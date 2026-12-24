#![allow(unused_variables)]
#![allow(unsafe_op_in_unsafe_fn)]
#![allow(non_snake_case, non_upper_case_globals)]
#![cfg_attr(rustfmt, rustfmt_skip)]
#![allow(clippy::missing_safety_doc, unused_parens, static_mut_refs)]
#![allow(
    clippy::too_many_arguments,
    clippy::needless_return,
    clippy::manual_range_contains,
    clippy::field_reassign_with_default,
    clippy::manual_map,
    clippy::match_like_matches_macro,
    clippy::upper_case_acronyms,
    clippy::let_and_return,
    clippy::double_parens,
)]
use crate::rcore::{GetRenderHeight, GetRenderWidth};
use crate::rcore::LoadFileData;
use crate::rlgl::{rlFramebufferAttachTextureType::*, rlNormal3f};
use crate::rlgl::rlFramebufferAttachType::*;
use crate::rlgl::{rlReadScreenPixels, rlUnloadFramebuffer};
use crate::rlgl::{RL_QUADS, RL_TEXTURE_FILTER_ANISOTROPIC, RL_TEXTURE_FILTER_LINEAR, RL_TEXTURE_FILTER_LINEAR_MIP_NEAREST, RL_TEXTURE_FILTER_MIP_LINEAR, RL_TEXTURE_FILTER_MIP_NEAREST, RL_TEXTURE_FILTER_NEAREST, RL_TEXTURE_MAG_FILTER, RL_TEXTURE_MIN_FILTER, RL_TEXTURE_WRAP_CLAMP, RL_TEXTURE_WRAP_MIRROR_CLAMP, RL_TEXTURE_WRAP_MIRROR_REPEAT, RL_TEXTURE_WRAP_REPEAT, RL_TEXTURE_WRAP_S, RL_TEXTURE_WRAP_T, rlBegin, rlColor4ub, rlDisableFramebuffer, rlEnableFramebuffer, rlEnd, rlFramebufferAttach, rlFramebufferComplete, rlGenTextureMipmaps, rlLoadFramebuffer, rlLoadTexture, rlLoadTextureArray, rlLoadTextureDepth, rlPopMatrix, rlPushMatrix, rlReadTexturePixelsLayer, rlRotatef, rlSetTexture, rlTexCoord3f, rlTexCoord2f, rlTextureParameters, rlTranslatef, rlUnloadTexture, rlUpdateTextureLayer, rlVertex2f};
use crate::texture_layout::{checked_update_rectangle, texture_data_size_checked, texture_layout, TextureLayout};
use crate::types::{RenderTexture2D, TextureFilter, TextureWrap};
use crate::types::{Color, Image, NPatchInfo, NPatchLayout, PixelFormat, Rectangle, Texture, Texture2D, Vector2};
use std::ffi::c_void;
use std::path::Path;
use image::ImageReader;
use log::{info, warn};
use crate::types::PixelFormat::*;

/// Get the byte size of one mip level for one layer.
/// Invalid sizes, unknown formats, arithmetic overflow, and sizes beyond the
/// OpenGL 32-bit size range return 0. This and rlgl use the same checked layout
/// helper so validation, allocation, and pointer advancement agree.
#[allow(non_snake_case)]
pub fn GetPixelDataSize(width: i32, height: i32, format: i32) -> i32
{
    return crate::texture_layout::texture_data_size_checked(width, height, format).unwrap_or(0) as i32;
}

/// Create an independently owned image from a rectangle in another image.
/// Release the result with [`UnloadImage()`].
///
/// # Safety
/// For a supported format, `image.data` must point to readable pixel storage
/// covering `image.width * image.height` pixels for the duration of this call.
#[allow(non_snake_case, unused_parens)]
pub unsafe fn ImageFromImage(image: &Image, rec: Rectangle) -> Image
{
    let mut result = Image::default();

    // Validate the complete backing image before reading a rectangle from it.
    if !IsImageValid(image) { warn!("IMAGE: ImageFromImage(), image data is not valid"); return result; }

    if image.format < PIXELFORMAT_COMPRESSED_DXT1_RGB as i32
    {
        if let Some((x, y, width, height)) = checked_update_rectangle(rec, image.width, image.height)
        {
            let Some(bytesPerPixel) = texture_data_size_checked(1, 1, image.format) else { return result; };
            let Some(resultSize) = texture_data_size_checked(width, height, image.format) else { return result; };

            result.width = width;
            result.height = height;
            result.format = image.format;
            result.mipmaps = 1;
            result.data = vec![0; resultSize];

            for row in 0..height
            {
                let src = ((y + row) as usize * image.width as usize + x as usize) * bytesPerPixel;
                let dst = row as usize * width as usize * bytesPerPixel;
                std::ptr::copy_nonoverlapping(
                    image.data.as_ptr().add(src),
                    result.data.as_mut_ptr().add(dst),
                    width as usize * bytesPerPixel,
                );
            }
        }
        else { warn!("IMAGE: ImageFromImage(), rectangle provided not valid"); }
    }
    else { warn!("IMAGE: Image manipulation not supported for compressed formats"); }

    return result;
}

