use raylib::{
    textures::load_image,
    types::{Image, PixelFormat},
};

pub fn load_floor_images(paths: &[String]) -> Vec<Image> {
    // The supplied PNGs mix grayscale, RGB and RGBA encodings. Array slices need
    // one format, so convert to RGBA explicitly without changing the source files.
    paths
        .iter()
        .map(|path| {
            let image = load_image(path);
            assert!(
                image.is_image_valid(),
                "Could not read {path}; run from the repository root"
            );
            let data = image
                .load_image_colors()
                .into_iter()
                .flat_map(|color| [color.r, color.g, color.b, color.a])
                .collect();
            Image::new(
                data,
                image.width,
                image.height,
                1,
                PixelFormat::PIXELFORMAT_UNCOMPRESSED_R8G8B8A8 as i32,
            )
        })
        .collect()
}
