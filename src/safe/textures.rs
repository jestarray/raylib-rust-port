//! Safe wrappers for the raw `rtextures` bindings.
//!
//! Global texture functions use `snake_case` names and can be called without `unsafe`.
//! Methods on images, textures, and pixel formats live in [`crate::types`].
//! Path-like parameters are generic over [`AsRef<Path>`](AsRef).
//!
//! Every sampled 2D texture is a `GL_TEXTURE_2D_ARRAY`; an ordinary texture is
//! an array with one layer. Use the `draw_texture_array*` functions (layer is the
//! second argument) or [`crate::rlgl::rlTexCoord3f`] to select a layer. The third
//! texture coordinate is an unnormalized layer index.

use std::path::Path;

use crate::rtextures::*;
use crate::safe::core::path_to_str;
use crate::types::{
    Color, Image, NPatchInfo, PixelFormat, Rectangle, RenderTexture2D, Texture, Vector2,
};

pub fn load_image<P: AsRef<Path>>(file_path: P) -> Image {
    LoadImage(file_path)
}

/// The data size is derived from `file_data.len()`.
pub fn load_image_from_memory(file_ext: &str, file_data: &[u8]) -> Image {
    LoadImageFromMemory(file_ext, file_data, file_data.len() as i32)
}

pub fn load_render_texture(width: i32, height: i32) -> RenderTexture2D {
    return unsafe { LoadRenderTexture(width, height) };
}

pub fn load_render_texture_ex(width: i32, height: i32, format: PixelFormat) -> RenderTexture2D {
    return unsafe { LoadRenderTextureEx(width, height, format as i32) };
}

pub fn load_image_from_screen() -> Image {
    unsafe { LoadImageFromScreen() }
}

/// Falls back to the "missing texture" checkerboard when the path is not valid UTF-8.
pub fn load_texture<P: AsRef<Path>>(file_name: P) -> Texture {
    match path_to_str(file_name.as_ref()) {
        Some(file_name) => LoadTexture(file_name),
        None => LoadTextureFromImage(&Image::default()),
    }
}

/// Build a 2D array texture from one single-layer image per layer.
///
/// All images must match in dimensions, pixel format, and mipmap count and
/// contain complete backing data. Validation happens before any GL call; an
/// invalid slice returns an invalid texture. Layers are selected with the
/// layer-aware draw functions (or an unnormalized third vertex texcoord).
pub fn load_texture_array_from_images(images: &[Image]) -> Texture {
    LoadTextureArrayFromImages(images)
}

/// Allocate a 2D texture array without uploading pixel data.
///
/// Every layer and mip level starts with unspecified contents. Upload each
/// layer later with [`Texture::update_texture_layer`] or
/// [`Texture::update_texture_layer_from_image`], or all base-level layers at
/// once with [`Texture::update_texture`]. Call [`Texture::gen_texture_mipmaps`]
/// after populating the base level to fill the remaining mip levels.
///
/// Invalid dimensions, format, mipmap count, or layer count return an invalid
/// texture before any GL call. Layouts larger than the active context's
/// `MAX_ARRAY_TEXTURE_LAYERS` also return an invalid texture.
pub fn load_texture_array_empty(
    width: i32,
    height: i32,
    format: PixelFormat,
    mipmaps: i32,
    layers: i32,
) -> Texture {
    LoadTextureArray(width, height, format as i32, mipmaps, layers)
}

/// Load matching images as slices of one texture. An unreadable path or invalid image
/// returns an invalid texture. Requires desktop OpenGL 3.3+ or OpenGL ES3.
pub fn load_texture_array<P: AsRef<Path>>(paths: &[P]) -> Texture {
    let mut images = Vec::with_capacity(paths.len());
    for path in paths {
        let Some(path) = path_to_str(path.as_ref()) else {
            return Texture::default();
        };
        images.push(LoadImage(path));
    }
    LoadTextureArrayFromImages(&images)
}

pub fn draw_texture(texture: &Texture, pos_x: i32, pos_y: i32, tint: Color) {
    DrawTexture(texture, pos_x, pos_y, tint)
}

pub fn draw_texture_v(texture: &Texture, pos: Vector2, tint: Color) {
    DrawTextureV(texture, pos, tint)
}

pub fn draw_texture_ex(
    texture: &Texture,
    position: Vector2,
    rotation: f32,
    scale: f32,
    tint: Color,
) {
    DrawTextureEx(texture, position, rotation, scale, tint)
}

pub fn draw_texture_rec(texture: &Texture, source: Rectangle, position: Vector2, tint: Color) {
    DrawTextureRec(texture, source, position, tint)
}

pub fn draw_texture_pro(
    texture: &Texture,
    source: Rectangle,
    dest: Rectangle,
    origin: Vector2,
    rotation: f32,
    tint: Color,
) {
    DrawTexturePro(texture, source, dest, origin, rotation, tint)
}

/// Draw a selected 2D-array layer with an integer position.
pub fn draw_texture_array(texture: &Texture, layer: i32, pos_x: i32, pos_y: i32, tint: Color) {
    DrawTextureArray(texture, layer, pos_x, pos_y, tint)
}

/// Draw a selected 2D-array layer with position defined as an integer pair.
pub fn draw_texture_array_v(texture: &Texture, layer: i32, pos: Vector2, tint: Color) {
    DrawTextureArrayV(texture, layer, pos, tint)
}

/// Draw a selected 2D-array layer with rotation and scale.
pub fn draw_texture_array_ex(
    texture: &Texture,
    layer: i32,
    position: Vector2,
    rotation: f32,
    scale: f32,
    tint: Color,
) {
    DrawTextureArrayEx(texture, layer, position, rotation, scale, tint)
}

/// Draw a rectangle of a selected 2D-array layer.
pub fn draw_texture_array_rec(
    texture: &Texture,
    layer: i32,
    source: Rectangle,
    position: Vector2,
    tint: Color,
) {
    DrawTextureArrayRec(texture, layer, source, position, tint)
}

/// Draw a selected 2D-array layer with full destination, origin, and rotation control.
/// Invalid layers are rejected before any vertices are emitted.
pub fn draw_texture_array_pro(
    texture: &Texture,
    layer: i32,
    source: Rectangle,
    dest: Rectangle,
    origin: Vector2,
    rotation: f32,
    tint: Color,
) {
    DrawTextureArrayPro(texture, layer, source, dest, origin, rotation, tint)
}

pub fn draw_texture_n_patch(
    texture: &Texture,
    n_patch_info: NPatchInfo,
    dest: Rectangle,
    origin: Vector2,
    rotation: f32,
    tint: Color,
) {
    unsafe { DrawTextureNPatch(texture, n_patch_info, dest, origin, rotation, tint) }
}

pub fn init_missing_texture() {
    unsafe { crate::rtextures::init_missing_texture() }
}