/// Copy an uncompressed image into RGBA colors. Drop the vector to release it.
/// Invalid dimensions, null data, and unsupported formats return an empty vector.
///
#[allow(clippy::chunks_exact_to_as_chunks)]
pub fn LoadImageColors(image: &Image) -> Vec<Color> {
    if image.is_data_null() || image.width <= 0 || image.height <= 0 {
        return Vec::new();
    }

    let stride = match image.format {
        f if f == PIXELFORMAT_UNCOMPRESSED_GRAYSCALE as i32 => 1,
        f if f == PIXELFORMAT_UNCOMPRESSED_GRAY_ALPHA as i32
            || f == PIXELFORMAT_UNCOMPRESSED_R5G6B5 as i32
            || f == PIXELFORMAT_UNCOMPRESSED_R5G5B5A1 as i32
            || f == PIXELFORMAT_UNCOMPRESSED_R4G4B4A4 as i32
            || f == PIXELFORMAT_UNCOMPRESSED_R16 as i32 => 2,
        f if f == PIXELFORMAT_UNCOMPRESSED_R8G8B8 as i32 => 3,
        f if f == PIXELFORMAT_UNCOMPRESSED_R8G8B8A8 as i32
            || f == PIXELFORMAT_UNCOMPRESSED_R32 as i32 => 4,
        f if f == PIXELFORMAT_UNCOMPRESSED_R16G16B16 as i32 => 6,
        f if f == PIXELFORMAT_UNCOMPRESSED_R16G16B16A16 as i32 => 8,
        f if f == PIXELFORMAT_UNCOMPRESSED_R32G32B32 as i32 => 12,
        f if f == PIXELFORMAT_UNCOMPRESSED_R32G32B32A32 as i32 => 16,
        _ => {
            warn!("IMAGE: Pixel data retrieval not supported for this image format");
            return Vec::new();
        }
    };
    let Some(pixel_count) = (image.width as usize).checked_mul(image.height as usize) else {
        return Vec::new();
    };
    let Some(byte_count) = pixel_count.checked_mul(stride) else {
        return Vec::new();
    };
    if byte_count > isize::MAX as usize || pixel_count > isize::MAX as usize / std::mem::size_of::<Color>() {
        return Vec::new();
    }

    // Decode half floats without requiring aligned input or a separate dependency.
    let half_to_float = |bits: u16| -> f32 {
        let sign = ((bits & 0x8000) as u32) << 16;
        let exponent = (bits >> 10) & 0x1f;
        let mantissa = (bits & 0x03ff) as u32;
        match exponent {
            0 => {
                let value = mantissa as f32 * (1.0 / 16_777_216.0);
                if sign == 0 { value } else { -value }
            }
            31 => f32::from_bits(sign | 0x7f800000 | (mantissa << 13)),
            _ => f32::from_bits(sign | (((exponent as u32) + 112) << 23) | (mantissa << 13)),
        }
    };

    if image.data.len() < byte_count {
        warn!("IMAGE: Pixel buffer is shorter than its dimensions and format require");
        return Vec::new();
    }
    let bytes = &image.data[..byte_count];
    let mut colors = Vec::with_capacity(pixel_count);
    for pixel in bytes.chunks_exact(stride) {
        let color = match image.format {
            f if f == PIXELFORMAT_UNCOMPRESSED_GRAYSCALE as i32 => Color::new(pixel[0], pixel[0], pixel[0], 255),
            f if f == PIXELFORMAT_UNCOMPRESSED_GRAY_ALPHA as i32 => Color::new(pixel[0], pixel[0], pixel[0], pixel[1]),
            f if f == PIXELFORMAT_UNCOMPRESSED_R8G8B8 as i32 => Color::new(pixel[0], pixel[1], pixel[2], 255),
            f if f == PIXELFORMAT_UNCOMPRESSED_R8G8B8A8 as i32 => Color::new(pixel[0], pixel[1], pixel[2], pixel[3]),
            f if f == PIXELFORMAT_UNCOMPRESSED_R5G6B5 as i32 => {
                let value = u16::from_ne_bytes([pixel[0], pixel[1]]);
                // Preserve the C helper's integer channel scaling.
                Color::new(((value >> 11) * (255 / 31)) as u8,
                    (((value >> 5) & 63) * (255 / 63)) as u8, ((value & 31) * (255 / 31)) as u8, 255)
            }
            f if f == PIXELFORMAT_UNCOMPRESSED_R5G5B5A1 as i32 => {
                let value = u16::from_ne_bytes([pixel[0], pixel[1]]);
                Color::new(((value >> 11) * (255 / 31)) as u8,
                    (((value >> 6) & 31) * (255 / 31)) as u8,
                    (((value >> 1) & 31) * (255 / 31)) as u8, ((value & 1) * 255) as u8)
            }
            f if f == PIXELFORMAT_UNCOMPRESSED_R4G4B4A4 as i32 => {
                let value = u16::from_ne_bytes([pixel[0], pixel[1]]);
                Color::new(((value >> 12) * 17) as u8, (((value >> 8) & 15) * 17) as u8,
                    (((value >> 4) & 15) * 17) as u8, ((value & 15) * 17) as u8)
            }
            _ => {
                let mut channels = [0, 0, 0, 255];
                if image.format >= PIXELFORMAT_UNCOMPRESSED_R16 as i32 {
                    for (channel, bytes) in channels.iter_mut().zip(pixel.chunks_exact(2)) {
                        *channel = (half_to_float(u16::from_ne_bytes([bytes[0], bytes[1]])) * 255.0) as u8;
                    }
                } else {
                    for (channel, bytes) in channels.iter_mut().zip(pixel.chunks_exact(4)) {
                        *channel = (f32::from_ne_bytes([bytes[0], bytes[1], bytes[2], bytes[3]]) * 255.0) as u8;
                    }
                }
                Color::new(channels[0], channels[1], channels[2], channels[3])
            }
        };
        colors.push(color);
    }
    colors
}

pub fn LoadImage<P: AsRef<Path>>(file_path: P) -> Image {
    let path = file_path.as_ref();
    let Some(ext) = path.extension() else {
        warn!("Bad filename, could not parse extension");
        return Image::default();
    };
    let try_load = LoadFileData(&file_path);
    let Ok(file_data) = try_load else { 
        if let Err(err) = try_load {
            warn!("{}! Could not LoadImage", err);
        }
        return Image::default();
    };
    let data_size = file_data.len() as i32;
    let image = LoadImageFromMemory(ext.to_str().unwrap(), &file_data, data_size);
    return image;
}

pub fn LoadImageFromMemory(file_ext: &str, file_data: &[u8], data_size: i32) -> Image {
    let mut res = Image::default();
    use std::io::Cursor;

    let reader = ImageReader::new(Cursor::new(file_data))
    .with_guessed_format()
    .expect("Cursor io never fails");
    let try_decode = reader.decode();
    if let Err(err) = try_decode {
        warn!("Failed to decode image: {}", err);
        return res;
    }
    let decode = try_decode.unwrap(); // safe because above
    let width = decode.width() as i32;
    let height = decode.height() as i32;
    let color = decode.color();
    let pixels = decode.into_bytes();
    res.data = pixels;
    res.width = width;
    res.height = height;
    res.mipmaps = 1;
    if let Some(format) = PixelFormat::from_color_type(color) {
        res.format = format as i32;
    } else {
        warn!("Could not map PixelFormat for {}!", file_ext);
    }
    return res;
}

pub unsafe fn LoadImageFromScreen() -> Image
{
    let mut image = Image::default();

    image.width = GetRenderWidth() as i32;
    image.height = GetRenderHeight() as i32;
    image.mipmaps = 1;
    image.format = PIXELFORMAT_UNCOMPRESSED_R8G8B8A8 as i32;
    image.data = rlReadScreenPixels(image.width as i32, image.height as i32);

    return image;
}

// Check if an image is ready: positive dimensions, a known pixel format, a
// valid mip count, and enough bytes for the complete mip chain. The same
// checked layout helper used for uploads calculates the required byte count.
pub fn IsImageValid(image: &Image) -> bool
{
    if image.is_data_null() || image.width <= 0 || image.height <= 0 || image.format <= 0 || image.mipmaps <= 0
    {
        return false;
    }
    let Some(layout) = texture_layout(image.width, image.height, image.format, image.mipmaps, 1) else { return false; };
    return image.data.len() >= layout.total_size;
}

pub fn UnloadImage(image: &mut Image) {
    if !image.is_data_null() {
        image.data = Vec::new();
    }
}

pub fn ExportImage(image: &Image, path: &str) {
    use image::*;
    let width = image.width as u32;
    let height= image.height as u32;
    let try_buffer: Option<ImageBuffer<Rgba<u8>, &[u8]>> = 
        ImageBuffer::from_raw(width, height, image.data.as_slice());
    if try_buffer.is_none() {
        warn!("Could not create buffer?");
    }
    let buffer = try_buffer.unwrap();
    if let Err(err) = buffer.save(path) {
        warn!("Could not write image {}", err);
    }
}

/// Encodes `image` into `file_type` (e.g. "png") and returns the bytes, or `None` if the
/// image data is not a valid RGBA buffer.
pub fn ExportImageToMemory(image: &Image, file_type: &str) -> Option<Vec<u8>> {
    use image::*;
    use std::io::Cursor;

    let width = image.width as u32;
    let height = image.height as u32;
    let try_buffer: Option<ImageBuffer<Rgba<u8>, &[u8]>> =
        ImageBuffer::from_raw(width, height, image.data.as_slice());
    let buffer = match try_buffer {
        Some(buffer) => buffer,
        None => {
            warn!("Could not create buffer?");
            return None;
        }
    };

    let format = match ImageFormat::from_extension(file_type) {
        Some(format) => format,
        None => {
            warn!("Image format not supported: {}", file_type);
            return None;
        }
    };

    let mut bytes = Vec::new();
    if let Err(err) = buffer.write_to(&mut Cursor::new(&mut bytes), format) {
        warn!("Could not encode image {}", err);
        return None;
    }
    Some(bytes)
}

pub fn LoadTexture(file_name: &str) -> Texture {
    let mut image = LoadImage(file_name);
    let texture = LoadTextureFromImage(&image);
    UnloadImage(&mut image);
    texture
}

