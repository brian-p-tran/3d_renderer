use glam::{Mat4, Vec4, Vec3};
use std::fmt;
use crate::ray::Ray;
use std::io::Cursor;
use image::{RgbImage, Rgb};

#[derive(Clone, Debug, PartialEq)]
pub struct Film {
    width: u32,
    height: u32,
    pixels: Vec<Color>,
}

#[derive(Copy, Clone, Debug, PartialEq)]
pub struct Color {
    r: u8,
    g: u8,
    b: u8,
}

impl Color {
    pub fn new(r: u8, g: u8, b: u8) -> Self {
        Self { r, g, b }
    }

    pub fn from_vec3(v: Vec3) -> Self {
        Self {
            r: (v.x * 255.0) as u8,
            g: (v.y * 255.0) as u8,
            b: (v.z * 255.0) as u8,
        }
    }
}

impl Film {
    pub fn new(width: u32, height: u32) -> Self {
        Self {
            width,
            height,
            pixels: vec![Color::new(0, 0, 0); (width * height) as usize] //frame size
        }
    }

    pub fn set_pixel(&mut self, x: u32, y: u32, c: Color) {
        //indexing for pixel vector
        let i = (y * self.width + x) as usize;
        self.pixels[i] = c;
    }

    pub fn get_pixel(&self, x: u32, y: u32) -> Color {
        //indexing for pixel vector
        let i = (y * self.width + x) as usize;
        self.pixels[i]
    }

    pub fn width(&self) -> u32 { self.width }

    pub fn height(&self) -> u32 { self.height }

    pub fn aspect(&self) -> f32 { self.width as f32 / self.height as f32 }

    pub fn save(&self, path: &str) {
        let mut img = RgbImage::new(self.width, self.height);
        //nested loop just check every pixel in Vector then set it in the image
        for y in 0..self.height {
            for x in 0..self.width {
                let pixel = self.get_pixel(x, y);
                img.put_pixel(x, y, Rgb([pixel.r, pixel.g, pixel.b]))
            }
        }
        img.save_with_format(path, image::ImageFormat::Png);
    }

}
#[cfg(test)]
mod tests {
    use super::*;
    use std::env;
    use std::fs;
    use std::path::PathBuf;

    /// Single point of contact with Color's constructor: if yours differs
    /// (a `Color::new`, or f32 channels), change this one function.
    fn rgb(r: u8, g: u8, b: u8) -> Color {
        Color::new(r, g, b)
    }

    /// Unique path per test so tests can run in parallel without collisions.
    /// A failing test deliberately leaves its file behind for inspection.
    fn temp_png(name: &str) -> PathBuf {
        env::temp_dir().join(format!("renderer_film_test_{}.png", name))
    }

    fn load(path: &PathBuf) -> RgbImage {
        image::open(path)
            .expect("saved file could not be reopened")
            .to_rgb8()
    }

    #[test]
    fn new_film_has_requested_dimensions() {
        let f = Film::new(7, 5);
        assert_eq!(f.width, 7);
        assert_eq!(f.height, 5);
        assert_eq!(f.pixels.len(), 35);
    }

    #[test]
    fn new_film_is_all_black() {
        let f = Film::new(4, 3);
        for y in 0..3 {
            for x in 0..4 {
                assert_eq!(f.get_pixel(x, y), Color::new(0, 0, 0), "pixel ({}, {})", x, y);
            }
        }
    }

    #[test]
    fn aspect_is_width_over_height() {
        assert_eq!(Film::new(800, 400).aspect(), 2.0);
        assert_eq!(Film::new(100, 100).aspect(), 1.0);
        assert!((Film::new(1920, 1080).aspect() - 16.0 / 9.0).abs() < 1e-6);
    }

    #[test]
    fn set_pixel_then_get_pixel_roundtrips() {
        let mut f = Film::new(7, 5);
        let c = rgb(12, 200, 255);
        f.set_pixel(3, 2, c);
        assert_eq!(f.get_pixel(3, 2), c);
    }

