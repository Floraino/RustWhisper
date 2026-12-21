use super::*;
use windows_sys::Win32::UI::Controls::{EM_GETLIMITTEXT, EM_REPLACESEL};

const MANUAL: &str = "Este campo não aceitou o texto. Use Copiar no histórico.";

pub(super) fn supported(hwnd: HWND) -> bool {
    let mut class = [0u16; 64];
    let n = unsafe { GetClassNameW(hwnd, class.as_mut_ptr(), class.len() as i32) };
    let name = String::from_utf16_lossy(&class[..n as usize]).to_ascii_lowercase();
    let style = unsafe { GetWindowLongW(hwnd, GWL_STYLE) };
    matches!(
        name.as_str(),
        "edit" | "richedit20w" | "richedit50w" | "richeditd2dpt" | "richeditd2d"
    ) && style & (ES_MULTILINE | ES_READONLY | ES_PASSWORD) == ES_MULTILINE
}

pub(super) fn replace(hwnd: HWND, text: &str, current: impl Fn() -> bool) -> Result<()> {
    ensure!(
        supported(hwnd)
            && !text.trim().is_empty()
            && !text
                .chars()
                .any(|c| (c.is_control() && !matches!(c, '\n' | '\r' | '\t'))
                    || matches!(c, '\u{2028}' | '\u{2029}')),
        MANUAL
    );
    let lines = text.replace("\r\n", "\n").replace(['\r', '\n'], "\r\n");
    let wide: Vec<_> = lines.encode_utf16().chain([0]).collect();
    let message = |code, wparam, lparam| -> Result<usize> {
        let mut result = 0;
        ensure!(current(), "O foco mudou. Use Copiar no histórico.");
        let sent = unsafe {
            SendMessageTimeoutW(
                hwnd,
                code,
                wparam,
                lparam,
                SMTO_ABORTIFHUNG | SMTO_BLOCK | SMTO_ERRORONEXIT,
                350,
                &mut result,
            )
        };
        ensure!(sent != 0, MANUAL);
        Ok(result)
    };
    // A troca de seleção preserva as linhas sem simular teclas nem tocar na área de transferência.
    let limit = message(EM_GETLIMITTEXT, 0, 0)?;
    let length = message(WM_GETTEXTLENGTH, 0, 0)?;
    ensure!(wide.len() - 1 <= limit.saturating_sub(length), MANUAL);
    message(EM_REPLACESEL, 1, wide.as_ptr() as isize)?;
    Ok(())
}
#[cfg(test)]
mod tests {
    use super::*;
    use windows_sys::core::w;
    #[test]
    fn inserts_lines_only_into_a_writable_multiline_editor() {
        for (style, ok) in [
            (0, false),
            (ES_MULTILINE | ES_READONLY, false),
            (ES_MULTILINE, true),
        ] {
            unsafe {
                let hwnd = CreateWindowExW(
                    0,
                    w!("EDIT"),
                    std::ptr::null(),
                    style as u32,
                    0,
                    0,
                    260,
                    100,
                    null_mut(),
                    null_mut(),
                    null_mut(),
                    null_mut(),
                );
                assert!(!hwnd.is_null());
                let allowed = supported(hwnd);
                let inserted = replace(hwnd, "Um\nDois\r\nTrês\t4", || true).is_ok();
                let mut buf = [0u16; 64];
                let n = GetWindowTextW(hwnd, buf.as_mut_ptr(), 64);
                let stale = replace(hwnd, "desatualizado", || false);
                let bad = replace(hwnd, "A\0B", || true);
                DestroyWindow(hwnd);
                assert_eq!(allowed, ok);
                assert_eq!(inserted, ok);
                assert!(stale.is_err() && bad.is_err());
                assert_eq!(
                    String::from_utf16(&buf[..n as usize]).unwrap(),
                    if ok { "Um\r\nDois\r\nTrês\t4" } else { "" }
                );
            }
        }
    }
}