pub fn LoadTextureFromImage(image: &Image) -> Texture {
    // Validate the complete mip chain before passing image.data to GL.
    if !IsImageValid(image) {
        warn!("IMAGE: Data is not valid to load texture");
        let missing = unsafe { MISSING_TEXTURE };
        let width = if image.width > 0 { image.width } else { missing.width };
        let height = if image.height > 0 { image.height } else { missing.height };
        return Texture {
            id: missing.id,
            width,
            height,
            mipmaps: 1,
            format: missing.format,
            layer: 1,
        };
    }
    unsafe {
        let id = rlLoadTexture(
            &image.data,
            image.width,
            image.height,
            image.format,
            image.mipmaps,
        );

        Texture {
            id,
            width: image.width,
            height: image.height,
            mipmaps: image.mipmaps,
            format: image.format,
            layer: 1,
        }
    }
}

/// Allocate a 2D texture array without uploading pixel data.
///
/// Every layer and mip level is allocated with unspecified contents. Populate
/// it later with [`UpdateTextureLayer`], [`UpdateTextureLayerFromImage`], or
/// [`UpdateTextureRecLayer`]; [`UpdateTexture`] uploads the base level of all
/// layers at once. [`GenTextureMipmaps`] can then fill the mip chain from the
/// populated base level.
///
/// Returns an invalid texture (id 0) when the dimensions, format, mipmap count,
/// or layer count cannot describe an array, or when the GPU context cannot
/// create array textures. Invalid layouts are rejected before any GL call.
pub fn LoadTextureArray(width: i32, height: i32, format: i32, mipmapCount: i32, layers: i32) -> Texture {
    let Some(_layout) = texture_layout(width, height, format, mipmapCount, layers) else {
        warn!("TEXTURE: Cannot allocate texture array with invalid dimensions, format, mip count, or layer count");
        return Texture::default();
    };

    let id = unsafe {
        rlLoadTextureArray(&[], width, height, format, mipmapCount, layers)
    };

    Texture {
        id,
        width,
        height,
        mipmaps: mipmapCount,
        format,
        layer: layers,
    }
}

/// Build a 2D texture array from one single-layer image per array layer.
///
/// Every image must be valid, have the same dimensions, pixel format, and
/// mipmap count, and contain complete backing data for its mip chain. The
/// loader interleaves each image's mip chain into mip-major raw array data:
/// all layers of mip 0, then all layers of mip 1, and so on.
///
/// Returns an invalid texture (id 0) and makes no GL calls if validation fails.
pub fn LoadTextureArrayFromImages(images: &[Image]) -> Texture {
    let mut invalid = Texture::default();
    if images.is_empty() {
        warn!("TEXTURE: Cannot load a texture array from no images");
        return invalid;
    }
    let layerCount = images.len() as i32;
    let first = &images[0];
    let Some(layout) = texture_layout(first.width, first.height, first.format, first.mipmaps, layerCount) else {
        warn!("TEXTURE: Texture array images have invalid dimensions, format, mip state, or layer count");
        return invalid;
    };

    // Check every layer, including complete backing data for all mips, before
    // allocating the interleaved buffer or calling GL.
    for image in images {
        if image.width != first.width || image.height != first.height ||
            image.format != first.format || image.mipmaps != first.mipmaps ||
            image.data.len() < layout.layer_size
        {
            warn!("TEXTURE: Texture array images must match dimensions, format, and mip state and have complete data");
            return invalid;
        }
    }

    let Some(rawData) = InterleaveTextureArrayData(images, &layout) else {
        warn!("TEXTURE: Texture array data could not be interleaved safely");
        return invalid;
    };

    let id = unsafe {
        rlLoadTextureArray(
            &rawData,
            first.width,
            first.height,
            first.format,
            first.mipmaps,
            layerCount,
        )
    };
    invalid = Texture {
        id,
        width: first.width,
        height: first.height,
        mipmaps: first.mipmaps,
        format: first.format,
        layer: layerCount,
    };
    invalid
}

// Copy each image's layer-major mip chain into the raw mip-major array layout.
// All offsets and sizes come from the already validated shared layout.
fn InterleaveTextureArrayData(images: &[Image], layout: &TextureLayout) -> Option<Vec<u8>> {
    let mut rawData = Vec::with_capacity(layout.total_size);
    for mip in 0..layout.mipmaps {
        let offset = layout.image_mip_offset(mip)?;
        let size = layout.mip_size(mip)?;
        let end = offset.checked_add(size)?;
        for image in images {
            rawData.extend_from_slice(image.data.get(offset..end)?);
        }
    }
    (rawData.len() == layout.total_size).then_some(rawData)
}

pub fn UnloadTexture(texture: &mut Texture) {
    if texture.id != 0 {
        unsafe { rlUnloadTexture(texture.id); }
    }
    texture.id = 0;
}

// Check if render texture is valid (loaded in GPU)
pub fn IsRenderTextureValid(target: RenderTexture2D) -> bool
{
    let mut result = false;

    if ((target.id > 0) &&                  // Validate OpenGL id (loaded on GPU)
        IsTextureValid(target.depth) &&     // Validate FBO depth texture/renderbuffer attachment
        IsTextureValid(target.texture)) { result = true; } // Validate FBO texture attachment

    return result;
}

// Unload render texture from GPU memory (VRAM)
pub unsafe fn UnloadRenderTexture(target: RenderTexture2D)
{
    if (target.id > 0)
    {
        if (target.texture.id > 0)
        {
            // Color texture attached to FBO is deleted
            rlUnloadTexture(target.texture.id);
        }

        // NOTE: Depth texture/renderbuffer is automatically
        // queried and deleted before deleting framebuffer
        rlUnloadFramebuffer(target.id);
    }
}

// Update GPU texture with new data
// NOTE 1: pixels data must match texture.format
// NOTE 2: pixels is layer-contiguous: one complete base level for layer 0,
//         then one for layer 1, and so on. All layers are updated.
pub unsafe fn UpdateTexture(texture: Texture2D, pixels: &[u8])
{
    if texture.id == 0 { return; }
    let Some(layout) = texture_layout(texture.width, texture.height, texture.format, 1, texture.layer) else {
        warn!("TEXTURE: Update rejected: invalid texture dimensions, format, or layer count");
        return;
    };
    let Some(required) = layout.layer_contiguous_base_size() else {
        warn!("TEXTURE: Update rejected: layer data size overflow");
        return;
    };
    if pixels.len() < required {
        warn!("TEXTURE: Update rejected: pixel buffer is too short for all layers");
        return;
    }

    for layer in 0..texture.layer {
        let offset = layout.layer_base_offset(layer).unwrap();
        rlUpdateTextureLayer(
            texture.id,
            layer,
            0,
            0,
            texture.width,
            texture.height,
            texture.format,
            pixels.as_ptr().add(offset) as *const c_void,
        );
    }
}

// Update one complete base level for a selected layer.
pub unsafe fn UpdateTextureLayer(texture: Texture2D, layer: i32, pixels: &[u8])
{
    if texture.id == 0 { return; }
    let Some(layout) = texture_layout(texture.width, texture.height, texture.format, 1, texture.layer) else {
        warn!("TEXTURE: Layer update rejected: invalid texture dimensions, format, or layer count");
        return;
    };
    if layer < 0 || layer >= texture.layer {
        warn!("TEXTURE: Layer update rejected: layer {} is outside 0..{}", layer, texture.layer);
        return;
    }
    let Some(required) = layout.mip_size(0) else { return; };
    if pixels.len() < required {
        warn!("TEXTURE: Layer update rejected: pixel buffer is too short for the layer");
        return;
    }
    rlUpdateTextureLayer(
        texture.id,
        layer,
        0,
        0,
        texture.width,
        texture.height,
        texture.format,
        pixels.as_ptr() as *const c_void,
    );
}

