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
