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

pub struct Frame {
    pub x: i32,
    pub y: i32,
    pub width: u32,
    pub height: u32,
    pub rgba: Vec<u8>,
    pub animate: bool,
}

/// Ícone quadrado de um programa, com alfa pré-multiplicado.
#[derive(Clone, Debug, PartialEq)]
pub struct Icon {
    pub size: u32,
    pub rgba: std::sync::Arc<[u8]>,
}

impl Icon {
    /// Brilho médio da parte visível, de 0 a 255.
    pub fn brightness(&self) -> u32 {
        let (mut light, mut alpha) = (0, 0);
        for p in self.rgba.as_chunks::<4>().0 {
            light += p[..3].iter().map(|v| u32::from(*v)).sum::<u32>() / 3;
            alpha += u32::from(p[3]);
        }
        (light * 255).checked_div(alpha).unwrap_or(0)
    }
}
