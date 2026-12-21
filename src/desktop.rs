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

impl PanelWindow {
    pub fn hidden(self) -> bool {
        self.0 != 0 && unsafe { IsWindowVisible(self.0 as _) == 0 }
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
                match event {
                    Event::Open | Event::TrayLost => {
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
