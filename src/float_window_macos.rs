pub use crate::float_types::{Area, Event, Frame, Icon};
use std::sync::Mutex;

// O AppKit trabalha em pontos a partir de baixo. A bolinha usa pixels a partir de cima.
#[repr(C)]
struct Screen {
    left: f64,
    bottom: f64,
    width: f64,
    height: f64,
    scale: f64,
}

impl Screen {
    fn decode(&self, kind: i32, x: f64, y: f64) -> Option<(Event, Area)> {
        let px = |v: f64| (v * self.scale).round() as i32;
        let area = Area {
            x: 0,
            y: 0,
            width: px(self.width),
            height: px(self.height),
            scale: self.scale as f32,
        };
        if area.width <= 0 || area.height <= 0 || !x.is_finite() || !y.is_finite() {
            return None;
        }
        let x = px(x - self.left);
        let y = px(self.bottom + self.height - y);
        let event = match kind {
            0 => Event::Draw,
            1 => Event::Move(x, y),
            2 => Event::Leave,
            3 => Event::Down(x, y),
            4 => Event::Up(x, y),
            5 => Event::Open,
            6 => Event::Meeting,
            7 => Event::Quit,
            -8 | 8 => Event::Scroll(kind.signum() as i16),
            _ => return None,
        };
        Some((event, area))
    }

    fn origin(&self, frame: &Frame) -> (f64, f64) {
        (
            self.left + f64::from(frame.x) / self.scale,
            self.bottom + self.height - (f64::from(frame.y) + f64::from(frame.height)) / self.scale,
        )
    }
}

type Draw = Box<dyn FnMut(Event, Area) -> Frame + Send>;
static DRAW: Mutex<Option<Draw>> = Mutex::new(None);

unsafe extern "C" {
    fn rw_overlay_install(
        icon: *const u8,
        draw: extern "C" fn(Screen, i32, f64, f64) -> bool,
    ) -> bool;
    fn rw_overlay_present(x: f64, y: f64, scale: f64, w: u32, h: u32, rgba: *const u8);
    fn rw_overlay_wake();
    fn rw_overlay_close();
}

extern "C" fn render(screen: Screen, kind: i32, x: f64, y: f64) -> bool {
    let Some((event, area)) = screen.decode(kind, x, y) else {
        return false;
    };
    // Mudar o tamanho do painel pode provocar outro evento antes de terminar o quadro.
    let Ok(mut slot) = DRAW.try_lock() else {
        return false;
    };
    let Some(draw) = slot.as_mut() else {
        return false;
    };
    let frame = draw(event, area);
    let pixels = u64::from(frame.width) * u64::from(frame.height);
    if pixels == 0 || pixels.checked_mul(4) != Some(frame.rgba.len() as u64) {
        return false;
    }
    let (x, y) = screen.origin(&frame);
    // O AppKit copia os pixels antes de devolver o controle.
    unsafe {
        rw_overlay_present(
            x,
            y,
            screen.scale,
            frame.width,
            frame.height,
            frame.rgba.as_ptr(),
        )
    };
    frame.animate
}

#[must_use]
pub struct Window(());

impl Window {
    pub fn open(
        icon: Vec<u8>,
        draw: impl FnMut(Event, Area) -> Frame + Send + 'static,
    ) -> Option<Self> {
        let mut slot = DRAW.lock().ok()?;
        if slot.is_some()
            || icon.len() != 64 * 64 * 4
            || !unsafe { rw_overlay_install(icon.as_ptr(), render) }
        {
            return None;
        }
        *slot = Some(Box::new(draw));
        drop(slot);
        let window = Self(());
        window.wake();
        Some(window)
    }

    pub fn wake(&self) {
        unsafe { rw_overlay_wake() }
    }
}

impl Drop for Window {
    fn drop(&mut self) {
        if let Ok(mut slot) = DRAW.lock() {
            slot.take();
        }
        unsafe { rw_overlay_close() }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn retina_and_dock_use_the_same_coordinates_for_drawing_and_clicks() {
        let screen = Screen {
            left: -1440.,
            bottom: 48.,
            width: 1440.,
            height: 826.,
            scale: 2.,
        };
        let (event, area) = screen.decode(3, -32., 80.).unwrap();
        assert_eq!((area.width, area.height, area.scale), (2880, 1652, 2.));
        assert_eq!(event, Event::Down(2816, 1588));
        let frame = Frame {
            x: 2752,
            y: 1524,
            width: 128,
            height: 128,
            rgba: vec![],
            animate: false,
        };
        assert_eq!(screen.origin(&frame), (-64., 48.));
        assert_eq!(screen.decode(4, -1440., 874.).unwrap().0, Event::Up(0, 0));
    }

    #[test]
    fn no_click_on_reconfiguration_or_unknown_action() {
        let mut screen = Screen {
            left: 0.,
            bottom: 0.,
            width: 0.,
            height: 700.,
            scale: 1.,
        };
        assert!(screen.decode(3, 4., 5.).is_none());
        screen.width = 900.;
        assert!(screen.decode(99, 4., 5.).is_none());
        assert!(screen.decode(4, f64::NAN, 5.).is_none());
        assert_eq!(screen.decode(6, 0., 0.).unwrap().0, Event::Meeting);
        assert_eq!(screen.decode(7, 0., 0.).unwrap().0, Event::Quit);
        assert_eq!(screen.decode(-8, 0., 0.).unwrap().0, Event::Scroll(-1));
    }
}
