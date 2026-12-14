CS 116A Final Project D: Distributed Ray Tracing - Brian Tran

This project extends the course ray tracer, written in Rust, with three effects: 
jittered supersampling for anti-aliasing
soft shadows from a rectangular area light
depth of field from a thin-lens camera. 
Each effect can be switched on and off.

Requirements:

Rust (stable) with Cargo, installed from https://rustup.rs. The project uses the 2024 edition, which needs Rust 1.85 or newer. Cargo downloads the crates it uses (glam, image and rand) on the first build.


Build and run:

1. Extract renderer.zip, then run these two commands:

2. cd renderer
3. cargo run --release

The program writes each image as a PNG to the folder you run the command from. For each image it prints the render time, the resolution and the samples per pixel, for example:

hero_after.png: <time>, (1920x1080, 64 spp)


Output images:

hero_before.png shows the base renderer: a pinhole camera, a point light, and no jitter.
hero_after.png has all effects on and is focused on the red sphere.
hero_focus_blue.png uses the same camera, focused on the blue sphere.
hero_focus_green.png uses the same camera, focused on the green sphere.

All four images use the same camera position and angle. Only the effects and the focus change.

Turning effects on and off

Each call to render::render in src/main.rs takes a Sampling value, for example:

Sampling::new(8, true).with_soft_shadows(true).with_depth_of_field(true)

The first argument to Sampling::new is the grid size n. Each pixel is split into an n by n grid with one sample per cell (with a bit of randomness within the cell), so 8 gives 64 samples per pixel. More samples give less noise but take longer.

The second argument turns jitter on or off. With false, every sample sits at the center of its cell.

with_soft_shadows(false) turns the area light into a point light.

with_depth_of_field(false) uses a pinhole camera, so everything is in focus.


Moving the focus:

The thin-lens camera is created with:

Camera::thin_lens(position, target, up, vfov_deg, aspect, aperture, focal_distance)

target is the point the camera looks at. 
aperture is the diameter of the lens: a larger value gives more blur, and 0.0 makes a pinhole camera. 
focal_distance is the depth of the plane that is in focus.

To focus on a different object, camera.depth_of(point) as the focal distance. src/main.rs does this for the blue and green spheres.


Lectures this project builds on:
Sampling and Distributed Ray Tracing is the core of the project.

It also extends three topics from the first half of the course. 
Cameras: the pinhole camera becomes a thin-lens camera.
Shadows: a shadow ray to a single point becomes shadow rays to points spread across an area light.


Where each technique lives
Jittered supersampling: src/render.rs, in Sampling, subpixel_offset and render.
Shuffled per-pixel sample patterns: src/render.rs, in shuffle_map.
Soft shadows from the area light: Light::rect and Light::sample in src/light.rs, light_uv in src/render.rs, and shade_pixel in src/material.rs.
Depth of field with the thin lens: src/camera.rs, in Camera::thin_lens, ray_through_lens, square_to_disk and depth_of.
Demo scene and renders: src/main.rs, in main and hero_scene.


Tests:
cargo test

References:
Cook, Porter and Carpenter, "Distributed ray tracing", SIGGRAPH 1984.
Cook, "Stochastic sampling in computer graphics", ACM TOG 5(1), 1986.
Pharr, Matt, Wenzel Jakob, and Greg Humphreys. Physically Based Rendering: From Theory to Implementation. 4th ed., MIT Press, 2023.
