//! cargo run --example texture_array_floors
//! For a finite visual check: -- --frames=3 --screenshot=target/texture-array-floors.png
use raylib::core::{self, is_key_pressed, set_target_fps};
use raylib::handle::{RaylibBuilder, RaylibDraw};
use raylib::rcolors::*;
use raylib::textures::{load_texture, load_texture_array};
use raylib::types::{
    Color, KeyboardKey, NPatchInfo, Rectangle, TextureFilter, TextureWrap, Vector2,
};

#[path = "support/floor_images.rs"]
mod floor_images;

fn main() {
    env_logger::init_from_env(env_logger::Env::default().default_filter_or("info"));
    let args: Vec<String> = std::env::args().collect();
    let frames: Option<usize> = args
        .iter()
        .find_map(|arg| arg.strip_prefix("--frames=")?.parse().ok());
    let screenshot = args
        .iter()
        .find_map(|arg| arg.strip_prefix("--screenshot="));
    let mut rl = RaylibBuilder::default()
        .size(1040, 680)
        .title("Texture arrays - floor gallery")
        .build();
    if !raylib::rlgl::rlIsTextureArraySupported() {
        eprintln!("This example requires desktop OpenGL 3.3+ or OpenGL ES3.");
        return;
    }
    let paths: Vec<_> = (0..34)
        .map(|i| format!("resources/floors/floors_{i}.png"))
        .collect();
    let images = floor_images::load_floor_images(&paths);
    let mut floors = raylib::types::Texture::load_texture_array_from_images(&images);
    assert!(
        floors.is_texture_valid(),
        "Run from the repository root with the floors assets available"
    );
    let mut ordinary = load_texture(&paths[0]);
    let original = &images[33];
    // These files all decode to grayscale, so the path loader can use them directly.
    let mut grayscale = load_texture_array(&paths[16..26]);
    assert!(grayscale.is_texture_valid());
    floors.gen_texture_mipmaps();
    floors.set_texture_filter(TextureFilter::TEXTURE_FILTER_POINT);
    floors.set_texture_wrap(TextureWrap::TEXTURE_WRAP_REPEAT);
    let source = Rectangle::new(0.0, 0.0, 32.0, 32.0);
    let mut frame = 0;
    let mut edited = false;
    set_target_fps(60);
    while !raylib::sdl::window_should_close() {
        if is_key_pressed(KeyboardKey::KEY_SPACE) {
            edited = !edited;
        }
        floors.update_texture_layer(33, &original.data);
        let angle = frame as f32 * 0.5;
        {
            let mut d = rl.begin_drawing();
            d.clear_background(Color::new(24, 28, 38, 255));
            d.draw_text("34 floors, one array texture", 24, 16, 28, RAYWHITE);
            // Consecutive layers share a draw record. Put labels after the whole grid.
            for i in 0..34 {
                d.draw_texture_array_ex(
                    &floors,
                    i,
                    Vector2::new(24.0 + (i % 17) as f32 * 58.0, 66.0 + (i / 17) as f32 * 82.0),
                    0.0,
                    1.5,
                    WHITE,
                );
            }
            for i in 0..34 {
                d.draw_text(
                    &i.to_string(),
                    24 + (i % 17) * 58,
                    118 + (i / 17) * 82,
                    16,
                    LIGHTGRAY,
                );
            }
            d.draw_text("Crop", 24, 252, 20, RAYWHITE);
            d.draw_texture_array_rec(
                &floors,
                4,
                Rectangle::new(8.0, 8.0, 16.0, 16.0),
                Vector2::new(24.0, 288.0),
                WHITE,
            );
            d.draw_text("Flip X / Y", 174, 252, 20, RAYWHITE);
            for (i, crop) in [
                Rectangle::new(0.0, 0.0, -32.0, 32.0),
                Rectangle::new(0.0, 0.0, 32.0, -32.0),
            ]
            .into_iter()
            .enumerate()
            {
                d.draw_texture_array_pro(
                    &floors,
                    7,
                    crop,
                    Rectangle::new(174.0 + i as f32 * 76.0, 288.0, 64.0, 64.0),
                    Vector2::ZERO,
                    0.0,
                    WHITE,
                );
            }
            d.draw_text("Rotation + origin", 370, 252, 20, RAYWHITE);
            d.draw_texture_array_pro(
                &floors,
                12,
                source,
                Rectangle::new(450.0, 330.0, 80.0, 80.0),
                Vector2::splat(40.0),
                angle,
                WHITE,
            );
            d.draw_text("Nine patch", 600, 252, 20, RAYWHITE);
            d.draw_texture_array_n_patch(
                &floors,
                17,
                NPatchInfo {
                    source,
                    left: 8,
                    top: 8,
                    right: 8,
                    bottom: 8,
                    layout: 0,
                },
                Rectangle::new(600.0, 288.0, 180.0, 90.0),
                Vector2::ZERO,
                0.0,
                WHITE,
            );
            d.draw_text("Grayscale", 820, 252, 20, RAYWHITE);
            d.draw_texture_array_ex(&grayscale, 0, Vector2::new(820.0, 288.0), 0.0, 2.0, WHITE);
            d.draw_text("Before upload", 24, 418, 20, RAYWHITE);
            d.draw_texture_array_pro(
                &floors,
                33,
                source,
                Rectangle::new(24.0, 452.0, 96.0, 96.0),
                Vector2::ZERO,
                0.0,
                WHITE,
            );
            // This flushes earlier drawing before uploading. Both samples retain their proper data.
            let color = if edited {
                [245, 80, 130, 255]
            } else {
                [50, 210, 160, 255]
            };
            let pixels: Vec<u8> = color.repeat(8 * 8);
            floors.update_texture_layer_rec(33, Rectangle::new(12.0, 12.0, 8.0, 8.0), &pixels);
            d.draw_text("After upload", 224, 418, 20, RAYWHITE);
            d.draw_texture_array_pro(
                &floors,
                33,
                source,
                Rectangle::new(224.0, 452.0, 96.0, 96.0),
                Vector2::ZERO,
                0.0,
                WHITE,
            );
            // Exercise array -> shape/text -> ordinary -> array submission ordering.
            d.draw_rectangle(600, 452, 290, 96, DARKGRAY);
            d.draw_texture_ex(&ordinary, Vector2::new(612.0, 464.0), 0.0, 2.0, WHITE);
            d.draw_texture_array_v(&floors, 3, Vector2::new(700.0, 464.0), WHITE);
            d.draw_texture_array(&floors, 8, 750, 464, WHITE);
            d.draw_text("2D + array + shapes + text", 600, 560, 18, RAYWHITE);
            d.draw_text(
                "SPACE: patch color | Negative source dimensions flip UVs | ESC: close",
                24,
                620,
                18,
                LIGHTGRAY,
            );
        }
        frame += 1;
        if frames.is_some_and(|limit| frame >= limit) {
            break;
        }
    }
    if let Some(path) = screenshot {
        core::take_screenshot(path);
    }
    floors.unload_texture();
    grayscale.unload_texture();
    ordinary.unload_texture();
}
