use crate::renderer::{color::Color, light_source::LightSource, render_object::RenderObject, vec3::Vec3};

pub struct Ray {
    pub origin: Vec3,
    pub direction: Vec3,
}

pub struct HitRecord {
    pub point: Vec3,
    pub normal: Vec3,
    pub hit_object_index: usize,
    pub ray_length: f32,
}

impl Ray {
    pub fn new(origin: Vec3, direction: Vec3) -> Self {
        let direction = direction.normalize();
        Self { origin, direction }
    }

    pub fn trace_objects(&self, world: &Vec<RenderObject>) -> Option<HitRecord> {
        world.iter().enumerate().filter_map(|(index, object)| {
            object.is_hit(self).map(|hit_record| HitRecord {
                point: hit_record.point,
                normal: hit_record.normal,
                hit_object_index: index,
                ray_length: hit_record.ray_length,
            })
        }).min_by(|a, b| a.ray_length.partial_cmp(&b.ray_length).unwrap())
    }

    pub fn trace(&self, objects: &Vec<RenderObject>, lights: &Vec<LightSource>, ambient_color: Color, bounces: u8) -> Option<Color> {
        if let Some(hit_record) = self.trace_objects(&objects) {
            let hit_object = &objects[hit_record.hit_object_index];
            let mut hit_color = hit_object.color;

            let offset_hit_point = hit_record.point.add(&hit_record.normal.mul_scalar(0.0001));

            // Start with ambient lighting
            let mut accumulated_light = ambient_color;

            for light_source in lights {
                match light_source {
                    LightSource::Directional { direction, color: light_col, intensity: light_intensity } => {
                        let light_dir = direction.mul_scalar(-1.0).normalize();
                        
                        // Shadow ray
                        let shadow_ray = Ray::new(offset_hit_point, light_dir);
                        let in_shadow = shadow_ray.trace_objects(&objects).is_some();
                        
                        if !in_shadow {
                            // Diffuse lighting (Lambertian)
                            let diffuse_intensity = hit_record.normal.dot(&light_dir).max(0.0) * light_intensity;
                            let diffuse_light = light_col.multiply_scalar(diffuse_intensity);
                            accumulated_light = accumulated_light.add_color(&diffuse_light);
                        }
                    }
                    LightSource::Point { position, color: light_col, intensity: light_intensity } => {
                        let light_dir = position.sub(&hit_record.point).normalize();
                        let light_distance = position.sub(&hit_record.point).length();
                        
                        // Shadow ray
                        let shadow_ray = Ray::new(offset_hit_point, light_dir);
                        
                        let in_shadow = if let Some(shadow_hit) = shadow_ray.trace_objects(&objects) {
                            shadow_hit.ray_length < light_distance
                        } else {
                            false
                        };
                        
                        if !in_shadow {
                            // Diffuse lighting with distance attenuation
                            let attenuation = 1.0 / (1.0 + 0.1 * light_distance + 0.01 * light_distance * light_distance);
                            let diffuse_intensity = hit_record.normal.dot(&light_dir).max(0.0) * light_intensity * attenuation;
                            let diffuse_light = light_col.multiply_scalar(diffuse_intensity);
                            accumulated_light = accumulated_light.add_color(&diffuse_light);
                        }
                    }
                }
            }

            // Apply accumulated lighting to object color
            hit_color = hit_color.multiply_color(&accumulated_light);

            // Handle reflections if bounces > 0
            if bounces > 0 && hit_object.reflectivity > 0.0 {
                let reflect_dir = self.direction.sub(&hit_record.normal.mul_scalar(2.0 * self.direction.dot(&hit_record.normal))).normalize();
                let reflect_ray = Ray::new(offset_hit_point, reflect_dir);
                if let Some(reflect_color) = reflect_ray.trace(objects, lights, ambient_color, bounces - 1) {
                    hit_color = hit_color.multiply_scalar(1.0 - hit_object.reflectivity)
                        .add_color(&reflect_color.multiply_scalar(hit_object.reflectivity));
                } else {
                    hit_color = hit_color.multiply_scalar(1.0 - hit_object.reflectivity)
                        .add_color(&ambient_color.multiply_scalar(hit_object.reflectivity));
                }
            }
            
            return Some(hit_color);
        }

        // Nothing was hit
        return None;
    }
}