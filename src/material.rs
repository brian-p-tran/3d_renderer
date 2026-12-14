use glam::{Vec2, Vec3};
use crate::film::Color;
use crate::ray::Ray;
use crate::hit::Hit;
use crate::render::Scene;

#[derive(Copy, Clone, Debug)]
pub struct Material {
    pub ambient: Vec3,
    pub diffuse: Vec3,
    pub specular: Vec3,
    pub shininess: f32, //the phong power, p in the blinn-phong shader equation
    pub texture: Option<usize>,
    pub glow: Vec3,
}

impl Material {
    pub fn new(ambient: Vec3, diffuse: Vec3, specular: Vec3, shininess: f32) -> Self {
        Self { ambient, diffuse, specular, shininess, texture: None, glow: Vec3::ZERO }
    }
    pub fn texture(texture: usize, specular: Vec3, shininess: f32) -> Self {
        Self { ambient: Vec3::ONE, diffuse: Vec3::ONE, specular, shininess, texture: Some(texture), glow: Vec3::ZERO }
    }

    pub fn glow(glow: Vec3) -> Self {
        Self { ambient: Vec3::ZERO, diffuse: Vec3::ZERO, specular: Vec3::ZERO, shininess: 1.0, texture: None, glow }
    }
}

pub fn shade_pixel(hit: &Hit, ray: &Ray, scene: &Scene, uv_on_light: Vec2) -> Vec3 {
    //hit point and vector pointing back towards the viewer
    let p = hit.p;
    let n = hit.n;
    let m = hit.material;

    let texel = match m.texture {
        Some(id) => scene.textures[id].sample(hit.uv),
        None => Vec3::ONE,
    };
    let ka = texel * m.ambient;
    let kd = texel * m.diffuse;

    //unit vector from p to eye
    let v = (ray.origin() - p).normalize();

    //Ambient start term
    let mut color = m.glow + ka * scene.ambient;
    let zero: f32 = 0.0;

    for light in &scene.lights {
        //Cook 1984 p.138, p.142
        //Shadow ray goes to a point on the light

        let to_light = light.sample(uv_on_light) - p;
        let t_light = to_light.length();
        let l = to_light.normalize();

        //shadow test
        let shadow_ray = Ray::new(p,l);
        if scene.hit(shadow_ray, 0.001, t_light).is_some() {continue; }

        //half vector, halfway between v and light unit vectors
        let h = (v + l).normalize();
        color += kd * light.intensity * zero.max(n.dot(l));
        color += m.specular * light.intensity * zero.max(n.dot(h).powf(m.shininess));
    }
    //Color::from_vec3(color.clamp(Vec3::ZERO, Vec3::ONE)) need to return float values to average pixels
    color
}