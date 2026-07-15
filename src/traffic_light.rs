use sdl2::pixels::Color;

#[derive(Clone, Copy, PartialEq)]
pub enum LightColor { Red, Green }

pub struct TrafficLight {
    pub x: i32,
    pub y: i32,
    pub color: LightColor,
}

impl TrafficLight {
    pub fn new(x: i32, y: i32, initial_color: LightColor) -> Self {
        Self { x, y, color: initial_color }
    }

    pub fn get_color(&self) -> Color {
        match self.color {
            LightColor::Red => Color::RGB(255, 0, 0),
            LightColor::Green => Color::RGB(0, 255, 0),
        }
    }
}