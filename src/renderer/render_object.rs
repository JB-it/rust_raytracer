use crate::renderer::{color::Color, vec3::Vec3};

pub struct RenderObject {
    pub object_type: ObjectType,
    pub color: Color,
    pub reflectivity: f32,
}

pub enum ObjectType {
    Sphere { center: Vec3, radius: f32 },
    Plane { point: Vec3, normal: Vec3 },
}

impl RenderObject {
    pub fn new_sphere(center: Vec3, radius: f32, color: Color, reflectivity: f32) -> Self {
        Self {
            object_type: ObjectType::Sphere { center, radius },
            color,
            reflectivity,
        }
    }

    pub fn new_plane(point: Vec3, normal: Vec3, color: Color, reflectivity: f32) -> Self {
        Self {
            object_type: ObjectType::Plane { point, normal },
            color,
            reflectivity,
        }
    }

    pub fn is_hit(&self, ray: &crate::renderer::ray::Ray) -> Option<crate::renderer::ray::HitRecord> {
        // Simple intersection logic based on object type
        match &self.object_type {
            ObjectType::Sphere { center, radius } => {

                let oc = ray.origin.sub(center);

                let a = ray.direction.dot(&ray.direction);
                let b = 2.0 * oc.dot(&ray.direction);
                let c = oc.dot(&oc) - radius * radius;
                let discriminant = b * b - 4.0 * a * c;
                if discriminant < 0.0 {
                    None
                } else {
                    let t = (-b - discriminant.sqrt()) / (2.0 * a);
                    if t < 0.0 {
                        return None;
                    }
                    let hit_point = Vec3::new(
                        ray.origin.x + t * ray.direction.x,
                        ray.origin.y + t * ray.direction.y,
                        ray.origin.z + t * ray.direction.z,
                    );
                    let normal = hit_point.sub(center).mul_scalar(1.0 / *radius);

                    Some(crate::renderer::ray::HitRecord {
                        point: hit_point,
                        normal: normal.normalize(),
                        hit_object_index: 0, // Placeholder, will be set in trace method
                        ray_length: t,
                    })
                }

            }
            ObjectType::Plane { point, normal } => {
                // Plane intersection logic
                let plane_normal = normal.normalize();
                let point_on_plane = *point;

                let denom = plane_normal.dot(&ray.direction);
                if denom.abs() < 1e-6 {
                    return None; // Ray is parallel to the plane
                }

                let t = (point_on_plane - ray.origin).dot(&plane_normal) / denom;
                if t < 0.0 {
                    return None; // Intersection is behind the ray origin
                }

                let hit_point = Vec3::new(
                    ray.origin.x + t * ray.direction.x,
                    ray.origin.y + t * ray.direction.y,
                    ray.origin.z + t * ray.direction.z,
                );

                Some(crate::renderer::ray::HitRecord {
                    point: hit_point,
                    normal: plane_normal.normalize(),
                    hit_object_index: 0, // Placeholder, will be set in trace method
                    ray_length: t,
                })
            }
        }
    }
}

