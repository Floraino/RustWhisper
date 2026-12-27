//! Fundo desfocado e posição da sobreposição. A imagem fica só na memória.
use super::*;
use windows_sys::Win32::Foundation::RECT;
use windows_sys::Win32::Graphics::Gdi::*;

// A redução já desfoca, e deixa o restante barato mesmo em 4K.
const SHRINK: i32 = 4;

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Area {
    pub left: i32,
    pub top: i32,
    pub width: i32,
    pub height: i32,
}

impl From<RECT> for Area {
    fn from(r: RECT) -> Self {
        Self {
            left: r.left,
            top: r.top,
            width: r.right - r.left,
            height: r.bottom - r.top,
        }
    }
}

/// O monitor onde a pessoa está trabalhando, em pixels.
pub fn front_monitor() -> Option<Area> {
    area(unsafe { MonitorFromWindow(GetForegroundWindow(), MONITOR_DEFAULTTOPRIMARY) })
}

pub fn monitors() -> Vec<Area> {
    unsafe extern "system" fn add(
        monitor: HMONITOR,
        _: HDC,
        _: *mut RECT,
        list: isize,
    ) -> windows_sys::core::BOOL {
        if let Some(area) = area(monitor) {
            unsafe { (*(list as *mut Vec<Area>)).push(area) };
        }
        1
    }
    let mut list = vec![];
    unsafe {
        EnumDisplayMonitors(
            null_mut(),
            std::ptr::null(),
            Some(add),
            &raw mut list as isize,
        )
    };
    list
}

fn area(monitor: HMONITOR) -> Option<Area> {
    let mut info = MONITORINFO {
        cbSize: size_of::<MONITORINFO>() as u32,
        ..Default::default()
    };
    (unsafe { GetMonitorInfoW(monitor, &mut info) } != 0).then(|| info.rcMonitor.into())
}

/// Largura, altura e pixels RGBA já desfocados.
pub fn capture(area: Area) -> Option<([usize; 2], Vec<u8>)> {
    let (w, h) = ((area.width / SHRINK).max(1), (area.height / SHRINK).max(1));
    let mut pixels = vec![0u8; (w * h * 4) as usize];
    let copied = unsafe {
        let screen = GetDC(null_mut());
        let memory = CreateCompatibleDC(screen);
        let bitmap = CreateCompatibleBitmap(screen, w, h);
        let old = SelectObject(memory, bitmap);
        SetStretchBltMode(memory, HALFTONE);
        let drawn = StretchBlt(
            memory,
            0,
            0,
            w,
            h,
            screen,
            area.left,
            area.top,
            area.width,
            area.height,
            SRCCOPY,
        );
        SelectObject(memory, old);
        let header = BITMAPINFOHEADER {
            biSize: size_of::<BITMAPINFOHEADER>() as u32,
            biWidth: w,
            // Altura negativa entrega as linhas de cima para baixo.
            biHeight: -h,
            biPlanes: 1,
            biBitCount: 32,
            ..Default::default()
        };
        let mut info = BITMAPINFO {
            bmiHeader: header,
            ..Default::default()
        };
        let rows = GetDIBits(
            memory,
            bitmap,
            0,
            h as u32,
            pixels.as_mut_ptr().cast(),
            &mut info,
            DIB_RGB_COLORS,
        );
        DeleteObject(bitmap);
        DeleteDC(memory);
        ReleaseDC(null_mut(), screen);
        drawn != 0 && rows == h
    };
    if !copied {
        return None;
    }
    for p in pixels.as_chunks_mut::<4>().0 {
        *p = [p[2], p[1], p[0], 255];
    }
    let size = [w as usize, h as usize];
    // Três médias seguidas ficam próximas de um desfoque gaussiano.
    for _ in 0..3 {
        blur(&mut pixels, size, 1);
    }
    Some((size, pixels))
}

fn blur(pixels: &mut [u8], [w, h]: [usize; 2], radius: usize) {
    let mut run = |start: usize, step: usize, len: usize| {
        let line: Vec<[u8; 3]> = (0..len)
            .map(|i| {
                let at = start + i * step;
                [pixels[at], pixels[at + 1], pixels[at + 2]]
            })
            .collect();
        for i in 0..len {
            let near = &line[i.saturating_sub(radius)..(i + radius + 1).min(len)];
            for c in 0..3 {
                let sum: usize = near.iter().map(|p| p[c] as usize).sum();
                pixels[start + i * step + c] = (sum / near.len()) as u8;
            }
        }
    };
    for y in 0..h {
        run(y * w * 4, 4, w);
    }
    for x in 0..w {
        run(x * 4, w * 4, h);
    }
}

/// Janela deste processo com o título dado.
pub fn own_window(title: &str) -> Option<isize> {
    let window = unsafe { FindWindowW(std::ptr::null(), wide(title).as_ptr()) };
    let mut pid = 0;
    unsafe { GetWindowThreadProcessId(window, &mut pid) };
    (!window.is_null() && pid == std::process::id()).then_some(window as isize)
}

pub fn window_area(window: isize) -> Option<Area> {
    let mut rect = RECT::default();
    (unsafe { GetWindowRect(window as HWND, &mut rect) } != 0).then(|| rect.into())
}

/// Cobre o monitor inteiro. Ao mudar de escala o Windows redimensiona a janela, por isso
/// quem chama confere de novo a cada quadro.
pub fn cover(window: isize, area: Area) {
    if window_area(window) != Some(area) {
        unsafe {
            SetWindowPos(
                window as HWND,
                HWND_TOPMOST,
                area.left,
                area.top,
                area.width,
                area.height,
                SWP_NOACTIVATE,
            );
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn blur_spreads_details_and_keeps_flat_colors() {
        let size = [40, 30];
        let mut flat = [90, 120, 200, 255].repeat(1200);
        blur(&mut flat, size, 1);
        assert_eq!(flat, [90, 120, 200, 255].repeat(1200));
        // Linhas de texto, preto e branco alternados, viram um cinza quase uniforme.
        let mut text: Vec<u8> = (0..1200)
            .flat_map(|i| {
                if i / 40 % 2 == 0 {
                    [0, 0, 0, 255]
                } else {
                    [255; 4]
                }
            })
            .collect();
        for _ in 0..3 {
            blur(&mut text, size, 1);
        }
        assert!(
            text.as_chunks::<4>()
                .0
                .iter()
                .all(|p| (90..165).contains(&p[0]))
        );
    }

    #[test]
    fn the_front_monitor_is_one_of_the_monitors() {
        let all = monitors();
        assert!(all.iter().all(|m| m.width > 0 && m.height > 0));
        if let Some(front) = front_monitor() {
            assert!(all.contains(&front));
        }
    }
}
