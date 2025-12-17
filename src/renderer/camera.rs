use crate::renderer::vec3::Vec3;

pub struct Camera {
    pub position: Vec3,
    pub up: Vec3,
    pub look_at: Vec3,
    pub near: f32,
    pub fovy: f32,
}

impl Default for Camera {
    fn default() -> Self {
        Camera {
            position: Vec3::new(0.0, 3.0, -4.0),
            up: Vec3::new(0.0, 1.0, 0.0),
            look_at: Vec3::new(0.0, 2.0, 4.0),
            near: 1.,
            fovy: 90.,
        }
    }
}

impl Camera {
    pub fn generate_ray(&self, x: f32, y: f32, aspect_ratio: f32) -> Vec3 {
        let forward = (self.look_at - self.position).normalize();
        let right = self.up.cross(&forward).normalize();
        let up = self.up;

        let half_height = (self.fovy.to_radians() / 2.0).tan() * self.near;
        let half_width = half_height * aspect_ratio;

        let center = (self.position + forward).mul_scalar(self.near);
        let horizontal = (right).mul_scalar(half_width);
        let vertical = (up).mul_scalar(half_height);

        let pixel_pos = center 
            + horizontal.mul_scalar(2.0 * x - 1.0)
            + vertical.mul_scalar(1.0 - 2.0 * y);

        (pixel_pos - self.position).normalize()
    }
}