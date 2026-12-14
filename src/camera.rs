use glam::{Mat4, Vec4, Vec3, Vec2};
use std::fmt;
use crate::ray::Ray;

#[derive(Copy, Clone, Debug, PartialEq)]
pub struct Camera {
    origin: Vec3,
    u: Vec3,
    v: Vec3,
    w: Vec3,
    horizontal: Vec3,
    vertical: Vec3,
    lower_left: Vec3,
    lens_radius: f32, //0 is pinhole camera
}

impl Camera {
    //pinhole camera 0 aperture, focal plane at dist 1
    pub fn new(position: Vec3, target: Vec3, up: Vec3, vfov_deg: f32, aspect: f32) -> Self {
        Self::thin_lens(position, target, up, vfov_deg, aspect, 0.0, 1.0)
    }

    //thin lens camera, Cook 1984 p.139
    //aperture n, focal length F, diameter of lens F/n
    //focal distance, distance from lens to focal plane
    pub fn thin_lens(position: Vec3, target: Vec3, up: Vec3, vfov_deg: f32, aspect: f32, aperture: f32, focal_distance: f32) -> Self {
        //building viewport
        let theta = vfov_deg.to_radians();
        let h = (theta * 0.5).tan();
        //height and width at distance 1
        let viewport_height = 2.0 * h;
        let viewport_width = aspect * viewport_height;
        // right handed basis camera looks down -w
        let w = (position - target).normalize();
        let u = up.cross(w).normalize();
        let v = w.cross(u);

        //focal distance scales our viewport 
        let horizontal = focal_distance * viewport_width * u;
        let vertical = focal_distance * viewport_height * v;
        let lower_left = position - horizontal * 0.5 - vertical * 0.5 - focal_distance * w;

        Self { origin: position, u, v, w, horizontal, vertical, lower_left, lens_radius: 0.5 * aperture }

    }

    /*
    pub fn new(position: Vec3, target: Vec3, up: Vec3, vfov_deg: f32, aspect: f32) -> Self {
        //building viewport
        let theta = vfov_deg.to_radians();
        let h = (theta * 0.5).tan();
        //height and width at distance 1
        let viewport_height = 2.0 * h;
        let viewport_width = aspect * viewport_height;
        // right handed basis camera looks down -w
        let w = (position - target).normalize();
        let u = up.cross(w).normalize();
        let v = w.cross(u);

        let horizontal = viewport_width * u;
        let vertical = viewport_height * v;
        let lower_left = position - horizontal * 0.5 - vertical * 0.5 - w;

        Self { origin: position, u, v, w, horizontal, vertical, lower_left }
    }*/

    pub fn ray(&self, s: f32, t: f32) -> Ray {
        //point on viewport pixel looks through
        let p = self.lower_left
            + s * self.horizontal
            + t * self.vertical;
        //perspective: ray leaves eye
        //origin direction not normalized
        Ray::new(self.origin, p - self.origin)
    }

    //PBR 5.2.3
    pub fn ray_through_lens(&self, s: f32, t: f32, lens_uv: Vec2) -> Ray {
        let p = self.lower_left + s * self.horizontal + t * self.vertical; //point on focal plane
        let d = self.lens_radius * Self::square_to_disk(lens_uv); // offset from lens center
        let lens_point = self.origin + d.x * self.u + d.y * self.v;
        Ray::new(lens_point, p - lens_point)
    }

