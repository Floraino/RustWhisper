use super::Event;
use windows_sys::Win32::Foundation::{HWND, POINT};
use windows_sys::Win32::UI::Controls::WM_MOUSELEAVE;
use windows_sys::Win32::UI::Input::KeyboardAndMouse::*;
use windows_sys::Win32::UI::WindowsAndMessaging::*;

#[derive(Default)]
pub(super) struct Pointer {
    pub down: bool,
    last: Option<(i32, i32)>,
}

impl Pointer {
    pub fn event(&mut self, message: u32, x: i32, y: i32) -> Option<Event> {
        let point = Some((x, y));
        match message {
            WM_LBUTTONDOWN => {
                self.down = true;
                self.last = point;
                Some(Event::Down(x, y))
            }
            WM_LBUTTONUP if self.down => {
                self.down = false;
                self.last = None;
                Some(Event::Up(x, y))
            }
            WM_MOUSEMOVE if self.last != point => {
                self.last = point;
                Some(Event::Move(x, y))
            }
            WM_MOUSELEAVE if !self.down => {
                self.last = None;
                Some(Event::Leave)
            }
            WM_RBUTTONUP => Some(Event::Meeting),
            _ => None,
        }
    }

    pub fn input(&mut self, hwnd: HWND, message: u32, p: POINT) -> Option<Event> {
        let event = self.event(message, p.x, p.y);
        unsafe {
            if message == WM_MOUSEMOVE {
                TrackMouseEvent(&mut TRACKMOUSEEVENT {
                    cbSize: size_of::<TRACKMOUSEEVENT>() as u32,
                    dwFlags: TME_LEAVE,
                    hwndTrack: hwnd,
                    ..Default::default()
                });
            }
            match event {
                Some(Event::Down(..)) => {
                    SetCapture(hwnd);
                }
                Some(Event::Up(..)) => {
                    ReleaseCapture();
                }
                _ => {}
            }
        }
        event
    }

    pub fn drag(&mut self, hwnd: HWND) -> Option<Event> {
        // Sem foco, o Windows pode deixar de enviar movimentos fora da janela.
        if !self.down {
            return None;
        }
        unsafe {
            let mut p = POINT::default();
            if GetCursorPos(&mut p) == 0 {
                return None;
            }
            let key = if GetSystemMetrics(SM_SWAPBUTTON) == 0 {
                VK_LBUTTON
            } else {
                VK_RBUTTON
            };
            let message = if GetAsyncKeyState(key.into()) < 0 {
                WM_MOUSEMOVE
            } else {
                WM_LBUTTONUP
            };
            self.input(hwnd, message, p)
        }
    }
}
