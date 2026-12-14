mod camera;
mod film;
mod ray;
mod sphere;
mod render;
mod hit;
mod material;
mod shape;
mod transform;
mod plane;
mod light;
mod polymesh;
mod obj;
mod texture;

use crate::sphere::Sphere;
use crate::plane::Plane;
use crate::camera::Camera;
use crate::film::Film;
use crate::material::Material;
use crate::render::Scene;
use crate::light::Light;
use crate::polymesh::PolyMesh;
use crate::transform::Transform;
use crate::film::Color;
use crate::render::Sampling;


use glam::Vec3;

const RED: Vec3 = Vec3::new(1.0, 0.0, 0.0);
const GREEN: Vec3 = Vec3::new(0.0, 1.0, 0.0);
const BLUE: Vec3 = Vec3::new(0.0, 0.0, 1.0);
const YELLOW: Vec3 = Vec3::new(1.0, 1.0, 0.0);
const GRAY: Vec3 = Vec3::new(0.5, 0.5, 0.5);

fn main() {
    let mut film = Film::new(1920, 1080);
    let mut target = Vec3::new(0.0, 1.0, -6.0);
    let position = Vec3::new(0.0, 3.0, 3.0);
    //pinhole camera
    let mut camera = Camera::new(position, target, Vec3::Y, 50.0, film.aspect());
    //lens camera adjust
    camera = Camera::thin_lens(position, target, Vec3::Y, 50.0, film.aspect(), 1.0, camera.depth_of(Vec3::new(0.0, 1.0, -6.0)));
    let mut aspect = film.aspect();
    let scene = hero_scene();
    render::render(&scene, &camera, &mut film, Sampling::new(1, false).with_soft_shadows(false).with_depth_of_field(false), "hero_before.png");

    render::render(&scene, &camera, &mut film, Sampling::new(8, true).with_soft_shadows(true).with_depth_of_field(true), "hero_after.png");

    camera = Camera::thin_lens(position, target, Vec3::Y, 50.0, film.aspect(), 1.0, camera.depth_of(Vec3::new(0.0, 2.0, -9.0)));
    render::render(&scene, &camera, &mut film, Sampling::new(8, true).with_soft_shadows(true).with_depth_of_field(true), "hero_focus_blue.png");

    camera = Camera::thin_lens(position, target, Vec3::Y, 50.0, film.aspect(), 1.0, camera.depth_of(Vec3::new(0.0, 0.0, -3.0)));
    render::render(&scene, &camera, &mut film, Sampling::new(8, true).with_soft_shadows(true).with_depth_of_field(true), "hero_focus_green.png");

    //pin hole camera
    camera = Camera::thin_lens(position, target, Vec3::Y, 50.0, film.aspect(), 0.0, 1.0);
    render::render(&scene, &camera, &mut film, Sampling::new(1, true).with_soft_shadows(false).with_depth_of_field(false), "hero_sample_1.png");
    render::render(&scene, &camera, &mut film, Sampling::new(2, true).with_soft_shadows(false).with_depth_of_field(false), "hero_sample_2.png");
    render::render(&scene, &camera, &mut film, Sampling::new(4, true).with_soft_shadows(false).with_depth_of_field(false), "hero_sample_4.png");
    render::render(&scene, &camera, &mut film, Sampling::new(8, true).with_soft_shadows(false).with_depth_of_field(false), "hero_sample_8.png");

    render::render(&scene, &camera, &mut film, Sampling::new(1, true).with_soft_shadows(true).with_depth_of_field(false), "hero_sample_1_shadow.png");
    render::render(&scene, &camera, &mut film, Sampling::new(2, true).with_soft_shadows(true).with_depth_of_field(false), "hero_sample_2_shadow.png");
    render::render(&scene, &camera, &mut film, Sampling::new(4, true).with_soft_shadows(true).with_depth_of_field(false), "hero_sample_4_shadow.png");
    render::render(&scene, &camera, &mut film, Sampling::new(8, true).with_soft_shadows(true).with_depth_of_field(false), "hero_sample_8_shadow.png");

    render::render(&scene, &camera, &mut film, Sampling::new(1, true).with_soft_shadows(true).with_depth_of_field(true), "hero_sample_1_depth.png");
    render::render(&scene, &camera, &mut film, Sampling::new(2, true).with_soft_shadows(true).with_depth_of_field(true), "hero_sample_2_depth.png");
    render::render(&scene, &camera, &mut film, Sampling::new(4, true).with_soft_shadows(true).with_depth_of_field(true), "hero_sample_4_depth.png");
    render::render(&scene, &camera, &mut film, Sampling::new(8, true).with_soft_shadows(true).with_depth_of_field(true), "hero_sample_8_depth.png");

    //let scene = blender_scene();
    //render::render(&lambert_scene_1(), &camera, &mut film, "render_1_lambert.png");
    //render::render(&blinn_phong_scene_1(), &camera, &mut film, "render_2_blinn_phong.png");
    //render::render(&lambert_scene_2(), &camera, &mut film, "render_3_lambert.png");
    //render::render(&blinn_phong_scene_2(), &camera, &mut film, Sampling::new(4, true), "render_4_blinn_phong_jittered.png");
    //render::render(&shininess_scene(), &camera, &mut film, "render_5_shininess.png");
    //render::render(&polymesh_scene(), &camera, &mut film, "render_6_polymesh.png");
    //render::render(&table_scene(), &camera, &mut film, "render_7_table.png");

    //let front = Camera::new(Vec3::new(7.0, 1.0, -6.0), target, Vec3::Y, 50.0, aspect);
    //render::render(&scene, &front, &mut film, Sampling::new(4, true), "render_8_blender_front_jittered.png");

    //let angled = Camera::new(Vec3::new(5.0, 2.0, -1.0), target, Vec3::Y, 50.0, aspect);
    //render::render(&scene, &angled, &mut film, Sampling::new(4, true), "render_9_blender_angled_jittered.png");

    //let above = Camera::new(Vec3::new(3.0, 7.0, -6.0), target, Vec3::Y, 50.0, aspect);
    //render::render(&scene, &above, &mut film, Sampling::new(4, true), "render_10_blender_above_jittered.png");

    //let earth_center = Vec3::new(0.0, 0.0, -6.0);
    //let to_north_america = Vec3::new(0.143, 0.574, -0.807);
    //let camera = Camera::new(earth_center + 14.0 * to_north_america, earth_center, Vec3::Y, 50.0, aspect);
    //render::render(&earth_scene(), &camera, &mut film, Sampling::new(4, true), "render_11_earth_jittered.png");
}