/// Upload the base level of an image into one layer of a 2D array texture.
///
/// The image must be valid and match the texture's width, height, and pixel
/// format. Mip levels beyond the base level are not uploaded; call
/// [`GenTextureMipmaps`] after populating the layers if the texture uses
/// mipmaps. Other layers are left untouched.
///
/// Returns false without calling GL when the texture, layer, or image does
/// not match.
pub fn UpdateTextureLayerFromImage(texture: Texture2D, layer: i32, image: &Image) -> bool {
    if texture.id == 0 { return false; }
    let Some(layout) = texture_layout(texture.width, texture.height, texture.format, 1, texture.layer) else {
        warn!("TEXTURE: Layer image update rejected: invalid texture dimensions, format, or layer count");
        return false;
    };
    if layer < 0 || layer >= texture.layer {
        warn!("TEXTURE: Layer image update rejected: layer {} is outside 0..{}", layer, texture.layer);
        return false;
    }
    if !IsImageValid(image) || image.width != texture.width || image.height != texture.height ||
        image.format != texture.format
    {
        warn!("TEXTURE: Layer image update rejected: image must be valid and match the texture dimensions and format");
        return false;
    }
    let Some(required) = layout.mip_size(0) else { return false; };
    if image.data.len() < required { return false; }
    unsafe { UpdateTextureLayer(texture, layer, &image.data); }
    true
}

// Update GPU texture rectangle with new data; compatibility entry point for layer 0.
// NOTE 1: pixels data must match texture.format
// NOTE 2: pixels data must contain as many pixels as rec contains
// NOTE 3: rec must fit completely within texture's width and height
pub unsafe fn UpdateTextureRec(texture: Texture2D, rec: Rectangle, pixels: &[u8])
{
    UpdateTextureRecLayer(texture, 0, rec, pixels);
}

// Update a rectangle in one explicit layer. Layer, rectangle, format support,
// size arithmetic, and backing length are checked before any GL call.
pub unsafe fn UpdateTextureRecLayer(texture: Texture2D, layer: i32, rec: Rectangle, pixels: &[u8])
{
    if texture.id == 0 { return; }
    let Some(layout) = texture_layout(texture.width, texture.height, texture.format, 1, texture.layer) else {
        warn!("TEXTURE: Rectangle update rejected: invalid texture dimensions, format, or layer count");
        return;
    };
    if layer < 0 || layer >= texture.layer {
        warn!("TEXTURE: Rectangle update rejected: layer {} is outside 0..{}", layer, texture.layer);
        return;
    }
    let Some((x, y, width, height)) = checked_update_rectangle(rec, texture.width, texture.height) else {
        warn!("TEXTURE: Rectangle update rejected: rectangle is outside texture bounds or not integral");
        return;
    };
    let Some(required) = texture_data_size_checked(width, height, texture.format) else {
        warn!("TEXTURE: Rectangle update rejected: unsupported format or invalid size");
        return;
    };
    if pixels.len() < required {
        warn!("TEXTURE: Rectangle update rejected: pixel buffer is too short");
        return;
    }
    let _ = layout; // layout above validated the texture metadata and layer count.
    rlUpdateTextureLayer(
        texture.id,
        layer,
        x,
        y,
        width,
        height,
        texture.format,
        pixels.as_ptr() as *const c_void,
    );
}

//------------------------------------------------------------------------------------
// Texture configuration functions
//------------------------------------------------------------------------------------
// Generate GPU mipmaps for a texture
pub unsafe fn GenTextureMipmaps(texture: &mut Texture2D)
{
    // NOTE: NPOT textures support check inside function
    // On WebGL (OpenGL ES 2.0) NPOT textures support is limited
    rlGenTextureMipmaps(
        texture.id,
        texture.width,
        texture.height,
        texture.format,
        &mut texture.mipmaps,
    );
}

// Set texture scaling filter mode
pub unsafe fn SetTextureFilter(texture: Texture2D, filter: i32)
{
    if filter == TextureFilter::TEXTURE_FILTER_POINT as i32
    {
        if texture.mipmaps > 1
        {
            // RL_TEXTURE_FILTER_MIP_NEAREST - tex filter: POINT, mipmaps filter: POINT (sharp switching between mipmaps)
            rlTextureParameters(texture.id, RL_TEXTURE_MIN_FILTER as i32, RL_TEXTURE_FILTER_MIP_NEAREST as i32);

            // RL_TEXTURE_FILTER_NEAREST - tex filter: POINT (no filter), no mipmaps
            rlTextureParameters(texture.id, RL_TEXTURE_MAG_FILTER as i32, RL_TEXTURE_FILTER_NEAREST as i32);
        }
        else
        {
            // RL_TEXTURE_FILTER_NEAREST - tex filter: POINT (no filter), no mipmaps
            rlTextureParameters(texture.id, RL_TEXTURE_MIN_FILTER as i32, RL_TEXTURE_FILTER_NEAREST as i32);
            rlTextureParameters(texture.id, RL_TEXTURE_MAG_FILTER as i32, RL_TEXTURE_FILTER_NEAREST as i32);
        }
    }
    else if filter == TextureFilter::TEXTURE_FILTER_BILINEAR as i32
    {
        if texture.mipmaps > 1
        {
            // RL_TEXTURE_FILTER_LINEAR_MIP_NEAREST - tex filter: BILINEAR, mipmaps filter: POINT (sharp switching between mipmaps)
            // Alternative: RL_TEXTURE_FILTER_NEAREST_MIP_LINEAR - tex filter: POINT, mipmaps filter: BILINEAR (smooth transition between mipmaps)
            rlTextureParameters(texture.id, RL_TEXTURE_MIN_FILTER as i32, RL_TEXTURE_FILTER_LINEAR_MIP_NEAREST as i32);

            // RL_TEXTURE_FILTER_LINEAR - tex filter: BILINEAR, no mipmaps
            rlTextureParameters(texture.id, RL_TEXTURE_MAG_FILTER as i32, RL_TEXTURE_FILTER_LINEAR as i32);
        }
        else
        {
            // RL_TEXTURE_FILTER_LINEAR - tex filter: BILINEAR, no mipmaps
            rlTextureParameters(texture.id, RL_TEXTURE_MIN_FILTER as i32, RL_TEXTURE_FILTER_LINEAR as i32);
            rlTextureParameters(texture.id, RL_TEXTURE_MAG_FILTER as i32, RL_TEXTURE_FILTER_LINEAR as i32);
        }
    }
    else if filter == TextureFilter::TEXTURE_FILTER_TRILINEAR as i32
    {
        if texture.mipmaps > 1
        {
            // RL_TEXTURE_FILTER_MIP_LINEAR - tex filter: BILINEAR, mipmaps filter: BILINEAR (smooth transition between mipmaps)
            rlTextureParameters(texture.id, RL_TEXTURE_MIN_FILTER as i32, RL_TEXTURE_FILTER_MIP_LINEAR as i32);

            // RL_TEXTURE_FILTER_LINEAR - tex filter: BILINEAR, no mipmaps
            rlTextureParameters(texture.id, RL_TEXTURE_MAG_FILTER as i32, RL_TEXTURE_FILTER_LINEAR as i32);
        }
        else
        {
            warn!(
                "TEXTURE: [ID {}] No mipmaps available for TRILINEAR texture filtering",
                texture.id,
            );

            // RL_TEXTURE_FILTER_LINEAR - tex filter: BILINEAR, no mipmaps
            rlTextureParameters(texture.id, RL_TEXTURE_MIN_FILTER as i32, RL_TEXTURE_FILTER_LINEAR as i32);
            rlTextureParameters(texture.id, RL_TEXTURE_MAG_FILTER as i32, RL_TEXTURE_FILTER_LINEAR as i32);
        }
    }
    else if filter == TextureFilter::TEXTURE_FILTER_ANISOTROPIC_4X as i32
    {
        rlTextureParameters(texture.id, RL_TEXTURE_FILTER_ANISOTROPIC as i32, 4);
    }
    else if filter == TextureFilter::TEXTURE_FILTER_ANISOTROPIC_8X as i32
    {
        rlTextureParameters(texture.id, RL_TEXTURE_FILTER_ANISOTROPIC as i32, 8);
    }
    else if filter == TextureFilter::TEXTURE_FILTER_ANISOTROPIC_16X as i32
    {
        rlTextureParameters(texture.id, RL_TEXTURE_FILTER_ANISOTROPIC as i32, 16);
    }
    // default: break;
}
pub unsafe fn SetTextureWrap(texture: Texture2D, wrap: i32)
{
    if wrap == TextureWrap::TEXTURE_WRAP_REPEAT as i32
    {
        // NOTE: It only works if NPOT textures are supported, i.e. OpenGL ES 2.0 could not support it
        rlTextureParameters(texture.id, RL_TEXTURE_WRAP_S as i32, RL_TEXTURE_WRAP_REPEAT as i32);
        rlTextureParameters(texture.id, RL_TEXTURE_WRAP_T as i32, RL_TEXTURE_WRAP_REPEAT as i32);
    }
    else if wrap == TextureWrap::TEXTURE_WRAP_CLAMP as i32
    {
        rlTextureParameters(texture.id, RL_TEXTURE_WRAP_S as i32, RL_TEXTURE_WRAP_CLAMP as i32);
        rlTextureParameters(texture.id, RL_TEXTURE_WRAP_T as i32, RL_TEXTURE_WRAP_CLAMP as i32);
    }
    else if wrap == TextureWrap::TEXTURE_WRAP_MIRROR_REPEAT as i32
    {
        rlTextureParameters(texture.id, RL_TEXTURE_WRAP_S as i32, RL_TEXTURE_WRAP_MIRROR_REPEAT as i32);
        rlTextureParameters(texture.id, RL_TEXTURE_WRAP_T as i32, RL_TEXTURE_WRAP_MIRROR_REPEAT as i32);
    }
    else if wrap == TextureWrap::TEXTURE_WRAP_MIRROR_CLAMP as i32
    {
        rlTextureParameters(texture.id, RL_TEXTURE_WRAP_S as i32, RL_TEXTURE_WRAP_MIRROR_CLAMP as i32);
        rlTextureParameters(texture.id, RL_TEXTURE_WRAP_T as i32, RL_TEXTURE_WRAP_MIRROR_CLAMP as i32);
    }
    // default: break;
}

