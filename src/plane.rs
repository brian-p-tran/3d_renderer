use glam::{Vec2, Vec3};
use crate::hit::LocalHit;
use crate::material::Material;
use crate::ray::Ray;
use crate::shape::{Shape, ShapeBase};
use crate::transform::Transform;


pub struct Plane {
    base: ShapeBase,
}

impl Plane {
    //horizontal plane passing through point
    pub fn new(point: Vec3, material: Material) -> Self {
        Self::with_transform(Transform::new(point, Vec3::ZERO, Vec3::ONE), material)
    }

    //rotation in the transform tilts the plane
    pub fn with_transform(transform: Transform, material: Material) -> Self {
        let base = ShapeBase {
            transform,
            material,
        };
        Plane { base }
    }
}

impl Shape for Plane {
    fn base(&self) -> &ShapeBase {
        &self.base
    }

    //object space: the plane is y = 0 with normal +y
    fn local_hit(&self, ray: &Ray, t_min: f32, t_max: f32) -> Option<LocalHit> {
        let e = ray.origin();
        let d = ray.direction();
        if d.y.abs() < 1e-8 { return None; }    // ray is parallel to the plane

        let t = -e.y / d.y;                     // solve e.y + t * d.y = 0
        if t < t_min || t > t_max { return None; }
        Some(LocalHit { t, n: Vec3::Y, uv: Vec2::ZERO })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const EPS: f32 = 1e-5;

    fn floor() -> Plane {
        Plane::new(Vec3::new(0.0, -1.5, 0.0), Material::new(Vec3::splat(0.5), Vec3::splat(0.5), Vec3::ZERO, 1.0))
    }

    #[test]
    fn ray_straight_down_hits_the_floor() {
        let h = floor().hit(Ray::new(Vec3::ZERO, Vec3::NEG_Y), 0.001, f32::INFINITY).unwrap();
        assert!((h.t - 1.5).abs() < EPS);
        assert!(h.p.abs_diff_eq(Vec3::new(0.0, -1.5, 0.0), EPS));
        assert!(h.n.abs_diff_eq(Vec3::Y, EPS));
        assert!(h.front_face);
    }

    #[test]
    fn parallel_ray_misses() {
        assert!(floor().hit(Ray::new(Vec3::ZERO, Vec3::X), 0.001, f32::INFINITY).is_none());
    }

    #[test]
    fn ray_pointing_away_misses() {
        assert!(floor().hit(Ray::new(Vec3::ZERO, Vec3::Y), 0.001, f32::INFINITY).is_none());
    }

    #[test]
    fn hit_beyond_t_max_is_rejected() {
        assert!(floor().hit(Ray::new(Vec3::ZERO, Vec3::NEG_Y), 0.001, 1.0).is_none());
    }

    #[test]
    fn hit_from_below_flips_the_normal() {
        let h = floor().hit(Ray::new(Vec3::new(0.0, -3.0, 0.0), Vec3::Y), 0.001, f32::INFINITY).unwrap();
        assert!((h.t - 1.5).abs() < EPS);
        assert!(h.n.abs_diff_eq(Vec3::NEG_Y, EPS));
        assert!(!h.front_face);
    }

    #[test]
    fn rotated_plane_becomes_a_wall() {
        // +y rotated 90 deg about z points along -x, so the plane is x = 0
        let t = Transform::new(Vec3::ZERO, Vec3::new(0.0, 0.0, std::f32::consts::FRAC_PI_2), Vec3::ONE);
        let wall = Plane::with_transform(t, Material::new(Vec3::splat(0.5), Vec3::splat(0.5), Vec3::ZERO, 1.0));

        let h = wall.hit(Ray::new(Vec3::new(2.0, 0.0, 0.0), Vec3::NEG_X), 0.001, f32::INFINITY).unwrap();
        assert!((h.t - 2.0).abs() < EPS);
        assert!(h.p.abs_diff_eq(Vec3::ZERO, EPS));
        assert!(h.n.abs_diff_eq(Vec3::X, EPS), "normal {:?}", h.n);
    }
}