fn hero_scene() -> Scene {
    let mut scene = Scene::new();
    scene.add_shape(Plane::new(Vec3::new(0.0, -1.0, 0.0), lambert(GRAY)));
    scene.add_shape(Sphere::new(1.0, Vec3::new(0.0, 1.0, -6.0), blinn_phong(RED, 50.0)));
    scene.add_shape(Sphere::new(1.0, Vec3::new(0.0, 2.0, -9.0), blinn_phong(BLUE, 50.0)));
    scene.add_shape(Sphere::new(1.0, Vec3::new(0.0, 0.0, -3.0), blinn_phong(GREEN, 50.0)));
    scene.add_light(Light::rect(Vec3::new(-5.5, 4.0, -4.5), Vec3::new(1.0, 1.0, 1.0), Vec3::new(3.0, 0.0, 0.0), Vec3::new(0.0,0.0,3.0)));
    scene
}

fn soft_shadow_scene() -> Scene {
    let mut scene = Scene::new();
    scene.add_shape(Plane::new(Vec3::new(0.0, -1.0, 0.0), lambert(GRAY)));
    scene.add_shape(Sphere::new(1.0, Vec3::new(0.0, 1.0, -6.0), blinn_phong(RED, 50.0)));
    scene.add_light(Light::rect(Vec3::new(-5.5, 4.0, -4.5), Vec3::new(1.0, 1.0, 1.0), Vec3::new(3.0, 0.0, 0.0), Vec3::new(0.0,0.0,3.0)));
    scene
}

