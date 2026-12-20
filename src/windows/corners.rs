use anyhow::{Result, ensure};
use windows_sys::Win32::Graphics::Dwm::{
    DWMWA_WINDOW_CORNER_PREFERENCE, DWMWCP_ROUND, DwmSetWindowAttribute,
};

fn applied(hr: i32) -> Result<()> {
    ensure!(
        hr >= 0,
        "O Windows não aplicou os cantos arredondados ({hr:#010X})."
    );
    Ok(())
}

pub fn round(hwnd: isize) -> Result<()> {
    ensure!(hwnd != 0, "A janela principal ainda não está disponível.");
    // O próprio DWM ajusta os cantos ao maximizar e restaurar a janela.
    let preference = DWMWCP_ROUND;
    applied(unsafe {
        DwmSetWindowAttribute(
            hwnd as _,
            DWMWA_WINDOW_CORNER_PREFERENCE as u32,
            (&raw const preference).cast(),
            size_of_val(&preference) as u32,
        )
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rejects_a_missing_handle_and_a_failed_preference() {
        assert!(round(0).is_err());
        assert!(applied(0).is_ok());
        assert!(applied(1).is_ok());
        assert!(applied(-1).is_err());
    }
}
