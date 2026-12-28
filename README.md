# Rust ray tracer

Dependency-free Rust port of the original ray tracer. It includes vector and color math, rays, intervals, AABBs/BVH acceleration, spheres (including moving spheres), planes and quads, Lambertian/metal/dielectric/emissive materials, solid/checker/gradient/Perlin/marble/image textures, depth-of-field and motion-blur cameras, two demo scenes, a PPM writer, and unit tests.

## Build and test

Requires Rust 1.70 or newer.

```sh
cargo test
cargo run --release -- image.ppm 400 30 lights
```

CLI: `ray-tracer [output.ppm] [width] [samples] [lights|balls]`. Defaults are `image.ppm`, 400 pixels wide, 30 samples per pixel, and the `lights` scene. The output is ASCII PPM (P3), which can be opened or converted by common image viewers. `--help` prints usage.

The `Texture::load_ppm` helper accepts ASCII P3 PPM image maps. PPM was chosen to keep the port dependency-free; the original Java version used built-in JPEG/PNG support.

## Library

The public API is exported from `ray_tracer`: `Vec3`/`Point`/`Color`, `Ray`, `Interval`, `Aabb`, `Hittable`, geometry and material types, `Texture`, `Camera`, `Image`, `RenderConfig`, `render`, `lights_scene`, and `balls_scene`.