fn table_scene() -> Scene {
    let mut scene = Scene::new();
    //scene.add_shape(Plane::new(Vec3::new(0.0, -1.0, 0.0), lambert(GRAY)));

    let t = Transform::new(Vec3::new(0.0, -1.0, -6.0), Vec3::new(-std::f32::consts::FRAC_PI_2, 0.0, 0.0), Vec3::splat(0.03));
    let text = std::fs::read_to_string("/Users/briantran/SWE/School/CS116A/renderer/src/Hans Compact Dining Set_Table N271026.obj").unwrap();
    scene.add_shape(obj::load_obj(&text, t, lambert(GRAY)));
    scene.add_light(Light::new(Vec3::new(0.0, 10.0, 0.0), Vec3::new(1.0, 1.0, 1.0)));
    scene
}

fn earth_scene() -> Scene {
    let mut scene = Scene::new();
    let earth = scene.load_texture("/Users/briantran/SWE/School/CS116A/renderer/src/earth-map.jpg");
    let t = Transform::new(Vec3::new(0.0, 0.0, -6.0), Vec3::ZERO, Vec3::ONE);
    scene.add_shape(Sphere::with_transform(2.0, t, Material::texture(earth, Vec3::splat(0.2), 20.0)));
    scene.add_light(Light::new(Vec3::new(-12.0, 10.0, -22.0), Vec3::new(1.0, 1.0, 1.0)));
    let earth_center = Vec3::new(0.0, 0.0, -6.0);
    for _ in 0..800 {
        scene.add_shape(Sphere::new(0.1, earth_center + 60.0 * Vec3::new(rand::random::<f32>() - 0.5, rand::random::<f32>() - 0.5, rand::random::<f32>() - 0.5).normalize(), Material::glow(Vec3::splat(0.8))))
    }

    scene
}
//blender scene vase, table, backdrop
fn blender_scene() -> Scene {
    let mut scene = Scene::new();

    let t = Transform::new(Vec3::new(0.0, -1.0, -6.0), Vec3::ZERO, Vec3::ONE);
    let text = std::fs::read_to_string("/Users/briantran/SWE/School/CS116A/renderer/src/cs116a stage3.obj").unwrap();
    scene.add_shape(obj::load_obj(&text, t, lambert(GRAY)));
    scene.add_light(Light::new(Vec3::new(0.0, 10.0, 0.0), Vec3::new(1.0, 1.0, 1.0)));
    scene.add_light(Light::new(Vec3::new(6.0, 4.0, -2.0), Vec3::new(0.4, 0.4, 0.4)));
    scene
}

//lambert 0 specular material method
fn lambert(color: Vec3) -> Material {
    Material::new(color, color, Vec3::ZERO, 1.0)
}

//blinn phong material method
fn blinn_phong(color: Vec3, shininess: f32) -> Material {
    Material::new(color, color, Vec3::ONE, shininess)
}

//matte gray plane with 4 spheres in a row
fn four_spheres_line(m1: Material, m2: Material, m3: Material, m4: Material) -> Scene {
    let mut scene = Scene::new();
    scene.add_shape(Plane::new(Vec3::new(0.0, -1.0, 0.0), lambert(GRAY)));
    scene.add_shape(Sphere::new(1.0, Vec3::new(-3.0, 0.0, -6.0), m1));
    scene.add_shape(Sphere::new(1.0, Vec3::new(-1.0, 0.0, -6.0), m2));
    scene.add_shape(Sphere::new(1.0, Vec3::new(1.0, 0.0, -6.0), m3));
    scene.add_shape(Sphere::new(1.0, Vec3::new(3.0, 0.0, -6.0), m4));
    scene
}

//matte gray plane with 4 spheres in a diamond
fn four_spheres_diamond(m1: Material, m2: Material, m3: Material, m4: Material) -> Scene {
    let mut scene = Scene::new();
    scene.add_shape(Plane::new(Vec3::new(0.0, -1.0, 0.0), lambert(GRAY)));
    scene.add_shape(Sphere::new(1.0, Vec3::new(0.0, 0.0, -4.0), m1));
    scene.add_shape(Sphere::new(1.0, Vec3::new(-2.0, 0.0, -6.0), m2));
    scene.add_shape(Sphere::new(1.0, Vec3::new(2.0, 0.0, -6.0), m3));
    scene.add_shape(Sphere::new(1.0, Vec3::new(0.0, 0.0, -8.0), m4));
    scene
}

