use crate::{
    controller::{Action, Live},
    overlay::Bubble,
    ui,
};
use eframe::egui::{self, ViewportCommand};
use raw_window_handle::{HasWindowHandle, RawWindowHandle};
use rustwhisper::float_window::{Event, Window};
use std::sync::{
    Arc, Mutex,
    atomic::{AtomicBool, Ordering},
    mpsc::Sender,
};
use windows_sys::Win32::UI::WindowsAndMessaging::*;

// Janelas ocultas não recebem o WM_PAINT que encerra a espera ativa do eframe.
// Entregue somente os quadros pendentes, sem manter um temporizador em repouso.
#[derive(Clone, Copy, Default)]
pub struct PanelWindow(isize);

pub fn choose_database(panel: PanelWindow) -> anyhow::Result<Option<std::path::PathBuf>> {
    choose_file(
        panel,
        "Escolha uma cópia de transcriptions.db",
        "Banco do OpenWhispr\0*.db;*.sqlite;*.sqlite3\0\0",
        None,
        false,
    )
}

pub fn choose_media(panel: PanelWindow) -> anyhow::Result<Option<std::path::PathBuf>> {
    choose_file(
        panel,
        "Escolha um arquivo de áudio ou vídeo",
        "Áudio e vídeo\0*.wav;*.mp3;*.m4a;*.ogg;*.opus;*.mp4;*.mov;*.webm\0\0",
        None,
        false,
    )
}

pub fn choose_backup(panel: PanelWindow, save: bool) -> anyhow::Result<Option<std::path::PathBuf>> {
    let dir = rustwhisper::engine::data_dir()?.join("backups");
    if save {
        std::fs::create_dir_all(&dir)?;
    }
    choose_file(
        panel,
        if save {
            "Salvar backup em um novo arquivo"
        } else {
            "Abrir backup do RustWhisper"
        },
        "Backup do RustWhisper (*.rwb)\0*.rwb\0\0",
        Some(&dir),
        save,
    )
}

fn choose_file(
    panel: PanelWindow,
    title: &str,
    filter: &str,
    folder: Option<&std::path::Path>,
    save: bool,
) -> anyhow::Result<Option<std::path::PathBuf>> {
    use std::os::windows::ffi::{OsStrExt, OsStringExt};
    use windows_sys::Win32::UI::Controls::Dialogs::*;
    let mut path = vec![0u16; 32768];
    let filter: Vec<_> = filter.encode_utf16().collect();
    let title: Vec<_> = title.encode_utf16().chain([0]).collect();
    let dir = folder.map(|p| p.as_os_str().encode_wide().chain([0]).collect::<Vec<_>>());
    let extension = [b'r' as u16, b'w' as u16, b'b' as u16, 0];
    if save {
        let name = jiff::Zoned::now()
            .strftime("RustWhisper-%Y-%m-%d_%H-%M-%S.rwb")
            .to_string();
        for (dst, c) in path.iter_mut().zip(name.encode_utf16()) {
            *dst = c;
        }
    }
    let mut params = OPENFILENAMEW {
        lStructSize: std::mem::size_of::<OPENFILENAMEW>() as u32,
        hwndOwner: panel.0 as _,
        lpstrFile: path.as_mut_ptr(),
        nMaxFile: path.len() as u32,
        lpstrFilter: filter.as_ptr(),
        lpstrTitle: title.as_ptr(),
        lpstrInitialDir: dir.as_ref().map_or(std::ptr::null(), |d| d.as_ptr()),
        lpstrDefExt: if save {
            extension.as_ptr()
        } else {
            std::ptr::null()
        },
        Flags: OFN_DONTADDTORECENT
            | OFN_NOCHANGEDIR
            | if save {
                OFN_NOTESTFILECREATE | OFN_HIDEREADONLY
            } else {
                OFN_FILEMUSTEXIST
            }
            | OFN_PATHMUSTEXIST
            | OFN_EXPLORER,
        ..Default::default()
    };
    let selected = unsafe {
        if save {
            GetSaveFileNameW(&mut params)
        } else {
            GetOpenFileNameW(&mut params)
        }
    };
    if selected == 0 {
        anyhow::ensure!(
            unsafe { CommDlgExtendedError() } == 0,
            "Falha ao abrir arquivo."
        );
        return Ok(None);
    }
    let end = path.iter().position(|&c| c == 0).unwrap_or(path.len());
    let mut choice = std::path::PathBuf::from(std::ffi::OsString::from_wide(&path[..end]));
    if save
        && !choice
            .extension()
            .is_some_and(|ext| ext.eq_ignore_ascii_case("rwb"))
    {
        choice.as_mut_os_string().push(".rwb");
    }
    Ok(Some(choice))
}

impl PanelWindow {
    pub fn foreground(self) -> bool {
        self.0 != 0 && unsafe { GetForegroundWindow() as isize == self.0 }
    }

