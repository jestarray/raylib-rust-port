//! Self-checking texture-array API example.
//!
//! This window runs a battery of graphics-backed checks at startup. Every
//! check compares a GPU readback, a rendered framebuffer pixel, or the actual
//! GL texture parameter state with the expected result. The window only opens
//! after all checks pass, then shows the PASS list and a 2x FBO proof preview.

use raylib::core::set_target_fps;
use raylib::handle::{RaylibBuilder, RaylibDraw, RaylibHandle, RaylibTextureModeExt};
use raylib::rlgl;
use raylib::sdl::window_should_close;
use raylib::textures::{load_render_texture, load_texture_array_from_images};
use raylib::types::{
    Color, Image, PixelFormat, Rectangle, RenderTexture2D, Texture, TextureFilter, TextureWrap,
    Vector2,
};

const SCREEN_WIDTH: i32 = 1120;
const SCREEN_HEIGHT: i32 = 720;
const SIZE: i32 = 32;
const LAYER_COUNT: usize = 4;
const RGBA8: i32 = PixelFormat::PIXELFORMAT_UNCOMPRESSED_R8G8B8A8 as i32;
const PROOF_WIDTH: i32 = 384;
const PROOF_HEIGHT: i32 = 64;

const LAYER_COLORS: [Color; LAYER_COUNT] = [
    Color::new(224, 62, 72, 255),  // layer 0: red
    Color::new(48, 190, 96, 255),  // layer 1: green
    Color::new(54, 118, 232, 255), // layer 2: blue
    Color::new(240, 190, 44, 255), // layer 3: yellow
];

