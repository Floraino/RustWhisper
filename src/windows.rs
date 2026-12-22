pub mod corners;
#[path = "windows/hotkey.rs"]
mod hotkey;
pub mod instance;
mod multiline;
#[path = "windows/shortcut.rs"]
mod shortcut;
pub mod startup;
pub use hotkey::{Hotkey, listen};
pub use shortcut::Shortcut;

use anyhow::{Result, ensure};
use std::ptr::null_mut;
use std::sync::atomic::{AtomicU64, AtomicUsize, Ordering};
use std::thread;
use std::time::{Duration, Instant};
use windows_sys::Win32::Foundation::HWND;
use windows_sys::Win32::UI::Accessibility::{HWINEVENTHOOK, SetWinEventHook, UnhookWinEvent};
use windows_sys::Win32::UI::Input::KeyboardAndMouse::*;
use windows_sys::Win32::UI::WindowsAndMessaging::*;

// Mesmo voltando à janela original entre duas verificações, o ditado perde o destino.
static FOREGROUND_GENERATION: AtomicU64 = AtomicU64::new(0);
static MONITORS: AtomicUsize = AtomicUsize::new(0);

struct ForegroundMonitor(HWINEVENTHOOK);

impl ForegroundMonitor {
    fn start() -> Option<Self> {
        let hook = unsafe {
            SetWinEventHook(
                EVENT_SYSTEM_FOREGROUND,
                EVENT_SYSTEM_FOREGROUND,
                null_mut(),
                Some(foreground_changed),
                0,
                0,
                WINEVENT_OUTOFCONTEXT,
            )
        };
        if hook.is_null() {
            return None;
        }
        MONITORS.fetch_add(1, Ordering::SeqCst);
        Some(Self(hook))
    }
}

impl Drop for ForegroundMonitor {
    fn drop(&mut self) {
        MONITORS.fetch_sub(1, Ordering::SeqCst);
        FOREGROUND_GENERATION.fetch_add(1, Ordering::SeqCst);
        unsafe { UnhookWinEvent(self.0) };
    }
}

