//! cargo run --example texture_array_batching
//! SPACE compares arrays with separate 2D textures; UP/DOWN changes the sprite count.
//! --frames=3 exits automatically; --2d selects the separate-texture path.
use raylib::core::{is_key_pressed, set_target_fps};
use raylib::handle::{RaylibBuilder, RaylibDraw};
use raylib::rcolors::*;
use raylib::sdl::window_should_close;
use raylib::types::*;

#[path = "support/floor_images.rs"]
mod floor_images;

fn main() {
    env_logger::init_from_env(env_logger::Env::default().default_filter_or("info"));
    let args: Vec<_> = std::env::args().collect();
    let frames: Option<usize> = args
        .iter()
        .find_map(|arg| arg.strip_prefix("--frames=")?.parse().ok());
    let mut use_arrays = !args.iter().any(|arg| arg == "--2d");
    let mut rl = RaylibBuilder::default()
        .size(1024, 640)
        .title("Floor arrays - batching stress test")
        .build();
    if !raylib::rlgl::rlIsTextureArraySupported() {
        eprintln!("This example requires desktop OpenGL 3.3+ or OpenGL ES3.");
        return;
    }
    let paths: Vec<_> = (0..34)
        .map(|i| format!("resources/floors/floors_{i}.png"))
        .collect();
    let images = floor_images::load_floor_images(&paths);
    let mut array = Texture::load_texture_array_from_images(&images);
    assert!(array.is_texture_valid());
    let mut separate: Vec<_> = images.iter().map(Image::load_texture_from_image).collect();
    let mut count = 25_000usize; // Deliberately crosses the default 8192-quad batch capacity.
    let mut frame = 0;
    set_target_fps(60);
    while !window_should_close() {
        if is_key_pressed(KeyboardKey::KEY_SPACE) {
            use_arrays = !use_arrays;
        }
        if is_key_pressed(KeyboardKey::KEY_UP) {
            count = (count + 5_000).min(100_000);
        }
        if is_key_pressed(KeyboardKey::KEY_DOWN) {
            count = count.saturating_sub(5_000).max(5_000);
        }
        let mut d = rl.begin_drawing();
        d.clear_background(BLACK);
        // Repeatable positions/layers make the two paths visually identical.
        for i in 0..count {
            let layer = (i * 13 + i / 64) % 34;
            let position = Vector2::new(((i * 37) % 1008) as f32, 68.0 + ((i * 53) % 544) as f32);
            if use_arrays {
                d.draw_texture_array_ex(&array, layer as i32, position, 0.0, 0.5, WHITE);
            } else {
                d.draw_texture_ex(&separate[layer], position, 0.0, 0.5, WHITE);
            }
        }
        draw_rectangle_header(&mut d, use_arrays, count);
        frame += 1;
        if frames.is_some_and(|limit| frame >= limit) {
            break;
        }
    }
    array.unload_texture();
    for texture in &mut separate {
        texture.unload_texture();
    }
}

fn draw_rectangle_header(d: &mut impl RaylibDraw, arrays: bool, count: usize) {
    d.draw_rectangle(0, 0, 1024, 64, BLACK);
    d.draw_text(
        &format!(
            "{} | {count} sprites | 34 layers",
            if arrays {
                "Texture array"
            } else {
                "Separate 2D textures"
            }
        ),
        16,
        8,
        22,
        RAYWHITE,
    );
    d.draw_text(
        "SPACE: switch  |  UP/DOWN: +/- 5000  |  ESC: close",
        16,
        38,
        18,
        LIGHTGRAY,
    );
    d.draw_fps(910, 10);
}
