use super::{program_path, wide};
use crate::float_types::Icon;
use std::ptr::null_mut;
use windows_sys::Win32::Foundation::HWND;
use windows_sys::Win32::Graphics::Gdi::*;
use windows_sys::Win32::UI::WindowsAndMessaging::*;

const SIZE: u32 = 64;

/// Ícone do programa dono da janela. Partes do próprio Windows ficam sem ícone.
pub(super) fn of(window: HWND) -> Option<Icon> {
    let mut pid = 0;
    unsafe { GetWindowThreadProcessId(window, &mut pid) };
    let path = program_path(window)?;
    let name = path.file_stem()?.to_str()?.to_lowercase();
    if pid == std::process::id()
        || matches!(
            name.as_str(),
            "explorer"
                | "applicationframehost"
                | "searchhost"
                | "startmenuexperiencehost"
                | "shellexperiencehost"
                | "textinputhost"
                | "lockapp"
        )
    {
        return None;
    }
    let mut file = [0u16; 260];
    let path = wide(path.to_str()?);
    // A função do Windows lê exatamente 260 posições.
    file.get_mut(..path.len())?.copy_from_slice(&path);
    let mut icon = null_mut();
    unsafe {
        let found = PrivateExtractIconsW(
            file.as_ptr(),
            0,
            SIZE as i32,
            SIZE as i32,
            &mut icon,
            null_mut(),
            1,
            0,
        );
        if found == 0 || found == u32::MAX || icon.is_null() {
            return None;
        }
        let rgba = pixels(icon);
        DestroyIcon(icon);
        Some(Icon {
            size: SIZE,
            rgba: rgba?.into(),
        })
    }
}

unsafe fn pixels(icon: HICON) -> Option<Vec<u8>> {
    unsafe {
        let info = BITMAPINFO {
            bmiHeader: BITMAPINFOHEADER {
                biSize: size_of::<BITMAPINFOHEADER>() as u32,
                biWidth: SIZE as i32,
                biHeight: -(SIZE as i32),
                biPlanes: 1,
                biBitCount: 32,
                ..Default::default()
            },
            ..Default::default()
        };
        let dc = CreateCompatibleDC(null_mut());
        let mut bits = null_mut();
        let bitmap = CreateDIBSection(dc, &info, DIB_RGB_COLORS, &mut bits, null_mut(), 0);
        let mut result = None;
        if !bitmap.is_null() {
            let previous = SelectObject(dc, bitmap);
            if DrawIconEx(
                dc,
                0,
                0,
                icon,
                SIZE as i32,
                SIZE as i32,
                0,
                null_mut(),
                DI_NORMAL,
            ) != 0
            {
                GdiFlush();
                let len = (SIZE * SIZE * 4) as usize;
                let mut data = std::slice::from_raw_parts(bits.cast::<u8>(), len).to_vec();
                // Ícones antigos não têm transparência. O Windows devolve zero nesse canal.
                let opaque = data.as_chunks::<4>().0.iter().all(|p| p[3] == 0);
                for p in data.as_chunks_mut::<4>().0 {
                    p.swap(0, 2);
                    if opaque {
                        p[3] = 255;
                    }
                    for i in 0..3 {
                        p[i] = p[i].min(p[3]);
                    }
                }
                result = Some(data);
            }
            SelectObject(dc, previous);
            DeleteObject(bitmap);
        }
        DeleteDC(dc);
        result
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_system_icon_has_visible_premultiplied_pixels() {
        let data = unsafe { pixels(LoadIconW(null_mut(), IDI_APPLICATION)) }.unwrap();
        assert_eq!(data.len(), (SIZE * SIZE * 4) as usize);
        assert!(data.as_chunks::<4>().0.iter().any(|p| p[3] > 0));
        assert!(
            data.as_chunks::<4>()
                .0
                .iter()
                .all(|p| p[..3].iter().all(|v| *v <= p[3]))
        );
    }

    #[test]
    fn a_missing_window_has_no_icon() {
        assert!(of(null_mut()).is_none());
    }
}
