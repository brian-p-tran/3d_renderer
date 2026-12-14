use glam::{Vec2, Vec3};

#[derive(Debug, Clone, PartialEq)]
pub struct Texture {
    w: usize,
    h: usize,
    texels: Vec<Vec3>,
}

impl Texture {
    pub fn new(w: usize, h: usize, texels: Vec<Vec3>) -> Self {
        Self { w, h, texels }
    }

    pub fn load(path: &str) -> Self {
        let img = image::open(path).unwrap().to_rgb8();
        let w = img.width() as usize;
        let h = img.height() as usize;
        let texels = img.pixels().map(|pixel| Vec3::new(pixel[0] as f32 / 255.0, pixel[1] as f32 / 255.0, pixel[2] as f32 / 255.0)).collect();
        Self::new(w, h, texels)
    }

    fn texel(&self, x: i32, y: i32) -> Vec3 {
        let x = x.rem_euclid(self.w as i32) as usize;
        let y = y.rem_euclid(self.h as i32) as usize;
        self.texels[y * self.w + x]
    }

    pub fn sample_nearest(&self, uv: Vec2) -> Vec3 {
        let i = (uv.x * self.w as f32).floor() as i32;
        let j = (uv.y * self.h as f32).floor() as i32;
        self.texel(i, j)
    }

    pub fn sample_bilinear(&self, uv: Vec2) -> Vec3 {
        let (x, y) = (uv.x * self.w as f32 - 0.5, uv.y * self.h as f32 - 0.5); // from texel centers
        let (s, t) = (x - x.floor(), y - y.floor());
        let (i, j) = (x.floor() as i32, y.floor() as i32);
        let top = self.texel(i, j).lerp(self.texel(i + 1, j), s);
        let bot = self.texel(i, j + 1).lerp(self.texel(i + 1, j + 1), s);
        top.lerp(bot, t)
    }

    pub fn sample(&self, uv: Vec2) -> Vec3 {
        self.sample_bilinear(uv)
    }
}