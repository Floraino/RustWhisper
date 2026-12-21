use crate::{
    controller::{Action, Live, meeting::Command, note::input_target},
    overlay::Bubble,
    ui,
};
use anyhow::{Context, Result};
use eframe::egui::{self, ViewportCommand};
use raw_window_handle::{HasWindowHandle, RawWindowHandle};
use rustwhisper::float_window::{Event, Window};
use std::path::PathBuf;
use std::{
    ffi::{CString, c_char, c_void},
    sync::{
        Arc, Mutex,
        atomic::{AtomicBool, AtomicI64, Ordering},
        mpsc::Sender,
    },
};

unsafe extern "C" {
    fn rw_panel_prepare(view: *mut c_void) -> bool;
    fn rw_panel_motion() -> bool;
    fn rw_panel_is_key() -> bool;
    fn rw_panel_hidden() -> bool;
    fn rw_panel_show();
    fn rw_choose(
        kind: i32,
        folder: *const c_char,
        name: *const c_char,
        out: *mut u8,
        cap: usize,
    ) -> isize;
}

#[derive(Clone, Copy, Default)]
pub struct PanelWindow;

impl PanelWindow {
    pub fn foreground(self) -> bool {
        unsafe { rw_panel_is_key() }
    }

    pub fn hidden(self) -> bool {
        unsafe { rw_panel_hidden() }
    }

    // winit agenda o desenho pelo loop do aplicativo mesmo com a janela oculta.
    pub fn paint(self) {}

    pub fn wake(self, ctx: &egui::Context) {
        ctx.request_repaint()
    }
}

pub fn choose_database(_: PanelWindow) -> Result<Option<PathBuf>> {
    choose_file(0)
}

pub fn choose_media(_: PanelWindow) -> Result<Option<PathBuf>> {
    choose_file(3)
}

pub fn choose_backup(_: PanelWindow, save: bool) -> Result<Option<PathBuf>> {
    choose_file(if save { 2 } else { 1 })
}

fn choose_file(kind: i32) -> Result<Option<PathBuf>> {
    let save = kind == 2;
    let dir = if save {
        let dir = rustwhisper::engine::data_dir()?.join("backups");
        std::fs::create_dir_all(&dir)?;
        CString::new(dir.to_str().context("Pasta de backup inválida.")?)?
    } else {
        CString::default()
    };
    let name = CString::new(
        jiff::Zoned::now()
            .strftime("RustWhisper-%Y-%m-%d_%H-%M-%S.rwb")
            .to_string(),
    )?;
    let mut path = [0; 4096];
    let size = unsafe {
        rw_choose(
            kind,
            dir.as_ptr(),
            name.as_ptr(),
            path.as_mut_ptr(),
            path.len(),
        )
    };
    selection(&path, size, save).map_err(anyhow::Error::msg)
}

pub struct Desktop {
    pub panel: PanelWindow,
    pub window: Option<Arc<Window>>,
    pub motion: bool,
    pub corner_error: Option<String>,
    quitting: Arc<AtomicBool>,
}

impl Desktop {
    pub fn new(
        cc: &eframe::CreationContext<'_>,
        state: Arc<Mutex<Live>>,
        actions: Sender<Action>,
        focused_field: Arc<AtomicI64>,
    ) -> Self {
        let motion = unsafe { rw_panel_motion() };
        let panel = PanelWindow;
        let quitting = Arc::new(AtomicBool::new(false));
        let quit = quitting.clone();
        let ctx = cc.egui_ctx.clone();
        let ready = match cc.window_handle().map(|h| h.as_raw()) {
            Ok(RawWindowHandle::AppKit(handle)) => unsafe {
                rw_panel_prepare(handle.ns_view.as_ptr())
            },
            _ => false,
        };
        let window = (|| {
            if !ready {
                return None;
            }
            let mut bubble = Bubble::new(motion)?;
            Window::open(ui::icon().rgba, move |event, area| {
                let view = state.lock().unwrap().clone();
                let (frame, mut action) = bubble.frame(event, area, &view);
                if event == Event::Meeting {
                    action = Some(Action::Meeting(Command::Open));
                }
                if matches!(event, Event::Open | Event::Quit)
                    || matches!(action, Some(Action::Meeting(Command::Open)))
                {
                    unsafe { rw_panel_show() };
                    ctx.send_viewport_cmd(ViewportCommand::Visible(true));
                    ctx.send_viewport_cmd(ViewportCommand::Focus);
                    if event == Event::Quit {
                        // Passe pela mesma verificação de notas e reuniões do botão de fechar.
                        quit.store(true, Ordering::Release);
                        ctx.send_viewport_cmd(ViewportCommand::Close);
                    }
                    ctx.request_repaint();
                }
                if let Some(mut action) = action {
                    if matches!(action, Action::Start(None))
                        && let Some(id) = input_target(
                            false,
                            panel.foreground(),
                            focused_field.load(Ordering::Acquire),
                        )
                    {
                        action = Action::StartField(id);
                    }
                    let _ = actions.send(action);
                }
                frame
            })
            .map(Arc::new)
        })();
        Self {
            panel,
            window,
            motion,
            corner_error: (!ready).then(|| "Não consegui preparar a janela do Mac.".into()),
            quitting,
        }
    }

    pub fn can_hide(&self) -> bool {
        self.window.is_some() && !self.quitting.load(Ordering::Acquire)
    }

    pub fn close(&self, ctx: &egui::Context) {
        if self.can_hide() {
            ctx.send_viewport_cmd(ViewportCommand::CancelClose);
            ctx.send_viewport_cmd(ViewportCommand::Visible(false));
        } else {
            ctx.send_viewport_cmd(ViewportCommand::Close);
        }
    }
}

fn selection(
    bytes: &[u8],
    count: isize,
    save: bool,
) -> std::result::Result<Option<PathBuf>, &'static str> {
    const INVALID: &str = "Não consegui abrir o arquivo selecionado.";
    if count == 0 {
        return Ok(None);
    }
    let path =
        std::str::from_utf8(bytes.get(..count as usize).ok_or(INVALID)?).map_err(|_| INVALID)?;
    let mut choice = PathBuf::from(path);
    if !choice.is_absolute() || path.contains('\0') {
        return Err(INVALID);
    }
    if save
        && !choice
            .extension()
            .is_some_and(|e| e.eq_ignore_ascii_case("rwb"))
    {
        choice.as_mut_os_string().push(".rwb");
    }
    Ok(Some(choice))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn cancel_or_invalid_selection_never_opens_a_file() {
        assert_eq!(selection(b"", 0, false), Ok(None));
        assert!(selection(b"", -1, true).is_err());
        assert!(selection(b"teste", 20, true).is_err());
        assert!(selection(b"\xff", 1, true).is_err());
        assert!(selection(b"relativo", 8, false).is_err());
    }

    #[test]
    fn save_adds_the_extension_only_once() {
        let path = if cfg!(windows) { "C:/teste" } else { "/teste" };
        for tail in ["", ".rwb"] {
            let value = format!("{path}{tail}");
            let selected = selection(value.as_bytes(), value.len() as isize, true)
                .unwrap()
                .unwrap();
            assert_eq!(selected, PathBuf::from(format!("{path}.rwb")));
        }
    }
}
