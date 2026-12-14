use crate::camera::Camera;
use crate::film::Film;
use crate::film::Color;
use crate::ray::Ray;
use crate::shape::Shape;
use crate::hit::Hit;
use crate::material::shade_pixel;
use crate::light::Light;
use crate::texture::Texture;
use glam::Vec3;
use glam::Vec2;
use rand::seq::SliceRandom;
use std::time::Instant;

pub struct Scene {
    pub shapes: Vec<Box<dyn Shape>>,
    pub lights: Vec<Light>,
    pub textures: Vec<Texture>,
    pub ambient: Vec3,
    pub background: Vec3, //changed to Vec3 from Color to average samples
}

impl Scene {
    pub fn new() -> Self {
        Self { shapes: Vec::new(), lights: Vec::new(), textures: Vec::new(), ambient: Vec3::new(0.1, 0.1, 0.1), background: Vec3::new(0.0, 0.0, 0.0) }
    }

    pub fn load_texture(&mut self, path: &str) -> usize {
        self.textures.push(Texture::load(path));
        self.textures.len() - 1
    }

    pub fn add_light(&mut self, light: Light) {
        self.lights.push(light);
    }

    pub fn add_shape(&mut self, shape: impl Shape + 'static) {
        self.shapes.push(Box::new(shape));
    }

    pub fn hit(&self, ray: Ray, t_min: f32, t_max: f32) -> Option<Hit> {
        let mut closest = None;
        let mut nearest = t_max;
        for shape in &self.shapes {
            if let Some(h) = shape.hit(ray, t_min, nearest) {
                nearest = h.t; //change t_max so stuff behind the current closest hit gets rejected.
                closest = Some(h);
            }
        }
        closest
    }
}

//Jittered supersampling, Cook 1986 p.60
pub struct Sampling {
    pub grid: u32, //n: each pixel is an nxn grid of subpixels, one sapmles per subpixel
    pub jitter: bool, //True = enable jitter, false = disable jitter "sample only center subpixel"
    pub soft_shadows: bool, //True = enable soft shadows, false = disable soft shadows
    pub depth_of_field: bool, //True = enable, False = disable pinhole ray
}

impl Sampling {
    pub const fn new(grid: u32, jitter: bool) -> Self {
        Self { grid, jitter, soft_shadows: true, depth_of_field: true }
    }

    pub fn with_soft_shadows(mut self, soft_shadows: bool) -> Self {
        self.soft_shadows = soft_shadows;
        self
    }

    pub fn with_depth_of_field(mut self, depth_of_field: bool) -> Self {
        self.depth_of_field = depth_of_field;
        self
    }

}

//sample (i, j) in our subpixel grid
//adding noise and the jitter
fn subpixel_offset(i: u32, j: u32, n: u32, jitter: bool) -> (f32, f32) {
    let (jx, jy) = if jitter {
        (rand::random::<f32>(), rand::random::<f32>())
    } else {
        (0.5, 0.5) //jitter off
    };
    let inv_n = 1.0 / n as f32;
    //jx and jy are positions within the subpixel.
    //convert back to pixel positions
    ((i as f32 + jx) * inv_n, (j as f32 + jy) * inv_n)
}

//randomly created prototype pattern Cook 1986 p.61-62
//pairs each subpixel with one cell of light randomly
//vector shuffle method
fn shuffle_map(len: u32) -> Vec<u32> {
    let mut map: Vec<u32> = (0..len).collect();
    map.shuffle(&mut rand::rng());
    map
}

//where on our light does the sample shadow ray hits
//Our rectangular light is split into n x n grid as our pixel, then we will jitter
fn light_uv(cell: u32, n: u32, sampling: &Sampling) -> Vec2 {
    if !sampling.soft_shadows {
        return Vec2::ZERO; //point light
    }
    let (u, v) = subpixel_offset(cell % n, cell / n, n, sampling.jitter);
    Vec2::new(u, v)
}

//trace color seen by a ray
fn trace(ray: Ray, scene: &Scene, uv_on_light: Vec2) -> Vec3 {
    match scene.hit(ray, 0.001, f32::INFINITY) {
        Some(h) => shade_pixel(&h, &ray, scene, uv_on_light),
        None => scene.background,
    }
}

pub fn render(scene: &Scene, camera: &Camera, film: &mut Film, sampling: Sampling, path: &str) {
    let start = Instant::now();
    let width = film.width();
    let height = film.height();
    let n = sampling.grid.max(1);
    let samples = n * n;

    for y in 0..height {
        for x in 0..width {
            let mut sum = Vec3::ZERO;
            let light_map = shuffle_map(samples);
            let lens_map = shuffle_map(samples);
            for j in 0..n {
                for i in 0..n {
                    //subpixel number to check for which cell of light_map
                    let k = (j * n + i) as usize;
                    //get sampling offset for this subpixel, but in pixel coordinates
                    let (sx, sy) = subpixel_offset(i, j, n, sampling.jitter);
                    let s = (x as f32 + sx) / width as f32;
                    let t = 1.0 - (y as f32 + sy) / height as f32;
                    let uv_on_light = light_uv(light_map[k], n, &sampling);
                    //Cook 1986 p.63 lens location from jittered samples
                    let ray = if sampling.depth_of_field {
                        let cell = lens_map[k];
                        let (a, b) = subpixel_offset(cell % n, cell / n, n, sampling.jitter);
                        camera.ray_through_lens(s, t, Vec2::new(a, b))
                    } else {
                        camera.ray(s,t)
                    };
                    sum += trace(ray, scene, uv_on_light);
                }
            }
            //box filter Cook 1986 p.60, pixel value is average of samples inside the pixel
            let avg = sum / samples as f32;
            film.set_pixel(x, y, Color::from_vec3(avg.clamp(Vec3::ZERO, Vec3::ONE)));
        }
    }
    let elapsed = start.elapsed();
    film.save(path);
    println!("{path}: {elapsed:.2?}, ({width}x{height}, {samples} spp)")
}


/* OLD render method
pub fn render(scene: &Scene, camera: &Camera, film: &mut Film, path: &str) {
    let width = film.width();
    let height = film.height();

    for y in 0..height {
        for x in 0..width {
            let s = (x as f32) / width as f32;
            //subtract to flip image vertically as current implementation has y-axis pointing downwards
            let t = 1.0 - (y as f32) / height as f32;
            let ray = camera.ray(s, t);

            let color = match scene.hit(ray, 0.001, f32::INFINITY) {
                Some(h) => shade_pixel(&h, &ray, scene),
                None => scene.background,
            };
            film.set_pixel(x, y, color);
        }
    }
    film.save(path);
}*/
