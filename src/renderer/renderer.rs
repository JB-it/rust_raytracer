use crate::renderer::{camera::Camera, color::{self, Color}, light_source::LightSource, ray::Ray, render_object::RenderObject, vec3::Vec3};

pub struct Renderer {
    // Renderer fields go here
    objects: Vec<RenderObject>,
    camera: Camera,
    lights: Vec<LightSource>,
}

impl Renderer {
    pub fn new() -> Self {
        Renderer {
            // Initialize renderer fields here
            objects: Vec::new(),
            camera: Camera::default(),
            lights: Vec::new(),
        }
    }

    pub fn setup_scene(&mut self) {
        self.objects.push(RenderObject::new_sphere(
            Vec3::new(-5.0, 1.5, 5.0),
            3.0,
            color::BLUE,
            0.6,
        ));
        
        self.objects.push(RenderObject::new_sphere(
            Vec3::new(2.0, 5.0, 14.0),
            6.,
            color::WHITE,
            0.7,
        ));
        
        self.objects.push(RenderObject::new_sphere(
            Vec3::new(5.0, 1.0, 3.0),
            2.0,
            color::RED,
            0.2,
        ));

        self.objects.push(RenderObject::new_plane(
            Vec3::new(0.0, -1.01, 0.0),
            Vec3::new(0.0, 1.0, 0.0),
            color::WHITE,
            0.001,
        ));

        self.lights.push(LightSource::Directional { direction: Vec3::new(-1.0, -1.0, 1.0).normalize(), color: color::WHITE, intensity: 0.2 });
        self.lights.push(LightSource::Point { position: Vec3::new(1.0, 5.0, 2.0), color: color::RED.add_color(&color::BLUE.multiply_scalar(0.5)), intensity: 1.0 });
    }

    pub fn update_scene(&mut self) {
        
    }

    pub fn render_pixel(&self, x: u32, y: u32, width: u32, height: u32) -> (u8, u8, u8) {
        let relation = width as f32 / height as f32;
        let direction = self.camera.generate_ray(x as f32 / width as f32, y as f32 / height as f32, relation);
        let origin = self.camera.position;

        let r = Ray::new(origin, direction);
        
        if let Some(col) = r.trace(&self.objects, &self.lights, color::WHITE.multiply_scalar(0.02), 4) {
            return col.to_u8()
        }

        return (0, 0, 0);

        // Simple gradient based on pixel position
        let red = ((x as f32 / width as f32) * 255.0) as u8;
        let green = ((y as f32 / height as f32) * 255.0) as u8;
        let blue = (((x + y) as f32 / (width + height) as f32) * 255.0) as u8;
        (red, green, blue)
    }
}