// Read back pixel data from layer 0.
pub unsafe fn LoadImageFromTexture(texture: Texture2D) -> Image
{
    LoadImageFromTextureLayer(texture, 0)
}

// Read back a selected 2D-array layer as a single 2D Image.
pub unsafe fn LoadImageFromTextureLayer(texture: Texture2D, layer: i32) -> Image
{
    let mut image = Image::default();

    if texture.id == 0 || layer < 0 || layer >= texture.layer
    {
        warn!("TEXTURE: [ID {}] Layer readback rejected: layer {} is outside 0..{}", texture.id, layer, texture.layer);
        return image;
    }

    if texture.format < (PIXELFORMAT_COMPRESSED_DXT1_RGB as i32)
    {
        image.data = rlReadTexturePixelsLayer(texture.id, layer, texture.width, texture.height, texture.format);

        if !image.is_data_null()
        {
            image.width  = texture.width;
            image.height = texture.height;
            image.format = texture.format;
            image.mipmaps = 1;

            info!("TEXTURE: [ID {}] Layer {} pixel data retrieved successfully", texture.id, layer);
        }
        else
        {
            warn!("TEXTURE: [ID {}] Failed to retrieve pixel data from layer {}", texture.id, layer);
        }
    }
    else
    {
        warn!("TEXTURE: [ID {}] Failed to retrieve compressed pixel data", texture.id);
    }

    return image;
}


// Load RGBA texture for rendering (framebuffer)
pub unsafe fn LoadRenderTexture(width: i32, height: i32) -> RenderTexture2D
{
    return LoadRenderTextureEx(width, height, PIXELFORMAT_UNCOMPRESSED_R8G8B8A8 as i32);
}

// Load texture for rendering (framebuffer), with specific format
// NOTE: Render texture is loaded by default with RGBA color attachment and depth RenderBuffer
pub unsafe fn LoadRenderTextureEx(width: i32, height: i32, format: i32) -> RenderTexture2D
{
    let mut target: RenderTexture2D = RenderTexture2D { id: 0, texture: Texture::default(), depth: Texture::default() };

    if format >= PIXELFORMAT_COMPRESSED_DXT1_RGB as i32
    {
        warn!("FBO: Render texture format not supported");
        return target;
    }

    target.id = rlLoadFramebuffer(); // Load an empty framebuffer

    if target.id > 0
    {
        rlEnableFramebuffer(target.id);

        // Create color texture (default to RGBA)
        target.texture.id = rlLoadTexture(&[], width, height, format, 1);
        target.texture.width = width;
        target.texture.height = height;
        target.texture.format = format;
        target.texture.mipmaps = 1;
        target.texture.layer = 1;

        // Create depth renderbuffer/texture
        target.depth.id = rlLoadTextureDepth(width, height, true);
        target.depth.width = width;
        target.depth.height = height;
        target.depth.format = 19;       //DEPTH_COMPONENT_24BIT?
        target.depth.mipmaps = 1;
        target.depth.layer = 1;

        // Attach color texture and depth renderbuffer/texture to FBO
        rlFramebufferAttach(target.id, target.texture.id, RL_ATTACHMENT_COLOR_CHANNEL0 as i32, RL_ATTACHMENT_TEXTURE2D as i32, 0);
        rlFramebufferAttach(target.id, target.depth.id, RL_ATTACHMENT_DEPTH as i32, RL_ATTACHMENT_RENDERBUFFER as i32, 0);

        // Check if fbo is complete with attachments (valid)
        if rlFramebufferComplete(target.id) { info!("FBO: [ID {}] Framebuffer object created successfully", target.id); }

        rlDisableFramebuffer();
    }
    else { warn!("FBO: Framebuffer object can not be created"); }

    return target;
}

#[allow(non_snake_case)]
pub fn IsTextureValid(texture: Texture2D) -> bool
{
    let mut result: bool = false;

    if (texture.id > 0) &&          // Validate OpenGL id (texture uploaded to GPU)
       (texture.width > 0) &&       // Validate texture width
       (texture.height > 0) &&      // Validate texture height
       (texture.format > 0) &&      // Validate texture pixel format
       (texture.mipmaps > 0) &&     // Validate texture mipmaps (at least 1 for basic mipmap level)
       (texture.layer > 0)          // Validate 2D array layer count
    {
        result = true;
    }

    return result;
}

// Draw a texture (layer 0 compatibility entry point)
pub fn DrawTexture(texture: &Texture, pos_x: i32, pos_y: i32, tint: Color) {
    DrawTextureArray(texture, 0, pos_x, pos_y, tint);
}

// Draw a selected 2D-array layer of a texture
pub fn DrawTextureArray(texture: &Texture, layer: i32, pos_x: i32, pos_y: i32, tint: Color) {
    DrawTextureArrayEx(texture, layer, Vector2::new(pos_x as f32, pos_y as f32), 0.0, 1.0, tint);
}

