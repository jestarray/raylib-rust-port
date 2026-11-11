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
use crate::rlgl::{RL_QUADS, RL_TEXTURE_FILTER_ANISOTROPIC, RL_TEXTURE_FILTER_LINEAR, RL_TEXTURE_FILTER_LINEAR_MIP_NEAREST, RL_TEXTURE_FILTER_MIP_LINEAR, RL_TEXTURE_FILTER_MIP_NEAREST, RL_TEXTURE_FILTER_NEAREST, RL_TEXTURE_MAG_FILTER, RL_TEXTURE_MIN_FILTER, RL_TEXTURE_WRAP_CLAMP, RL_TEXTURE_WRAP_MIRROR_CLAMP, RL_TEXTURE_WRAP_MIRROR_REPEAT, RL_TEXTURE_WRAP_REPEAT, RL_TEXTURE_WRAP_S, RL_TEXTURE_WRAP_T, rlBegin, rlColor4ub, rlDisableFramebuffer, rlEnableFramebuffer, rlEnd, rlFramebufferAttach, rlFramebufferComplete, rlLoadFramebuffer, rlLoadTexture, rlLoadTextureDepth, rlPopMatrix, rlPushMatrix, rlReadTexturePixels, rlRotatef, rlSetTexture, rlTranslatef, rlUnloadTexture, rlUpdateTexture, rlVertex2f};
use crate::types::{RenderTexture2D, TextureFilter, TextureWrap, TextureKind};
use crate::rlgl::{self, rlSetTextureArray, rlTexCoord3f};
use crate::types::{Color, Image, NPatchInfo, NPatchLayout, PixelFormat, Rectangle, Texture, Texture2D, Vector2};
use std::path::Path;
use image::ImageReader;
use log::{info, warn};
use crate::types::PixelFormat::*;

#[allow(non_snake_case)]
pub fn GetPixelDataSize(width: i32, height: i32, format: i32) -> i32
{
    let mut dataSize = 0;       // Size in bytes
    let mut bpp = 0;            // Bits per pixel

    match format
    {
        f if f == PIXELFORMAT_UNCOMPRESSED_GRAYSCALE as i32 => bpp = 8,
        f if f == PIXELFORMAT_UNCOMPRESSED_GRAY_ALPHA as i32 ||
             f == PIXELFORMAT_UNCOMPRESSED_R5G6B5 as i32 ||
             f == PIXELFORMAT_UNCOMPRESSED_R5G5B5A1 as i32 ||
             f == PIXELFORMAT_UNCOMPRESSED_R4G4B4A4 as i32 => bpp = 16,
        f if f == PIXELFORMAT_UNCOMPRESSED_R8G8B8A8 as i32 => bpp = 32,
        f if f == PIXELFORMAT_UNCOMPRESSED_R8G8B8 as i32 => bpp = 24,
        f if f == PIXELFORMAT_UNCOMPRESSED_R32 as i32 => bpp = 32,
        f if f == PIXELFORMAT_UNCOMPRESSED_R32G32B32 as i32 => bpp = 32*3,
        f if f == PIXELFORMAT_UNCOMPRESSED_R32G32B32A32 as i32 => bpp = 32*4,
        f if f == PIXELFORMAT_UNCOMPRESSED_R16 as i32 => bpp = 16,
        f if f == PIXELFORMAT_UNCOMPRESSED_R16G16B16 as i32 => bpp = 16*3,
        f if f == PIXELFORMAT_UNCOMPRESSED_R16G16B16A16 as i32 => bpp = 16*4,
        f if f == PIXELFORMAT_COMPRESSED_DXT1_RGB as i32 ||
             f == PIXELFORMAT_COMPRESSED_DXT1_RGBA as i32 ||
             f == PIXELFORMAT_COMPRESSED_ETC1_RGB as i32 ||
             f == PIXELFORMAT_COMPRESSED_ETC2_RGB as i32 ||
             f == PIXELFORMAT_COMPRESSED_PVRT_RGB as i32 ||
             f == PIXELFORMAT_COMPRESSED_PVRT_RGBA as i32 => bpp = 4,
        f if f == PIXELFORMAT_COMPRESSED_DXT3_RGBA as i32 ||
             f == PIXELFORMAT_COMPRESSED_DXT5_RGBA as i32 ||
             f == PIXELFORMAT_COMPRESSED_ETC2_EAC_RGBA as i32 ||
             f == PIXELFORMAT_COMPRESSED_ASTC_4x4_RGBA as i32 => bpp = 8,
        f if f == PIXELFORMAT_COMPRESSED_ASTC_8x8_RGBA as i32 => bpp = 2,
        _ => {}
    }

    let dataSizeBytes = (width as u64).wrapping_mul(height as u64).wrapping_mul(bpp as u64) >> 3;  // Get size in bytes (dividing by 8)

    if dataSizeBytes < i32::MAX as u64
    {
        dataSize = dataSizeBytes as i32;

        // Most compressed formats works on 4x4 blocks,
        // if texture is smaller, minimum dataSize is 8 or 16
        if (width < 4) && (height < 4)
        {
            if (format >= PIXELFORMAT_COMPRESSED_DXT1_RGB as i32) && (format < PIXELFORMAT_COMPRESSED_DXT3_RGBA as i32) { dataSize = 8; }
            else if (format >= PIXELFORMAT_COMPRESSED_DXT3_RGBA as i32) && (format < PIXELFORMAT_COMPRESSED_ASTC_8x8_RGBA as i32) { dataSize = 16; }
        }
    }

    // NOTE: In case required image data larger than 2GB, no memory allocated at all (NULL)
    if dataSize == 0 { eprintln!("Requested image size is larger than 2GB, it can not be allocated"); }

    return dataSize;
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

    // Security check to avoid program crash
    if !IsImageValid(image) { return result; }

    if (image.format < PIXELFORMAT_COMPRESSED_DXT1_RGB as i32)
    {
        // Basic rectangle validation: size smaller than image size
        if ((rec.x >= 0.0) && (rec.y >= 0.0) && (rec.width > 0.0) && (rec.height > 0.0) &&
            [rec.x, rec.y, rec.width, rec.height].iter().all(|v| v.is_finite() && v.fract() == 0.0) &&
            (rec.x as f64 + rec.width as f64 <= image.width as f64) &&
            (rec.y as f64 + rec.height as f64 <= image.height as f64))
        {
            let bytesPerPixel = GetPixelDataSize(1, 1, image.format) as usize;

            result.width = rec.width as i32;
            result.height = rec.height as i32;
            result.data = vec![0; rlgl::texture_level_size(result.width, result.height, image.format).unwrap()];
            result.format = image.format;
            result.mipmaps = 1;

            for y in 0..rec.height as i32
            {
                unsafe {
                    let src = &image.data[((y as usize + rec.y as usize)*image.width as usize + rec.x as usize)*bytesPerPixel];
                    let res = &mut result.data[y as usize*rec.width as usize*bytesPerPixel];
                    std::ptr::copy_nonoverlapping(
                        src,
                        res,
                        rec.width as i32 as usize*bytesPerPixel);
                }
            }
        }
        else { warn!("IMAGE: ImageToImage(), rectangle provided not valid"); }
    }
    else { warn!("IMAGE: Image manipulation not supported for compressed formats"); }

    return result;
}

