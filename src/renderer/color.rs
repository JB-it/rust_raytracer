#[derive(Clone, Copy)]
pub struct Color {
    pub r: f32,
    pub g: f32,
    pub b: f32,
}

#[allow(dead_code)]
impl Color {
    pub fn new(r: f32, g: f32, b: f32) -> Self {
        Self { r, g, b }
    }

    pub fn from_u8(r: u8, g: u8, b: u8) -> Self {
        Self {
            r: r as f32 / 255.0,
            g: g as f32 / 255.0,
            b: b as f32 / 255.0,
        }
    }

    pub fn to_u8(&self) -> (u8, u8, u8) {
        (
            (self.r.clamp(0.0, 1.0) * 255.0) as u8,
            (self.g.clamp(0.0, 1.0) * 255.0) as u8,
            (self.b.clamp(0.0, 1.0) * 255.0) as u8,
        )
    }

    pub fn multiply_scalar(&self, scalar: f32) -> Self {
        Self {
            r: (self.r * scalar).clamp(0.0, 1.0),
            g: (self.g * scalar).clamp(0.0, 1.0),
            b: (self.b * scalar).clamp(0.0, 1.0),
        }
    }

    pub fn multiply_color(&self, other: &Color) -> Self {
        Self {
            r: (self.r * other.r).clamp(0.0, 1.0),
            g: (self.g * other.g).clamp(0.0, 1.0),
            b: (self.b * other.b).clamp(0.0, 1.0),
        }
    }

    pub fn add_color(&self, other: &Color) -> Self {
        Self {
            r: (self.r + other.r).clamp(0.0, 1.0),
            g: (self.g + other.g).clamp(0.0, 1.0),
            b: (self.b + other.b).clamp(0.0, 1.0),
        }
    }

    pub fn lerp(&self, other: &Color, t: f32) -> Self {
        Self {
            r: (self.r + (other.r - self.r) * t).clamp(0.0, 1.0),
            g: (self.g + (other.g - self.g) * t).clamp(0.0, 1.0),
            b: (self.b + (other.b - self.b) * t).clamp(0.0, 1.0),
        }
    }
}

#[allow(dead_code)]
pub const RED: Color = Color { r: 1.0, g: 0.0, b: 0.0 };
#[allow(dead_code)]
pub const GREEN: Color = Color { r: 0.0, g: 1.0, b: 0.0 };
#[allow(dead_code)]
pub const BLUE: Color = Color { r: 0.0, g: 0.0, b: 1.0 };
#[allow(dead_code)]
pub const WHITE: Color = Color { r: 1.0, g: 1.0, b: 1.0 };
#[allow(dead_code)]
pub const BLACK: Color = Color { r: 0.0, g: 0.0, b: 0.0 };