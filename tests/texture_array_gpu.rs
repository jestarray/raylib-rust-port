//! Opt-in runtime check: cargo test --test texture_array_gpu -- --ignored
//! Requires a desktop OpenGL 3.3+ or ES3 context. Run separately from context-free tests.
use raylib::{core::*, textures::*, types::*};

#[test]
#[ignore = "requires SDL and a live OpenGL 3.3+/ES3 context"]
fn array_upload_batching_mutation_and_array_shader_render_correct_pixels() {
    init_window(64, 32, "Texture array GPU regression");
    assert!(is_window_ready());
    assert!(raylib::rlgl::rlIsTextureArraySupported());
    let images = [
        Image::gen_image_color(2, 2, Color::RED),
        Image::gen_image_color(2, 2, Color::GREEN),
    ];
    let mut array = load_texture_array_from_images(&images);
    assert!(array.is_texture_valid());
    let mut ordinary = images[0].load_texture_from_image();
    let target = load_render_texture(64, 32);
    assert!(target.is_render_texture_valid());
    let src = Rectangle::new(0.0, 0.0, 2.0, 2.0);
    begin_texture_mode(target.clone());
    clear_background(Color::BLACK);
    draw_texture_array_pro(
        &array,
        0,
        src,
        Rectangle::new(0.0, 0.0, 16.0, 32.0),
        Vector2::ZERO,
        0.0,
        Color::WHITE,
    );
    draw_texture_array_pro(
        &array,
        1,
        src,
        Rectangle::new(16.0, 0.0, 16.0, 32.0),
        Vector2::ZERO,
        0.0,
        Color::WHITE,
    );
    // Must flush queued RED before replacing layer 0 with BLUE.
    unsafe { raylib::rlgl::rlDrawRenderBatchActive() };
    let blue = Image::gen_image_color(2, 2, Color::BLUE);
    array.update_texture_layer(0, &blue.data);
    draw_texture_array_pro(
        &array,
        0,
        src,
        Rectangle::new(32.0, 0.0, 16.0, 32.0),
        Vector2::ZERO,
        0.0,
        Color::WHITE,
    );
    draw_texture_pro(
        &ordinary,
        src,
        Rectangle::new(48.0, 0.0, 16.0, 32.0),
        Vector2::ZERO,
        0.0,
        Color::WHITE,
    );
    end_texture_mode();
    let colors = target.texture.load_image_from_texture().load_image_colors();
    for (x, expected) in [
        (8, Color::RED),
        (24, Color::GREEN),
        (40, Color::BLUE),
        (56, Color::RED),
    ] {
        assert_eq!(colors[16 * 64 + x], expected, "mixed draw at x={x}");
    }

    // Allocate an empty array first and populate its layers later, including
    // through the image-based layer helper and whole-array layer-contiguous update.
    let mut late = Texture::gen_texture_array(
        2,
        2,
        PixelFormat::PIXELFORMAT_UNCOMPRESSED_R8G8B8A8,
        1,
        2,
    );
    assert!(late.is_texture_valid());
    assert_eq!((late.width, late.height, late.mipmaps, late.layer), (2, 2, 1, 2));
    assert!(late.update_texture_layer_from_image(0, &images[0]));
    assert!(late.update_texture_layer_from_image(1, &images[1]));
    begin_texture_mode(target.clone());
    clear_background(Color::BLACK);
    draw_texture_array_pro(
        &late,
        0,
        src,
        Rectangle::new(0.0, 0.0, 32.0, 32.0),
        Vector2::ZERO,
        0.0,
        Color::WHITE,
    );
    draw_texture_array_pro(
        &late,
        1,
        src,
        Rectangle::new(32.0, 0.0, 32.0, 32.0),
        Vector2::ZERO,
        0.0,
        Color::WHITE,
    );
    end_texture_mode();
    let colors = target.texture.load_image_from_texture().load_image_colors();
    assert_eq!(colors[16 * 64 + 8], Color::RED);
    assert_eq!(colors[16 * 64 + 40], Color::GREEN);
    let wrong = Image::gen_image_color(1, 1, Color::MAGENTA);
    assert!(!late.update_texture_layer_from_image(0, &wrong));
    let blue = Image::gen_image_color(2, 2, Color::BLUE);
    let mut both = blue.data.clone();
    both.extend_from_slice(&images[1].data);
    late.update_texture(&both);
    begin_texture_mode(target.clone());
    clear_background(Color::BLACK);
    draw_texture_array_ex(&late, 0, Vector2::ZERO, 0.0, 32.0, Color::WHITE);
    end_texture_mode();
    assert!(
        target
            .texture
            .load_image_from_texture()
            .load_image_colors()
            .iter()
            .all(|color| *color == Color::BLUE)
    );
    late.gen_texture_mipmaps();
    assert_eq!(late.mipmaps, 2);
    assert_eq!(late.layer, 2);
    late.unload_texture();

    // Empty allocation can also reserve a full mip chain before a later upload.
    let mut preallocated = Texture::gen_texture_array(
        4,
        4,
        PixelFormat::PIXELFORMAT_UNCOMPRESSED_R8G8B8A8,
        3,
        2,
    );
    assert!(preallocated.is_texture_valid());
    assert_eq!((preallocated.mipmaps, preallocated.layer), (3, 2));
    let yellow = Image::gen_image_color(4, 4, Color::YELLOW);
    assert!(preallocated.update_texture_layer_from_image(0, &yellow));
    assert!(preallocated.update_texture_layer_from_image(1, &yellow));
    preallocated.gen_texture_mipmaps();
    assert_eq!(preallocated.mipmaps, 3);
    preallocated.unload_texture();

    // Supplied mip chains and mip generation preserve the number of slices.
    let mips: Vec<_> = images
        .iter()
        .map(|image| {
            let mut image = image.clone();
            image.data.extend_from_slice(&image.data[..4].to_vec());
            image.mipmaps = 2;
            image
        })
        .collect();
    let mut mip_array = load_texture_array_from_images(&mips);
    assert!(mip_array.is_texture_valid());
    array.gen_texture_mipmaps();
    assert_eq!(array.mipmaps, 2);
    assert_eq!(array.layer, 2);
    array.set_texture_filter(TextureFilter::TEXTURE_FILTER_TRILINEAR);
    array.set_texture_wrap(TextureWrap::TEXTURE_WRAP_CLAMP);

    // Cross several vertex-capacity flushes while changing only the layer.
    begin_texture_mode(target.clone());
    clear_background(Color::BLACK);
    for i in 0..25_000 {
        // Only the sprites immediately surrounding two capacity boundaries are visible.
        let x = match i {
            8191 => 0.0,
            8192 => 16.0,
            16383 => 32.0,
            16384 => 48.0,
            _ => -128.0,
        };
        draw_texture_array_pro(
            &array,
            i % 2,
            src,
            Rectangle::new(x, 0.0, 16.0, 32.0),
            Vector2::ZERO,
            0.0,
            Color::WHITE,
        );
    }
    end_texture_mode();
    let colors = target.texture.load_image_from_texture().load_image_colors();
    for (x, expected) in [
        (8, Color::GREEN),
        (24, Color::BLUE),
        (40, Color::GREEN),
        (56, Color::BLUE),
    ] {
        assert_eq!(colors[16 * 64 + x], expected, "capacity boundary at x={x}");
    }

    // Modern GL and ES3 store grayscale as RED, gray-alpha as RG, with a swizzle.
    for (format, bytes) in [(1, vec![128; 4]), (2, [128, 255].repeat(4))] {
        let mut gray =
            load_texture_array_from_images(&[Image::new(bytes, 2, 2, 1, format)]);
        assert!(gray.is_texture_valid());
        begin_texture_mode(target.clone());
        clear_background(Color::BLACK);
        draw_texture_array_ex(&gray, 0, Vector2::ZERO, 0.0, 32.0, Color::WHITE);
        end_texture_mode();
        assert!(
            target
                .texture
                .load_image_from_texture()
                .load_image_colors()
                .iter()
                .all(|color| *color == Color::new(128, 128, 128, 255))
        );
        gray.unload_texture();
    }

    #[cfg(feature = "GRAPHICS_API_OPENGL_33")]
    const VERSION: &str = "#version 330\n";
    #[cfg(all(
        feature = "GRAPHICS_API_OPENGL_ES3",
        not(feature = "GRAPHICS_API_OPENGL_33")
    ))]
    const VERSION: &str = "#version 300 es\nprecision mediump float;\n";
    #[cfg(not(any(
        feature = "GRAPHICS_API_OPENGL_33",
        feature = "GRAPHICS_API_OPENGL_ES3"
    )))]
    const VERSION: &str = "";
    let vs = format!(
        "{VERSION}in vec3 vertexPosition; in vec3 vertexTexCoord; in vec4 vertexColor;
        out vec3 fragTexCoord; out vec4 fragColor; uniform mat4 mvp;
        void main() {{ fragTexCoord = vertexTexCoord; fragColor = vertexColor;
        gl_Position = mvp * vec4(vertexPosition, 1.0); }}"
    );
    let fs = format!(
        "{VERSION}in vec3 fragTexCoord; in vec4 fragColor; out vec4 finalColor;
        uniform sampler2DArray texture0; uniform vec4 colDiffuse;
        void main() {{ finalColor = texture(texture0, fragTexCoord) * fragColor * colDiffuse; }}"
    );
    let mut shader = load_shader_from_memory(Some(&vs), Some(&fs));
    assert!(shader.is_shader_valid());
    assert_ne!(
        shader.id,
        unsafe { raylib::rlgl::rlGetShaderIdDefault() },
        "custom shader must compile"
    );
    begin_texture_mode(target.clone());
    clear_background(Color::BLACK);
    begin_shader_mode(&mut shader);
    draw_texture_pro(
        &ordinary,
        src,
        Rectangle::new(0.0, 0.0, 64.0, 32.0),
        Vector2::ZERO,
        0.0,
        Color::WHITE,
    );
    end_shader_mode();
    end_texture_mode();
    assert!(
        target
            .texture
            .load_image_from_texture()
            .load_image_colors()
            .iter()
            .all(|color| *color == Color::RED)
    );

    // A custom shader can sample an array through an additional texture slot.
    let array_fs = format!(
        "{VERSION}in vec3 fragTexCoord; out vec4 finalColor;
        uniform highp sampler2DArray floors;
        void main() {{ finalColor = texture(floors, vec3(fragTexCoord.xy, 1.0)); }}"
    );
    let mut array_shader = load_shader_from_memory(None, Some(&array_fs));
    assert_ne!(array_shader.id, unsafe {
        raylib::rlgl::rlGetShaderIdDefault()
    });
    begin_texture_mode(target.clone());
    begin_shader_mode(&mut array_shader);
    array_shader.set_shader_value_texture(array_shader.get_shader_location("floors"), array);
    // Additional sampler targets must survive capacity flushes too.
    for _ in 0..9_000 {
        draw_texture(&ordinary, -8, -8, Color::WHITE);
    }
    draw_texture_pro(
        &ordinary,
        src,
        Rectangle::new(0.0, 0.0, 64.0, 32.0),
        Vector2::ZERO,
        0.0,
        Color::WHITE,
    );
    end_shader_mode();
    end_texture_mode();
    assert!(
        target
            .texture
            .load_image_from_texture()
            .load_image_colors()
            .iter()
            .all(|color| *color == Color::GREEN)
    );

    // Custom array shaders receive the layer as fragTexCoord.z.
    let direct_fs = format!("{VERSION}in vec3 fragTexCoord; out vec4 finalColor;
        uniform highp sampler2DArray texture0;
        void main() {{ finalColor = vec4(texture(texture0, fragTexCoord).bgr, 1.0); }}");
    let mut direct_shader = load_shader_from_memory(None, Some(&direct_fs));
    assert_ne!(direct_shader.id, unsafe {
        raylib::rlgl::rlGetShaderIdDefault()
    });
    begin_texture_mode(target.clone());
    begin_shader_mode(&mut direct_shader);
    draw_texture_array_ex(&array, 0, Vector2::ZERO, 0.0, 32.0, Color::WHITE);
    end_shader_mode();
    end_texture_mode();
    // BLUE.bgr is RED, unlike the built-in array shader's output.
    assert!(
        target
            .texture
            .load_image_from_texture()
            .load_image_colors()
            .iter()
            .all(|color| *color == Color::new(241, 121, 0, 255))
    );
    // One vec3-coordinate shader can mix an ordinary texture with both array
    // layers in one batch, since the layer travels in fragTexCoord.z.
    begin_texture_mode(target.clone());
    clear_background(Color::BLACK);
    begin_shader_mode(&mut shader);
    draw_texture_pro(&ordinary, src, Rectangle::new(0.0, 0.0, 16.0, 32.0), Vector2::ZERO, 0.0, Color::WHITE);
    draw_texture_array_pro(&array, 0, src, Rectangle::new(16.0, 0.0, 16.0, 32.0), Vector2::ZERO, 0.0, Color::WHITE);
    draw_texture_array_pro(&array, 1, src, Rectangle::new(32.0, 0.0, 16.0, 32.0), Vector2::ZERO, 0.0, Color::WHITE);
    draw_texture_pro(&ordinary, src, Rectangle::new(48.0, 0.0, 16.0, 32.0), Vector2::ZERO, 0.0, Color::WHITE);
    end_shader_mode();
    end_texture_mode();
    let colors = target.texture.load_image_from_texture().load_image_colors();
    for (x, expected) in [
        (8, Color::RED),
        (24, Color::BLUE),
        (40, Color::GREEN),
        (56, Color::RED),
    ] {
        assert_eq!(colors[16 * 64 + x], expected, "mixed custom shader at x={x}");
    }
    assert_eq!(unsafe { gl::GetError() }, gl::NO_ERROR);
    direct_shader.unload_shader();
    direct_shader.unload_shader();
    array_shader.unload_shader();
    shader.unload_shader();
    array.unload_texture();
    mip_array.unload_texture();
    ordinary.unload_texture();
    target.unload_render_texture();
    close_window();
}
