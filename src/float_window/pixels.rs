use super::Frame;
use anyhow::{Result, ensure};
use std::ptr::null_mut;
use windows_sys::Win32::Foundation::{HWND, POINT, SIZE};
use windows_sys::Win32::Graphics::Gdi::*;
use windows_sys::Win32::UI::WindowsAndMessaging::*;

pub(super) fn to_bgra(rgba: &mut [u8], width: u32, height: u32) -> Result<()> {
    let bytes = width.checked_mul(height).and_then(|n| n.checked_mul(4));
    ensure!(
        !rgba.is_empty() && bytes.is_some_and(|size| size as usize == rgba.len()),
        "Tamanho de imagem inválido."
    );
    for pixel in rgba.as_chunks_mut::<4>().0 {
        pixel.swap(0, 2);
    }
    Ok(())
}

struct Bitmap(HBITMAP);

impl Bitmap {
    fn new(rgba: &mut [u8], width: u32, height: u32) -> Result<Self> {
        to_bgra(rgba, width, height)?;
        let info = BITMAPINFO {
            bmiHeader: BITMAPINFOHEADER {
                biSize: size_of::<BITMAPINFOHEADER>() as u32,
                biWidth: width as i32,
                biHeight: -(height as i32),
                biPlanes: 1,
                biBitCount: 32,
                biCompression: BI_RGB,
                ..Default::default()
            },
            ..Default::default()
        };
        let mut bits = null_mut();
        unsafe {
            let bitmap =
                CreateDIBSection(null_mut(), &info, DIB_RGB_COLORS, &mut bits, null_mut(), 0);
            ensure!(!bitmap.is_null(), "Não consegui criar a imagem.");
            // O formato de 32 bits não exige preenchimento no fim de cada linha.
            std::ptr::copy_nonoverlapping(rgba.as_ptr(), bits.cast(), rgba.len());
            Ok(Self(bitmap))
        }
    }
}

impl Drop for Bitmap {
    fn drop(&mut self) {
        unsafe {
            DeleteObject(self.0);
        }
    }
}

pub(super) fn icon(mut rgba: Vec<u8>) -> Result<HICON> {
    for pixel in rgba.as_chunks_mut::<4>().0 {
        let alpha = u16::from(pixel[3]);
        for channel in &mut pixel[..3] {
            *channel = ((u16::from(*channel) * alpha + 127) / 255) as u8;
        }
    }
    let color = Bitmap::new(&mut rgba, 64, 64)?;
    unsafe {
        let mask = Bitmap(CreateBitmap(64, 64, 1, 1, [0u8; 512].as_ptr().cast()));
        ensure!(!mask.0.is_null(), "Não consegui criar a máscara do ícone.");
        let icon = CreateIconIndirect(&ICONINFO {
            fIcon: 1,
            hbmMask: mask.0,
            hbmColor: color.0,
            ..Default::default()
        });
        ensure!(!icon.is_null(), "Não consegui criar o ícone.");
        Ok(icon)
    }
}

pub(super) fn show(hwnd: HWND, mut frame: Frame) -> Result<()> {
    let bitmap = Bitmap::new(&mut frame.rgba, frame.width, frame.height)?;
    let blend = BLENDFUNCTION {
        BlendOp: AC_SRC_OVER as u8,
        BlendFlags: 0,
        SourceConstantAlpha: 255,
        AlphaFormat: AC_SRC_ALPHA as u8,
    };
    let dest = POINT {
        x: frame.x,
        y: frame.y,
    };
    let size = SIZE {
        cx: frame.width as i32,
        cy: frame.height as i32,
    };
    unsafe {
        let dc = CreateCompatibleDC(null_mut());
        ensure!(!dc.is_null(), "Não consegui preparar o desenho.");
        let previous = SelectObject(dc, bitmap.0);
        let ok = !previous.is_null()
            && UpdateLayeredWindow(
                hwnd,
                null_mut(),
                &dest,
                &size,
                dc,
                &POINT::default(),
                0,
                &blend,
                ULW_ALPHA,
            ) != 0;
        if !previous.is_null() {
            SelectObject(dc, previous);
        }
        DeleteDC(dc);
        ensure!(ok, "Não consegui desenhar o controle flutuante.");
    }
    Ok(())
}