//lights in front of spheres, light on the right is weaker
fn lambert_scene_1() -> Scene {
    let mut scene = four_spheres_diamond(lambert(RED), lambert(GREEN), lambert(BLUE), lambert(YELLOW));
    scene.add_light(Light::new(Vec3::new(-6.0, 8.0, 0.0), Vec3::new(0.8, 0.8, 0.8)));
    scene.add_light(Light::new(Vec3::new(6.0, 4.0, -2.0), Vec3::new(0.3, 0.3, 0.3)));
    scene
}

//lights in front of spheres, light on the right is weaker
fn blinn_phong_scene_1() -> Scene {
    let mut scene = four_spheres_diamond(
        blinn_phong(RED, 50.0),
        blinn_phong(GREEN, 50.0),
        blinn_phong(BLUE, 50.0),
        blinn_phong(YELLOW, 50.0),
    );
    scene.add_light(Light::new(Vec3::new(-6.0, 8.0, 0.0), Vec3::new(0.8, 0.8, 0.8)));
    scene.add_light(Light::new(Vec3::new(6.0, 4.0, -2.0), Vec3::new(0.3, 0.3, 0.3)));
    scene
}

//lights behind spheres, light on the right is weaker
fn lambert_scene_2() -> Scene {
    let mut scene = four_spheres_diamond(lambert(RED), lambert(GREEN), lambert(BLUE), lambert(YELLOW));
    scene.add_light(Light::new(Vec3::new(-5.0, 6.0, -14.0), Vec3::new(0.4, 0.4, 0.4)));
    scene.add_light(Light::new(Vec3::new(5.0, 4.0, -12.0), Vec3::new(0.3, 0.3, 0.3)));
    scene
}

//lights behind spheres
fn blinn_phong_scene_2() -> Scene {
    let mut scene = four_spheres_diamond(
        blinn_phong(RED, 50.0),
        blinn_phong(GREEN, 50.0),
        blinn_phong(BLUE, 50.0),
        blinn_phong(YELLOW, 50.0),
    );
    scene.add_light(Light::new(Vec3::new(-6.0, 6.0, -14.0), Vec3::new(0.4, 0.4, 0.4)));
    scene.add_light(Light::new(Vec3::new(6.0, 6.0, -14.0), Vec3::new(0.3, 0.3, 0.3)));
    scene
}

fn shininess_scene() -> Scene {
    let mut scene = four_spheres_line(
        blinn_phong(RED, 5.0),
        blinn_phong(RED, 25.0),
        blinn_phong(RED, 100.0),
        blinn_phong(RED, 500.0),
    );
    scene.add_light(Light::new(Vec3::new(0.0, 8.0, 4.0), Vec3::new(1.0, 1.0, 1.0)));
    scene.add_light(Light::new(Vec3::new(-8.0, 3.0, -2.0), Vec3::new(0.3, 0.3, 0.3)));
    scene
}

//hardcoded meshes: pyramid on the left for hard edges, smooth sphere patch on the right
fn polymesh_scene() -> Scene {
    let mut scene = Scene::new();
    scene.add_shape(Plane::new(Vec3::new(0.0, -1.0, 0.0), lambert(GRAY)));

    //rotated about y so two side faces face the camera
    let t = Transform::new(Vec3::new(-1.8, -1.0, -6.0), Vec3::new(0.0, 0.6, 0.0), Vec3::ONE);
    scene.add_shape(PolyMesh::pyramid(1.5, t, blinn_phong(RED, 50.0)));

    //patch y runs from 0.53 to 1, scaled by 2 and shifted so its corners sit on the floor
    let t = Transform::new(Vec3::new(1.8, -2.06, -6.0), Vec3::ZERO, Vec3::splat(2.0));
    scene.add_shape(PolyMesh::smooth_patch(4, t, blinn_phong(BLUE, 50.0)));

    scene.add_light(Light::new(Vec3::new(-6.0, 8.0, 0.0), Vec3::new(0.8, 0.8, 0.8)));
    scene.add_light(Light::new(Vec3::new(6.0, 4.0, -2.0), Vec3::new(0.3, 0.3, 0.3)));
    scene
}