extern "system" fn foreground_changed(
    _: HWINEVENTHOOK,
    _: u32,
    _: HWND,
    _: i32,
    _: i32,
    _: u32,
    _: u32,
) {
    FOREGROUND_GENERATION.fetch_add(1, Ordering::SeqCst);
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Target {
    window: usize,
    focus: usize,
    pid: u32,
    generation: u64,
}

impl Target {
    fn monitored_generation() -> Option<u64> {
        (MONITORS.load(Ordering::SeqCst) > 0).then(|| FOREGROUND_GENERATION.load(Ordering::SeqCst))
    }

    pub fn capture() -> Option<Self> {
        let generation = Self::monitored_generation()?;
        let mut gui = GUITHREADINFO {
            cbSize: size_of::<GUITHREADINFO>() as u32,
            ..Default::default()
        };
        let mut pid = 0;
        let mut focus_pid = 0;
        unsafe {
            if GetGUIThreadInfo(0, &mut gui) == 0
                || GetWindowThreadProcessId(gui.hwndActive, &mut pid) == 0
                || GetWindowThreadProcessId(gui.hwndFocus, &mut focus_pid) == 0
            {
                return None;
            }
            Self::from_gui(&gui, GetForegroundWindow(), pid, focus_pid).filter(|target| {
                target.generation == generation && Self::monitored_generation() == Some(generation)
            })
        }
    }

    fn from_gui(gui: &GUITHREADINFO, foreground: HWND, pid: u32, focus_pid: u32) -> Option<Self> {
        const BUSY: u32 = GUI_INMENUMODE | GUI_POPUPMENUMODE | GUI_SYSTEMMENUMODE | GUI_INMOVESIZE;
        if foreground.is_null()
            || gui.hwndActive != foreground
            || gui.hwndFocus.is_null()
            || gui.flags & BUSY != 0
            || pid == 0
            || pid == std::process::id()
            || pid != focus_pid
        {
            return None;
        }
        Some(Self {
            window: foreground as usize,
            focus: gui.hwndFocus as usize,
            pid,
            generation: FOREGROUND_GENERATION.load(Ordering::SeqCst),
        })
    }

    fn matches(&self, current: Option<Self>) -> bool {
        current == Some(*self)
    }

    pub fn is_current(&self) -> bool {
        self.matches(Self::capture())
    }

    pub fn supports_lines(&self) -> bool {
        self.is_current() && multiline::supported(self.focus as HWND)
    }

    pub fn insert(&self, text: &str, send_enter: bool) -> Result<()> {
        let multiline = text.contains(['\r', '\n', '\t']);
        let events = if multiline {
            encode_events("", send_enter)
        } else {
            input_events(text, send_enter)?
        };
        let count = u32::try_from(events.len())?;
        let start = Instant::now();
        loop {
            let held = modifiers_down(|vk| unsafe { GetAsyncKeyState(vk) });
            ensure!(
                self.is_current(),
                "O foco mudou. Copie o texto manualmente."
            );
            if !held {
                break;
            }
            ensure!(
                start.elapsed() < Duration::from_millis(400),
                "Tecla modificadora pressionada. Copie o texto manualmente."
            );
            thread::sleep(Duration::from_millis(10));
        }
        if multiline {
            multiline::replace(self.focus as HWND, text, || self.is_current())?;
            if !send_enter {
                return Ok(());
            }
            ensure!(
                self.is_current() && !modifiers_down(|vk| unsafe { GetAsyncKeyState(vk) }),
                "Texto inserido. O foco ou as teclas mudaram e o Enter foi cancelado."
            );
        }
        // SendInput não fixa o destino. Envie um só lote logo após conferir o foco.
        let sent = unsafe { SendInput(count, events.as_ptr(), size_of::<INPUT>() as i32) };
        ensure!(
            sent == count,
            "O Windows não recebeu todo o texto. Confira antes de copiar."
        );
        Ok(())
    }
}

/// Destino do ditado para escolher o tom. O título não sai desta consulta.
pub fn front_app() -> Option<usize> {
    use std::os::windows::io::{AsRawHandle, FromRawHandle, OwnedHandle};
    use windows_sys::Win32::System::Threading::{
        OpenProcess, PROCESS_QUERY_LIMITED_INFORMATION, QueryFullProcessImageNameW,
    };
    let window = unsafe { GetForegroundWindow() };
    let program = || {
        let mut class = [0u16; 64];
        let len = unsafe { GetClassNameW(window, class.as_mut_ptr(), class.len() as i32) };
        // O console clássico informa o programa que roda dentro dele.
        if String::from_utf16_lossy(&class[..len.max(0) as usize]) == "ConsoleWindowClass" {
            return Some("conhost".into());
        }
        let mut pid = 0;
        let raw = unsafe {
            GetWindowThreadProcessId(window, &mut pid);
            OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, 0, pid)
        };
        if raw.is_null() {
            return None;
        }
        let process = unsafe { OwnedHandle::from_raw_handle(raw) };
        let mut path = [0u16; 1024];
        let mut len = path.len() as u32;
        let ok = unsafe {
            QueryFullProcessImageNameW(process.as_raw_handle(), 0, path.as_mut_ptr(), &mut len)
        };
        if ok == 0 {
            return None;
        }
        let path = String::from_utf16_lossy(&path[..len as usize]);
        Some(
            std::path::Path::new(&path)
                .file_stem()?
                .to_str()?
                .to_owned(),
        )
    };
    crate::tone::find(&program().unwrap_or_default(), || {
        let mut title = [0u16; 1024];
        let len = unsafe { GetWindowTextW(window, title.as_mut_ptr(), title.len() as i32) };
        String::from_utf16_lossy(&title[..len.max(0) as usize])
    })
}

fn input_events(text: &str, send_enter: bool) -> Result<Vec<INPUT>> {
    ensure!(
        !text.trim().is_empty()
            && !text
                .chars()
                .any(|c| c.is_control() || matches!(c, '\u{2028}' | '\u{2029}')),
        "Texto vazio, com quebra de linha ou controle. Copie manualmente."
    );
    Ok(encode_events(text, send_enter))
}

fn encode_events(text: &str, send_enter: bool) -> Vec<INPUT> {
    let mut events = Vec::with_capacity((text.len() + usize::from(send_enter)) * 2);
    let mut pair = |vk, scan, flags| {
        for flags in [flags, flags | KEYEVENTF_KEYUP] {
            events.push(INPUT {
                r#type: INPUT_KEYBOARD,
                Anonymous: INPUT_0 {
                    ki: KEYBDINPUT {
                        wVk: vk,
                        wScan: scan,
                        dwFlags: flags,
                        ..Default::default()
                    },
                },
            });
        }
    };
    for unit in text.encode_utf16() {
        pair(0, unit, KEYEVENTF_UNICODE);
    }
    if send_enter {
        pair(VK_RETURN, 0, 0);
    }
    events
}

