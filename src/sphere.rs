use glam::{Vec2, Vec3};
use crate::hit::LocalHit;
use crate::material::Material;
use crate::ray::Ray;
use crate::shape::{Shape, ShapeBase};
use crate::transform::Transform;
use std::f32::consts::{PI, TAU};

pub struct Sphere {
    base: ShapeBase,
    radius: f32,
}

impl Sphere {
    pub fn new(radius: f32, center: Vec3, material: Material) -> Self {
        let base = ShapeBase {
            transform: Transform::new(center, Vec3::ZERO, Vec3::ONE),
            material,
        };
        Sphere { base, radius: radius }
    }

    pub fn with_transform(radius: f32, transform: Transform, material: Material) -> Self {
        let base = ShapeBase {
            transform,
            material,
        };
        Sphere { base, radius: radius }
    }

    pub fn radius(&self) -> f32 {
        self.radius
    }

}

fn spherical_uv(n: Vec3) -> Vec2 {
        let phi = (-n.z).atan2(n.x).rem_euclid(TAU);
        let theta = n.y.clamp(-1.0, 1.0).acos(); // 0 at the north pole
        Vec2::new(phi / TAU, theta / PI)
    }

impl Shape for Sphere {
    fn base(&self) -> &ShapeBase {
        &self.base
    }

    //object space: the sphere is centered at the origin, the transform handles its position
    fn local_hit(&self, ray: &Ray, t_min: f32, t_max: f32) -> Option<LocalHit> {
        let e = ray.origin();
        let d = ray.direction();
        let a = d.dot(d);                       // A
        let b = 2.0 * d.dot(e);                 // B
        let c = e.dot(e) - self.radius * self.radius;   // C
        let disc = b * b - 4.0 * a * c;
        if disc < 0.0 { return None; }          // the ray misses
        let sq = disc.sqrt();

        let mut t = (-b - sq) / (2.0 * a);      // near root first
        if t < t_min || t > t_max {
            t = (-b + sq) / (2.0 * a);              // ...else the far root
            if t < t_min || t > t_max { return None; }
        }
        let p = e + t * d;
        let n = p / self.radius;
        Some(LocalHit { t, n, uv: spherical_uv(n) })
    }
}