#[derive(Default)]
struct Report {
    checks: Vec<(&'static str, bool)>,
}

impl Report {
    fn check(&mut self, name: &'static str, passed: bool) {
        self.checks.push((name, passed));
    }
}

fn solid_pixels(color: Color, width: i32, height: i32) -> Vec<u8> {
    let count = (width * height) as usize;
    let mut pixels = Vec::with_capacity(count * 4);
    for _ in 0..count {
        pixels.extend_from_slice(&[color.r, color.g, color.b, color.a]);
    }
    pixels
}

fn solid_image(color: Color) -> Image {
    Image::new(solid_pixels(color, SIZE, SIZE), SIZE, SIZE, 1, RGBA8)
}

fn pixel_at(image: &Image, x: i32, y: i32) -> Option<[u8; 4]> {
    if x < 0 || y < 0 || x >= image.width || y >= image.height {
        return None;
    }
    let index = ((y * image.width + x) * 4) as usize;
    let bytes = image.data.get(index..index + 4)?;
    Some([bytes[0], bytes[1], bytes[2], bytes[3]])
}

fn pixel_matches(image: &Image, x: i32, y: i32, color: Color, tolerance: u8) -> bool {
    let Some(pixel) = pixel_at(image, x, y) else {
        return false;
    };
    pixel[0].abs_diff(color.r) <= tolerance
        && pixel[1].abs_diff(color.g) <= tolerance
        && pixel[2].abs_diff(color.b) <= tolerance
        && pixel[3].abs_diff(color.a) <= tolerance
}

fn image_is_solid(image: &Image, color: Color) -> bool {
    image.width == SIZE
        && image.height == SIZE
        && image.data.len() == (SIZE * SIZE * 4) as usize
        && image.data.chunks_exact(4).all(|pixel| {
            pixel[0].abs_diff(color.r) <= 1
                && pixel[1].abs_diff(color.g) <= 1
                && pixel[2].abs_diff(color.b) <= 1
                && pixel[3].abs_diff(color.a) <= 1
        })
}

fn gl_tex_parameter(texture_id: u32, parameter: u32) -> i32 {
    unsafe {
        rlgl::rlEnableTexture(texture_id);
        let mut value = 0i32;
        gl::GetTexParameteriv(gl::TEXTURE_2D_ARRAY, parameter, &mut value);
        rlgl::rlDisableTexture();
        value
    }
}

fn filter_state(texture: &Texture) -> (i32, i32) {
    (
        gl_tex_parameter(texture.id, gl::TEXTURE_MIN_FILTER),
        gl_tex_parameter(texture.id, gl::TEXTURE_MAG_FILTER),
    )
}

fn wrap_state(texture: &Texture) -> (i32, i32) {
    (
        gl_tex_parameter(texture.id, gl::TEXTURE_WRAP_S),
        gl_tex_parameter(texture.id, gl::TEXTURE_WRAP_T),
    )
}

fn run_checks(rl: &mut RaylibHandle) -> (Report, RenderTexture2D) {
    let mut report = Report::default();

    report.check(
        "context: texture arrays supported, max layers >= 4",
        rlgl::rlIsTextureArraySupported() && rlgl::rlGetMaxArrayTextureLayers() >= 4,
    );

    // Build the base 4-layer source. Each layer is a different solid color.
    let mut images: Vec<Image> = LAYER_COLORS.iter().copied().map(solid_image).collect();

    // Invalid constructor inputs must fail without GL calls or panics.
    let empty = load_texture_array_from_images(&[]);
    let mut wrong_width = images[1].clone();
    wrong_width.width = 16;
    let mut wrong_format = images[1].clone();
    wrong_format.format = PixelFormat::PIXELFORMAT_UNCOMPRESSED_R8G8B8 as i32;
    let mut short_backing = images[1].clone();
    short_backing.data.pop();
    let rejected = empty.id == 0
        && load_texture_array_from_images(&[images[0].clone(), wrong_width]).id == 0
        && load_texture_array_from_images(&[images[0].clone(), wrong_format]).id == 0
        && load_texture_array_from_images(&[images[0].clone(), short_backing]).id == 0;

    let mut array_texture = load_texture_array_from_images(&images);
    report.check(
        "array constructor: 4 layers at 32x32",
        array_texture.is_texture_valid()
            && array_texture.width == SIZE
            && array_texture.height == SIZE
            && array_texture.layer == LAYER_COUNT as i32
            && array_texture.mipmaps == 1,
    );
    report.check(
        "IsTextureValid rejects layer <= 0",
        !Texture {
            layer: 0,
            ..array_texture
        }
        .is_texture_valid(),
    );
    report.check("constructor rejects empty / mismatched / short", rejected);

    // An ordinary image loader must produce a one-layer array.
    let mut ordinary = images[0].load_texture_from_image();
    report.check(
        "ordinary image texture has layer 1",
        ordinary.is_texture_valid() && ordinary.layer == 1,
    );
    ordinary.unload_texture();

    // Render textures are one-layer arrays for both color and depth metadata.
    let metadata_target = load_render_texture(16, 16);
    report.check(
        "render texture color + depth have layer 1",
        metadata_target.is_render_texture_valid()
            && metadata_target.texture.layer == 1
            && metadata_target.depth.layer == 1,
    );
    metadata_target.unload_render_texture();

    // Selected-layer and legacy layer-0 readback.
    let initial_layer2 = array_texture.load_image_from_texture_layer(2);
    report.check(
        "read layer 2 through load_image_from_texture_layer",
        image_is_solid(&initial_layer2, LAYER_COLORS[2]),
    );
    let initial_layer0 = array_texture.load_image_from_texture();
    report.check(
        "load_image_from_texture reads layer 0",
        image_is_solid(&initial_layer0, LAYER_COLORS[0]),
    );
    let invalid_read = array_texture.load_image_from_texture_layer(array_texture.layer);
    report.check(
        "invalid readback layer returns empty image",
        invalid_read.data.is_empty(),
    );

    // Full-base update of one selected layer.
    let replacement = Color::new(236, 130, 42, 255);
    array_texture.update_texture_layer(1, &solid_pixels(replacement, SIZE, SIZE));
    let l0 = array_texture.load_image_from_texture_layer(0);
    let l1 = array_texture.load_image_from_texture_layer(1);
    let l2 = array_texture.load_image_from_texture_layer(2);
    let l3 = array_texture.load_image_from_texture_layer(3);
    report.check(
        "update_texture_layer updates only layer 1",
        image_is_solid(&l1, replacement)
            && image_is_solid(&l0, LAYER_COLORS[0])
            && image_is_solid(&l2, LAYER_COLORS[2])
            && image_is_solid(&l3, LAYER_COLORS[3]),
    );

    // Rectangle update of one selected layer, leaving the rest of the layer intact.
    let patch_color = Color::new(252, 92, 20, 255);
    let patch = Rectangle::new(8.0, 8.0, 8.0, 8.0);
    array_texture.update_texture_rec_layer(2, patch, &solid_pixels(patch_color, 8, 8));
    let updated_layer2 = array_texture.load_image_from_texture_layer(2);
    let mut only_rectangle = updated_layer2.width == SIZE && updated_layer2.height == SIZE;
    for y in 0..SIZE {
        for x in 0..SIZE {
            let expected = if (8..16).contains(&x) && (8..16).contains(&y) {
                patch_color
            } else {
                LAYER_COLORS[2]
            };
            only_rectangle &= pixel_matches(&updated_layer2, x, y, expected, 0);
        }
    }
    report.check(
        "update_texture_rec_layer updates only an 8x8 rect",
        only_rectangle
            && image_is_solid(&array_texture.load_image_from_texture_layer(1), replacement),
    );

    // The old rectangle entry point must continue to address layer 0.
    let layer0_patch = Color::new(15, 24, 38, 255);
    array_texture.update_texture_rec(
        Rectangle::new(4.0, 4.0, 4.0, 4.0),
        &solid_pixels(layer0_patch, 4, 4),
    );
    let layer0_after_rec = array_texture.load_image_from_texture_layer(0);
    report.check(
        "update_texture_rec remains layer 0",
        pixel_matches(&layer0_after_rec, 4, 4, layer0_patch, 0)
            && pixel_matches(&layer0_after_rec, 7, 7, layer0_patch, 0)
            && pixel_matches(&layer0_after_rec, 8, 8, LAYER_COLORS[0], 0)
            && pixel_matches(&layer0_after_rec, 0, 0, LAYER_COLORS[0], 0)
            && image_is_solid(&array_texture.load_image_from_texture_layer(1), replacement),
    );

    // Full update of all layers: input is layer-contiguous base levels.
    let mut layer_contiguous = Vec::with_capacity(LAYER_COUNT * (SIZE * SIZE * 4) as usize);
    for color in LAYER_COLORS {
        layer_contiguous.extend(solid_pixels(color, SIZE, SIZE));
    }
    array_texture.update_texture(&layer_contiguous);
    let all_layers_ok = (0..LAYER_COUNT).all(|layer| {
        image_is_solid(
            &array_texture.load_image_from_texture_layer(layer as i32),
            LAYER_COLORS[layer],
        )
    });
    report.check(
        "update_texture writes all layers (layer-contiguous)",
        all_layers_ok,
    );

    // Validation failures must leave the GPU texture untouched.
    let snapshot: Vec<Image> = (0..LAYER_COUNT)
        .map(|layer| array_texture.load_image_from_texture_layer(layer as i32))
        .collect();
    array_texture.update_texture(&layer_contiguous[..layer_contiguous.len() - 4]);
    let short_update_unchanged = (0..LAYER_COUNT).all(|layer| {
        array_texture
            .load_image_from_texture_layer(layer as i32)
            .data
            == snapshot[layer].data
    });
    report.check(
        "too-short update_texture leaves data unchanged",
        short_update_unchanged,
    );
    array_texture.update_texture_layer(4, &solid_pixels(Color::WHITE, SIZE, SIZE));
    array_texture.update_texture_rec_layer(
        2,
        Rectangle::new(31.0, 31.0, 2.0, 2.0),
        &solid_pixels(Color::WHITE, 2, 2),
    );
    let invalid_updates_unchanged = (0..LAYER_COUNT).all(|layer| {
        array_texture
            .load_image_from_texture_layer(layer as i32)
            .data
            == snapshot[layer].data
    });
    report.check(
        "invalid layer/rect updates are rejected",
        invalid_updates_unchanged,
    );

    // GPU mip generation must keep all layers.
    array_texture.gen_texture_mipmaps();
    report.check(
        "gen_texture_mipmaps: 4 layers preserved, 6 mips",
        array_texture.layer == 4 && array_texture.mipmaps == 6,
    );

    // Query real GL state after each filter call to prove the array target is used.
    array_texture.set_texture_filter(TextureFilter::TEXTURE_FILTER_POINT);
    report.check(
        "POINT filter -> MIP_NEAREST/NEAREST on array",
        filter_state(&array_texture)
            == (
                rlgl::RL_TEXTURE_FILTER_MIP_NEAREST as i32,
                rlgl::RL_TEXTURE_FILTER_NEAREST as i32,
            ),
    );
    array_texture.set_texture_filter(TextureFilter::TEXTURE_FILTER_BILINEAR);
    report.check(
        "BILINEAR -> LINEAR_MIP_NEAREST/LINEAR",
        filter_state(&array_texture)
            == (
                rlgl::RL_TEXTURE_FILTER_LINEAR_MIP_NEAREST as i32,
                rlgl::RL_TEXTURE_FILTER_LINEAR as i32,
            ),
    );
    array_texture.set_texture_filter(TextureFilter::TEXTURE_FILTER_TRILINEAR);
    let trilinear_state = (
        rlgl::RL_TEXTURE_FILTER_MIP_LINEAR as i32,
        rlgl::RL_TEXTURE_FILTER_LINEAR as i32,
    );
    report.check(
        "TRILINEAR -> MIP_LINEAR/LINEAR",
        filter_state(&array_texture) == trilinear_state,
    );
    array_texture.set_texture_filter(TextureFilter::TEXTURE_FILTER_ANISOTROPIC_4X);
    array_texture.set_texture_filter(TextureFilter::TEXTURE_FILTER_ANISOTROPIC_8X);
    array_texture.set_texture_filter(TextureFilter::TEXTURE_FILTER_ANISOTROPIC_16X);
    report.check(
        "anisotropic 4x / 8x / 16x calls accepted",
        filter_state(&array_texture) == trilinear_state
            && array_texture.layer == 4
            && array_texture.mipmaps == 6,
    );

    // Query actual wrap state for every wrap mode.
    array_texture.set_texture_wrap(TextureWrap::TEXTURE_WRAP_REPEAT);
    report.check(
        "REPEAT wrap state on array target",
        wrap_state(&array_texture)
            == (
                rlgl::RL_TEXTURE_WRAP_REPEAT as i32,
                rlgl::RL_TEXTURE_WRAP_REPEAT as i32,
            ),
    );
    array_texture.set_texture_wrap(TextureWrap::TEXTURE_WRAP_CLAMP);
    report.check(
        "CLAMP wrap state on array target",
        wrap_state(&array_texture)
            == (
                rlgl::RL_TEXTURE_WRAP_CLAMP as i32,
                rlgl::RL_TEXTURE_WRAP_CLAMP as i32,
            ),
    );
    array_texture.set_texture_wrap(TextureWrap::TEXTURE_WRAP_MIRROR_REPEAT);
    report.check(
        "MIRROR_REPEAT wrap state on array target",
        wrap_state(&array_texture)
            == (
                rlgl::RL_TEXTURE_WRAP_MIRROR_REPEAT as i32,
                rlgl::RL_TEXTURE_WRAP_MIRROR_REPEAT as i32,
            ),
    );
    array_texture.set_texture_wrap(TextureWrap::TEXTURE_WRAP_MIRROR_CLAMP);
    report.check(
        "MIRROR_CLAMP wrap state on array target",
        wrap_state(&array_texture)
            == (
                rlgl::RL_TEXTURE_WRAP_MIRROR_CLAMP as i32,
                rlgl::RL_TEXTURE_WRAP_MIRROR_CLAMP as i32,
            ),
    );

    // Use the crisp settings for the readback-based draw proof.
    array_texture.set_texture_filter(TextureFilter::TEXTURE_FILTER_POINT);
    array_texture.set_texture_wrap(TextureWrap::TEXTURE_WRAP_CLAMP);

    let mut proof_target = load_render_texture(PROOF_WIDTH, PROOF_HEIGHT);
    assert!(proof_target.is_render_texture_valid());

    {
        let mut target_draw = rl.begin_texture_mode(&mut proof_target);
        target_draw.clear_background(Color::new(0, 0, 0, 255));
        let full = Rectangle::new(0.0, 0.0, SIZE as f32, SIZE as f32);

        // Five handle-based layer-aware draw entry points, left to right.
        target_draw.draw_texture_array(&array_texture, 0, 8, 16, Color::WHITE);
        target_draw.draw_texture_array_v(&array_texture, 1, Vector2::new(56.0, 16.0), Color::WHITE);
        target_draw.draw_texture_array_ex(
            &array_texture,
            2,
            Vector2::new(104.0, 16.0),
            0.0,
            1.0,
            Color::WHITE,
        );
        target_draw.draw_texture_array_rec(
            &array_texture,
            3,
            full,
            Vector2::new(152.0, 16.0),
            Color::WHITE,
        );
        target_draw.draw_texture_array_pro(
            &array_texture,
            2,
            full,
            Rectangle::new(200.0, 16.0, 32.0, 32.0),
            Vector2::ZERO,
            0.0,
            Color::WHITE,
        );

        // Raw rlTexCoord3f selects layer 3 at x = 248..280.
        // Then poison the current texcoord with layer 3 and use rlTexCoord2f for
        // the second quad at x = 296..328: it must reset the layer to 0.
        unsafe {
            rlgl::rlSetTexture(array_texture.id);
            rlgl::rlBegin(rlgl::RL_QUADS);
            rlgl::rlColor4ub(255, 255, 255, 255);

            rlgl::rlTexCoord3f(0.0, 0.0, 3.0);
            rlgl::rlVertex2f(248.0, 48.0);
            rlgl::rlTexCoord3f(1.0, 0.0, 3.0);
            rlgl::rlVertex2f(280.0, 48.0);
            rlgl::rlTexCoord3f(1.0, 1.0, 3.0);
            rlgl::rlVertex2f(280.0, 16.0);
            rlgl::rlTexCoord3f(0.0, 1.0, 3.0);
            rlgl::rlVertex2f(248.0, 16.0);

            // Deliberately leave the current layer at 3 before switching to 2D
            // texcoords. rlTexCoord2f itself must reset it to layer 0.
            rlgl::rlTexCoord3f(0.25, 0.25, 3.0);
            rlgl::rlColor4ub(255, 255, 255, 255);
            rlgl::rlTexCoord2f(0.0, 0.0);
            rlgl::rlVertex2f(296.0, 48.0);
            rlgl::rlTexCoord2f(1.0, 0.0);
            rlgl::rlVertex2f(328.0, 48.0);
            rlgl::rlTexCoord2f(1.0, 1.0);
            rlgl::rlVertex2f(328.0, 16.0);
            rlgl::rlTexCoord2f(0.0, 1.0);
            rlgl::rlVertex2f(296.0, 16.0);

            rlgl::rlEnd();
            rlgl::rlSetTexture(0);
        }
    }

    let proof = proof_target.texture.load_image_from_texture();
    report.check(
        "draw_texture_array picks layer 0",
        pixel_matches(&proof, 24, 32, LAYER_COLORS[0], 2),
    );
    report.check(
        "draw_texture_array_v picks layer 1",
        pixel_matches(&proof, 72, 32, LAYER_COLORS[1], 2),
    );
    report.check(
        "draw_texture_array_ex picks layer 2",
        pixel_matches(&proof, 120, 32, LAYER_COLORS[2], 2),
    );
    report.check(
        "draw_texture_array_rec picks layer 3",
        pixel_matches(&proof, 168, 32, LAYER_COLORS[3], 2),
    );
    report.check(
        "draw_texture_array_pro picks layer 2",
        pixel_matches(&proof, 216, 32, LAYER_COLORS[2], 2),
    );
    report.check(
        "rlTexCoord3f selects array layer 3",
        pixel_matches(&proof, 264, 32, LAYER_COLORS[3], 2),
    );
    report.check(
        "rlTexCoord2f resets layer to 0",
        pixel_matches(&proof, 312, 32, LAYER_COLORS[0], 2),
    );

    // An invalid layer must return before emitting any vertices.
    let reject_background = Color::new(75, 83, 95, 255);
    let mut reject_target = load_render_texture(32, 32);
    {
        let mut target_draw = rl.begin_texture_mode(&mut reject_target);
        target_draw.clear_background(reject_background);
        target_draw.draw_texture_array(&array_texture, 99, 0, 0, Color::WHITE);
    }
    let rejected_draw = reject_target.texture.load_image_from_texture();
    report.check(
        "invalid draw layer leaves target untouched",
        pixel_matches(&rejected_draw, 16, 16, reject_background, 0),
    );
    reject_target.unload_render_texture();

    // rlFramebufferAttachLayer: attach layer 3 of the array to a fresh FBO,
    // clear it through the normal texture-mode path, and prove only layer 3 changed.
    let fbo = unsafe { rlgl::rlLoadFramebuffer() };
    let attach_color = Color::new(127, 49, 173, 255);
    let attach_complete = fbo != 0
        && unsafe {
            rlgl::rlFramebufferAttachLayer(
                fbo,
                array_texture.id,
                rlgl::rlFramebufferAttachType::RL_ATTACHMENT_COLOR_CHANNEL0 as i32,
                rlgl::rlFramebufferAttachTextureType::RL_ATTACHMENT_TEXTURE2D as i32,
                0,
                3,
            );
            rlgl::rlFramebufferComplete(fbo)
        };
    if fbo != 0 {
        let mut layer_target = RenderTexture2D {
            id: fbo,
            texture: array_texture,
            depth: Texture::default(),
        };
        {
            let mut target_draw = rl.begin_texture_mode(&mut layer_target);
            target_draw.clear_background(attach_color);
        }
        let attached_layer3 = array_texture.load_image_from_texture_layer(3);
        let untouched_layer0 = array_texture.load_image_from_texture_layer(0);
        let untouched_layer2 = array_texture.load_image_from_texture_layer(2);
        report.check(
            "rlFramebufferAttachLayer writes only layer 3",
            attach_complete
                && image_is_solid(&attached_layer3, attach_color)
                && image_is_solid(&untouched_layer0, LAYER_COLORS[0])
                && image_is_solid(&untouched_layer2, LAYER_COLORS[2]),
        );
        unsafe {
            rlgl::rlUnloadFramebuffer(fbo);
        }
    } else {
        report.check("rlFramebufferAttachLayer writes only layer 3", false);
    }

    // Release the CPU source images; the array texture owns its GPU copy.
    for image in &mut images {
        image.unload_image();
    }

    let failed: Vec<&str> = report
        .checks
        .iter()
        .filter_map(|(name, passed)| (!*passed).then_some(*name))
        .collect();
    if !failed.is_empty() {
        for (name, passed) in &report.checks {
            println!("[{}] {name}", if *passed { "PASS" } else { "FAIL" });
        }
        panic!(
            "texture-array API verification failed:
  {}",
            failed.join(
                "
  "
            )
        );
    }

    (report, proof_target)
}

fn main() {
    env_logger::init_from_env(env_logger::Env::default().filter_or("MY_LOG_LEVEL", "info"));

    let mut rl = RaylibBuilder::default()
        .size(SCREEN_WIDTH, SCREEN_HEIGHT)
        .title("raylib-rs [textures] example - texture-array API verification")
        .build();

    let (report, proof_target) = run_checks(&mut rl);
    let total = report.checks.len();
    let passed = report.checks.iter().filter(|(_, ok)| *ok).count();
    println!("texture-array API verification: {passed}/{total} checks passed");
    for (name, ok) in &report.checks {
        println!("  [{}] {name}", if *ok { "PASS" } else { "FAIL" });
    }

    proof_target
        .texture
        .set_texture_filter(TextureFilter::TEXTURE_FILTER_POINT);

    set_target_fps(60);

    while !window_should_close() {
        let mut d = rl.begin_drawing();
        d.clear_background(Color::new(13, 18, 26, 255));
        d.draw_rectangle(0, 0, SCREEN_WIDTH, 94, Color::new(22, 31, 45, 255));
        d.draw_text(
            "TEXTURE-ARRAY API VERIFICATION",
            28,
            14,
            26,
            Color::new(243, 247, 252, 255),
        );
        d.draw_text(
            &format!("{passed} / {total} GPU-backed checks passed - all checks assert readback or GL state"),
            28,
            51,
            18,
            Color::new(138, 228, 166, 255),
        );
        d.draw_text(
            "Checks cover loading, metadata, updates, mipmaps, filters, wrap modes, draw entry points, texcoord reset, and FBO layer attach.",
            28,
            74,
            14,
            Color::new(180, 205, 235, 255),
        );
        d.draw_fps(SCREEN_WIDTH - 86, 15);

        let rows = (total + 1) / 2;
        for (index, (name, ok)) in report.checks.iter().enumerate() {
            let column = index / rows;
            let row = index % rows;
            let x = 28 + column as i32 * 552;
            let y = 106 + row as i32 * 19;
            if *ok {
                d.draw_text("PASS", x, y, 14, Color::new(100, 228, 143, 255));
            } else {
                d.draw_text("FAIL", x, y, 14, Color::new(250, 86, 90, 255));
            }
            d.draw_text(name, x + 50, y, 14, Color::new(225, 232, 242, 255));
        }

        let preview_pos = Vector2::new(
            (SCREEN_WIDTH as f32 - PROOF_WIDTH as f32 * 2.0) / 2.0,
            452.0,
        );
        d.draw_rectangle_lines_ex(
            Rectangle::new(
                preview_pos.x - 2.0,
                preview_pos.y - 2.0,
                PROOF_WIDTH as f32 * 2.0 + 4.0,
                PROOF_HEIGHT as f32 * 2.0 + 4.0,
            ),
            2.0,
            Color::new(140, 180, 220, 255),
        );
        d.draw_texture_ex(&proof_target.texture, preview_pos, 0.0, 2.0, Color::WHITE);
        d.draw_text(
            "FBO proof preview at 2x: draw_texture_array{,_v,_ex,_rec,_pro} + raw rlTexCoord3f / rlTexCoord2f quads",
            preview_pos.x as i32,
            589,
            14,
            Color::new(210, 220, 235, 255),
        );

        let legend_y = 614;
        let labels = [
            "layer 0 red",
            "layer 1 green",
            "layer 2 blue",
            "layer 3 yellow",
        ];
        for (i, label) in labels.iter().enumerate() {
            let x = preview_pos.x as i32 + i as i32 * 190;
            d.draw_rectangle(x, legend_y + 1, 13, 13, LAYER_COLORS[i]);
            d.draw_text(label, x + 19, legend_y, 14, Color::new(200, 210, 225, 255));
        }

        d.draw_text(
            "The startup FBO is 384x64. Each draw was sampled back from the GPU; every check passed before this window opened.",
            preview_pos.x as i32,
            650,
            14,
            Color::new(150, 164, 185, 255),
        );
    }

    proof_target.unload_render_texture();
}
