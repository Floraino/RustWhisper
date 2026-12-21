use anyhow::{Context, Result, ensure};
use std::os::windows::io::AsRawHandle;
use std::ptr::{null, null_mut};
use std::sync::mpsc;
use std::thread;
use windows_sys::Win32::Foundation::*;
use windows_sys::Win32::System::LibraryLoader::GetModuleHandleW;
use windows_sys::Win32::System::Threading::INFINITE;
use windows_sys::Win32::UI::Controls::WM_MOUSELEAVE;
use windows_sys::Win32::UI::HiDpi::*;
use windows_sys::Win32::UI::WindowsAndMessaging::*;
use windows_sys::core::w;

#[path = "float_window/pixels.rs"]
mod pixels;
#[path = "float_window/pointer.rs"]
mod pointer;
#[path = "float_window/tray.rs"]
mod tray;
use pointer::Pointer;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Event {
    Draw,
    Move(i32, i32),
    Leave,
    Down(i32, i32),
    Up(i32, i32),
    Open,
    Meeting,
    TrayLost,
    Scroll(i16),
    Quit,
}

#[derive(Clone, Copy, Debug)]
pub struct Area {
    pub x: i32,
    pub y: i32,
    pub width: i32,
    pub height: i32,
    pub scale: f32,
}

impl Area {
    fn new(work: RECT, dpi: u32) -> Self {
        Self {
            x: work.left,
            y: work.top,
            width: work.right - work.left,
            height: work.bottom - work.top,
            scale: dpi as f32 / 96.0,
        }
    }

    fn current(hwnd: HWND) -> Result<Self> {
        let mut work = RECT::default();
        unsafe {
            ensure!(
                SystemParametersInfoW(SPI_GETWORKAREA, 0, (&raw mut work).cast(), 0) != 0,
                "Não consegui ler a área útil da tela."
            );
            Ok(Self::new(work, GetDpiForWindow(hwnd)))
        }
    }
}

pub struct Frame {
    pub x: i32,
    pub y: i32,
    pub width: u32,
    pub height: u32,
    pub rgba: Vec<u8>,
    pub animate: bool,
}

const DRAW: u32 = WM_APP + 1;
const TRAY: u32 = WM_APP + 2;
const TRAY_ACTION: u32 = WM_APP + 3;
const RECONFIGURE: u32 = WM_APP + 4;
const RESTORE_ICON: u32 = WM_APP + 5;
const STOP: u32 = WM_APP + 6;
const OPEN: u32 = WM_APP + 7;

#[must_use]
pub struct Window(usize);

impl Window {
    pub fn open(
        icon_rgba: Vec<u8>,
        mut draw: impl FnMut(Event, Area) -> Frame + Send + 'static,
    ) -> Result<Self> {
        let (ready, started) = mpsc::sync_channel(1);
        thread::Builder::new()
            .name("flutuante".into())
            .spawn(move || {
                if let Err(error) = run(icon_rgba, &mut draw, &ready) {
                    let _ = ready.send(Err(error));
                }
            })?;
        started
            .recv()
            .context("Não consegui iniciar o controle flutuante.")?
    }

    pub fn wake(&self) {
        unsafe {
            PostMessageW(self.0 as HWND, DRAW, 0, 0);
        }
    }
}

impl Drop for Window {
    fn drop(&mut self) {
        unsafe {
            PostMessageW(self.0 as HWND, STOP, 0, 0);
        }
    }
}

// O Windows pode chamar este procedimento durante o próprio desenho ou menu.
// O loop processa os eventos em série, sem reentrar na função de desenho.
extern "system" fn procedure(hwnd: HWND, message: u32, w: WPARAM, l: LPARAM) -> LRESULT {
    unsafe {
        let posted = match message {
            WM_MOUSEACTIVATE => return MA_NOACTIVATE as LRESULT,
            STOP => {
                EndMenu();
                PostQuitMessage(0);
                return 0;
            }
            WM_CLOSE => return 0,
            WM_DPICHANGED | WM_DISPLAYCHANGE | WM_SETTINGCHANGE => RECONFIGURE,
            TRAY => TRAY_ACTION,
            id if id >= 0xc000 && id == RegisterWindowMessageW(w!("TaskbarCreated")) => {
                RESTORE_ICON
            }
            _ => return DefWindowProcW(hwnd, message, w, l),
        };
        PostMessageW(hwnd, posted, w, l);
        0
    }
}

struct Native(HWND);

