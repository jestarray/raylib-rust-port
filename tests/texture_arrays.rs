use raylib::textures::*;
use raylib::types::{Color, Image, NPatchInfo, Rectangle, Texture, TextureKind, Vector2};

fn array() -> Texture {
    Texture {
        id: 1,
        width: 2,
        height: 2,
        mipmaps: 1,
        format: 7,
        kind: TextureKind::Texture2DArray { slices: 2 },
    }
}

#[test]
fn default_and_compatibility_names_use_the_unified_type() {
    assert_eq!(Texture::default().kind, TextureKind::Texture2D);
    let texture: raylib::types::Texture2D = array();
    let cubemap: raylib::types::TextureCubemap = texture;
    assert_eq!(cubemap.kind, texture.kind);
    assert_eq!(texture.wh(), Vector2::splat(2.0));
    assert_eq!(
        texture.is_texture_valid(),
        raylib::rlgl::rlIsTextureArraySupported()
    );
}

#[test]
fn render_target_depth_metadata_is_checked_without_sampled_texture_dispatch() {
    let ordinary = Texture {
        kind: TextureKind::Texture2D,
        ..array()
    };
    let target = raylib::types::RenderTexture {
        id: 1,
        texture: ordinary,
        depth: Texture {
            format: 19,
            ..ordinary
        },
    };
    assert!(target.is_render_texture_valid());
    assert!(
        !raylib::types::RenderTexture {
            texture: array(),
            ..target.clone()
        }
        .is_render_texture_valid()
    );
    assert!(
        !raylib::types::RenderTexture {
            depth: array(),
            ..target
        }
        .is_render_texture_valid()
    );
}

#[test]
fn malformed_images_and_mip_chains_are_rejected_before_upload() {
    let valid = Image::gen_image_color(2, 2, Color::RED);
    let mut short = valid.clone();
    short.data.pop();
    assert!(!short.is_image_valid());
    assert_eq!(Texture::load_texture_array_from_images(&[short]).id, 0);
    let mut mipmapped = valid.clone();
    mipmapped.mipmaps = 2;
    assert!(!mipmapped.is_image_valid());
    mipmapped.data.extend_from_slice(&[255, 0, 0, 255]);
    assert!(mipmapped.is_image_valid());
    mipmapped.mipmaps = 3;
    assert!(!mipmapped.is_image_valid());
    for (width, height, format) in [(i32::MAX, i32::MAX, 10), (-1, 2, 7), (0, 2, 7), (2, 2, 999)] {
        let image = Image::new(vec![0; 16], width, height, 1, format);
        assert!(!image.is_image_valid());
        assert_eq!(Texture::load_texture_array_from_images(&[image]).id, 0);
    }
    assert_eq!(Texture::load_texture_array_from_images(&[]).id, 0);
    assert_eq!(
        Texture::load_texture_array_from_images(&[valid, mipmapped]).id,
        0
    );
    assert_eq!(
        load_texture_array(&["resources/floors/does-not-exist.png"]).id,
        0
    );
}

#[test]
fn invalid_array_metadata_is_rejected() {
    for slices in [0, u32::MAX] {
        assert!(
            !Texture {
                kind: TextureKind::Texture2DArray { slices },
                ..array()
            }
            .is_texture_valid()
        );
    }
    assert!(
        !Texture {
            width: i32::MAX,
            height: i32::MAX,
            format: 10,
            ..array()
        }
        .is_texture_valid()
    );
    assert!(
        !Texture {
            mipmaps: 9,
            ..array()
        }
        .is_texture_valid()
    );
    assert!(
        !Texture {
            format: 14,
            ..array()
        }
        .is_texture_valid()
    );
}

#[test]
fn kind_layer_and_buffer_boundaries_return_before_gl() {
    let texture = array();
    let ordinary = Texture {
        kind: TextureKind::Texture2D,
        ..texture
    };
    // A valid id is deliberately supplied without loading GL functions.
    // Wrong-kind operations must reject it before touching renderer state.
    texture.update_texture(&[0; 16]);
    texture.update_texture_rec(Rectangle::new(0.0, 0.0, 1.0, 1.0), &[0; 4]);
    assert!(texture.load_image_from_texture().data.is_empty());
    texture.set_shapes_texture(Rectangle::new(0.0, 0.0, 1.0, 1.0));
    ordinary.update_texture_layer(0, &[0; 16]);
    for layer in [-1, 2, i32::MAX] {
        texture.update_texture_layer(layer, &[0; 16]);
        draw_texture_array(&texture, layer, 0, 0, Color::WHITE);
    }
    texture.update_texture_layer(0, &[0; 15]);
    for rec in [
        Rectangle::new(-1.0, 0.0, 1.0, 1.0),
        Rectangle::new(1.0, 1.0, 2.0, 2.0),
        Rectangle::new(0.5, 0.0, 1.0, 1.0),
        Rectangle::new(f32::NAN, 0.0, 1.0, 1.0),
        Rectangle::new(0.0, 0.0, f32::INFINITY, 1.0),
        Rectangle::new(0.0, 0.0, 0.0, 1.0),
    ] {
        texture.update_texture_layer_rec(0, rec, &[0; 64]);
    }
    texture.update_texture_layer_rec(0, Rectangle::new(0.0, 0.0, 1.0, 1.0), &[0; 3]);
    let rec = Rectangle::new(0.0, 0.0, 2.0, 2.0);
    draw_texture(&texture, 0, 0, Color::WHITE);
    draw_texture_v(&texture, Vector2::ZERO, Color::WHITE);
    draw_texture_ex(&texture, Vector2::ZERO, 0.0, 1.0, Color::WHITE);
    draw_texture_rec(&texture, rec, Vector2::ZERO, Color::WHITE);
    draw_texture_pro(&texture, rec, rec, Vector2::ZERO, 0.0, Color::WHITE);
    let patch = NPatchInfo {
        source: rec,
        left: 1,
        top: 1,
        right: 1,
        bottom: 1,
        layout: 0,
    };
    draw_texture_n_patch(&texture, patch, rec, Vector2::ZERO, 0.0, Color::WHITE);
    draw_texture_array(&ordinary, 0, 0, 0, Color::WHITE);
    draw_texture_array_v(&ordinary, 0, Vector2::ZERO, Color::WHITE);
    draw_texture_array_ex(&ordinary, 0, Vector2::ZERO, 0.0, 1.0, Color::WHITE);
    draw_texture_array_rec(&ordinary, 0, rec, Vector2::ZERO, Color::WHITE);
    draw_texture_array_pro(&ordinary, 0, rec, rec, Vector2::ZERO, 0.0, Color::WHITE);
    draw_texture_array_n_patch(&ordinary, 0, patch, rec, Vector2::ZERO, 0.0, Color::WHITE);
}
