#[path = "windows/backdrop.rs"]
pub mod backdrop;
#[path = "windows/clipboard.rs"]
mod clipboard;
pub mod corners;
#[path = "windows/hotkey.rs"]
mod hotkey;
mod icon;
pub mod instance;
mod multiline;
mod running;
#[path = "windows/shortcut.rs"]
mod shortcut;
pub mod startup;
pub use hotkey::{Hotkey, listen};
pub use running::running;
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

const CLOSED: &str = "Não encontrei a janela onde você começou. Use Copiar no histórico.";
const MOVED: &str = "Não consegui voltar ao campo onde você começou. Use Copiar no histórico.";

// Mesmo voltando à janela original entre duas verificações, a escrita em andamento para.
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
    title: u64,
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
            title: title_key(&window_title(foreground)),
        })
    }

    // Fora dos navegadores, o título pode mudar sozinho enquanto a janela continua em foco.
    fn matches(&self, current: Option<Self>, browser: impl FnOnce() -> bool) -> bool {
        current.is_some_and(|c| {
            c == Self {
                title: c.title,
                ..*self
            } && (c.title == self.title || !browser())
        })
    }

    /// Mesma janela, controle e aba, ainda que o foco tenha saído e voltado.
    fn returned(&self, current: Option<Self>) -> Option<Self> {
        current.filter(|c| {
            *self
                == Self {
                    generation: self.generation,
                    ..*c
                }
        })
    }

    /// A janela onde o ditado começou ainda existe.
    pub fn is_reachable(&self) -> bool {
        let mut pid = 0;
        unsafe {
            GetWindowThreadProcessId(self.window as HWND, &mut pid);
        }
        pid == self.pid
    }

    /// Programa do destino e, só em navegadores, o título da janela.
    pub fn program(&self) -> Option<(String, String)> {
        let window = self.window as HWND;
        let name = front_name(window)?;
        let title = if crate::tone::is_host(&name) {
            window_title(window)
        } else {
            String::new()
        };
        Some((name, title))
    }

    pub fn icon(&self) -> Option<crate::float_types::Icon> {
        icon::of(self.window as HWND)
    }

    // O ditado pertence ao campo onde começou, então a janela dele volta para a frente.
    fn restore(&self) -> Result<Self> {
        if self.is_current() {
            return Ok(*self);
        }
        ensure!(self.is_reachable(), CLOSED);
        // Em outra linha de execução, um programa travado não prende o ditado.
        let handle = self.window;
        thread::spawn(move || {
            let window = handle as HWND;
            unsafe {
                if IsIconic(window) != 0 {
                    ShowWindowAsync(window, SW_RESTORE);
                }
            }
            bring_forward(window);
        });
        // Logo após voltar, a janela ainda descarta teclas. O foco precisa ficar parado.
        let start = Instant::now();
        let mut steady: Option<(Self, Instant)> = None;
        while start.elapsed() < Duration::from_millis(1200) {
            let found = self.returned(Self::capture());
            match (steady, found) {
                (Some((before, since)), Some(now)) if before == now => {
                    if since.elapsed() >= Duration::from_millis(200) {
                        return Ok(now);
                    }
                }
                _ => steady = found.map(|target| (target, Instant::now())),
            }
            thread::sleep(Duration::from_millis(15));
        }
        anyhow::bail!(MOVED)
    }

    pub fn is_current(&self) -> bool {
        self.matches(Self::capture(), || {
            program_name(self.window as HWND).is_some_and(|name| crate::tone::is_host(&name))
        })
    }

    pub fn supports_lines(&self) -> bool {
        self.is_reachable() && multiline::supported(self.focus as HWND)
    }

    pub fn insert(&self, text: &str, send_enter: bool) -> Result<()> {
        self.restore()?.write(text, send_enter)
    }

    fn write(&self, text: &str, send_enter: bool) -> Result<()> {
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
        // Quem manda enviar quer o texto inteiro na hora. Sem como guardar o que estava copiado,
        // ou num terminal em que o Ctrl+V não cola, o texto ainda é escrito.
        if send_enter
            && !multiline
            && front_name(self.window as HWND).is_some_and(|name| clipboard::accepts(&name))
            && clipboard::paste(text, true, || self.is_current())?
        {
            return Ok(());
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
    let window = unsafe { GetForegroundWindow() };
    crate::tone::find(&front_name(window).unwrap_or_default(), || {
        window_title(window)
    })
}

fn front_name(window: HWND) -> Option<String> {
    let mut class = [0u16; 64];
    let len = unsafe { GetClassNameW(window, class.as_mut_ptr(), class.len() as i32) };
    // O console clássico informa o programa que roda dentro dele.
    if String::from_utf16_lossy(&class[..len.max(0) as usize]) == "ConsoleWindowClass" {
        return Some("conhost".into());
    }
    program_name(window)
}

/// Ícone do programa em foco, para a bolinha.
pub fn front_icon() -> Option<crate::float_types::Icon> {
    icon::of(unsafe { GetForegroundWindow() })
}

/// Mostra uma janela deste programa e a traz para a frente.
pub fn raise(window: isize) {
    thread::spawn(move || {
        let window = window as HWND;
        unsafe {
            ShowWindowAsync(
                window,
                if IsIconic(window) != 0 {
                    SW_RESTORE
                } else {
                    SW_SHOW
                },
            );
        }
        bring_forward(window);
    });
}

// O Windows só deixa trocar de janela quem recebeu a última entrada. Ligar a fila de entrada
// à da janela em foco, só durante a chamada, dá essa permissão.
fn bring_forward(window: HWND) {
    use windows_sys::Win32::System::Threading::{AttachThreadInput, GetCurrentThreadId};
    unsafe {
        let front = GetForegroundWindow();
        let (own, thread) = (
            GetCurrentThreadId(),
            GetWindowThreadProcessId(front, null_mut()),
        );
        // Uma janela travada prenderia esta também.
        let attached = thread != 0
            && thread != own
            && IsHungAppWindow(front) == 0
            && IsHungAppWindow(window) == 0
            && AttachThreadInput(own, thread, 1) != 0;
        SetForegroundWindow(window);
        if attached {
            AttachThreadInput(own, thread, 0);
        }
    }
}

fn wide(text: &str) -> Vec<u16> {
    text.encode_utf16().chain([0]).collect()
}

fn window_title(window: HWND) -> String {
    let mut title = [0u16; 1024];
    let len = unsafe { GetWindowTextW(window, title.as_mut_ptr(), title.len() as i32) };
    String::from_utf16_lossy(&title[..len.max(0) as usize])
}

// Contadores como "(3) WhatsApp" mudam sozinhos e não indicam outra aba.
fn title_key(title: &str) -> u64 {
    use std::hash::{DefaultHasher, Hash, Hasher};
    let mut hash = DefaultHasher::new();
    let mut rest = title;
    while let Some(c) = rest.chars().next() {
        let counter = rest
            .strip_prefix('(')
            .and_then(|r| r.split_once(')'))
            .filter(|(n, _)| n.starts_with(|c: char| c.is_ascii_digit()) && n.len() < 8);
        if let Some((_, after)) = counter {
            rest = after;
            continue;
        }
        if c.is_alphanumeric() {
            c.hash(&mut hash);
        }
        rest = &rest[c.len_utf8()..];
    }
    hash.finish()
}

fn program_name(window: HWND) -> Option<String> {
    Some(program_path(window)?.file_stem()?.to_str()?.to_owned())
}

fn program_path(window: HWND) -> Option<std::path::PathBuf> {
    use std::os::windows::io::{AsRawHandle, FromRawHandle, OwnedHandle};
    use windows_sys::Win32::System::Threading::{
        OpenProcess, PROCESS_QUERY_LIMITED_INFORMATION, QueryFullProcessImageNameW,
    };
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
    (ok != 0).then(|| String::from_utf16_lossy(&path[..len as usize]).into())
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
            title: 5,
        };
        assert!(target.matches(Some(target), || false));
        let renamed = Some(Target { title: 6, ..target });
        assert!(target.matches(renamed, || false));
        assert!(!target.matches(renamed, || true));
        assert_ne!(title_key("Pedido 123"), title_key("Pedido 456"));
        assert!(!target.matches(None, || false));
        for (window, focus, pid) in [(4, 2, 3), (1, 4, 3), (1, 2, 4)] {
            assert!(!target.matches(
                Some(Target {
                    window,
                    focus,
                    pid,
                    ..target
                }),
                || false
            ));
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
        assert!(original.matches(capture(), || false));
        for window in [std::ptr::without_provenance_mut(3), gui.hwndActive] {
            foreground_changed(null_mut(), EVENT_SYSTEM_FOREGROUND, window, 0, 0, 0, 0);
        }
        assert!(!original.matches(capture(), || false));
    }

    #[test]
    fn dictation_returns_only_to_the_same_window_field_and_tab() {
        let target = Target {
            window: 1,
            focus: 2,
            pid: 3,
            generation: 0,
            title: title_key("(1) Projeto novo"),
        };
        let back = Target {
            generation: 9,
            title: title_key("(23) Projeto novo"),
            ..target
        };
        assert_eq!(target.returned(Some(back)), Some(back));
        assert_eq!(target.returned(None), None);
        for other in [
            Target { window: 4, ..back },
            Target { focus: 4, ..back },
            Target { pid: 4, ..back },
            Target {
                title: title_key("Outra aba"),
                ..back
            },
        ] {
            assert_eq!(target.returned(Some(other)), None);
        }
        assert!(!target.is_reachable());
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
    #[ignore = "Abre duas janelas de teste e troca o foco da área de trabalho"]
    fn text_returns_to_the_window_where_the_dictation_started() -> Result<()> {
        use std::io::{BufRead, BufReader, Write};
        use std::process::{Command, Stdio};
        const FORMS: &str = r#"
Add-Type -AssemblyName System.Windows.Forms
[Console]::OutputEncoding = New-Object Text.UTF8Encoding $false
$made = foreach ($n in 'Origem','Outra') {
  $f = New-Object Windows.Forms.Form; $f.Text = "Ensaio $n"; $f.Width = 320; $f.Height = 120
  $t = New-Object Windows.Forms.TextBox; $t.Dock = 'Fill'; $f.Controls.Add($t); $t.Select(0, 0); $f.Show(); ,@($f,$t) }
[Console]::Out.WriteLine("$($made[0][0].Handle) $($made[1][0].Handle)")
$read = [Console]::OpenStandardInput().ReadAsync((New-Object byte[] 8), 0, 8)
while (!$read.IsCompleted) { [Windows.Forms.Application]::DoEvents(); Start-Sleep -Milliseconds 10 }
[Console]::Out.WriteLine($made[0][1].Text + '|' + $made[1][1].Text)
"#;
        let mut child = Command::new("powershell.exe")
            .args(["-NoProfile", "-STA", "-Command", FORMS])
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .spawn()?;
        let mut lines = BufReader::new(child.stdout.take().unwrap()).lines();
        let handles: Vec<usize> = lines
            .next()
            .unwrap()?
            .split_whitespace()
            .map(|n| n.parse().unwrap())
            .collect();
        let _monitor = listen(Shortcut::new(true, true, true, 0x87)?, |_, _| (), || ())?;
        let focus = |window: usize| -> Result<Target> {
            bring_forward(window as HWND);
            for _ in 0..60 {
                thread::sleep(Duration::from_millis(25));
                if let Some(t) = Target::capture().filter(|t| t.window == window) {
                    return Ok(t);
                }
            }
            anyhow::bail!(
                "A janela de teste não recebeu o foco. Em foco: {}, destino: {:?}",
                unsafe { GetForegroundWindow() } as usize == window,
                Target::capture().is_some()
            )
        };
        let origin = focus(handles[0])?;
        let other = focus(handles[1])?;
        assert!(!origin.is_current() && origin.is_reachable());
        origin.insert("voltou ação", false)?;
        thread::sleep(Duration::from_millis(200));
        assert!(!other.is_current());
        unsafe { ShowWindow(handles[0] as HWND, SW_MINIMIZE) };
        thread::sleep(Duration::from_millis(400));
        origin.insert(" minimizada", false)?;
        thread::sleep(Duration::from_millis(200));
        child.stdin.take().unwrap().write_all(b"\n")?;
        assert_eq!(lines.next().unwrap()?, "voltou ação minimizada|");
        child.wait()?;
        assert!(!origin.is_reachable());
        assert!(origin.insert("perdido", false).is_err());
        Ok(())
    }

    #[test]
    fn no_destination_without_monitoring() {
        assert_eq!(Target::monitored_generation(), None);
    }
}