// Draw a texture with position defined as Vector2 (layer 0)
pub fn DrawTextureV(texture: &Texture, pos: Vector2,  tint: Color) {
    DrawTextureArrayV(texture, 0, pos, tint);
}

// Draw a selected 2D-array layer with position defined as Vector2
pub fn DrawTextureArrayV(texture: &Texture, layer: i32, pos: Vector2, tint: Color) {
    DrawTextureArrayEx(texture, layer, pos, 0.0, 1.0, tint);
}

// Draw a texture with rotation and scale (layer 0)
pub fn DrawTextureEx(texture: &Texture, position: Vector2, rotation: f32, scale: f32, tint: Color) {
    DrawTextureArrayEx(texture, 0, position, rotation, scale, tint);
}

// Draw a selected 2D-array layer with rotation and scale
pub fn DrawTextureArrayEx(texture: &Texture, layer: i32, position: Vector2, rotation: f32, scale: f32, tint: Color) {
    let source = Rectangle::new(0.0, 0.0, texture.width as f32, texture.height as f32);
    let dest = Rectangle::new(
        position.x,
        position.y,
        texture.width as f32 * scale,
        texture.height as f32 * scale,
    );
    let origin = Vector2::new(0.0, 0.0);
    DrawTextureArrayPro(texture, layer, source, dest, origin, rotation, tint);
}

// Draw a part of a texture (defined by a rectangle) at layer 0
pub fn DrawTextureRec(texture: &Texture, source: Rectangle, position: Vector2, tint: Color) {
    DrawTextureArrayRec(texture, 0, source, position, tint);
}

// Draw a part of one selected 2D-array layer (defined by a rectangle)
pub fn DrawTextureArrayRec(texture: &Texture, layer: i32, source: Rectangle, position: Vector2, tint: Color) {
    let dest = Rectangle::new(position.x, position.y, source.width.abs(), source.height.abs());
    let origin = Vector2::new(0.0, 0.0);
    DrawTextureArrayPro(texture, layer, source, dest, origin, 0.0, tint);
}

// Draw a part of a texture (defined by a rectangle) with 'pro' parameters; layer 0
// NOTE: origin is relative to destination rectangle size
pub fn DrawTexturePro(
    texture: &Texture,
    source: Rectangle,
    dest: Rectangle,
    origin: Vector2,
    rotation: f32,
    tint: Color,
) {
    DrawTextureArrayPro(texture, 0, source, dest, origin, rotation, tint);
}

// Draw a part of one selected 2D-array layer with 'pro' parameters. This is
// the single quad-emitting implementation for all layer-aware draw variants.
// NOTE: origin is relative to destination rectangle size
pub fn DrawTextureArrayPro(
    texture: &Texture,
    layer: i32,
    source: Rectangle,
    dest: Rectangle,
    origin: Vector2,
    rotation: f32,
    tint: Color,
) {
    if texture.id == 0 {
        return;
    }

    let layer = layer as f32;
    let width = texture.width as f32;
    let height = texture.height as f32;

    let mut flip_x = false;
    let mut flip_y = false;
    let mut src = source;

    if source.width < 0.0 {
        flip_x = true;
        src.width *= -1.0;
    }
    if source.height < 0.0 {
        flip_y = true;
        src.height *= -1.0;
    }

    let mut top_left = Vector2::new(0.0, 0.0);
    let mut top_right = Vector2::new(0.0, 0.0);
    let mut bottom_left = Vector2::new(0.0, 0.0);
    let mut bottom_right = Vector2::new(0.0, 0.0);

    if rotation == 0.0 {
        let x = dest.x - origin.x;
        let y = dest.y - origin.y;
        top_left = Vector2::new(x, y);
        top_right = Vector2::new(x + dest.width, y);
        bottom_left = Vector2::new(x, y + dest.height);
        bottom_right = Vector2::new(x + dest.width, y + dest.height);
    } else {
        let sin = (rotation * crate::math::DEG2RAD).sin();
        let cos = (rotation * crate::math::DEG2RAD).cos();

        let dx = -origin.x;
        let dy = -origin.y;

        top_left.x = dest.x + dx * cos - dy * sin;
        top_left.y = dest.y + dx * sin + dy * cos;

        top_right.x = dest.x + (dx + dest.width) * cos - dy * sin;
        top_right.y = dest.y + (dx + dest.width) * sin + dy * cos;

        bottom_left.x = dest.x + dx * cos - (dy + dest.height) * sin;
        bottom_left.y = dest.y + dx * sin + (dy + dest.height) * cos;

        bottom_right.x = dest.x + (dx + dest.width) * cos - (dy + dest.height) * sin;
        bottom_right.y = dest.y + (dx + dest.width) * sin + (dy + dest.height) * cos;
    }

    unsafe {
        rlSetTexture(texture.id);
        rlBegin(RL_QUADS);
        rlColor4ub(tint.r, tint.g, tint.b, tint.a);

        // Bottom-left corner
        rlTexCoord3f(
            if flip_x { (src.x + src.width) / width } else { src.x / width },
            if flip_y { src.y / height } else { (src.y + src.height) / height },
            layer,
        );
        rlVertex2f(bottom_left.x, bottom_left.y);

        // Bottom-right corner
        rlTexCoord3f(
            if flip_x { src.x / width } else { (src.x + src.width) / width },
            if flip_y { src.y / height } else { (src.y + src.height) / height },
            layer,
        );
        rlVertex2f(bottom_right.x, bottom_right.y);

        // Top-right corner
        rlTexCoord3f(
            if flip_x { src.x / width } else { (src.x + src.width) / width },
            if flip_y { (src.y + src.height) / height } else { src.y / height },
            layer,
        );
        rlVertex2f(top_right.x, top_right.y);

        // Top-left corner
        rlTexCoord3f(
            if flip_x { (src.x + src.width) / width } else { src.x / width },
            if flip_y { (src.y + src.height) / height } else { src.y / height },
            layer,
        );
        rlVertex2f(top_left.x, top_left.y);

        rlEnd();
        rlSetTexture(0);
    }
}

