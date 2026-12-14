use glam::{Vec2, Vec3};


// Point Light or rectangular area light Cook 1984 pp.138-139
#[derive(Copy, Clone, Debug)]
pub struct Light {
    pub position: Vec3,
    pub intensity: Vec3,
    pub u: Vec3, // set this to zero for a point light
    pub v: Vec3
}

impl Light {
    pub fn new(position: Vec3, intensity: Vec3) -> Self {
        Self { position, intensity, u: Vec3::ZERO, v: Vec3::ZERO }
    }

    pub fn rect(position: Vec3, intensity: Vec3, u: Vec3, v: Vec3) -> Self {
        Self { position, intensity, u, v }
    }

    // Sample the light at a given uv coordinate
    pub fn sample(&self, uv: Vec2) -> Vec3 {
        self.position + uv.x * self.u + uv.y * self.v
    }
}