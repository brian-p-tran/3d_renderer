use glam::{Mat4, Vec4, Vec3};
use std::fmt;

#[derive(Copy, Clone, Debug, PartialEq)]
pub struct Ray {
    origin: Vec3,
    direction: Vec3,
}

//Constructor
impl Ray{
    pub fn new(origin: Vec3, direction: Vec3) -> Self {
        Ray {origin, direction}
    }

    //accessors copy type
    pub fn origin(&self) -> Vec3 {
        self.origin
    }

    pub fn direction(&self) -> Vec3 {
        self.direction
    }
    //evaluate point of ray given f32
    //P(t) = O + t * D
    pub fn eval(&self, t: f32) -> Vec3 {
        self.origin + t * self.direction
    }

    pub fn transform(&self, matrix: &Mat4) -> Ray {
        Ray::new(
            matrix.transform_point3(self.origin),
            matrix.transform_vector3(self.direction),
        )
    }

}

impl fmt::Display for Ray {
        fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
            write!(f, "Ray | origin: {:.1} {:.1} {:.1} | direction {:.1} {:.1} {:.1}",
            self.origin.x,
            self.origin.y,
            self.origin.z,
            self.direction.x,
            self.direction.y,
            self.direction.z
        )
        }
    }

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ray_constructor() {
        let r = Ray::new(Vec3::new(0.0, 0.0, 0.0), Vec3::new(1.0, 1.0, 1.0));
        assert_eq!(r.origin(), Vec3::new(0.0, 0.0, 0.0));
        assert_eq!(r.direction(), Vec3::new(1.0, 1.0, 1.0));
    }

    #[test]
    fn ray_eval() {
        let r = Ray::new(Vec3::new(0.0, 0.0, 0.0), Vec3::new(1.0, 1.0, 1.0));
        assert_eq!(r.eval(0.0), r.origin());
        assert_eq!(r.eval(2.0), Vec3::new(2.0, 2.0, 2.0));

        let r2 = Ray::new(Vec3::new(0.0, 1.0, 0.0), Vec3::new(1.0, 1.0, 1.0));
        assert_eq!(r2.eval(2.0), Vec3::new(2.0, 3.0, 2.0));
    }

    #[test]
    fn ray_transform() {
        let r = Ray::new(Vec3::new(1.0, 1.0, 1.0), Vec3::new(1.0, 2.0, 1.0));
        let m = Mat4::from_cols(
            Vec4::new(1.0, 1.0, 1.0, 0.0),
            Vec4::new(1.0, 1.0, 0.0, 0.0),
            Vec4::new(0.0, 0.0, 1.0, 0.0),
            Vec4::new(0.0, 0.0, 0.0, 1.0),
        );
        let t = r.transform(&m);
        assert_eq!(t.origin(), Vec3::new(2.0, 2.0, 2.0));
        assert_eq!(t.direction(), Vec3::new(3.0, 3.0, 2.0));
    }

    #[test]
    fn ray_accessor() {
        let r = Ray::new(Vec3::new(1.0, 1.0, 1.0), Vec3::new(3.0, 3.0, 3.0));
        let r2 = Ray::new(Vec3::new(2.0, 2.0, 2.0), Vec3::new(2.0, 2.0, 2.0));
        assert_eq!(r2.origin(), Vec3::new(2.0, 2.0, 2.0));
        assert_eq!(r.direction(), Vec3::new(3.0, 3.0, 3.0));
    }

    #[test]
    fn ray_display() {
        let r = Ray::new(Vec3::new(1.0, 1.0, 1.0), Vec3::new(3.0, 3.0, 3.0));
        assert_eq!(r.to_string(), "Ray | origin: 1.0 1.0 1.0 | direction 3.0 3.0 3.0");
    }
}