//! Graphics-context-free size and range validation for 2D texture data.
//!
//! Array texture data is **mip-major**: all layers of mip 0, followed by all
//! layers of mip 1, and so on. A single image's mip chain is the same layout
//! with one layer. These helpers are the single source of truth for the byte
//! sizes and offsets used by both validation and pointer advancement.

use crate::rlgl::PixelFormat;
use crate::types::Rectangle;

pub(crate) const MAX_TEXTURE_MIPMAP_LEVELS: usize = 32;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum PixelBlockLayout {
    Uncompressed {
        bytes_per_pixel: usize,
    },
    Compressed {
        block_width: usize,
        block_height: usize,
        bytes_per_block: usize,
    },
}

/// Pixel layout for every supported raylib pixel format.
pub(crate) fn pixel_format_layout(format: i32) -> Option<PixelBlockLayout> {
    use PixelFormat::*;

    let res = match PixelFormat::from_repr(format)? {
        PIXELFORMAT_UNCOMPRESSED_GRAYSCALE => PixelBlockLayout::Uncompressed { bytes_per_pixel: 1 },
        PIXELFORMAT_UNCOMPRESSED_GRAY_ALPHA
        | PIXELFORMAT_UNCOMPRESSED_R5G6B5
        | PIXELFORMAT_UNCOMPRESSED_R5G5B5A1
        | PIXELFORMAT_UNCOMPRESSED_R4G4B4A4
        | PIXELFORMAT_UNCOMPRESSED_R16 => PixelBlockLayout::Uncompressed { bytes_per_pixel: 2 },
        PIXELFORMAT_UNCOMPRESSED_R8G8B8 => PixelBlockLayout::Uncompressed { bytes_per_pixel: 3 },
        PIXELFORMAT_UNCOMPRESSED_R8G8B8A8 | PIXELFORMAT_UNCOMPRESSED_R32 => {
            PixelBlockLayout::Uncompressed { bytes_per_pixel: 4 }
        }
        PIXELFORMAT_UNCOMPRESSED_R16G16B16 => PixelBlockLayout::Uncompressed { bytes_per_pixel: 6 },
        PIXELFORMAT_UNCOMPRESSED_R16G16B16A16 => {
            PixelBlockLayout::Uncompressed { bytes_per_pixel: 8 }
        }
        PIXELFORMAT_UNCOMPRESSED_R32G32B32 => PixelBlockLayout::Uncompressed {
            bytes_per_pixel: 12,
        },
        PIXELFORMAT_UNCOMPRESSED_R32G32B32A32 => PixelBlockLayout::Uncompressed {
            bytes_per_pixel: 16,
        },
        PIXELFORMAT_COMPRESSED_DXT1_RGB
        | PIXELFORMAT_COMPRESSED_DXT1_RGBA
        | PIXELFORMAT_COMPRESSED_ETC1_RGB
        | PIXELFORMAT_COMPRESSED_ETC2_RGB
        | PIXELFORMAT_COMPRESSED_PVRT_RGB
        | PIXELFORMAT_COMPRESSED_PVRT_RGBA => PixelBlockLayout::Compressed {
            block_width: 4,
            block_height: 4,
            bytes_per_block: 8,
        },
        PIXELFORMAT_COMPRESSED_DXT3_RGBA
        | PIXELFORMAT_COMPRESSED_DXT5_RGBA
        | PIXELFORMAT_COMPRESSED_ETC2_EAC_RGBA
        | PIXELFORMAT_COMPRESSED_ASTC_4x4_RGBA => PixelBlockLayout::Compressed {
            block_width: 4,
            block_height: 4,
            bytes_per_block: 16,
        },
        PIXELFORMAT_COMPRESSED_ASTC_8x8_RGBA => PixelBlockLayout::Compressed {
            block_width: 8,
            block_height: 8,
            bytes_per_block: 16,
        },
    };
    Some(res)
}

/// Size of one mip level for one layer. Returns `None` for invalid dimensions,
/// an unknown format, or a result that cannot be passed to OpenGL's 32-bit
/// `sizei` / `imageSize` parameters.
pub(crate) fn texture_data_size_checked(width: i32, height: i32, format: i32) -> Option<usize> {
    if width <= 0 || height <= 0 {
        return None;
    }
    let width = width as u64;
    let height = height as u64;

    let size = match pixel_format_layout(format)? {
        PixelBlockLayout::Uncompressed { bytes_per_pixel } => {
            width * height * bytes_per_pixel as u64
        }
        PixelBlockLayout::Compressed {
            block_width,
            block_height,
            bytes_per_block,
        } => {
            let block_width = block_width as u64;
            let block_height = block_height as u64;
            let blocks_wide = (width + block_width - 1) / block_width;
            let blocks_high = (height + block_height - 1) / block_height;
            blocks_wide * blocks_high * bytes_per_block as u64
        }
    };

    if size > i32::MAX as u64 {
        return None;
    }
    Some(size as usize)
}

