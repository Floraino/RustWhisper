//! Cola o texto de uma vez e devolve o que a pessoa tinha copiado.
use super::*;
use windows_sys::Win32::Foundation::GlobalFree;
use windows_sys::Win32::System::DataExchange::*;
use windows_sys::Win32::System::Memory::*;

const TEXT: u32 = 13;
// Acima disto, copiar tudo de volta travaria a entrega.
const LIMIT: usize = 64 * 1024 * 1024;
// O destino lê a área de transferência um pouco depois do Ctrl+V.
const BEFORE_ENTER: Duration = Duration::from_millis(250);
const BEFORE_RESTORE: Duration = Duration::from_millis(500);
// Nestes terminais o Ctrl+V não cola.
const TYPED: [&str; 5] = ["mintty", "wezterm-gui", "alacritty", "putty", "kitty"];

type Saved = Vec<(u32, Vec<u8>)>;

struct Open;

impl Open {
    fn new() -> Option<Self> {
        // Outro programa pode estar usando por um instante.
        (0..20).find_map(|_| {
            if unsafe { OpenClipboard(null_mut()) } != 0 {
                return Some(Self);
            }
            thread::sleep(Duration::from_millis(10));
            None
        })
    }
}

impl Drop for Open {
    fn drop(&mut self) {
        unsafe { CloseClipboard() };
    }
}

pub(super) fn accepts(program: &str) -> bool {
    !TYPED.contains(&program.to_lowercase().as_str())
}

/// `false`: não deu para guardar o que estava copiado, e nada foi alterado.
pub(super) fn paste(text: &str, enter: bool, current: impl Fn() -> bool) -> Result<bool> {
    let Some(saved) = save() else {
        return Ok(false);
    };
    let wide: Vec<u8> = text
        .encode_utf16()
        .chain([0])
        .flat_map(u16::to_le_bytes)
        .collect();
    let result = if put(&[(TEXT, wide.clone())]) {
        deliver(enter, current)
    } else {
        Err(anyhow::anyhow!(
            "Não consegui colar. Use Copiar no histórico."
        ))
    };
    thread::sleep(BEFORE_RESTORE);
    // Se a pessoa copiou outra coisa nesse meio-tempo, vale a dela.
    if result.is_err() || read(TEXT).is_some_and(|now| now.starts_with(&wide)) {
        put(&saved);
    }
    result.map(|()| true)
}

fn deliver(enter: bool, current: impl Fn() -> bool) -> Result<()> {
    ensure!(current(), "O foco mudou. Copie o texto manualmente.");
    press(&[
        (VK_CONTROL, 0),
        (VK_V, 0),
        (VK_V, KEYEVENTF_KEYUP),
        (VK_CONTROL, KEYEVENTF_KEYUP),
    ])?;
    if enter {
        thread::sleep(BEFORE_ENTER);
        ensure!(
            current() && !modifiers_down(|vk| unsafe { GetAsyncKeyState(vk) }),
            "Texto colado. O foco ou as teclas mudaram e o Enter foi cancelado."
        );
        press(&[(VK_RETURN, 0), (VK_RETURN, KEYEVENTF_KEYUP)])?;
    }
    Ok(())
}

fn press(keys: &[(u16, u32)]) -> Result<()> {
    let events: Vec<_> = keys
        .iter()
        .map(|&(vk, flags)| INPUT {
            r#type: INPUT_KEYBOARD,
            Anonymous: INPUT_0 {
                ki: KEYBDINPUT {
                    wVk: vk,
                    dwFlags: flags,
                    ..Default::default()
                },
            },
        })
        .collect();
    let count = events.len() as u32;
    let sent = unsafe { SendInput(count, events.as_ptr(), size_of::<INPUT>() as i32) };
    if sent < count {
        // O Ctrl não pode ficar preso.
        let up = INPUT {
            r#type: INPUT_KEYBOARD,
            Anonymous: INPUT_0 {
                ki: KEYBDINPUT {
                    wVk: VK_CONTROL,
                    dwFlags: KEYEVENTF_KEYUP,
                    ..Default::default()
                },
            },
        };
        unsafe { SendInput(1, &up, size_of::<INPUT>() as i32) };
    }
    ensure!(
        sent == count,
        "O Windows não recebeu todo o texto. Confira antes de copiar."
    );
    Ok(())
}

// Bitmaps, metarquivos e formatos privados guardam identificadores, não memória copiável.
// O Windows oferece as imagens também como DIB, que é copiável.
fn copyable(format: u32) -> bool {
    !matches!(format, 2 | 3 | 9 | 14 | 0x80..=0x8E | 0x200..=0x3FF)
}

fn save() -> Option<Saved> {
    let _open = Open::new()?;
    let (mut saved, mut format, mut size, mut skipped) = (vec![], 0, 0, false);
    loop {
        format = unsafe { EnumClipboardFormats(format) };
        if format == 0 {
            break;
        }
        match copyable(format).then(|| bytes(format)).flatten() {
            Some(data) => {
                size += data.len();
                if size > LIMIT {
                    return None;
                }
                saved.push((format, data));
            }
            None => skipped = true,
        }
    }
    // Havia algo copiado que não sei devolver.
    (!saved.is_empty() || !skipped).then_some(saved)
}

