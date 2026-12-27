//! Programas e páginas abertos, para a pessoa escolher no Modo Dev.
use super::*;
use windows_sys::Win32::Graphics::Dwm::{DWMWA_CLOAKED, DwmGetWindowAttribute};

/// Programa e título das janelas visíveis, sem este aplicativo.
pub fn running() -> Vec<(String, String)> {
    unsafe extern "system" fn add(window: HWND, list: isize) -> windows_sys::core::BOOL {
        let mut pid = 0;
        let mut cloaked = 0u32;
        unsafe {
            GetWindowThreadProcessId(window, &mut pid);
            DwmGetWindowAttribute(window, DWMWA_CLOAKED as u32, (&raw mut cloaked).cast(), 4);
        }
        let tool = unsafe { GetWindowLongW(window, GWL_EXSTYLE) } as u32 & WS_EX_TOOLWINDOW != 0;
        if unsafe { IsWindowVisible(window) } != 0
            && !tool
            && cloaked == 0
            && pid != std::process::id()
        {
            let title = window_title(window);
            if !title.trim().is_empty()
                && let Some(name) = front_name(window)
            {
                unsafe { (*(list as *mut Vec<(String, String)>)).push((name, title)) };
            }
        }
        1
    }
    let mut list = vec![];
    unsafe { EnumWindows(Some(add), &raw mut list as isize) };
    list
}
