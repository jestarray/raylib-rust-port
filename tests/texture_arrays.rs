use raylib::textures::*;
use raylib::types::{
    Color, Image, PixelFormat, Rectangle, RenderTexture, Texture, Texture2D, TextureCubemap,
    Vector2,
};

fn array() -> Texture {
    Texture {
        id: 1,
        width: 2,
        height: 2,
        mipmaps: 1,
        format: 7,
        layer: 2,
    }
}

#[test]
fn default_and_compatibility_names_use_the_unified_type() {
    assert_eq!(Texture::default().layer, 1);
    let texture: Texture2D = array();
    let cubemap: TextureCubemap = texture;
    assert_eq!(cubemap.layer, texture.layer);
    assert_eq!(texture.wh(), Vector2::splat(2.0));
    assert!(texture.is_texture_valid());
}

#[test]
fn render_target_metadata_is_checked_without_sampled_texture_dispatch() {
    let texture = array();
    let target = RenderTexture {
        id: 1,
        texture,
        depth: Texture {
            format: 19,
            ..texture
        },
    };
    assert!(target.is_render_texture_valid());
    assert!(
        !RenderTexture {
            texture: Texture {
                layer: 0,
                ..texture
            },
            ..target.clone()
        }
        .is_render_texture_valid()
    );
    assert!(
        !RenderTexture {
            depth: Texture {
                id: 0,
                ..texture
            },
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
    assert_eq!(load_texture_array_from_images(&[short]).id, 0);
    let mut mipmapped = valid.clone();
    mipmapped.mipmaps = 2;
    assert!(!mipmapped.is_image_valid());
    mipmapped.data.extend_from_slice(&[255, 0, 0, 255]);
    assert!(mipmapped.is_image_valid());
    mipmapped.mipmaps = 3;
    assert!(!mipmapped.is_image_valid());
    for (width, height, format) in [(-1, 2, 7), (0, 2, 7), (2, 2, 999)] {
        let image = Image::new(vec![0; 16], width, height, 1, format);
        assert!(!image.is_image_valid());
        assert_eq!(load_texture_array_from_images(&[image]).id, 0);
    }
    assert_eq!(load_texture_array_from_images(&[]).id, 0);
    assert_eq!(
        load_texture_array_from_images(&[valid, mipmapped]).id,
        0
    );
    assert_eq!(
        load_texture_array(&["resources/floors/does-not-exist.png"]).id,
        0
    );
}

#[test]
fn invalid_array_metadata_is_rejected() {
    for layer in [0, -1] {
        assert!(
            !Texture {
                layer,
                ..array()
            }
            .is_texture_valid()
        );
    }
    for texture in [
        Texture {
            id: 0,
            ..array()
        },
        Texture {
            width: 0,
            ..array()
        },
        Texture {
            height: -1,
            ..array()
        },
        Texture {
            format: 0,
            ..array()
        },
        Texture {
            mipmaps: 0,
            ..array()
        },
    ] {
        assert!(!texture.is_texture_valid());
    }
}

#[test]
fn empty_array_creation_validates_its_layout_before_gl() {
    let rgba = PixelFormat::PIXELFORMAT_UNCOMPRESSED_R8G8B8A8;
    for (width, height, mipmaps, layers) in [
        (0, 2, 1, 2),
        (-1, 2, 1, 2),
        (2, 0, 1, 2),
        (2, 2, 0, 2),
        (2, 2, 3, 2),
        (2, 2, 1, 0),
        (2, 2, 1, -1),
    ] {
        let texture = load_texture_array_empty(width, height, rgba, mipmaps, layers);
        assert_eq!(texture.id, 0, "{width}x{height}, {mipmaps} mips, {layers} layers");
        assert_eq!(
            Texture::gen_texture_array(width, height, rgba, mipmaps, layers).id,
            0,
        );
    }

    // Without a GL context a valid empty layout must fail cleanly instead of
    // panicking or trying to use unloaded GL entry points.
    assert_eq!(load_texture_array_empty(2, 2, rgba, 1, 2).id, 0);
    assert_eq!(Texture::gen_texture_array(2, 2, rgba, 2, 3).id, 0);
}

#[test]
fn image_layer_updates_reject_mismatched_or_invalid_inputs_before_gl() {
    let texture = array();
    let valid = Image::gen_image_color(2, 2, Color::RED);
    for layer in [-1, 2, i32::MAX] {
        assert!(!texture.update_texture_layer_from_image(layer, &valid));
    }
    let wrong_size = Image::gen_image_color(1, 1, Color::RED);
    assert!(!texture.update_texture_layer_from_image(0, &wrong_size));
    let wrong_format = Image::new(vec![0; 16], 2, 2, 1, 4);
    assert!(!texture.update_texture_layer_from_image(0, &wrong_format));
    let mut short = valid.clone();
    short.data.pop();
    assert!(!texture.update_texture_layer_from_image(0, &short));
    assert!(!Texture::default().update_texture_layer_from_image(0, &valid));
}

#[test]
fn layer_and_buffer_boundaries_return_before_gl() {
    let texture = array();
    let rec = Rectangle::new(0.0, 0.0, 1.0, 1.0);

    // An invalid layer must be rejected by every layer-aware operation before GL.
    for layer in [-1, 2, i32::MAX] {
        texture.update_texture_layer(layer, &[0; 16]);
        texture.update_texture_rec_layer(layer, rec, &[0; 4]);
        assert!(texture.load_image_from_texture_layer(layer).data.is_empty());
    }

    // Short buffers and out-of-bounds rectangles are rejected before GL.
    texture.update_texture_layer(0, &[0; 15]);
    texture.update_texture_rec_layer(0, rec, &[0; 3]);
    texture.update_texture(&[0; 16]); // Two RGBA layers need 32 bytes.
    for rec in [
        Rectangle::new(-1.0, 0.0, 1.0, 1.0),
        Rectangle::new(1.0, 1.0, 2.0, 2.0),
        Rectangle::new(0.0, 0.0, 3.0, 1.0),
        Rectangle::new(0.0, 0.0, f32::INFINITY, 1.0),
        Rectangle::new(0.0, 0.0, 0.0, 1.0),
        Rectangle::new(0.0, 0.0, 1.0, -1.0),
    ] {
        texture.update_texture_rec_layer(0, rec, &[0; 64]);
    }
}