    #[test]
    fn set_pixel_leaves_every_other_pixel_untouched() {
        let mut f = Film::new(7, 5);
        f.set_pixel(3, 2, rgb(255, 255, 255));
        for y in 0..5 {
            for x in 0..7 {
                if (x, y) == (3, 2) {
                    continue;
                }
                assert_eq!(f.get_pixel(x, y), Color::new(0, 0, 0), "pixel ({}, {}) was disturbed", x, y);
            }
        }
    }

    /// x and y are not interchangeable: on a non-square film, a transposed
    /// index would panic or alias. 7x5 catches it; a square film would not.
    #[test]
    fn x_and_y_are_not_transposed() {
        let mut f = Film::new(7, 5);
        f.set_pixel(6, 0, rgb(1, 0, 0)); // far right, valid
        f.set_pixel(0, 4, rgb(0, 1, 0)); // far bottom, valid
        assert_eq!(f.get_pixel(6, 0), rgb(1, 0, 0));
        assert_eq!(f.get_pixel(0, 4), rgb(0, 1, 0));
    }

    #[test]
    fn saved_png_has_the_films_dimensions() {
        let path = temp_png("dimensions");
        let f = Film::new(7, 5);
        f.save(path.to_str().unwrap());

        let img = load(&path);
        assert_eq!(img.width(), 7);
        assert_eq!(img.height(), 5);

        fs::remove_file(&path).ok();
    }

    #[test]
    fn corner_pixels_survive_the_png_roundtrip() {
        let path = temp_png("corners");
        let (w, h) = (7u32, 5u32);
        let mut f = Film::new(w, h);

        // four distinct colors, one per corner, plus the center
        let bl = rgb(255, 0, 0);
        let br = rgb(0, 255, 0);
        let tl = rgb(0, 0, 255);
        let tr = rgb(255, 255, 0);
        let mid = rgb(128, 64, 32);

        f.set_pixel(0, h - 1, bl);
        f.set_pixel(w - 1, h - 1, br);
        f.set_pixel(0, 0, tl);
        f.set_pixel(w - 1, 0, tr);
        f.set_pixel(w / 2, h / 2, mid);

        f.save(path.to_str().unwrap());
        let img = load(&path);

        // save() writes film row y straight to image row y, so indices match
        assert_eq!(img.get_pixel(0, h - 1), &Rgb([255, 0, 0]));
        assert_eq!(img.get_pixel(w - 1, h - 1), &Rgb([0, 255, 0]));
        assert_eq!(img.get_pixel(0, 0), &Rgb([0, 0, 255]));
        assert_eq!(img.get_pixel(w - 1, 0), &Rgb([255, 255, 0]));
        assert_eq!(img.get_pixel(w / 2, h / 2), &Rgb([128, 64, 32]));

        fs::remove_file(&path).ok();
    }

    /// Pins the vertical convention: film row 0 lands in image row 0, which
    /// `image` treats as the TOP scanline.
    #[test]
    fn film_row_zero_is_the_top_row_of_the_image() {
        let path = temp_png("row_order");
        let mut f = Film::new(2, 3);
        f.set_pixel(0, 0, rgb(10, 10, 10));
        f.set_pixel(0, 2, rgb(250, 250, 250));

        f.save(path.to_str().unwrap());
        let img = load(&path);

        assert_eq!(img.get_pixel(0, 0), &Rgb([10, 10, 10]), "film row 0 should be image row 0");
        assert_eq!(img.get_pixel(0, 2), &Rgb([250, 250, 250]));

        fs::remove_file(&path).ok();
    }

    /// Every pixel distinct, so any stride, offset, or row-order bug shows up.
    #[test]
    fn full_gradient_survives_the_png_roundtrip() {
        let path = temp_png("gradient");
        let (w, h) = (7u32, 5u32);
        let mut f = Film::new(w, h);

        for y in 0..h {
            for x in 0..w {
                f.set_pixel(x, y, rgb((x * 30) as u8, (y * 50) as u8, (x * 7 + y) as u8));
            }
        }

        f.save(path.to_str().unwrap());
        let img = load(&path);

        for y in 0..h {
            for x in 0..w {
                assert_eq!(
                    img.get_pixel(x, y),
                    &Rgb([(x * 30) as u8, (y * 50) as u8, (x * 7 + y) as u8]),
                    "mismatch at ({}, {})",
                    x,
                    y
                );
            }
        }

        fs::remove_file(&path).ok();
    }