/// Copy an uncompressed image into RGBA colors. Drop the vector to release it.
/// Invalid dimensions, null data, and unsupported formats return an empty vector.
///
#[allow(clippy::chunks_exact_to_as_chunks)]
pub fn LoadImageColors(image: &Image) -> Vec<Color> {
    if !IsImageValid(image) {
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

// Check if an image is ready
pub fn IsImageValid(image: &Image) -> bool
{
    rlgl::texture_mip_chain_size(image.width, image.height, image.format, image.mipmaps)
        .is_some_and(|required| image.data.len() >= required)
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
    if !IsImageValid(image) {
        warn!("IMAGE: Data is not valid to load texture");
        let width = if image.width > 0 { image.width } else { unsafe { MISSING_TEXTURE.width } };
        let height = if image.height > 0 { image.height } else { unsafe { MISSING_TEXTURE.height } };
        return unsafe { Texture { kind: TextureKind::Texture2D, id: MISSING_TEXTURE.id, width, height, mipmaps: 1, format: 7 } };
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
            kind: TextureKind::Texture2D,
            id,
            width: image.width,
            height: image.height,
            mipmaps: image.mipmaps,
            format: image.format,
        }
    }
}

pub fn UnloadTexture(texture: &mut Texture) {
    unsafe {
        rlUnloadTexture(texture.id);
        texture.id = 0;
    }
}

// Check if render texture is valid (loaded in GPU)
pub fn IsRenderTextureValid(target: RenderTexture2D) -> bool
{
    let mut result = false;

    if ((target.id > 0) &&                  // Validate OpenGL id (loaded on GPU)
        (target.depth.id > 0 && target.depth.width > 0 && target.depth.height > 0 &&
            target.depth.format > 0 && target.depth.mipmaps > 0 &&
            target.depth.kind == TextureKind::Texture2D) && // Explicit depth renderbuffer metadata
        target.texture.kind == TextureKind::Texture2D &&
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
// NOTE 2: pixels data must contain at least as many pixels as texture
pub unsafe fn UpdateTexture(texture: Texture2D, pixels: &[u8])
{
    UpdateTextureRec(texture, Rectangle::new(0.0, 0.0, texture.width as f32, texture.height as f32), pixels);
}

// Validate at the implementation boundary shared by every safe update method.
fn TextureUpdateValid(texture: Texture, layer: Option<i32>, rec: Rectangle, pixels: &[u8]) -> bool
{
    if !TextureDrawValid(&texture, layer) || texture.format >= PIXELFORMAT_COMPRESSED_DXT1_RGB as i32 {
        return false;
    }
    let coords = [rec.x, rec.y, rec.width, rec.height];
    if coords.iter().any(|v| !v.is_finite() || v.fract() != 0.0)
        || rec.x < 0.0 || rec.y < 0.0 || rec.width <= 0.0 || rec.height <= 0.0
        || rec.x as f64 + rec.width as f64 > texture.width as f64
        || rec.y as f64 + rec.height as f64 > texture.height as f64 {
        return false;
    }
    rlgl::texture_mip_chain_size(rec.width as i32, rec.height as i32, texture.format, 1)
        .is_some_and(|required| pixels.len() >= required)
}

pub unsafe fn UpdateTextureRec(texture: Texture2D, rec: Rectangle, pixels: &[u8])
{
    if !TextureUpdateValid(texture, None, rec, pixels) {
        warn!("TEXTURE: Invalid 2D texture update");
        return;
    }
    rlUpdateTexture(texture.id, rec.x as i32, rec.y as i32, rec.width as i32, rec.height as i32,
        texture.format, pixels.as_ptr().cast());
}

pub unsafe fn UpdateTextureLayer(texture: Texture, layer: i32, pixels: &[u8])
{
    UpdateTextureLayerRec(texture, layer, Rectangle::new(0.0, 0.0, texture.width as f32, texture.height as f32), pixels);
}

pub unsafe fn UpdateTextureLayerRec(texture: Texture, layer: i32, rec: Rectangle, pixels: &[u8])
{
    if !TextureUpdateValid(texture, Some(layer), rec, pixels) {
        warn!("TEXTURE: Invalid array texture update");
        return;
    }
    rlgl::rlUpdateTextureArray(texture.id, layer, rec.x as i32, rec.y as i32, rec.width as i32,
        rec.height as i32, texture.format, pixels.as_ptr().cast());
}

//------------------------------------------------------------------------------------
// Texture configuration functions
//------------------------------------------------------------------------------------
// Generate GPU mipmaps for a texture
pub unsafe fn GenTextureMipmaps(texture: &mut Texture2D)
{
    if !IsTextureValid(*texture) { return; }
    // NOTE: NPOT textures support check inside function
    // On WebGL (OpenGL ES 2.0) NPOT textures support is limited
    rlgl::rlGenTextureMipmapsTarget(
        TextureTarget(*texture), texture.id,
        texture.width,
        texture.height,
        texture.format,
        &mut texture.mipmaps,
    );
}

// Set texture scaling filter mode
pub unsafe fn SetTextureFilter(texture: Texture2D, filter: i32)
{
    if !IsTextureValid(texture) { return; }
    if filter == TextureFilter::TEXTURE_FILTER_POINT as i32
    {
        if texture.mipmaps > 1
        {
            // RL_TEXTURE_FILTER_MIP_NEAREST - tex filter: POINT, mipmaps filter: POINT (sharp switching between mipmaps)
            rlgl::rlTextureParametersTarget(TextureTarget(texture), texture.id, RL_TEXTURE_MIN_FILTER as i32, RL_TEXTURE_FILTER_MIP_NEAREST as i32);

            // RL_TEXTURE_FILTER_NEAREST - tex filter: POINT (no filter), no mipmaps
            rlgl::rlTextureParametersTarget(TextureTarget(texture), texture.id, RL_TEXTURE_MAG_FILTER as i32, RL_TEXTURE_FILTER_NEAREST as i32);
        }
        else
        {
            // RL_TEXTURE_FILTER_NEAREST - tex filter: POINT (no filter), no mipmaps
            rlgl::rlTextureParametersTarget(TextureTarget(texture), texture.id, RL_TEXTURE_MIN_FILTER as i32, RL_TEXTURE_FILTER_NEAREST as i32);
            rlgl::rlTextureParametersTarget(TextureTarget(texture), texture.id, RL_TEXTURE_MAG_FILTER as i32, RL_TEXTURE_FILTER_NEAREST as i32);
        }
    }
    else if filter == TextureFilter::TEXTURE_FILTER_BILINEAR as i32
    {
        if texture.mipmaps > 1
        {
            // RL_TEXTURE_FILTER_LINEAR_MIP_NEAREST - tex filter: BILINEAR, mipmaps filter: POINT (sharp switching between mipmaps)
            // Alternative: RL_TEXTURE_FILTER_NEAREST_MIP_LINEAR - tex filter: POINT, mipmaps filter: BILINEAR (smooth transition between mipmaps)
            rlgl::rlTextureParametersTarget(TextureTarget(texture), texture.id, RL_TEXTURE_MIN_FILTER as i32, RL_TEXTURE_FILTER_LINEAR_MIP_NEAREST as i32);

            // RL_TEXTURE_FILTER_LINEAR - tex filter: BILINEAR, no mipmaps
            rlgl::rlTextureParametersTarget(TextureTarget(texture), texture.id, RL_TEXTURE_MAG_FILTER as i32, RL_TEXTURE_FILTER_LINEAR as i32);
        }
        else
        {
            // RL_TEXTURE_FILTER_LINEAR - tex filter: BILINEAR, no mipmaps
            rlgl::rlTextureParametersTarget(TextureTarget(texture), texture.id, RL_TEXTURE_MIN_FILTER as i32, RL_TEXTURE_FILTER_LINEAR as i32);
            rlgl::rlTextureParametersTarget(TextureTarget(texture), texture.id, RL_TEXTURE_MAG_FILTER as i32, RL_TEXTURE_FILTER_LINEAR as i32);
        }
    }
    else if filter == TextureFilter::TEXTURE_FILTER_TRILINEAR as i32
    {
        if texture.mipmaps > 1
        {
            // RL_TEXTURE_FILTER_MIP_LINEAR - tex filter: BILINEAR, mipmaps filter: BILINEAR (smooth transition between mipmaps)
            rlgl::rlTextureParametersTarget(TextureTarget(texture), texture.id, RL_TEXTURE_MIN_FILTER as i32, RL_TEXTURE_FILTER_MIP_LINEAR as i32);

            // RL_TEXTURE_FILTER_LINEAR - tex filter: BILINEAR, no mipmaps
            rlgl::rlTextureParametersTarget(TextureTarget(texture), texture.id, RL_TEXTURE_MAG_FILTER as i32, RL_TEXTURE_FILTER_LINEAR as i32);
        }
        else
        {
            warn!(
                "TEXTURE: [ID {}] No mipmaps available for TRILINEAR texture filtering",
                texture.id,
            );

            // RL_TEXTURE_FILTER_LINEAR - tex filter: BILINEAR, no mipmaps
            rlgl::rlTextureParametersTarget(TextureTarget(texture), texture.id, RL_TEXTURE_MIN_FILTER as i32, RL_TEXTURE_FILTER_LINEAR as i32);
            rlgl::rlTextureParametersTarget(TextureTarget(texture), texture.id, RL_TEXTURE_MAG_FILTER as i32, RL_TEXTURE_FILTER_LINEAR as i32);
        }
    }
    else if filter == TextureFilter::TEXTURE_FILTER_ANISOTROPIC_4X as i32
    {
        rlgl::rlTextureParametersTarget(TextureTarget(texture), texture.id, RL_TEXTURE_FILTER_ANISOTROPIC as i32, 4);
    }
    else if filter == TextureFilter::TEXTURE_FILTER_ANISOTROPIC_8X as i32
    {
        rlgl::rlTextureParametersTarget(TextureTarget(texture), texture.id, RL_TEXTURE_FILTER_ANISOTROPIC as i32, 8);
    }
    else if filter == TextureFilter::TEXTURE_FILTER_ANISOTROPIC_16X as i32
    {
        rlgl::rlTextureParametersTarget(TextureTarget(texture), texture.id, RL_TEXTURE_FILTER_ANISOTROPIC as i32, 16);
    }
    // default: break;
}
pub unsafe fn SetTextureWrap(texture: Texture2D, wrap: i32)
{
    if !IsTextureValid(texture) { return; }
    if wrap == TextureWrap::TEXTURE_WRAP_REPEAT as i32
    {
        // NOTE: It only works if NPOT textures are supported, i.e. OpenGL ES 2.0 could not support it
        rlgl::rlTextureParametersTarget(TextureTarget(texture), texture.id, RL_TEXTURE_WRAP_S as i32, RL_TEXTURE_WRAP_REPEAT as i32);
        rlgl::rlTextureParametersTarget(TextureTarget(texture), texture.id, RL_TEXTURE_WRAP_T as i32, RL_TEXTURE_WRAP_REPEAT as i32);
    }
    else if wrap == TextureWrap::TEXTURE_WRAP_CLAMP as i32
    {
        rlgl::rlTextureParametersTarget(TextureTarget(texture), texture.id, RL_TEXTURE_WRAP_S as i32, RL_TEXTURE_WRAP_CLAMP as i32);
        rlgl::rlTextureParametersTarget(TextureTarget(texture), texture.id, RL_TEXTURE_WRAP_T as i32, RL_TEXTURE_WRAP_CLAMP as i32);
    }
    else if wrap == TextureWrap::TEXTURE_WRAP_MIRROR_REPEAT as i32
    {
        rlgl::rlTextureParametersTarget(TextureTarget(texture), texture.id, RL_TEXTURE_WRAP_S as i32, RL_TEXTURE_WRAP_MIRROR_REPEAT as i32);
        rlgl::rlTextureParametersTarget(TextureTarget(texture), texture.id, RL_TEXTURE_WRAP_T as i32, RL_TEXTURE_WRAP_MIRROR_REPEAT as i32);
    }
    else if wrap == TextureWrap::TEXTURE_WRAP_MIRROR_CLAMP as i32
    {
        rlgl::rlTextureParametersTarget(TextureTarget(texture), texture.id, RL_TEXTURE_WRAP_S as i32, RL_TEXTURE_WRAP_MIRROR_CLAMP as i32);
        rlgl::rlTextureParametersTarget(TextureTarget(texture), texture.id, RL_TEXTURE_WRAP_T as i32, RL_TEXTURE_WRAP_MIRROR_CLAMP as i32);
    }
    // default: break;
}

pub unsafe fn LoadImageFromTexture(texture: Texture2D) -> Image
{
    let mut image = Image::default();
    if !TextureDrawValid(&texture, None)
        || rlgl::texture_level_size(texture.width, texture.height, texture.format).is_none_or(|size| size > i32::MAX as usize) { return image; }

    if texture.format < (PIXELFORMAT_COMPRESSED_DXT1_RGB as i32)
    {
        image.data = rlReadTexturePixels(texture.id, texture.width, texture.height, texture.format);

        if !image.is_data_null()
        {
            image.width  = texture.width;
            image.height = texture.height;
            image.format = texture.format;
            image.mipmaps = 1;

            info!("TEXTURE: [ID {}] Pixel data retrieved successfully", texture.id);
        }
        else
        {
            warn!("TEXTURE: [ID {}] Failed to retrieve pixel data", texture.id);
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

        // Create depth renderbuffer/texture
        target.depth.id = rlLoadTextureDepth(width, height, true);
        target.depth.width = width;
        target.depth.height = height;
        target.depth.format = 19;       //DEPTH_COMPONENT_24BIT?
        target.depth.mipmaps = 1;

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
    texture.id > 0
        && rlgl::texture_mip_chain_size(texture.width, texture.height, texture.format, texture.mipmaps).is_some()
        && match texture.kind {
            TextureKind::Texture2D => true,
            TextureKind::Texture2DArray { slices } => slices > 0 && slices <= i32::MAX as u32
                && texture.format < PIXELFORMAT_COMPRESSED_DXT1_RGB as i32
                && rlgl::rlIsTextureArraySupported()
                && rlgl::texture_mip_chain_size(texture.width, texture.height, texture.format, texture.mipmaps)
                    .and_then(|size| size.checked_mul(slices as usize)).is_some_and(|size| size <= isize::MAX as usize),
        }
}

pub(crate) fn TextureTarget(texture: Texture) -> u32
{
    match texture.kind {
        TextureKind::Texture2D => gl::TEXTURE_2D,
        TextureKind::Texture2DArray { .. } => gl::TEXTURE_2D_ARRAY,
    }
}

fn TextureDrawValid(texture: &Texture, layer: Option<i32>) -> bool
{
    IsTextureValid(*texture) && match (texture.kind, layer) {
        (TextureKind::Texture2D, None) => true,
        (TextureKind::Texture2DArray { slices }, Some(layer)) => layer >= 0 && (layer as u32) < slices,
        _ => false,
    }
}

pub fn LoadTextureArrayFromImages(images: &[Image]) -> Texture
{
    let Some(first) = images.first() else {
        warn!("TEXTURE: An array requires at least one image");
        return Texture::default();
    };
    if !TextureArrayImagesValid(images) {
        warn!("TEXTURE: Array images must have matching dimensions, formats and complete mip chains");
        return Texture::default();
    }
    let layers: Vec<&[u8]> = images.iter().map(|image| image.data.as_slice()).collect();
    let id = unsafe { rlgl::rlLoadTextureArray(&layers, first.width, first.height, first.format, first.mipmaps) };
    if id == 0 { return Texture::default(); }
    Texture { id, width: first.width, height: first.height, mipmaps: first.mipmaps,
        format: first.format, kind: TextureKind::Texture2DArray { slices: images.len() as u32 } }
}

fn TextureArrayImagesValid(images: &[Image]) -> bool
{
    let Some(first) = images.first() else { return false; };
    images.len() <= i32::MAX as usize
        && first.format < PIXELFORMAT_COMPRESSED_DXT1_RGB as i32
        && images.iter().all(|image| image.width == first.width && image.height == first.height
            && image.format == first.format && image.mipmaps == first.mipmaps && IsImageValid(image))
        && rlgl::texture_mip_chain_size(first.width, first.height, first.format, first.mipmaps)
            .and_then(|size| size.checked_mul(images.len())).is_some_and(|size| size <= isize::MAX as usize)
}

// Draw a texture
pub fn DrawTexture(texture: &Texture, pos_x: i32, pos_y: i32, tint: Color) {
    DrawTextureEx(texture, Vector2::new(pos_x as f32, pos_y as f32), 0.0, 1.0, tint);
}

// Draw a texture with position defined as Vector2
pub fn DrawTextureV(texture: &Texture, pos: Vector2,  tint: Color) {
    DrawTextureEx(texture, pos, 0.0, 1.0, tint);
}

// Draw a texture with rotation and scale
pub fn DrawTextureEx(texture: &Texture, position: Vector2, rotation: f32, scale: f32, tint: Color) {
    let source = Rectangle::new(0.0, 0.0, texture.width as f32, texture.height as f32);
    let dest = Rectangle::new(
        position.x,
        position.y,
        texture.width as f32 * scale,
        texture.height as f32 * scale,
    );
    let origin = Vector2::new(0.0, 0.0);
    DrawTexturePro(texture, source, dest, origin, rotation, tint);
}

// Draw a part of a texture (defined by a rectangle)
pub fn DrawTextureRec(texture: &Texture, source: Rectangle, position: Vector2, tint: Color) {
    let dest = Rectangle::new(position.x, position.y, source.width.abs(), source.height.abs());
    let origin = Vector2::new(0.0, 0.0);
    DrawTexturePro(texture, source, dest, origin, 0.0, tint);
}

// Draw a part of a texture (defined by a rectangle) with 'pro' parameters
// NOTE: origin is relative to destination rectangle size
pub fn DrawTexturePro(
    texture: &Texture,
    source: Rectangle,
    dest: Rectangle,
    origin: Vector2,
    rotation: f32,
    tint: Color,
) {
    DrawTextureProLayer(texture, None, source, dest, origin, rotation, tint);
}

fn DrawTextureProLayer(texture: &Texture, layer: Option<i32>, source: Rectangle, dest: Rectangle,
    origin: Vector2, rotation: f32, tint: Color)
{
    if !TextureDrawValid(texture, layer) { return; }
    if texture.id == 0 {
        return;
    }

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
        if layer.is_some() { rlSetTextureArray(texture.id); } else { rlSetTexture(texture.id); }
        rlBegin(RL_QUADS);
        rlColor4ub(tint.r, tint.g, tint.b, tint.a);

        // Bottom-left corner
        TextureTexCoord(layer,
            if flip_x { (src.x + src.width) / width } else { src.x / width },
            if flip_y { src.y / height } else { (src.y + src.height) / height },
        );
        rlVertex2f(bottom_left.x, bottom_left.y);

        // Bottom-right corner
        TextureTexCoord(layer,
            if flip_x { src.x / width } else { (src.x + src.width) / width },
            if flip_y { src.y / height } else { (src.y + src.height) / height },
        );
        rlVertex2f(bottom_right.x, bottom_right.y);

        // Top-right corner
        TextureTexCoord(layer,
            if flip_x { src.x / width } else { (src.x + src.width) / width },
            if flip_y { (src.y + src.height) / height } else { src.y / height },
        );
        rlVertex2f(top_right.x, top_right.y);

        // Top-left corner
        TextureTexCoord(layer,
            if flip_x { (src.x + src.width) / width } else { src.x / width },
            if flip_y { (src.y + src.height) / height } else { src.y / height },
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
    DrawTextureNPatchLayer(texture, None, n_patch_info, dest, origin, rotation, tint);
}

unsafe fn DrawTextureNPatchLayer(texture: &Texture, layer: Option<i32>, n_patch_info: NPatchInfo,
    dest: Rectangle, origin: Vector2, rotation: f32, tint: Color)
{
    if !TextureDrawValid(texture, layer) { return; }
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

        if layer.is_some() { rlSetTextureArray(texture.id); } else { rlSetTexture(texture.id); }
        rlPushMatrix();
        rlTranslatef(dest.x, dest.y, 0.0);
        rlRotatef(rotation, 0.0, 0.0, 1.0);
        rlTranslatef(-origin.x, -origin.y, 0.0);

        rlBegin(RL_QUADS);
        rlColor4ub(tint.r, tint.g, tint.b, tint.a);
        rlNormal3f(0.0, 0.0, 1.0);               // Normal vector pointing towards viewer

        if n_patch_info.layout == NPatchLayout::NinePatch as i32 {
            // TOP-LEFT QUAD
            TextureTexCoord(layer, coord_a.x, coord_b.y); rlVertex2f(vert_a.x, vert_b.y);
            TextureTexCoord(layer, coord_b.x, coord_b.y); rlVertex2f(vert_b.x, vert_b.y);
            TextureTexCoord(layer, coord_b.x, coord_a.y); rlVertex2f(vert_b.x, vert_a.y);
            TextureTexCoord(layer, coord_a.x, coord_a.y); rlVertex2f(vert_a.x, vert_a.y);

            if draw_center {
                // TOP-CENTER QUAD
                TextureTexCoord(layer, coord_b.x, coord_b.y); rlVertex2f(vert_b.x, vert_b.y);
                TextureTexCoord(layer, coord_c.x, coord_b.y); rlVertex2f(vert_c.x, vert_b.y);
                TextureTexCoord(layer, coord_c.x, coord_a.y); rlVertex2f(vert_c.x, vert_a.y);
                TextureTexCoord(layer, coord_b.x, coord_a.y); rlVertex2f(vert_b.x, vert_a.y);
            }

            // TOP-RIGHT QUAD
            TextureTexCoord(layer, coord_c.x, coord_b.y); rlVertex2f(vert_c.x, vert_b.y);
            TextureTexCoord(layer, coord_d.x, coord_b.y); rlVertex2f(vert_d.x, vert_b.y);
            TextureTexCoord(layer, coord_d.x, coord_a.y); rlVertex2f(vert_d.x, vert_a.y);
            TextureTexCoord(layer, coord_c.x, coord_a.y); rlVertex2f(vert_c.x, vert_a.y);

            if draw_middle {
                // MIDDLE-LEFT QUAD
                TextureTexCoord(layer, coord_a.x, coord_c.y); rlVertex2f(vert_a.x, vert_c.y);
                TextureTexCoord(layer, coord_b.x, coord_c.y); rlVertex2f(vert_b.x, vert_c.y);
                TextureTexCoord(layer, coord_b.x, coord_b.y); rlVertex2f(vert_b.x, vert_b.y);
                TextureTexCoord(layer, coord_a.x, coord_b.y); rlVertex2f(vert_a.x, vert_b.y);

                if draw_center {
                    // MIDDLE-CENTER QUAD
                    TextureTexCoord(layer, coord_b.x, coord_c.y); rlVertex2f(vert_b.x, vert_c.y);
                    TextureTexCoord(layer, coord_c.x, coord_c.y); rlVertex2f(vert_c.x, vert_c.y);
                    TextureTexCoord(layer, coord_c.x, coord_b.y); rlVertex2f(vert_c.x, vert_b.y);
                    TextureTexCoord(layer, coord_b.x, coord_b.y); rlVertex2f(vert_b.x, vert_b.y);
                }

                // MIDDLE-RIGHT QUAD
                TextureTexCoord(layer, coord_c.x, coord_c.y); rlVertex2f(vert_c.x, vert_c.y);
                TextureTexCoord(layer, coord_d.x, coord_c.y); rlVertex2f(vert_d.x, vert_c.y);
                TextureTexCoord(layer, coord_d.x, coord_b.y); rlVertex2f(vert_d.x, vert_b.y);
                TextureTexCoord(layer, coord_c.x, coord_b.y); rlVertex2f(vert_c.x, vert_b.y);
            }

            // BOTTOM-LEFT QUAD
            TextureTexCoord(layer, coord_a.x, coord_d.y); rlVertex2f(vert_a.x, vert_d.y);
            TextureTexCoord(layer, coord_b.x, coord_d.y); rlVertex2f(vert_b.x, vert_d.y);
            TextureTexCoord(layer, coord_b.x, coord_c.y); rlVertex2f(vert_b.x, vert_c.y);
            TextureTexCoord(layer, coord_a.x, coord_c.y); rlVertex2f(vert_a.x, vert_c.y);

            if draw_center {
                // BOTTOM-CENTER QUAD
                TextureTexCoord(layer, coord_b.x, coord_d.y); rlVertex2f(vert_b.x, vert_d.y);
                TextureTexCoord(layer, coord_c.x, coord_d.y); rlVertex2f(vert_c.x, vert_d.y);
                TextureTexCoord(layer, coord_c.x, coord_c.y); rlVertex2f(vert_c.x, vert_c.y);
                TextureTexCoord(layer, coord_b.x, coord_c.y); rlVertex2f(vert_b.x, vert_c.y);
            }

            // BOTTOM-RIGHT QUAD
            TextureTexCoord(layer, coord_c.x, coord_d.y); rlVertex2f(vert_c.x, vert_d.y);
            TextureTexCoord(layer, coord_d.x, coord_d.y); rlVertex2f(vert_d.x, vert_d.y);
            TextureTexCoord(layer, coord_d.x, coord_c.y); rlVertex2f(vert_d.x, vert_c.y);
            TextureTexCoord(layer, coord_c.x, coord_c.y); rlVertex2f(vert_c.x, vert_c.y);
        } else if n_patch_info.layout == NPatchLayout::ThreePatchVertical as i32 {
            // TOP QUAD
            TextureTexCoord(layer, coord_a.x, coord_b.y); rlVertex2f(vert_a.x, vert_b.y);
            TextureTexCoord(layer, coord_d.x, coord_b.y); rlVertex2f(vert_d.x, vert_b.y);
            TextureTexCoord(layer, coord_d.x, coord_a.y); rlVertex2f(vert_d.x, vert_a.y);
            TextureTexCoord(layer, coord_a.x, coord_a.y); rlVertex2f(vert_a.x, vert_a.y);

            if draw_center {
                // MIDDLE QUAD
                TextureTexCoord(layer, coord_a.x, coord_c.y); rlVertex2f(vert_a.x, vert_c.y);
                TextureTexCoord(layer, coord_d.x, coord_c.y); rlVertex2f(vert_d.x, vert_c.y);
                TextureTexCoord(layer, coord_d.x, coord_b.y); rlVertex2f(vert_d.x, vert_b.y);
                TextureTexCoord(layer, coord_a.x, coord_b.y); rlVertex2f(vert_a.x, vert_b.y);
            }

            // BOTTOM QUAD
            TextureTexCoord(layer, coord_a.x, coord_d.y); rlVertex2f(vert_a.x, vert_d.y);
            TextureTexCoord(layer, coord_d.x, coord_d.y); rlVertex2f(vert_d.x, vert_d.y);
            TextureTexCoord(layer, coord_d.x, coord_c.y); rlVertex2f(vert_d.x, vert_c.y);
            TextureTexCoord(layer, coord_a.x, coord_c.y); rlVertex2f(vert_a.x, vert_c.y);
        } else if n_patch_info.layout == NPatchLayout::ThreePatchHorizontal as i32 {
            // LEFT QUAD
            TextureTexCoord(layer, coord_a.x, coord_d.y); rlVertex2f(vert_a.x, vert_d.y);
            TextureTexCoord(layer, coord_b.x, coord_d.y); rlVertex2f(vert_b.x, vert_d.y);
            TextureTexCoord(layer, coord_b.x, coord_a.y); rlVertex2f(vert_b.x, vert_a.y);
            TextureTexCoord(layer, coord_a.x, coord_a.y); rlVertex2f(vert_a.x, vert_a.y);

            if draw_center {
                // CENTER QUAD
                TextureTexCoord(layer, coord_b.x, coord_d.y); rlVertex2f(vert_b.x, vert_d.y);
                TextureTexCoord(layer, coord_c.x, coord_d.y); rlVertex2f(vert_c.x, vert_d.y);
                TextureTexCoord(layer, coord_c.x, coord_a.y); rlVertex2f(vert_c.x, vert_a.y);
                TextureTexCoord(layer, coord_b.x, coord_a.y); rlVertex2f(vert_b.x, vert_a.y);
            }

            // RIGHT QUAD
            TextureTexCoord(layer, coord_c.x, coord_d.y); rlVertex2f(vert_c.x, vert_d.y);
            TextureTexCoord(layer, coord_d.x, coord_d.y); rlVertex2f(vert_d.x, vert_d.y);
            TextureTexCoord(layer, coord_d.x, coord_a.y); rlVertex2f(vert_d.x, vert_a.y);
            TextureTexCoord(layer, coord_c.x, coord_a.y); rlVertex2f(vert_c.x, vert_a.y);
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

pub static mut MISSING_TEXTURE: Texture = Texture { kind: TextureKind::Texture2D, id: 0, width: 0, height: 0, mipmaps: 0, format: 0 };
/// Creates a 2x2 magenta/black checkerboard fallback texture.
/// 
/// # Safety
/// Calls unsafe OpenGL FFI functions. An active OpenGL context must be bound on the calling thread.
pub unsafe fn init_missing_texture() {
    let magenta: [u8; 4] = [255, 0, 255, 255];
    let black: [u8; 4]   = [0, 0, 0, 255];

    // 2x2 pixel grid (RGBA):
    // [ Magenta, Black   ]
    // [ Black,   Magenta ]
    let mut pixels = [0u8; 2 * 2 * 4];
    pixels[0..4].copy_from_slice(&magenta);
    pixels[4..8].copy_from_slice(&black);
    pixels[8..12].copy_from_slice(&black);
    pixels[12..16].copy_from_slice(&magenta);

    let mut texture_id: gl::types::GLuint = 0;
    gl::GenTextures(1, &mut texture_id);
    gl::BindTexture(gl::TEXTURE_2D, texture_id);

    // Upload 2x2 RGBA8 pixel data to GPU
    gl::TexImage2D(
        gl::TEXTURE_2D,
        0, // Base mipmap level
        gl::RGBA8 as gl::types::GLint,
        2, // Width
        2, // Height
        0, // Border (must be 0)
        gl::RGBA,
        gl::UNSIGNED_BYTE,
        pixels.as_ptr() as *const std::ffi::c_void,
    );

    // GL_NEAREST keeps the checkerboard grid edges crisp without blur
    gl::TexParameteri(gl::TEXTURE_2D, gl::TEXTURE_MIN_FILTER, gl::NEAREST as i32);
    gl::TexParameteri(gl::TEXTURE_2D, gl::TEXTURE_MAG_FILTER, gl::NEAREST as i32);

    // GL_REPEAT lets UVs scale and tile the pattern seamlessly
    gl::TexParameteri(gl::TEXTURE_2D, gl::TEXTURE_WRAP_S, gl::REPEAT as i32);
    gl::TexParameteri(gl::TEXTURE_2D, gl::TEXTURE_WRAP_T, gl::REPEAT as i32);

    // Unbind texture
    gl::BindTexture(gl::TEXTURE_2D, 0);

    MISSING_TEXTURE = Texture { kind: TextureKind::Texture2D, id: texture_id, width: 32, height: 32, format: 7, mipmaps: 1 };
}

unsafe fn TextureTexCoord(layer: Option<i32>, u: f32, v: f32) {
    rlTexCoord3f(u, v, layer.unwrap_or(0) as f32);
}

pub fn DrawTextureArray(texture: &Texture, layer: i32, x: i32, y: i32, tint: Color) {
    DrawTextureArrayV(texture, layer, Vector2::new(x as f32, y as f32), tint);
}
pub fn DrawTextureArrayV(texture: &Texture, layer: i32, position: Vector2, tint: Color) {
    DrawTextureArrayEx(texture, layer, position, 0.0, 1.0, tint);
}
pub fn DrawTextureArrayEx(texture: &Texture, layer: i32, position: Vector2, rotation: f32, scale: f32, tint: Color) {
    DrawTextureArrayPro(texture, layer, Rectangle::new(0.0, 0.0, texture.width as f32, texture.height as f32),
        Rectangle::new(position.x, position.y, texture.width as f32*scale, texture.height as f32*scale), Vector2::ZERO, rotation, tint);
}
pub fn DrawTextureArrayRec(texture: &Texture, layer: i32, source: Rectangle, position: Vector2, tint: Color) {
    DrawTextureArrayPro(texture, layer, source, Rectangle::new(position.x, position.y, source.width.abs(), source.height.abs()), Vector2::ZERO, 0.0, tint);
}
pub fn DrawTextureArrayPro(texture: &Texture, layer: i32, source: Rectangle, dest: Rectangle, origin: Vector2, rotation: f32, tint: Color) {
    DrawTextureProLayer(texture, Some(layer), source, dest, origin, rotation, tint);
}
pub unsafe fn DrawTextureArrayNPatch(texture: &Texture, layer: i32, info: NPatchInfo, dest: Rectangle, origin: Vector2, rotation: f32, tint: Color) {
    DrawTextureNPatchLayer(texture, Some(layer), info, dest, origin, rotation, tint);
}

#[cfg(test)]
mod array_validation_tests {
    use super::*;

    #[test]
    fn array_images_require_matching_metadata_and_every_mip_byte() {
        let image = Image::new(vec![0; 20], 2, 2, 2, 7);
        assert!(TextureArrayImagesValid(&[image.clone(), image.clone()]));
        for changed in [
            Image::new(vec![0; 20], 1, 2, 2, 7),
            Image::new(vec![0; 20], 2, 1, 2, 7),
            Image::new(vec![0; 20], 2, 2, 1, 7),
            Image::new(vec![0; 20], 2, 2, 2, 4),
            Image::new(vec![0; 19], 2, 2, 2, 7),
            Image::new(vec![0; 20], 2, 2, i32::MAX, 7),
        ] { assert!(!TextureArrayImagesValid(&[image.clone(), changed])); }
        assert!(!TextureArrayImagesValid(&[Image::new(vec![0; 8], 2, 2, 1, 14)]));
    }

    #[test]
    fn update_validation_accepts_only_complete_in_bounds_slices() {
        if !rlgl::rlIsTextureArraySupported() { return; }
        let texture = Texture { id: 1, width: 2, height: 2, format: 7, mipmaps: 1,
            kind: TextureKind::Texture2DArray { slices: 2 } };
        let rec = Rectangle::new(1.0, 1.0, 1.0, 1.0);
        assert!(TextureUpdateValid(texture, Some(1), rec, &[0; 4]));
        assert!(!TextureUpdateValid(texture, Some(1), rec, &[0; 3]));
        assert!(!TextureUpdateValid(texture, Some(2), rec, &[0; 4]));
        assert!(!TextureUpdateValid(texture, None, rec, &[0; 4]));
    }
}
