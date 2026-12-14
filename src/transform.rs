use glam::{EulerRot, Mat3, Mat4, Vec3};
use crate::ray::Ray;

#[derive(Copy, Clone, Debug)]
pub struct Transform {
    translate: Vec3,
    rotation: Vec3,
    scale: Vec3,

    to_world: Mat4, // M = T * R * S
    to_object: Mat4, // M^-1
    normal_matrix: Mat3, // (M^-1)^T
}

impl Transform {
    pub fn new(translate: Vec3, rotation: Vec3, scale: Vec3) -> Self {
        let to_world = Mat4::from_translation(translate)
            * Mat4::from_euler(EulerRot::XYZ, rotation.x, rotation.y, rotation.z)
            * Mat4::from_scale(scale);
        let to_object = to_world.inverse();
        let normal_matrix = Mat3::from_mat4(to_object).transpose();

        Transform {
            translate,
            rotation,
            scale,
            to_world,
            to_object,
            normal_matrix,
        }
    }

    pub fn identity() -> Self {
        Transform {
            translate: Vec3::ZERO,
            rotation: Vec3::ZERO,
            scale: Vec3::ONE,
            to_world: Mat4::IDENTITY,
            to_object: Mat4::IDENTITY,
            normal_matrix: Mat3::IDENTITY,
        }
    }

    pub fn translate(&self) -> Vec3 {
        self.translate
    }

    pub fn rotation(&self) -> Vec3 {
        self.rotation
    }

    pub fn scale(&self) -> Vec3 {
        self.scale
    }

    //setters rebuild the cached matrices so they never go stale
    pub fn set_translate(&mut self, t: Vec3) {
        *self = Transform::new(t, self.rotation, self.scale);
    }

    pub fn set_rotation(&mut self, r: Vec3) {
        *self = Transform::new(self.translate, r, self.scale);
    }

    pub fn set_scale(&mut self, s: Vec3) {
        *self = Transform::new(self.translate, self.rotation, s);
    }

    pub fn ray_to_object(&self, ray: Ray) -> Ray {
        ray.transform(&self.to_object)
    }

    //normals use (M^-1)^T, not M, so they stay perpendicular under non-uniform scale
    pub fn normal_to_world(&self, n: Vec3) -> Vec3 {
        (self.normal_matrix * n).normalize()
    }
}

impl Default for Transform {
    fn default() -> Self {
        Transform::identity()
    }
}