pub(crate) fn maximum_mipmap_count(width: i32, height: i32) -> i32 {
    let max_dimension = width.max(height) as u32;
    (u32::BITS - max_dimension.leading_zeros()) as i32
}

/// Validated mip layout for a 2D texture array.
///
/// `mip_offsets[m]` is the offset of mip `m` inside one layer's image data
/// (layer-major, as an ordinary `Image` stores it). `array_mip_offset` and
/// `layer_mip_offset` translate that into the mip-major array upload layout.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct TextureLayout {
    pub width: i32,
    pub height: i32,
    pub format: i32,
    pub mipmaps: i32,
    pub layers: i32,
    pub mip_sizes: [usize; MAX_TEXTURE_MIPMAP_LEVELS],
    pub mip_offsets: [usize; MAX_TEXTURE_MIPMAP_LEVELS],
    pub layer_size: usize,
    pub total_size: usize,
}

impl TextureLayout {
    pub(crate) fn mip_size(&self, mip: i32) -> Option<usize> {
        if mip < 0 || mip >= self.mipmaps {
            return None;
        }
        Some(self.mip_sizes[mip as usize])
    }

    /// Offset of a mip level in one layer's image (layer-major image data).
    pub(crate) fn image_mip_offset(&self, mip: i32) -> Option<usize> {
        if mip < 0 || mip >= self.mipmaps {
            return None;
        }
        Some(self.mip_offsets[mip as usize])
    }

    /// Offset of the first layer of a mip level in raw mip-major array data.
    pub(crate) fn array_mip_offset(&self, mip: i32) -> Option<usize> {
        Some(self.image_mip_offset(mip)? * self.layers as usize)
    }

    pub(crate) fn layer_mip_offset(&self, layer: i32, mip: i32) -> Option<usize> {
        if layer < 0 || layer >= self.layers {
            return None;
        }
        let mip_offset = self.array_mip_offset(mip)?;
        Some(mip_offset + layer as usize * self.mip_size(mip)?)
    }

    /// Offset of a complete base level for `layer` in layer-contiguous data.
    pub(crate) fn layer_base_offset(&self, layer: i32) -> Option<usize> {
        self.layer_mip_offset(layer, 0)
    }

    /// Byte count of a complete layer-contiguous base level for all layers.
    pub(crate) fn layer_contiguous_base_size(&self) -> Option<usize> {
        Some(self.mip_sizes[0] * self.layers as usize)
    }
}

/// Validate dimensions, format, mip count, and layer count and compute the
/// checked layout. A total larger than OpenGL's signed 32-bit size range is
/// treated as an overflow and rejected.
pub(crate) fn texture_layout(
    width: i32,
    height: i32,
    format: i32,
    mipmaps: i32,
    layers: i32,
) -> Option<TextureLayout> {
    if width <= 0 || height <= 0 || format <= 0 || mipmaps <= 0 || layers <= 0 {
        return None;
    }
    if mipmaps > maximum_mipmap_count(width, height) {
        return None;
    }

    let mut layout = TextureLayout {
        width,
        height,
        format,
        mipmaps,
        layers,
        mip_sizes: [0; MAX_TEXTURE_MIPMAP_LEVELS],
        mip_offsets: [0; MAX_TEXTURE_MIPMAP_LEVELS],
        layer_size: 0,
        total_size: 0,
    };

    let mut mip_width = width;
    let mut mip_height = height;
    let mut offset = 0usize;
    for mip in 0..mipmaps as usize {
        let size = texture_data_size_checked(mip_width, mip_height, format)?;
        let next_offset = offset.checked_add(size)?;
        layout.mip_offsets[mip] = offset;
        layout.mip_sizes[mip] = size;
        offset = next_offset;
        mip_width = (mip_width / 2).max(1);
        mip_height = (mip_height / 2).max(1);
    }

    let total_size = offset.checked_mul(layers as usize)?;
    if total_size > i32::MAX as usize {
        return None;
    }
    layout.layer_size = offset;
    layout.total_size = total_size;
    Some(layout)
}

/// Validate and normalize a rectangle update against texture dimensions.
/// The returned integers are guaranteed to fit the texture and not overflow.
pub(crate) fn checked_update_rectangle(
    rec: Rectangle,
    texture_width: i32,
    texture_height: i32,
) -> Option<(i32, i32, i32, i32)> {
    if rec.x < 0.0
        || rec.y < 0.0
        || rec.width <= 0.0
        || rec.height <= 0.0
        || texture_width <= 0
        || texture_height <= 0
    {
        return None;
    }

    let x = rec.x as i32;
    let y = rec.y as i32;
    let width = rec.width as i32;
    let height = rec.height as i32;
    if width <= 0 || height <= 0 {
        return None;
    }
    if x > texture_width - width || y > texture_height - height {
        return None;
    }
    Some((x, y, width, height))
}

