use crate::renderer::{color::Color, vec3::Vec3};

pub enum LightSource {
    Directional { direction: Vec3, color: Color, intensity: f32 },
    Point { position: Vec3, color: Color, intensity: f32 },
}