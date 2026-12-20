use super::{Event, TRAY, pixels};
use anyhow::{Result, ensure};
use std::ptr::null;
use windows_sys::Win32::Foundation::{HWND, POINT};
use windows_sys::Win32::UI::Shell::*;
use windows_sys::Win32::UI::WindowsAndMessaging::*;
use windows_sys::core::w;

pub(super) struct Tray {
    data: NOTIFYICONDATAW,
    menu: HMENU,
}

impl Tray {
    pub fn new(hwnd: HWND, rgba: Vec<u8>) -> Result<Self> {
        let mut data = NOTIFYICONDATAW {
            cbSize: size_of::<NOTIFYICONDATAW>() as u32,
            hWnd: hwnd,
            uID: 1,
            uFlags: NIF_ICON | NIF_MESSAGE | NIF_TIP | NIF_SHOWTIP,
            uCallbackMessage: TRAY,
            hIcon: pixels::icon(rgba)?,
            Anonymous: NOTIFYICONDATAW_0 {
                uVersion: NOTIFYICON_VERSION_4,
            },
            ..Default::default()
        };
        for (out, unit) in data.szTip.iter_mut().zip("RustWhisper".encode_utf16()) {
            *out = unit;
        }
        let menu = unsafe { CreatePopupMenu() };
        let tray = Self { data, menu };
        unsafe {
            ensure!(
                !menu.is_null()
                    && AppendMenuW(menu, MF_STRING, 1, w!("&Abrir")) != 0
                    && AppendMenuW(menu, MF_STRING, 2, w!("&Sair")) != 0
                    && tray.register(),
                "Não consegui colocar o RustWhisper na bandeja."
            );
        }
        Ok(tray)
    }

    pub fn register(&self) -> bool {
        unsafe {
            (Shell_NotifyIconW(NIM_ADD, &self.data) != 0
                || Shell_NotifyIconW(NIM_MODIFY, &self.data) != 0)
                && Shell_NotifyIconW(NIM_SETVERSION, &self.data) != 0
        }
    }

    pub fn action(&self, message: isize) -> Option<Event> {
        const KEY_SELECT: u32 = NIN_SELECT | NINF_KEY;
        match message as u32 & 0xffff {
            WM_LBUTTONDBLCLK | KEY_SELECT => Some(Event::Open),
            WM_CONTEXTMENU => Some(self.popup()),
            _ => None,
        }
    }

    fn popup(&self) -> Event {
        let hwnd = self.data.hWnd;
        unsafe {
            let mut p = POINT::default();
            GetCursorPos(&mut p);
            // Só o menu da bandeja exige primeiro plano para fechar ao clicar fora.
            SetForegroundWindow(hwnd);
            let command = TrackPopupMenu(
                self.menu,
                TPM_RETURNCMD | TPM_NONOTIFY | TPM_RIGHTBUTTON | TPM_BOTTOMALIGN,
                p.x,
                p.y,
                0,
                hwnd,
                null(),
            );
            PostMessageW(hwnd, WM_NULL, 0, 0);
            match command {
                1 => Event::Open,
                2 => Event::Quit,
                _ => {
                    Shell_NotifyIconW(NIM_SETFOCUS, &self.data);
                    Event::Draw
                }
            }
        }
    }
}

impl Drop for Tray {
    fn drop(&mut self) {
        unsafe {
            Shell_NotifyIconW(NIM_DELETE, &self.data);
            DestroyMenu(self.menu);
            DestroyIcon(self.data.hIcon);
        }
    }
}