    pub fn hidden(self) -> bool {
        self.0 != 0 && unsafe { IsWindowVisible(self.0 as _) == 0 }
    }

    pub fn raise(self) {
        if self.0 != 0 {
            rustwhisper::windows::raise(self.0);
        }
    }

    pub fn paint(self) {
        if self.0 != 0 {
            unsafe {
                PostMessageW(self.0 as _, WM_PAINT, 0, 0);
            }
        }
    }

    pub fn wake(self, ctx: &egui::Context) {
        if self.hidden() {
            self.paint()
        } else {
            ctx.request_repaint()
        }
    }
}

pub struct Desktop {
    pub panel: PanelWindow,
    pub window: Option<Arc<Window>>,
    pub motion: bool,
    pub corner_error: Option<String>,
    close_exits: Arc<AtomicBool>,
}

impl Desktop {
    pub fn new(
        cc: &eframe::CreationContext<'_>,
        state: Arc<Mutex<Live>>,
        actions: Sender<Action>,
        focused_field: Arc<std::sync::atomic::AtomicI64>,
    ) -> Self {
        let mut enabled = 1i32;
        unsafe {
            SystemParametersInfoW(SPI_GETCLIENTAREAANIMATION, 0, (&raw mut enabled).cast(), 0);
        }
        let motion = enabled != 0;
        let close_exits = Arc::new(AtomicBool::new(false));
        let quit = close_exits.clone();
        let ctx = cc.egui_ctx.clone();
        let mut corner_error = None;
        let mut panel = PanelWindow::default();
        let window = (|| {
            let RawWindowHandle::Win32(handle) = cc.window_handle().ok()?.as_raw() else {
                return None;
            };
            let hwnd = handle.hwnd.get();
            panel = PanelWindow(hwnd);
            corner_error = rustwhisper::windows::corners::round(hwnd)
                .err()
                .map(|e| e.to_string());
            let mut bubble = Bubble::new(motion)?;
            Window::open(ui::icon().rgba, move |event, area| {
                let hwnd = hwnd as *mut _;
                if event == Event::Meeting {
                    let _ =
                        actions.send(Action::Meeting(crate::controller::meeting::Command::Open));
                }
                match event {
                    Event::Meeting | Event::Open | Event::TrayLost => {
                        if event == Event::TrayLost {
                            quit.store(true, Ordering::Release);
                        }
                        unsafe {
                            ShowWindowAsync(
                                hwnd,
                                if IsIconic(hwnd) != 0 {
                                    SW_RESTORE
                                } else {
                                    SW_SHOW
                                },
                            );
                            SetForegroundWindow(hwnd);
                        }
                        ctx.send_viewport_cmd(ViewportCommand::Visible(true));
                        ctx.send_viewport_cmd(ViewportCommand::Focus);
                        ctx.request_repaint();
                    }
                    Event::Quit => {
                        quit.store(true, Ordering::Release);
                        unsafe {
                            PostMessageW(hwnd, WM_CLOSE, 0, 0);
                            // O eframe só confirma o fechamento ao processar um quadro.
                            PostMessageW(hwnd, WM_PAINT, 0, 0);
                        }
                        ctx.request_repaint();
                    }
                    _ => {}
                }
                let view = state.lock().unwrap().clone();
                let (frame, action) = bubble.frame(event, area, &view);
                if let Some(action) = action {
                    if matches!(
                        action,
                        Action::ShowProposal
                            | Action::Meeting(crate::controller::meeting::Command::Open)
                    ) {
                        unsafe {
                            ShowWindowAsync(
                                hwnd,
                                if IsIconic(hwnd) != 0 {
                                    SW_RESTORE
                                } else {
                                    SW_SHOW
                                },
                            );
                            SetForegroundWindow(hwnd);
                        }
                        ctx.send_viewport_cmd(ViewportCommand::Visible(true));
                        ctx.send_viewport_cmd(ViewportCommand::Focus);
                        ctx.request_repaint();
                    }
                    let action = if matches!(action, Action::Start(None))
                        && let Some(id) = crate::controller::note::input_target(
                            false,
                            panel.foreground(),
                            focused_field.load(Ordering::Acquire),
                        ) {
                        Action::StartField(id)
                    } else {
                        action
                    };
                    let _ = actions.send(action);
                }
                frame
            })
            .ok()
            .map(Arc::new)
        })();
        Self {
            panel,
            window,
            motion,
            corner_error,
            close_exits,
        }
    }
    pub fn can_hide(&self) -> bool {
        self.window.is_some() && !self.close_exits.load(Ordering::Acquire)
    }
    pub fn close(&self, ctx: &egui::Context) {
        if self.can_hide() {
            ctx.send_viewport_cmd(ViewportCommand::CancelClose);
            ctx.send_viewport_cmd(ViewportCommand::Visible(false));
            self.panel.paint();
        } else {
            ctx.send_viewport_cmd(ViewportCommand::Close);
        }
    }
}