    //PDR A.5.1 SampleUniformDiskConcentric, maps concentric squares to concentric cricle
    fn square_to_disk(uv: Vec2) -> Vec2 {
        let uOffset = 2.0 * uv - Vec2::ONE;
        if uOffset.x == 0.0 && uOffset.y == 0.0 {
            return Vec2::ZERO;
        }
        if uOffset.x.abs() > uOffset.y.abs() {
            let r = uOffset.x;
            let theta = std::f32::consts::FRAC_PI_4 * (uOffset.y / uOffset.x);
            return r * Vec2::new(theta.cos(), theta.sin());
        } else {
            let r = uOffset.y;
            let theta = std::f32::consts::FRAC_PI_2 - std::f32::consts::FRAC_PI_4 * (uOffset.x / uOffset.y);
            return r * Vec2::new(theta.cos(), theta.sin());
        }
    }
    pub fn depth_of(&self, subject: Vec3) -> f32 {
        (subject - self.origin).dot(-self.w)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const EPS: f32 = 1e-5;

    fn assert_vec_eq(got: Vec3, want: Vec3) {
        assert!(
            got.abs_diff_eq(want, EPS),
            "expected {:?}, got {:?} (diff {:?})",
            want,
            got,
            got - want
        );
    }

    /// vfov 90, aspect 1 => viewport is exactly 2x2 at distance 1,
    /// so every corner direction has components of magnitude 1.
    fn canonical() -> Camera {
        Camera::new(Vec3::ZERO, Vec3::NEG_Z, Vec3::Y, 90.0, 1.0)
    }

    #[test]
    fn basis_is_orthonormal_and_right_handed() {
        // deliberately skewed `up`: it is not perpendicular to the view direction,
        // so the constructor has to re-orthogonalize it.
        let c = Camera::new(
            Vec3::new(3.0, 4.0, 5.0),
            Vec3::new(-1.0, 0.5, 2.0),
            Vec3::new(0.2, 1.0, -0.4),
            55.0,
            1.7,
        );

        assert!((c.u.length() - 1.0).abs() < EPS, "u not unit: {:?}", c.u);
        assert!((c.v.length() - 1.0).abs() < EPS, "v not unit: {:?}", c.v);
        assert!((c.w.length() - 1.0).abs() < EPS, "w not unit: {:?}", c.w);

        assert!(c.u.dot(c.v).abs() < EPS, "u.v = {}", c.u.dot(c.v));
        assert!(c.u.dot(c.w).abs() < EPS, "u.w = {}", c.u.dot(c.w));
        assert!(c.v.dot(c.w).abs() < EPS, "v.w = {}", c.v.dot(c.w));

        // right handed: u x v == w
        assert_vec_eq(c.u.cross(c.v), c.w);
        // w points from target back toward the eye
        assert_vec_eq(c.w, (Vec3::new(3.0, 4.0, 5.0) - Vec3::new(-1.0, 0.5, 2.0)).normalize());
    }

    #[test]
    fn canonical_corner_rays_are_hand_computed() {
        let c = canonical();

        // (s, t) = (0, 0) is the lower-left corner, (1, 1) the upper-right.
        assert_vec_eq(c.ray(0.0, 0.0).direction(), Vec3::new(-1.0, -1.0, -1.0));
        assert_vec_eq(c.ray(1.0, 0.0).direction(), Vec3::new(1.0, -1.0, -1.0));
        assert_vec_eq(c.ray(0.0, 1.0).direction(), Vec3::new(-1.0, 1.0, -1.0));
        assert_vec_eq(c.ray(1.0, 1.0).direction(), Vec3::new(1.0, 1.0, -1.0));
    }

    #[test]
    fn canonical_edge_midpoints_are_hand_computed() {
        let c = canonical();

        assert_vec_eq(c.ray(0.5, 0.0).direction(), Vec3::new(0.0, -1.0, -1.0)); // bottom
        assert_vec_eq(c.ray(0.5, 1.0).direction(), Vec3::new(0.0, 1.0, -1.0));  // top
        assert_vec_eq(c.ray(0.0, 0.5).direction(), Vec3::new(-1.0, 0.0, -1.0)); // left
        assert_vec_eq(c.ray(1.0, 0.5).direction(), Vec3::new(1.0, 0.0, -1.0));  // right
    }

    #[test]
    fn center_ray_looks_straight_down_the_view_axis() {
        let c = canonical();
        assert_vec_eq(c.ray(0.5, 0.5).direction(), Vec3::new(0.0, 0.0, -1.0));
        // in general the center ray is exactly -w
        assert_vec_eq(c.ray(0.5, 0.5).direction(), -c.w);
    }

    #[test]
    fn every_ray_starts_at_the_eye() {
        let position = Vec3::new(2.0, -3.0, 7.0);
        let c = Camera::new(position, Vec3::new(0.0, 1.0, 0.0), Vec3::Y, 70.0, 1.5);

        for &(s, t) in &[(0.0, 0.0), (1.0, 0.0), (0.0, 1.0), (1.0, 1.0), (0.5, 0.5), (0.3, 0.8)] {
            assert_vec_eq(c.ray(s, t).origin(), position);
        }
    }

    #[test]
    fn corner_directions_are_independent_of_camera_position() {
        // Same orientation, different eye positions: only the origin should move.
        let a = Camera::new(Vec3::ZERO, Vec3::NEG_Z, Vec3::Y, 90.0, 1.0);
        let b = Camera::new(Vec3::new(0.0, 0.0, 5.0), Vec3::new(0.0, 0.0, 4.0), Vec3::Y, 90.0, 1.0);

        for &(s, t) in &[(0.0, 0.0), (1.0, 0.0), (0.0, 1.0), (1.0, 1.0)] {
            assert_vec_eq(b.ray(s, t).direction(), a.ray(s, t).direction());
        }
        assert_vec_eq(b.ray(0.0, 0.0).origin(), Vec3::new(0.0, 0.0, 5.0));
    }

    #[test]
    fn aspect_ratio_widens_only_the_horizontal_extent() {
        // vfov 90 => half-height 1; aspect 2 => half-width 2.
        let c = Camera::new(Vec3::ZERO, Vec3::NEG_Z, Vec3::Y, 90.0, 2.0);

        assert_vec_eq(c.ray(0.0, 0.0).direction(), Vec3::new(-2.0, -1.0, -1.0));
        assert_vec_eq(c.ray(1.0, 0.0).direction(), Vec3::new(2.0, -1.0, -1.0));
        assert_vec_eq(c.ray(0.0, 1.0).direction(), Vec3::new(-2.0, 1.0, -1.0));
        assert_vec_eq(c.ray(1.0, 1.0).direction(), Vec3::new(2.0, 1.0, -1.0));
    }

    #[test]
    fn vfov_sets_the_viewplane_half_height() {
        // half-height = tan(30 deg) = 0.57735027
        let k = 30.0_f32.to_radians().tan();
        let c = Camera::new(Vec3::ZERO, Vec3::NEG_Z, Vec3::Y, 60.0, 1.0);

        assert_vec_eq(c.ray(0.0, 0.0).direction(), Vec3::new(-k, -k, -1.0));
        assert_vec_eq(c.ray(1.0, 1.0).direction(), Vec3::new(k, k, -1.0));
    }

    /// Independent check: the angle subtended by the top and bottom edge rays
    /// must be the requested vertical field of view.
    #[test]
    fn vertical_fov_angle_matches_request() {
        for &vfov in &[20.0_f32, 45.0, 60.0, 90.0, 120.0] {
            let c = Camera::new(Vec3::new(1.0, 2.0, 3.0), Vec3::ZERO, Vec3::Y, vfov, 1.6);
            let bottom = c.ray(0.5, 0.0).direction().normalize();
            let top = c.ray(0.5, 1.0).direction().normalize();
            let angle = bottom.dot(top).clamp(-1.0, 1.0).acos().to_degrees();
            assert!(
                (angle - vfov).abs() < 1e-3,
                "vfov {}: measured {} deg",
                vfov,
                angle
            );
        }
    }

    /// Horizontal fov is the derived quantity: 2*atan(aspect * tan(vfov/2)).
    #[test]
    fn horizontal_fov_follows_from_aspect() {
        let vfov = 60.0_f32;
        for &aspect in &[1.0_f32, 4.0 / 3.0, 16.0 / 9.0, 2.35] {
            let c = Camera::new(Vec3::ZERO, Vec3::NEG_Z, Vec3::Y, vfov, aspect);
            let left = c.ray(0.0, 0.5).direction().normalize();
            let right = c.ray(1.0, 0.5).direction().normalize();
            let measured = left.dot(right).clamp(-1.0, 1.0).acos().to_degrees();
            let expected =
                2.0 * (aspect * (vfov * 0.5).to_radians().tan()).atan().to_degrees();
            assert!(
                (measured - expected).abs() < 1e-3,
                "aspect {}: measured {} deg, expected {} deg",
                aspect,
                measured,
                expected
            );
        }
    }

    /// Camera on the -X axis looking at the origin: the basis is rotated 90 deg,
    /// so the corner directions permute into x/z.
    #[test]
    fn rotated_camera_corner_rays_are_hand_computed() {
        let eye = Vec3::new(-5.0, 0.0, 0.0);
        let c = Camera::new(eye, Vec3::ZERO, Vec3::Y, 90.0, 1.0);

        // w = (-1,0,0), u = up x w = (0,0,1), v = w x u = (0,1,0)
        assert_vec_eq(c.w, Vec3::new(-1.0, 0.0, 0.0));
        assert_vec_eq(c.u, Vec3::new(0.0, 0.0, 1.0));
        assert_vec_eq(c.v, Vec3::new(0.0, 1.0, 0.0));

        // dir = (2s-1)u + (2t-1)v - w
        assert_vec_eq(c.ray(0.0, 0.0).direction(), Vec3::new(1.0, -1.0, -1.0));
        assert_vec_eq(c.ray(1.0, 0.0).direction(), Vec3::new(1.0, -1.0, 1.0));
        assert_vec_eq(c.ray(0.0, 1.0).direction(), Vec3::new(1.0, 1.0, -1.0));
        assert_vec_eq(c.ray(1.0, 1.0).direction(), Vec3::new(1.0, 1.0, 1.0));

        // every ray still leaves the eye
        assert_vec_eq(c.ray(0.0, 0.0).origin(), eye);
    }

    #[test]
    fn opposite_corners_are_symmetric_about_the_view_axis() {
        let c = Camera::new(Vec3::new(-2.0, 6.0, 1.5), Vec3::new(4.0, -1.0, 0.0), Vec3::Y, 75.0, 1.25);

        // dir(0,0) + dir(1,1) == -2w, and likewise for the other diagonal
        assert_vec_eq(c.ray(0.0, 0.0).direction() + c.ray(1.0, 1.0).direction(), -2.0 * c.w);
        assert_vec_eq(c.ray(1.0, 0.0).direction() + c.ray(0.0, 1.0).direction(), -2.0 * c.w);
        // all four corners are the same distance off-axis
        let len = c.ray(0.0, 0.0).direction().length();
        for &(s, t) in &[(1.0, 0.0), (0.0, 1.0), (1.0, 1.0)] {
            assert!((c.ray(s, t).direction().length() - len).abs() < EPS);
        }
    }

    /// Directions are intentionally left unnormalized so that eval(1.0) lands
    /// exactly on the viewplane, one unit in front of the eye.
    #[test]
    fn corner_rays_hit_the_viewplane_at_t_equals_one() {
        let eye = Vec3::new(1.0, -2.0, 4.0);
        let c = Camera::new(eye, Vec3::new(0.0, 0.0, -1.0), Vec3::Y, 50.0, 1.5);

        for &(s, t) in &[(0.0, 0.0), (1.0, 0.0), (0.0, 1.0), (1.0, 1.0), (0.5, 0.5)] {
            let p = c.ray(s, t).eval(1.0);
            // p must equal the sampled viewplane point
            assert_vec_eq(p, c.lower_left + s * c.horizontal + t * c.vertical);
            // and lie on the plane one unit along the view direction (-w)
            let depth = (p - eye).dot(-c.w);
            assert!((depth - 1.0).abs() < EPS, "depth at ({}, {}) = {}", s, t, depth);
        }
    }

    #[test]
    fn rays_point_into_the_scene_not_behind_the_camera() {
        let c = Camera::new(Vec3::new(0.0, 3.0, 9.0), Vec3::ZERO, Vec3::Y, 110.0, 2.0);
        for &(s, t) in &[(0.0, 0.0), (1.0, 0.0), (0.0, 1.0), (1.0, 1.0), (0.5, 0.5)] {
            assert!(
                c.ray(s, t).direction().dot(-c.w) > 0.0,
                "ray ({}, {}) points behind the camera",
                s,
                t
            );
        }
    }

    /// Closed form over a grid of samples, derived independently of the struct's
    /// cached horizontal/vertical/lower_left fields:
    ///   dir(s, t) = (s - 0.5) * width * u + (t - 0.5) * height * v - w
    #[test]
    fn direction_matches_closed_form_over_a_grid() {
        let eye = Vec3::new(2.5, -1.0, 3.0);
        let target = Vec3::new(-3.0, 2.0, -4.0);
        let up = Vec3::new(0.0, 1.0, 0.0);
        let vfov = 42.0_f32;
        let aspect = 16.0 / 9.0;
        let c = Camera::new(eye, target, up, vfov, aspect);

        let half_h = (vfov * 0.5).to_radians().tan();
        let height = 2.0 * half_h;
        let width = aspect * height;

        let w = (eye - target).normalize();
        let u = up.cross(w).normalize();
        let v = w.cross(u);

        for i in 0..=4 {
            for j in 0..=4 {
                let s = i as f32 / 4.0;
                let t = j as f32 / 4.0;
                let expected = (s - 0.5) * width * u + (t - 0.5) * height * v - w;
                let got = c.ray(s, t).direction();
                assert!(
                    got.abs_diff_eq(expected, 1e-4),
                    "({}, {}): expected {:?}, got {:?}",
                    s,
                    t,
                    expected,
                    got
                );
            }
        }
    }

    /// Sample coordinates outside [0, 1] still extrapolate linearly, which is
    /// what supersampling / jittered sampling at the image border relies on.
    #[test]
    fn sampling_is_linear_in_s_and_t() {
        let c = canonical();
        let base = c.ray(0.5, 0.5).direction();
        let ds = c.ray(1.0, 0.5).direction() - base;
        let dt = c.ray(0.5, 1.0).direction() - base;

        for &(s, t) in &[(0.25, 0.75), (-0.5, 1.5), (2.0, -1.0)] {
            let expected = base + (s - 0.5) * 2.0 * ds + (t - 0.5) * 2.0 * dt;
            assert_vec_eq(c.ray(s, t).direction(), expected);
        }
    }
}