fn read(format: u32) -> Option<Vec<u8>> {
    let _open = Open::new()?;
    bytes(format)
}

fn bytes(format: u32) -> Option<Vec<u8>> {
    unsafe {
        let handle = GetClipboardData(format);
        if handle.is_null() {
            return None;
        }
        let data = GlobalLock(handle);
        if data.is_null() {
            return None;
        }
        let copy = std::slice::from_raw_parts(data.cast::<u8>(), GlobalSize(handle)).to_vec();
        GlobalUnlock(handle);
        Some(copy)
    }
}

/// Fora do histórico e da nuvem da área de transferência: o texto ditado passa só um instante.
fn put(data: &[(u32, Vec<u8>)]) -> bool {
    let Some(_open) = Open::new() else {
        return false;
    };
    let private = [
        "ExcludeClipboardContentFromMonitorProcessing",
        "CanIncludeInClipboardHistory",
        "CanUploadToCloudClipboard",
    ]
    .map(|name| {
        let id = unsafe { RegisterClipboardFormatW(wide(name).as_ptr()) };
        (id, vec![0; 4])
    });
    if unsafe { EmptyClipboard() } == 0 {
        return false;
    }
    if data.is_empty() {
        return true;
    }
    private.iter().chain(data).fold(true, |ok, (format, data)| {
        let stored = unsafe {
            let memory = GlobalAlloc(GMEM_MOVEABLE, data.len().max(1));
            let target = GlobalLock(memory);
            if target.is_null() {
                GlobalFree(memory);
                return false;
            }
            std::ptr::copy_nonoverlapping(data.as_ptr(), target.cast(), data.len());
            GlobalUnlock(memory);
            let stored = !SetClipboardData(*format, memory).is_null();
            if !stored {
                GlobalFree(memory);
            }
            stored
        };
        ok && stored
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use windows_sys::core::w;

    #[test]
    fn only_formats_with_plain_memory_are_kept() {
        assert!([1, TEXT, 8, 15, 17, 0xC001].into_iter().all(copyable));
        assert!(![2, 3, 9, 14, 0x80, 0x201, 0x301].into_iter().any(copyable));
        assert!(accepts("T3 Code (Beta)") && !accepts("Mintty"));
    }

    /// Usa uma janela própria e só envia teclas enquanto ela estiver em foco.
    /// Devolve o que estava copiado, sem mostrar o conteúdo.
    #[test]
    #[ignore = "abre uma janela e usa a área de transferência"]
    fn pastes_at_once_and_gives_the_clipboard_back() {
        let before = save().expect("conteúdo copiado que não dá para guardar");
        let sample = vec![
            (
                TEXT,
                "guardado\0"
                    .encode_utf16()
                    .flat_map(u16::to_le_bytes)
                    .collect(),
            ),
            (15, vec![7u8; 24]),
        ];
        assert!(put(&sample));
        let text = "Colado de uma vez: ação, ç e 😀. ".repeat(60);
        let (sent, received) = std::sync::mpsc::channel();
        let ui = thread::spawn(move || unsafe {
            let edit = CreateWindowExW(
                WS_EX_TOPMOST,
                w!("EDIT"),
                w!(""),
                WS_POPUP | WS_VISIBLE | ES_AUTOHSCROLL as u32,
                50,
                50,
                400,
                40,
                null_mut(),
                null_mut(),
                null_mut(),
                std::ptr::null(),
            );
            bring_forward(edit);
            SetFocus(edit);
            sent.send(edit as isize).unwrap();
            let start = Instant::now();
            let (mut msg, mut enters, mut chars) = (MSG::default(), 0, 0);
            while start.elapsed() < Duration::from_secs(3) {
                while PeekMessageW(&mut msg, null_mut(), 0, 0, PM_REMOVE) != 0 {
                    enters += u32::from(msg.message == WM_KEYDOWN && msg.wParam == 13);
                    TranslateMessage(&msg);
                    chars += u32::from(msg.message == WM_CHAR && msg.wParam >= 32);
                    DispatchMessageW(&msg);
                }
                thread::sleep(Duration::from_millis(2));
            }
            let mut buffer = vec![0u16; 8192];
            let len = GetWindowTextW(edit, buffer.as_mut_ptr(), 8192);
            DestroyWindow(edit);
            (
                String::from_utf16_lossy(&buffer[..len as usize]),
                enters,
                chars,
            )
        });
        let window = received.recv().unwrap();
        thread::sleep(Duration::from_millis(300));
        let front = || unsafe { GetForegroundWindow() } as isize == window;
        let result = paste(&text, true, front);
        let again = save().unwrap_or_default();
        let other = paste("nada", false, || false);
        let kept = save().unwrap_or_default();
        put(&before);
        let (shown, enters, chars) = ui.join().unwrap();
        assert!(result.unwrap());
        assert!(other.is_err());
        assert!(shown == text, "recebeu {} de {}", shown.len(), text.len());
        assert_eq!((enters, chars), (1, 0), "Enter e letras digitadas");
        for list in [again, kept] {
            for (format, data) in &sample {
                let found = list.iter().find(|(f, _)| f == format).unwrap();
                assert!(found.1.starts_with(data), "formato {format}");
            }
        }
    }
}