fn modifiers_down(key_state: impl Fn(i32) -> i16) -> bool {
    [VK_CONTROL, VK_MENU, VK_SHIFT, VK_LWIN, VK_RWIN]
        .into_iter()
        .any(|vk| key_state(i32::from(vk)) < 0)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reading_the_front_window_always_returns_a_known_destination() {
        assert!(front_app().is_none_or(|app| app < crate::tone::APPS.len()));
    }

    #[test]
    fn reject_own_app_missing_focus_and_uncertain_windows() {
        let mut gui = GUITHREADINFO {
            hwndActive: std::ptr::without_provenance_mut(1),
            hwndFocus: std::ptr::without_provenance_mut(2),
            ..Default::default()
        };
        let own = std::process::id();
        let external = own + 1;
        let capture =
            |gui: &GUITHREADINFO| Target::from_gui(gui, gui.hwndActive, external, external);
        assert!(capture(&gui).is_some());
        for (pid, focus_pid) in [(0, 0), (external, 0), (own, own), (external, own)] {
            assert!(Target::from_gui(&gui, gui.hwndActive, pid, focus_pid).is_none());
        }
        assert!(Target::from_gui(&gui, gui.hwndFocus, external, external).is_none());
        gui.flags = GUI_INMENUMODE;
        assert!(capture(&gui).is_none());
        gui.flags = 0;
        gui.hwndFocus = null_mut();
        assert!(capture(&gui).is_none());
    }

    #[test]
    fn reject_a_different_window_control_or_process() {
        let target = Target {
            window: 1,
            focus: 2,
            pid: 3,
            generation: 0,
        };
        assert!(target.matches(Some(target)));
        assert!(!target.matches(None));
        for (window, focus, pid) in [(4, 2, 3), (1, 4, 3), (1, 2, 4)] {
            assert!(!target.matches(Some(Target {
                window,
                focus,
                pid,
                ..target
            })));
        }
    }

    #[test]
    fn returning_to_the_same_window_does_not_restore_permission() {
        let gui = GUITHREADINFO {
            hwndActive: std::ptr::without_provenance_mut(1),
            hwndFocus: std::ptr::without_provenance_mut(2),
            ..Default::default()
        };
        let external = std::process::id() + 1;
        let capture = || Target::from_gui(&gui, gui.hwndActive, external, external);
        let original = capture().unwrap();
        assert!(original.matches(capture()));
        for window in [std::ptr::without_provenance_mut(3), gui.hwndActive] {
            foreground_changed(null_mut(), EVENT_SYSTEM_FOREGROUND, window, 0, 0, 0, 0);
        }
        assert!(!original.matches(capture()));
    }

    #[test]
    fn refuse_line_breaks_controls_and_empty_input() {
        for bad in [
            "",
            "  ",
            "a\rb",
            "a\nb",
            "a\tb",
            "a\0b",
            "a\u{1b}b",
            "a\u{85}b",
            "a\u{2028}b",
            "a\u{2029}b",
        ] {
            assert!(input_events(bad, false).is_err());
            assert!(input_events(bad, true).is_err());
        }
    }

    #[test]
    fn send_only_unicode_down_up_pairs_including_surrogates() {
        let events = input_events("ã 🐣", false).unwrap();
        let expected = [0xe3, 32, 0xd83d, 0xdc23];
        assert_eq!(events.len(), expected.len() * 2);
        for (pair, code) in events.as_chunks::<2>().0.iter().zip(expected) {
            for (event, flags) in pair
                .iter()
                .zip([KEYEVENTF_UNICODE, KEYEVENTF_UNICODE | KEYEVENTF_KEYUP])
            {
                assert_eq!(event.r#type, INPUT_KEYBOARD);
                let key = unsafe { event.Anonymous.ki };
                assert_eq!(key.wVk, 0);
                assert_eq!(key.wScan, code);
                assert_eq!(key.dwFlags, flags);
            }
        }
    }

    #[test]
    fn block_held_modifiers_but_ignore_old_presses() {
        assert!(!modifiers_down(|_| 1));
        for held in [VK_CONTROL, VK_MENU, VK_SHIFT, VK_LWIN, VK_RWIN] {
            assert!(modifiers_down(|vk| if vk == i32::from(held) {
                i16::MIN
            } else {
                0
            }));
        }
    }

    #[test]
    fn only_send_appends_a_single_enter_after_text() {
        let events = input_events("a", true).unwrap();
        assert_eq!(events.len(), 4);
        for (event, flags) in events[2..].iter().zip([0, KEYEVENTF_KEYUP]) {
            let key = unsafe { event.Anonymous.ki };
            assert_eq!(event.r#type, INPUT_KEYBOARD);
            assert_eq!(key.wVk, VK_RETURN);
            assert_eq!(key.wScan, 0);
            assert_eq!(key.dwFlags, flags);
        }
    }

    #[test]
    fn no_destination_without_monitoring() {
        assert_eq!(Target::monitored_generation(), None);
    }
}
