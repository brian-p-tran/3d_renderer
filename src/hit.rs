use glam::{Vec3, Vec2};
use crate::material::Material;

pub struct LocalHit {
    pub t: f32,
    pub n: Vec3,
    pub uv: Vec2,
}

#[derive(Copy, Clone, Debug)]
pub struct Hit {
    pub t: f32,  //ray parameter, used for closest-hit test
    pub p: Vec3, // world-space hit point, start of light vector and shadow ray
    pub n: Vec3, //unit length, points back towards incoming ray.
    pub uv: Vec2, // texture coordinates
    pub front_face: bool,
    pub material: Material,
}