pub unsafe fn DrawTextureNPatch(
    texture: &Texture,
    n_patch_info: NPatchInfo,
    dest: Rectangle,
    origin: Vector2,
    rotation: f32,
    tint: Color,
) {
    if texture.id > 0 {
        let width = texture.width as f32;
        let height = texture.height as f32;

        let mut patch_width = if dest.width <= 0.0 { 0.0 } else { dest.width };
        let mut patch_height = if dest.height <= 0.0 { 0.0 } else { dest.height };

        let mut source = n_patch_info.source;
        if source.width < 0.0 {
            source.x -= source.width;
        }
        if source.height < 0.0 {
            source.y -= source.height;
        }

        if n_patch_info.layout == NPatchLayout::ThreePatchHorizontal as i32 {
            patch_height = source.height;
        }
        if n_patch_info.layout == NPatchLayout::ThreePatchVertical as i32 {
            patch_width = source.width;
        }

        let mut draw_center = true;
        let mut draw_middle = true;
        let mut left_border = n_patch_info.left as f32;
        let mut top_border = n_patch_info.top as f32;
        let mut right_border = n_patch_info.right as f32;
        let mut bottom_border = n_patch_info.bottom as f32;

        // Adjust lateral border widths
        if patch_width <= (left_border + right_border)
            && n_patch_info.layout != NPatchLayout::ThreePatchVertical as i32
        {
            draw_center = false;
            left_border = (left_border / (left_border + right_border)) * patch_width;
            right_border = patch_width - left_border;
        }

        // Adjust lateral border heights
        if patch_height <= (top_border + bottom_border)
            && n_patch_info.layout != NPatchLayout::ThreePatchHorizontal as i32
        {
            draw_middle = false;
            top_border = (top_border / (top_border + bottom_border)) * patch_height;
            bottom_border = patch_height - top_border;
        }

        let vert_a = Vector2::new(0.0, 0.0);
        let vert_b = Vector2::new(left_border, top_border);
        let vert_c = Vector2::new(patch_width - right_border, patch_height - bottom_border);
        let vert_d = Vector2::new(patch_width, patch_height);

        let coord_a = Vector2::new(source.x / width, source.y / height);
        let coord_b = Vector2::new((source.x + left_border) / width, (source.y + top_border) / height);
        let coord_c = Vector2::new(
            (source.x + source.width - right_border) / width,
            (source.y + source.height - bottom_border) / height,
        );
        let coord_d = Vector2::new((source.x + source.width) / width, (source.y + source.height) / height);

        rlSetTexture(texture.id);
        rlPushMatrix();
        rlTranslatef(dest.x, dest.y, 0.0);
        rlRotatef(rotation, 0.0, 0.0, 1.0);
        rlTranslatef(-origin.x, -origin.y, 0.0);

        rlBegin(RL_QUADS);
        rlColor4ub(tint.r, tint.g, tint.b, tint.a);
        rlNormal3f(0.0, 0.0, 1.0);               // Normal vector pointing towards viewer

        if n_patch_info.layout == NPatchLayout::NinePatch as i32 {
            // TOP-LEFT QUAD
            rlTexCoord2f(coord_a.x, coord_b.y); rlVertex2f(vert_a.x, vert_b.y);
            rlTexCoord2f(coord_b.x, coord_b.y); rlVertex2f(vert_b.x, vert_b.y);
            rlTexCoord2f(coord_b.x, coord_a.y); rlVertex2f(vert_b.x, vert_a.y);
            rlTexCoord2f(coord_a.x, coord_a.y); rlVertex2f(vert_a.x, vert_a.y);

            if draw_center {
                // TOP-CENTER QUAD
                rlTexCoord2f(coord_b.x, coord_b.y); rlVertex2f(vert_b.x, vert_b.y);
                rlTexCoord2f(coord_c.x, coord_b.y); rlVertex2f(vert_c.x, vert_b.y);
                rlTexCoord2f(coord_c.x, coord_a.y); rlVertex2f(vert_c.x, vert_a.y);
                rlTexCoord2f(coord_b.x, coord_a.y); rlVertex2f(vert_b.x, vert_a.y);
            }

            // TOP-RIGHT QUAD
            rlTexCoord2f(coord_c.x, coord_b.y); rlVertex2f(vert_c.x, vert_b.y);
            rlTexCoord2f(coord_d.x, coord_b.y); rlVertex2f(vert_d.x, vert_b.y);
            rlTexCoord2f(coord_d.x, coord_a.y); rlVertex2f(vert_d.x, vert_a.y);
            rlTexCoord2f(coord_c.x, coord_a.y); rlVertex2f(vert_c.x, vert_a.y);

            if draw_middle {
                // MIDDLE-LEFT QUAD
                rlTexCoord2f(coord_a.x, coord_c.y); rlVertex2f(vert_a.x, vert_c.y);
                rlTexCoord2f(coord_b.x, coord_c.y); rlVertex2f(vert_b.x, vert_c.y);
                rlTexCoord2f(coord_b.x, coord_b.y); rlVertex2f(vert_b.x, vert_b.y);
                rlTexCoord2f(coord_a.x, coord_b.y); rlVertex2f(vert_a.x, vert_b.y);

                if draw_center {
                    // MIDDLE-CENTER QUAD
                    rlTexCoord2f(coord_b.x, coord_c.y); rlVertex2f(vert_b.x, vert_c.y);
                    rlTexCoord2f(coord_c.x, coord_c.y); rlVertex2f(vert_c.x, vert_c.y);
                    rlTexCoord2f(coord_c.x, coord_b.y); rlVertex2f(vert_c.x, vert_b.y);
                    rlTexCoord2f(coord_b.x, coord_b.y); rlVertex2f(vert_b.x, vert_b.y);
                }

                // MIDDLE-RIGHT QUAD
                rlTexCoord2f(coord_c.x, coord_c.y); rlVertex2f(vert_c.x, vert_c.y);
                rlTexCoord2f(coord_d.x, coord_c.y); rlVertex2f(vert_d.x, vert_c.y);
                rlTexCoord2f(coord_d.x, coord_b.y); rlVertex2f(vert_d.x, vert_b.y);
                rlTexCoord2f(coord_c.x, coord_b.y); rlVertex2f(vert_c.x, vert_b.y);
            }

            // BOTTOM-LEFT QUAD
            rlTexCoord2f(coord_a.x, coord_d.y); rlVertex2f(vert_a.x, vert_d.y);
            rlTexCoord2f(coord_b.x, coord_d.y); rlVertex2f(vert_b.x, vert_d.y);
            rlTexCoord2f(coord_b.x, coord_c.y); rlVertex2f(vert_b.x, vert_c.y);
            rlTexCoord2f(coord_a.x, coord_c.y); rlVertex2f(vert_a.x, vert_c.y);

            if draw_center {
                // BOTTOM-CENTER QUAD
                rlTexCoord2f(coord_b.x, coord_d.y); rlVertex2f(vert_b.x, vert_d.y);
                rlTexCoord2f(coord_c.x, coord_d.y); rlVertex2f(vert_c.x, vert_d.y);
                rlTexCoord2f(coord_c.x, coord_c.y); rlVertex2f(vert_c.x, vert_c.y);
                rlTexCoord2f(coord_b.x, coord_c.y); rlVertex2f(vert_b.x, vert_c.y);
            }

            // BOTTOM-RIGHT QUAD
            rlTexCoord2f(coord_c.x, coord_d.y); rlVertex2f(vert_c.x, vert_d.y);
            rlTexCoord2f(coord_d.x, coord_d.y); rlVertex2f(vert_d.x, vert_d.y);
            rlTexCoord2f(coord_d.x, coord_c.y); rlVertex2f(vert_d.x, vert_c.y);
            rlTexCoord2f(coord_c.x, coord_c.y); rlVertex2f(vert_c.x, vert_c.y);
        } else if n_patch_info.layout == NPatchLayout::ThreePatchVertical as i32 {
            // TOP QUAD
            rlTexCoord2f(coord_a.x, coord_b.y); rlVertex2f(vert_a.x, vert_b.y);
            rlTexCoord2f(coord_d.x, coord_b.y); rlVertex2f(vert_d.x, vert_b.y);
            rlTexCoord2f(coord_d.x, coord_a.y); rlVertex2f(vert_d.x, vert_a.y);
            rlTexCoord2f(coord_a.x, coord_a.y); rlVertex2f(vert_a.x, vert_a.y);

            if draw_center {
                // MIDDLE QUAD
                rlTexCoord2f(coord_a.x, coord_c.y); rlVertex2f(vert_a.x, vert_c.y);
                rlTexCoord2f(coord_d.x, coord_c.y); rlVertex2f(vert_d.x, vert_c.y);
                rlTexCoord2f(coord_d.x, coord_b.y); rlVertex2f(vert_d.x, vert_b.y);
                rlTexCoord2f(coord_a.x, coord_b.y); rlVertex2f(vert_a.x, vert_b.y);
            }

            // BOTTOM QUAD
            rlTexCoord2f(coord_a.x, coord_d.y); rlVertex2f(vert_a.x, vert_d.y);
            rlTexCoord2f(coord_d.x, coord_d.y); rlVertex2f(vert_d.x, vert_d.y);
            rlTexCoord2f(coord_d.x, coord_c.y); rlVertex2f(vert_d.x, vert_c.y);
            rlTexCoord2f(coord_a.x, coord_c.y); rlVertex2f(vert_a.x, vert_c.y);
        } else if n_patch_info.layout == NPatchLayout::ThreePatchHorizontal as i32 {
            // LEFT QUAD
            rlTexCoord2f(coord_a.x, coord_d.y); rlVertex2f(vert_a.x, vert_d.y);
            rlTexCoord2f(coord_b.x, coord_d.y); rlVertex2f(vert_b.x, vert_d.y);
            rlTexCoord2f(coord_b.x, coord_a.y); rlVertex2f(vert_b.x, vert_a.y);
            rlTexCoord2f(coord_a.x, coord_a.y); rlVertex2f(vert_a.x, vert_a.y);

            if draw_center {
                // CENTER QUAD
                rlTexCoord2f(coord_b.x, coord_d.y); rlVertex2f(vert_b.x, vert_d.y);
                rlTexCoord2f(coord_c.x, coord_d.y); rlVertex2f(vert_c.x, vert_d.y);
                rlTexCoord2f(coord_c.x, coord_a.y); rlVertex2f(vert_c.x, vert_a.y);
                rlTexCoord2f(coord_b.x, coord_a.y); rlVertex2f(vert_b.x, vert_a.y);
            }

            // RIGHT QUAD
            rlTexCoord2f(coord_c.x, coord_d.y); rlVertex2f(vert_c.x, vert_d.y);
            rlTexCoord2f(coord_d.x, coord_d.y); rlVertex2f(vert_d.x, vert_d.y);
            rlTexCoord2f(coord_d.x, coord_a.y); rlVertex2f(vert_d.x, vert_a.y);
            rlTexCoord2f(coord_c.x, coord_a.y); rlVertex2f(vert_c.x, vert_a.y);
        }

        rlEnd();
        rlPopMatrix();
        rlSetTexture(0);
    }
}