    /// PNG is lossless for 8-bit RGB, so the reloaded film must be bit-identical.
    #[test]
    fn png_is_lossless_for_all_256_channel_values() {
        let path = temp_png("lossless");
        let mut f = Film::new(256, 1);
        for x in 0..256u32 {
            f.set_pixel(x, 0, rgb(x as u8, 255 - x as u8, x as u8 / 2));
        }

        f.save(path.to_str().unwrap());
        let img = load(&path);

        for x in 0..256u32 {
            assert_eq!(
                img.get_pixel(x, 0),
                &Rgb([x as u8, 255 - x as u8, x as u8 / 2]),
                "channel value {} was not preserved",
                x
            );
        }

        fs::remove_file(&path).ok();
    }

    /// The extension is .png but the format comes from save_with_format;
    /// confirm the bytes really are PNG and not guessed from the name.
    #[test]
    fn saved_file_is_really_png_encoded() {
        let path = env::temp_dir().join("renderer_film_test_magic.bin");
        let mut f = Film::new(2, 2);
        f.set_pixel(0, 0, rgb(1, 2, 3));
        f.save(path.to_str().unwrap());

        let bytes = fs::read(&path).expect("file not written");
        assert_eq!(&bytes[..8], b"\x89PNG\r\n\x1a\n", "not a PNG signature");

        fs::remove_file(&path).ok();
    }

    #[test]
    fn single_pixel_film_roundtrips() {
        let path = temp_png("one_pixel");
        let mut f = Film::new(1, 1);
        f.set_pixel(0, 0, rgb(42, 43, 44));
        f.save(path.to_str().unwrap());

        let img = load(&path);
        assert_eq!(img.dimensions(), (1, 1));
        assert_eq!(img.get_pixel(0, 0), &Rgb([42, 43, 44]));

        fs::remove_file(&path).ok();
    }

    /// Writes a viewable test pattern into src/ so you can open it in the IDE
    /// and eyeball orientation. Unlike the other tests this file is NOT
    /// cleaned up -- looking at it is the point.
    ///
    /// The pattern encodes position in color, so a flipped, transposed, or
    /// mis-strided image is obvious at a glance:
    ///   red   ramps left -> right
    ///   green ramps along film rows (row 0 -> last row)
    ///   a white square marks film (0, 0), the first pixel in the Vec
    #[test]
    fn writes_a_viewable_test_pattern_into_src() {
        // CARGO_MANIFEST_DIR is the crate root, so this lands in src/
        // no matter what directory cargo test was run from.
        let path = PathBuf::from(concat!(env!("CARGO_MANIFEST_DIR"), "/src/film_test_pattern.png"));

        // non-square on purpose: a transposed image would be visibly wrong
        let (w, h) = (64u32, 48u32);
        let mut f = Film::new(w, h);

        for y in 0..h {
            for x in 0..w {
                let r = (x * 255 / (w - 1)) as u8;
                let g = (y * 255 / (h - 1)) as u8;
                f.set_pixel(x, y, Color::new(r, g, 64));
            }
        }

        // 8x8 white marker at film (0, 0)
        for y in 0..8 {
            for x in 0..8 {
                f.set_pixel(x, y, Color::new(255, 255, 255));
            }
        }

        f.save(path.to_str().unwrap());

        // the file really got written, and it really is a PNG
        let bytes = fs::read(&path).expect("no image written to src/");
        assert_eq!(&bytes[..8], b"\x89PNG\r\n\x1a\n", "src/ file is not a PNG");

        // and it decodes back to the pattern we drew
        let img = load(&path);
        assert_eq!(img.dimensions(), (w, h));
        assert_eq!(img.get_pixel(0, 0), &Rgb([255, 255, 255]), "marker should be at image (0, 0)");
        assert_eq!(img.get_pixel(w - 1, 0), &Rgb([255, 0, 64]), "top-right");
        assert_eq!(img.get_pixel(0, h - 1), &Rgb([0, 255, 64]), "bottom-left");
        assert_eq!(img.get_pixel(w - 1, h - 1), &Rgb([255, 255, 64]), "bottom-right");

        eprintln!("test pattern written to {}", path.display());
    }
}