impl Native {
    fn create() -> Result<Self> {
        unsafe {
            let dpi = SetThreadDpiAwarenessContext(DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2);
            ensure!(!dpi.is_null(), "Não consegui ajustar a escala do controle.");
            let class = WNDCLASSW {
                lpfnWndProc: Some(procedure),
                hInstance: GetModuleHandleW(null()),
                hCursor: LoadCursorW(null_mut(), IDC_HAND),
                lpszClassName: w!("RustWhisper.Floating"),
                ..Default::default()
            };
            ensure!(
                RegisterClassW(&class) != 0 || GetLastError() == ERROR_CLASS_ALREADY_EXISTS,
                "Não consegui registrar o controle flutuante."
            );
            let hwnd = CreateWindowExW(
                WS_EX_LAYERED | WS_EX_NOACTIVATE | WS_EX_TOOLWINDOW | WS_EX_TOPMOST,
                class.lpszClassName,
                w!("RustWhisper"),
                WS_POPUP,
                0,
                0,
                1,
                1,
                null_mut(),
                null_mut(),
                class.hInstance,
                null(),
            );
            ensure!(!hwnd.is_null(), "Não consegui criar o controle flutuante.");
            Ok(Self(hwnd))
        }
    }
}

impl Drop for Native {
    fn drop(&mut self) {
        unsafe {
            DestroyWindow(self.0);
        }
    }
}

fn run(
    icon: Vec<u8>,
    draw: &mut impl FnMut(Event, Area) -> Frame,
    ready: &mpsc::SyncSender<Result<Window>>,
) -> Result<()> {
    let (open, _) = crate::windows::instance::open_event()?;
    let native = Native::create()?;
    let hwnd = native.0;
    let tray = tray::Tray::new(hwnd, icon)?;
    let mut area = Area::current(hwnd)?;
    let first = draw(Event::Draw, area);
    let mut animate = first.animate;
    pixels::show(hwnd, first)?;
    unsafe {
        ensure!(
            SetWindowPos(
                hwnd,
                HWND_TOPMOST,
                0,
                0,
                0,
                0,
                SWP_NOMOVE | SWP_NOSIZE | SWP_NOACTIVATE | SWP_SHOWWINDOW
            ) != 0,
            "Não consegui exibir o controle flutuante."
        );
    }
    if ready.send(Ok(Window(hwnd as usize))).is_err() {
        return Ok(());
    }

    let mut pointer = Pointer::default();
    let mut ticking = false;
    let mut msg = MSG::default();
    loop {
        let active = animate || pointer.down;
        if active != ticking {
            unsafe {
                if active {
                    SetTimer(hwnd, 1, 16, None);
                } else {
                    KillTimer(hwnd, 1);
                }
            }
            ticking = active;
        }
        let wait = unsafe {
            MsgWaitForMultipleObjectsEx(
                1,
                &open.as_raw_handle(),
                INFINITE,
                QS_ALLINPUT,
                MWMO_INPUTAVAILABLE,
            )
        };
        ensure!(
            wait != WAIT_FAILED,
            "Falha ao aguardar o controle flutuante."
        );
        if wait == WAIT_OBJECT_0 {
            unsafe { PostMessageW(hwnd, OPEN, 0, 0) };
        }
        if unsafe { PeekMessageW(&mut msg, null_mut(), 0, 0, PM_REMOVE) } == 0 {
            continue;
        }
        if msg.message == WM_QUIT {
            break;
        }
        if msg.hwnd != hwnd {
            unsafe {
                DispatchMessageW(&msg);
            }
            continue;
        }
        let event = match msg.message {
            DRAW => Some(Event::Draw),
            OPEN => Some(Event::Open),
            WM_TIMER if msg.wParam == 1 => pointer.drag(hwnd).or(animate.then_some(Event::Draw)),
            WM_MOUSEMOVE | WM_MOUSELEAVE | WM_LBUTTONDOWN | WM_LBUTTONUP | WM_RBUTTONUP => {
                pointer.input(hwnd, msg.message, msg.pt)
            }
            RECONFIGURE => {
                area = Area::current(hwnd).unwrap_or(area);
                Some(Event::Draw)
            }
            TRAY_ACTION => tray.action(msg.lParam),
            RESTORE_ICON => (!tray.register()).then_some(Event::TrayLost),
            WM_MOUSEWHEEL => Some(Event::Scroll((msg.wParam >> 16) as i16)),
            _ => {
                unsafe {
                    DispatchMessageW(&msg);
                }
                None
            }
        };
        if let Some(event) = event {
            let frame = draw(event, area);
            animate = frame.animate;
            let _ = pixels::show(hwnd, frame);
        }
    }
    Ok(())
}

#[cfg(test)]
#[path = "float_window/tests.rs"]
mod tests;
