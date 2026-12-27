use super::shortcut::{Event, State};
use super::{ForegroundMonitor, Shortcut, Target};
use anyhow::{Context, Result, ensure};
use std::ptr::{null, null_mut};
use std::sync::atomic::{AtomicBool, AtomicU32, Ordering};
use std::sync::{Arc, mpsc};
use std::thread;
use windows_sys::Win32::Foundation::WAIT_FAILED;
use windows_sys::Win32::System::Threading::GetCurrentThreadId;
use windows_sys::Win32::UI::Input::KeyboardAndMouse::*;
use windows_sys::Win32::UI::WindowsAndMessaging::*;

enum Command {
    Change(Shortcut),
    Suspend(bool),
}

type Request = (Command, mpsc::Sender<Result<()>>);

#[must_use]
pub struct Hotkey {
    thread_id: u32,
    worker: Option<thread::JoinHandle<()>>,
    commands: mpsc::Sender<Request>,
    registered: AtomicBool,
    recorded: Arc<AtomicU32>,
}

impl Hotkey {
    pub fn is_registered(&self) -> bool {
        self.registered.load(Ordering::Relaxed)
            && self
                .worker
                .as_ref()
                .is_some_and(|worker| !worker.is_finished())
    }

    pub fn change(&self, shortcut: Shortcut) -> Result<()> {
        self.command(Command::Change(shortcut))?;
        self.registered.store(true, Ordering::Relaxed);
        Ok(())
    }

    pub fn suspend(&self, paused: bool) -> Result<()> {
        self.command(Command::Suspend(paused))
    }

    pub fn recorded(&self) -> Option<Shortcut> {
        match self.recorded.swap(0, Ordering::Relaxed) {
            0 => None,
            code => Shortcut::from_code(code).ok(),
        }
    }

    fn command(&self, command: Command) -> Result<()> {
        const STOPPED: &str = "O serviço de atalhos está indisponível.";
        ensure!(unsafe { GetCurrentThreadId() } != self.thread_id, STOPPED);
        let (reply, result) = mpsc::channel();
        ensure!(self.commands.send((command, reply)).is_ok(), STOPPED);
        // Se a fila do Windows estiver cheia, o laço verifica o canal ao expirar a espera.
        unsafe {
            PostThreadMessageW(self.thread_id, WM_APP, 0, 0);
        }
        result.recv().context(STOPPED)?
    }
}

impl Drop for Hotkey {
    fn drop(&mut self) {
        if let Some(worker) = self.worker.take()
            && !worker.is_finished()
            && unsafe { PostThreadMessageW(self.thread_id, WM_QUIT, 0, 0) } != 0
            && worker.thread().id() != thread::current().id()
        {
            let _ = worker.join();
        }
    }
}

fn register(id: i32, key: Shortcut) -> bool {
    unsafe { RegisterHotKey(null_mut(), id, key.modifiers | MOD_NOREPEAT, key.vk.into()) != 0 }
}

fn unregister(id: i32) -> bool {
    unsafe { UnregisterHotKey(null_mut(), id) != 0 }
}

fn held(key: Shortcut) -> bool {
    unsafe { GetAsyncKeyState(key.vk.into()) < 0 }
}

pub fn listen(
    shortcut: Shortcut,
    on_press: impl Fn(bool, Option<Target>) + Send + 'static,
    on_front: impl Fn() + Send + 'static,
) -> Result<Hotkey> {
    let (ready, started) = mpsc::sync_channel(1);
    let (commands, inbox) = mpsc::channel::<Request>();
    let recorded = Arc::new(AtomicU32::default());
    let capture = Arc::clone(&recorded);
    let worker = thread::Builder::new()
        .spawn(move || {
            let mut msg = MSG::default();
            unsafe {
                PeekMessageW(&mut msg, null_mut(), 0, 0, PM_NOREMOVE);
            }
            let Some(_monitor) = ForegroundMonitor::start() else {
                return;
            };
            // Um conflito do atalho não pode desativar a proteção da janela flutuante.
            let mut state = State::default();
            let registered = state
                .change(shortcut, held(shortcut), register, unregister)
                .is_ok();
            if ready
                .send((unsafe { GetCurrentThreadId() }, registered))
                .is_ok()
            {
                let mut front = None;
                loop {
                    let seen = Some(super::FOREGROUND_GENERATION.load(Ordering::SeqCst));
                    if front != seen {
                        front = seen;
                        on_front();
                    }
                    // Apenas Ctrl direito e teclas aguardando soltura precisam de consulta periódica.
                    let timeout = if state.needs_poll() { 10 } else { 1000 };
                    if unsafe {
                        MsgWaitForMultipleObjectsEx(
                            0,
                            null(),
                            timeout,
                            QS_ALLINPUT,
                            MWMO_INPUTAVAILABLE,
                        )
                    } == WAIT_FAILED
                    {
                        break;
                    }
                    let received =
                        unsafe { PeekMessageW(&mut msg, null_mut(), 0, 0, PM_REMOVE) } != 0;
                    if received && msg.message == WM_QUIT {
                        break;
                    }
                    if !received || msg.message == WM_APP {
                        match inbox.try_recv() {
                            Ok((command, reply)) => {
                                let result = match command {
                                    Command::Change(key) => {
                                        state.change(key, held(key), register, unregister)
                                    }
                                    Command::Suspend(paused) => {
                                        capture.store(0, Ordering::Relaxed);
                                        state.suspend(paused, state.active.is_some_and(held))
                                    }
                                };
                                let _ = reply.send(result);
                                continue;
                            }
                            Err(mpsc::TryRecvError::Disconnected) => break,
                            Err(mpsc::TryRecvError::Empty) => {}
                        }
                    }

                    let signal = received && state.matches(&msg);
                    let down = state.needs_poll() && state.active.is_some_and(held);
                    match state.sample(signal, down) {
                        Some(Event::Press(pressed)) => on_press(pressed, Target::capture()),
                        Some(Event::Recorded(key)) => capture.store(key.code(), Ordering::Relaxed),
                        None => {}
                    }
                }
            }
            if state.active.is_some_and(|key| key.vk != VK_RCONTROL) {
                unregister(state.id);
            }
        })
        .context("Não consegui iniciar o atalho.")?;
    let (thread_id, registered) = started
        .recv()
        .context("Não consegui acompanhar a janela ativa. Use os botões.")?;
    Ok(Hotkey {
        thread_id,
        worker: Some(worker),
        commands,
        registered: AtomicBool::new(registered),
        recorded,
    })
}