// Get color with alpha applied, alpha goes from 0.0 to 1.0
pub fn Fade(color: Color, alpha: f32) -> Color {
    let mut result = color;

    // Clamp alpha between 0.0 and 1.0
    let alpha = alpha.clamp(0.0, 1.0);

    result.a = (255.0 * alpha) as u8;

    result
}

pub static mut MISSING_TEXTURE: Texture = Texture { id: 0, width: 0, height: 0, mipmaps: 1, format: 0, layer: 1 };
/// Creates a 32x32 magenta/black checkerboard fallback texture through the normal
/// one-layer 2D-array texture path and records complete array metadata.
/// 
/// # Safety
/// Calls unsafe OpenGL FFI functions. An active OpenGL context must be bound on the calling thread.
pub unsafe fn init_missing_texture() {
    let magenta: [u8; 4] = [255, 0, 255, 255];
    let black: [u8; 4]   = [0, 0, 0, 255];

    // 32x32 fallback: a two-by-two checker of 16-pixel blocks (the original
    // 2x2 checker scaled up so it is clearly visible when used as a fallback).
    let mut pixels = [0u8; 32 * 32 * 4];
    for y in 0..32usize {
        for x in 0..32usize {
            let color = if ((x / 16) + (y / 16)) % 2 == 0 { magenta } else { black };
            let index = (y * 32 + x) * 4;
            pixels[index..index + 4].copy_from_slice(&color);
        }
    }

    let format = PixelFormat::PIXELFORMAT_UNCOMPRESSED_R8G8B8A8 as i32;
    let texture_id = rlLoadTexture(&pixels, 32, 32, format, 1);
    MISSING_TEXTURE = Texture { id: texture_id, width: 32, height: 32, format, mipmaps: 1, layer: 1 };
}

#[cfg(test)]
mod texture_array_constructor_tests {
    use super::*;

    fn image_with_mip_bytes(width: i32, height: i32, mipmaps: i32, base_byte: u8) -> Image {
        let layout = texture_layout(width, height, PIXELFORMAT_UNCOMPRESSED_R8G8B8A8 as i32, mipmaps, 1).unwrap();
        let mut data = vec![0u8; layout.layer_size];
        for mip in 0..mipmaps {
            let offset = layout.image_mip_offset(mip).unwrap();
            let size = layout.mip_size(mip).unwrap();
            data[offset..offset + size].fill(base_byte + mip as u8);
        }
        Image { data, width, height, mipmaps, format: PIXELFORMAT_UNCOMPRESSED_R8G8B8A8 as i32 }
    }

    #[test]
    fn interleaves_layer_mips_into_mip_major_array_data() {
        let layers = [
            image_with_mip_bytes(4, 4, 2, 10),
            image_with_mip_bytes(4, 4, 2, 20),
            image_with_mip_bytes(4, 4, 2, 30),
        ];
        let layout = texture_layout(4, 4, PIXELFORMAT_UNCOMPRESSED_R8G8B8A8 as i32, 2, 3).unwrap();
        let interleaved = InterleaveTextureArrayData(&layers, &layout).unwrap();
        assert_eq!(interleaved.len(), layout.total_size);

        // Mip 0 holds all three layers (64 bytes each), then mip 1 holds all three (16 bytes each).
        assert!(interleaved[0..64].iter().all(|&b| b == 10));
        assert!(interleaved[64..128].iter().all(|&b| b == 20));
        assert!(interleaved[128..192].iter().all(|&b| b == 30));
        assert!(interleaved[192..208].iter().all(|&b| b == 11));
        assert!(interleaved[208..224].iter().all(|&b| b == 21));
        assert!(interleaved[224..240].iter().all(|&b| b == 31));
    }

    #[test]
    fn invalid_array_image_sets_return_an_invalid_texture_without_gl() {
        let valid = image_with_mip_bytes(4, 4, 2, 10);
        let mut short = valid.clone();
        short.data.pop();
        let mut wrong_format = valid.clone();
        wrong_format.format = PIXELFORMAT_UNCOMPRESSED_R8G8B8 as i32;
        let mut wrong_mips = valid.clone();
        wrong_mips.mipmaps = 1;

        assert_eq!(LoadTextureArrayFromImages(&[]).id, 0);
        assert_eq!(LoadTextureArrayFromImages(&[valid.clone(), short]).id, 0);
        assert_eq!(LoadTextureArrayFromImages(&[valid.clone(), wrong_format]).id, 0);
        assert_eq!(LoadTextureArrayFromImages(&[valid.clone(), wrong_mips]).id, 0);
    }

    #[test]
    fn empty_array_allocation_validates_layout_without_gl() {
        let rgba = PIXELFORMAT_UNCOMPRESSED_R8G8B8A8 as i32;
        for (width, height, format, mipmaps, layers) in [
            (0, 4, rgba, 1, 2),
            (4, -1, rgba, 1, 2),
            (4, 4, 0, 1, 2),
            (4, 4, 999, 1, 2),
            (4, 4, rgba, 0, 2),
            (4, 4, rgba, 4, 2),
            (4, 4, rgba, 1, 0),
            (4, 4, rgba, 1, -1),
        ] {
            assert_eq!(
                LoadTextureArray(width, height, format, mipmaps, layers).id,
                0,
                "{width}x{height} format {format}, {mipmaps} mips, {layers} layers"
            );
        }

        // A valid layout without a GL context returns an invalid texture.
        let texture = LoadTextureArray(4, 4, rgba, 2, 3);
        assert_eq!(texture.id, 0);
        assert_eq!((texture.width, texture.height, texture.mipmaps, texture.layer), (4, 4, 2, 3));
    }
}