#[cfg(test)]
pub(crate) fn valid_layer(layer: i32, layer_count: i32) -> bool {
    layer >= 0 && layer < layer_count
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::rlgl::PixelFormat::*;

    const RGBA8: i32 = PIXELFORMAT_UNCOMPRESSED_R8G8B8A8 as i32;

    #[test]
    fn mip_major_array_offsets_are_checked_and_exact() {
        let layout = texture_layout(4, 4, RGBA8, 3, 3).unwrap();
        assert_eq!(layout.mip_sizes[0], 64);
        assert_eq!(layout.mip_sizes[1], 16);
        assert_eq!(layout.mip_sizes[2], 4);
        assert_eq!(layout.layer_size, 84);
        assert_eq!(layout.total_size, 84 * 3);

        assert_eq!(layout.image_mip_offset(0), Some(0));
        assert_eq!(layout.image_mip_offset(1), Some(64));
        assert_eq!(layout.image_mip_offset(2), Some(80));
        assert_eq!(layout.array_mip_offset(0), Some(0));
        assert_eq!(layout.array_mip_offset(1), Some(192));
        assert_eq!(layout.array_mip_offset(2), Some(240));
        assert_eq!(layout.layer_mip_offset(0, 1), Some(192));
        assert_eq!(layout.layer_mip_offset(1, 1), Some(208));
        assert_eq!(layout.layer_mip_offset(2, 2), Some(248));
        assert_eq!(layout.layer_base_offset(2), Some(128));
        assert_eq!(layout.layer_contiguous_base_size(), Some(192));
    }

    #[test]
    fn compressed_sizes_use_block_layout() {
        assert_eq!(
            texture_data_size_checked(5, 5, PIXELFORMAT_COMPRESSED_DXT1_RGB as i32),
            Some(32)
        );
        assert_eq!(
            texture_data_size_checked(5, 5, PIXELFORMAT_COMPRESSED_DXT5_RGBA as i32),
            Some(64)
        );
        assert_eq!(
            texture_data_size_checked(9, 9, PIXELFORMAT_COMPRESSED_ASTC_8x8_RGBA as i32),
            Some(64)
        );
        assert_eq!(
            texture_data_size_checked(8, 8, PIXELFORMAT_COMPRESSED_ASTC_4x4_RGBA as i32),
            Some(64)
        );
    }

    #[test]
    fn invalid_layouts_and_overflow_are_rejected() {
        assert!(texture_layout(0, 4, RGBA8, 1, 1).is_none());
        assert!(texture_layout(4, 4, RGBA8, 0, 1).is_none());
        assert!(texture_layout(4, 4, RGBA8, 1, 0).is_none());
        assert!(texture_layout(4, 4, RGBA8, 1, -1).is_none());
        assert!(texture_layout(4, 4, RGBA8, 4, 1).is_none());
        assert!(texture_layout(i32::MAX, i32::MAX, RGBA8, 1, 1).is_none());
        assert!(texture_layout(4, 4, 999_999, 1, 1).is_none());
        assert_eq!(texture_data_size_checked(-1, 4, RGBA8), None);
        assert_eq!(texture_data_size_checked(46341, 46341, RGBA8), None);
    }

    #[test]
    fn layer_range_and_rectangle_checks_are_bounded() {
        let layout = texture_layout(4, 4, RGBA8, 1, 2).unwrap();
        assert_eq!(layout.layer_mip_offset(-1, 0), None);
        assert_eq!(layout.layer_mip_offset(2, 0), None);
        assert_eq!(layout.layer_base_offset(2), None);
        assert!(valid_layer(0, 2));
        assert!(!valid_layer(-1, 2));
        assert!(!valid_layer(2, 2));

        let ok = checked_update_rectangle(Rectangle::new(1.0, 2.0, 3.0, 2.0), 4, 4);
        assert_eq!(ok, Some((1, 2, 3, 2)));
        assert_eq!(
            checked_update_rectangle(Rectangle::new(1.5, 0.0, 1.0, 1.0), 4, 4),
            Some((1, 0, 1, 1))
        );
        assert!(checked_update_rectangle(Rectangle::new(3.0, 0.0, 2.0, 1.0), 4, 4).is_none());
        assert!(
            checked_update_rectangle(Rectangle::new(0.0, 0.0, i32::MAX as f32, 1.0), 4, 4)
                .is_none()
        );
    }
}
