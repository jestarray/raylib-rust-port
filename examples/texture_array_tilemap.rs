//! Texture-array tilemap example.
//!
//! Every tileset in `resources/tilesets` is loaded into one 256x256,
//! multi-layer texture array. A 96x64 tile map (32 px tiles) is then drawn
//! through a Camera2D into a render texture every frame and sampled fullscreen.
//! The map is much larger than the 960x600 viewport: hold an arrow key or WASD
//! to scroll around it.

use std::fs;
use std::path::{Path, PathBuf};

use raylib::core::{get_frame_time, is_key_down, set_target_fps};
use raylib::handle::{RaylibBuilder, RaylibDraw, RaylibMode2DExt, RaylibTextureModeExt};
use raylib::sdl::window_should_close;
use raylib::textures::{load_render_texture, load_texture_array_from_images};
use raylib::types::{
    Camera2D, Color, Image, KeyboardKey, PixelFormat, Rectangle, Texture, TextureFilter,
    TextureWrap, Vector2,
};

const SCREEN_WIDTH: i32 = 960;
const SCREEN_HEIGHT: i32 = 600;
const TILESET_SIZE: i32 = 256;
const TILE_SIZE: i32 = 32;
const MAP_COLS: i32 = 96;
const MAP_ROWS: i32 = 64;
const WORLD_WIDTH: i32 = MAP_COLS * TILE_SIZE;
const WORLD_HEIGHT: i32 = MAP_ROWS * TILE_SIZE;
const CAMERA_SPEED: f32 = 420.0;

// The garden is an ellipse cut from the indoor-floor region.
const GARDEN_CENTER_X: i32 = 36;
const GARDEN_CENTER_Y: i32 = 32;
const GARDEN_RADIUS_X: f32 = 14.0;
const GARDEN_RADIUS_Y: f32 = 11.0;

// A walled room on the right side of the starting view. Its interior uses the
// wall_tops tileset; its border uses the walls_0 tileset.
const ROOM_X0: i32 = 52;
const ROOM_X1: i32 = 68;
const ROOM_Y0: i32 = 24;
const ROOM_Y1: i32 = 40;

#[derive(Clone, Copy)]
struct TilesetLayers {
    indoor: i32,
    grass: i32,
    wall_tops: i32,
    walls: i32,
}

#[derive(Clone, Copy)]
struct MapTile {
    layer: i32,
    source_x: i32,
    source_y: i32,
}

fn hash2(x: i32, y: i32) -> u32 {
    let mut hash = (x as u32).wrapping_mul(0x9E37_79B1) ^ (y as u32).wrapping_mul(0x85EB_CA77);
    hash = (hash ^ (hash >> 16)).wrapping_mul(0x7FEB_352D);
    hash = (hash ^ (hash >> 15)).wrapping_mul(0x846C_A68B);
    hash ^ (hash >> 16)
}

fn in_garden(x: i32, y: i32) -> bool {
    let dx = (x - GARDEN_CENTER_X) as f32 / GARDEN_RADIUS_X;
    let dy = (y - GARDEN_CENTER_Y) as f32 / GARDEN_RADIUS_Y;
    dx * dx + dy * dy <= 1.0
}

fn is_outer_wall(x: i32, y: i32) -> bool {
    x == 0 || y == 0 || x == MAP_COLS - 1 || y == MAP_ROWS - 1
}

fn is_room_border(x: i32, y: i32) -> bool {
    x >= ROOM_X0
        && x <= ROOM_X1
        && y >= ROOM_Y0
        && y <= ROOM_Y1
        && (x == ROOM_X0 || x == ROOM_X1 || y == ROOM_Y0 || y == ROOM_Y1)
}

fn is_room_entrance(x: i32, y: i32) -> bool {
    y == ROOM_Y1 && (ROOM_X0 + 7..=ROOM_X0 + 9).contains(&x)
}

fn wall_tile(y: i32, layers: TilesetLayers) -> MapTile {
    let horizontal = y == 0 || y == MAP_ROWS - 1 || y == ROOM_Y0 || y == ROOM_Y1;
    let (source_x, source_y) = if horizontal { (6, 1) } else { (7, 1) };
    MapTile {
        layer: layers.walls,
        source_x,
        source_y,
    }
}

fn floor_tile(x: i32, y: i32, layers: TilesetLayers) -> MapTile {
    // Only fully opaque indoor floor tiles are used here. Each large patch
    // picks a different palette from the indoor_floors tileset.
    let palettes: [&[(i32, i32)]; 3] = [
        &[(0, 0), (1, 0), (2, 0), (3, 0), (4, 0)],
        &[(0, 1), (1, 1), (2, 1), (4, 1), (5, 1), (7, 1)],
        &[(0, 2), (1, 2), (2, 2), (3, 2), (4, 2), (5, 2)],
    ];
    let palette_index = (x.div_euclid(11) + y.div_euclid(9)).rem_euclid(3) as usize;
    let palette = palettes[palette_index];
    let (source_x, source_y) = palette[(hash2(x, y) as usize) % palette.len()];
    MapTile {
        layer: layers.indoor,
        source_x,
        source_y,
    }
}

fn grass_tile(x: i32, y: i32, layers: TilesetLayers) -> MapTile {
    let top = !in_garden(x, y - 1);
    let bottom = !in_garden(x, y + 1);
    let left = !in_garden(x - 1, y);
    let right = !in_garden(x + 1, y);

    // 3x3 edge/corner pieces from outdoor_nature_floors_grass.png.
    let (source_x, source_y) = if top && left {
        (0, 0)
    } else if top && right {
        (2, 0)
    } else if bottom && left {
        (0, 2)
    } else if bottom && right {
        (2, 2)
    } else if top {
        (1, 0)
    } else if bottom {
        (1, 2)
    } else if left {
        (0, 1)
    } else if right {
        (2, 1)
    } else {
        (1, 1)
    };
    MapTile {
        layer: layers.grass,
        source_x,
        source_y,
    }
}

fn tile_at(x: i32, y: i32, layers: TilesetLayers) -> MapTile {
    if is_outer_wall(x, y) {
        return wall_tile(y, layers);
    }

    if x >= ROOM_X0 && x <= ROOM_X1 && y >= ROOM_Y0 && y <= ROOM_Y1 {
        if is_room_border(x, y) {
            if is_room_entrance(x, y) {
                return floor_tile(x, y, layers);
            }
            return wall_tile(y, layers);
        }

        // Tile the 3x3 wall-top motif from the top-left of wall_tops.png.
        return MapTile {
            layer: layers.wall_tops,
            source_x: (x - ROOM_X0 - 1).rem_euclid(3),
            source_y: (y - ROOM_Y0 - 1).rem_euclid(3),
        };
    }

    if in_garden(x, y) {
        return grass_tile(x, y, layers);
    }

    floor_tile(x, y, layers)
}

fn build_tilemap(layers: TilesetLayers) -> Vec<MapTile> {
    let mut tiles = Vec::with_capacity((MAP_COLS * MAP_ROWS) as usize);
    for y in 0..MAP_ROWS {
        for x in 0..MAP_COLS {
            tiles.push(tile_at(x, y, layers));
        }
    }
    tiles
}

fn draw_tilemap(draw: &mut impl RaylibDraw, atlas: &Texture, tiles: &[MapTile], camera: &Camera2D) {
    // Cull to the camera's visible tile range. This keeps the example cheap
    // even though the map is 96 by 64 tiles (3072 by 2048 pixels).
    let half_width = SCREEN_WIDTH as f32 / (2.0 * camera.zoom);
    let half_height = SCREEN_HEIGHT as f32 / (2.0 * camera.zoom);
    let first_x = (((camera.target.x - half_width) / TILE_SIZE as f32).floor() as i32 - 1).max(0);
    let last_x =
        (((camera.target.x + half_width) / TILE_SIZE as f32).ceil() as i32 + 1).min(MAP_COLS - 1);
    let first_y = (((camera.target.y - half_height) / TILE_SIZE as f32).floor() as i32 - 1).max(0);
    let last_y =
        (((camera.target.y + half_height) / TILE_SIZE as f32).ceil() as i32 + 1).min(MAP_ROWS - 1);

    for y in first_y..=last_y {
        for x in first_x..=last_x {
            let tile = tiles[(y * MAP_COLS + x) as usize];
            let source = Rectangle::new(
                (tile.source_x * TILE_SIZE) as f32,
                (tile.source_y * TILE_SIZE) as f32,
                TILE_SIZE as f32,
                TILE_SIZE as f32,
            );
            draw.draw_texture_array_rec(
                atlas,
                tile.layer,
                source,
                Vector2::new((x * TILE_SIZE) as f32, (y * TILE_SIZE) as f32),
                Color::WHITE,
            );
        }
    }
}

fn layer_for(tileset_paths: &[PathBuf], file_name: &str) -> i32 {
    tileset_paths
        .iter()
        .position(|path| path.file_name().and_then(|name| name.to_str()) == Some(file_name))
        .unwrap_or_else(|| panic!("required tileset {file_name} was not found")) as i32
}

// Load one tileset as a 32 px-aligned 256x256 image. Smaller tilesets are
// expanded onto a larger transparent canvas in memory with the image crate;
// the source PNG on disk is never modified. Padding (rather than scaling)
// preserves the original 32x32 tile grid, including for wall_tops and grass.
fn load_tileset_image(path: &Path) -> Image {
    let decoded = image::open(path)
        .unwrap_or_else(|error| panic!("failed to decode tileset {}: {error}", path.display()));
    let mut rgba = decoded.to_rgba8();
    let (width, height) = (rgba.width(), rgba.height());

    if width != TILESET_SIZE as u32 || height != TILESET_SIZE as u32 {
        assert!(
            width <= TILESET_SIZE as u32 && height <= TILESET_SIZE as u32,
            "tileset {} is larger than the 256x256 texture-array layer",
            path.display()
        );
        let mut expanded = image::RgbaImage::new(TILESET_SIZE as u32, TILESET_SIZE as u32);
        image::imageops::overlay(&mut expanded, &rgba, 0, 0);
        rgba = expanded;
        println!(
            "expanded {} from {width}x{height} to {TILESET_SIZE}x{TILESET_SIZE} in memory",
            path.display()
        );
    }

    Image::new(
        rgba.into_raw(),
        TILESET_SIZE,
        TILESET_SIZE,
        1,
        PixelFormat::PIXELFORMAT_UNCOMPRESSED_R8G8B8A8 as i32,
    )
}

fn main() {
    env_logger::init_from_env(env_logger::Env::default().filter_or("MY_LOG_LEVEL", "info"));

    let mut rl = RaylibBuilder::default()
        .size(SCREEN_WIDTH, SCREEN_HEIGHT)
        .title("raylib-rs [textures] example - texture-array tilemap to render texture")
        .build();

    // Gather every PNG tileset rather than hard-coding texture IDs. Sorting
    // makes the layer numbers stable from run to run.
    let mut tileset_paths: Vec<PathBuf> = fs::read_dir("resources/tilesets")
        .expect("could not open resources/tilesets")
        .filter_map(|entry| entry.ok())
        .map(|entry| entry.path())
        .filter(|path| path.extension().and_then(|ext| ext.to_str()) == Some("png"))
        .collect();
    tileset_paths.sort();
    assert!(
        !tileset_paths.is_empty(),
        "no tilesets found in resources/tilesets"
    );

    let layers = TilesetLayers {
        indoor: layer_for(&tileset_paths, "indoor_floors.png"),
        grass: layer_for(&tileset_paths, "outdoor_nature_floors_grass.png"),
        wall_tops: layer_for(&tileset_paths, "wall_tops.png"),
        walls: layer_for(&tileset_paths, "walls_0.png"),
    };

    let mut tileset_images: Vec<Image> = tileset_paths
        .iter()
        .map(|path| load_tileset_image(path))
        .collect();
    let mut atlas = load_texture_array_from_images(&tileset_images);
    assert!(
        atlas.is_texture_valid(),
        "could not load the tileset texture array"
    );
    assert_eq!(atlas.layer, tileset_images.len() as i32);
    println!(
        "loaded {} tileset layers into one {}x{} texture array",
        atlas.layer, atlas.width, atlas.height
    );
    for image in &mut tileset_images {
        image.unload_image();
    }
    atlas.set_texture_filter(TextureFilter::TEXTURE_FILTER_POINT);
    atlas.set_texture_wrap(TextureWrap::TEXTURE_WRAP_CLAMP);

    let tilemap = build_tilemap(layers);

    let mut render_target = load_render_texture(SCREEN_WIDTH, SCREEN_HEIGHT);
    assert!(
        render_target.is_render_texture_valid(),
        "could not create render texture"
    );
    render_target
        .texture
        .set_texture_filter(TextureFilter::TEXTURE_FILTER_POINT);

    let mut camera = Camera2D {
        offset: Vector2::new(SCREEN_WIDTH as f32 / 2.0, SCREEN_HEIGHT as f32 / 2.0),
        target: Vector2::new(WORLD_WIDTH as f32 / 2.0, WORLD_HEIGHT as f32 / 2.0),
        rotation: 0.0,
        zoom: 1.0,
    };

    set_target_fps(60);

    while !window_should_close() {
        // Scroll the Camera2D with the arrow keys or WASD. The camera view is
        // rendered into the framebuffer with begin_mode2D below.
        let delta_time = get_frame_time().min(0.1);
        let mut direction = Vector2::ZERO;
        if is_key_down(KeyboardKey::KEY_RIGHT) || is_key_down(KeyboardKey::KEY_D) {
            direction.x += 1.0;
        }
        if is_key_down(KeyboardKey::KEY_LEFT) || is_key_down(KeyboardKey::KEY_A) {
            direction.x -= 1.0;
        }
        if is_key_down(KeyboardKey::KEY_DOWN) || is_key_down(KeyboardKey::KEY_S) {
            direction.y += 1.0;
        }
        if is_key_down(KeyboardKey::KEY_UP) || is_key_down(KeyboardKey::KEY_W) {
            direction.y -= 1.0;
        }
        if direction.length_squared() > 0.0 {
            camera.target += direction.normalize() * CAMERA_SPEED * delta_time;
        }

        // Keep the camera inside the map and snap to whole pixels so the 32 px
        // tile grid stays crisp.
        let half_width = SCREEN_WIDTH as f32 / (2.0 * camera.zoom);
        let half_height = SCREEN_HEIGHT as f32 / (2.0 * camera.zoom);
        camera.target.x = camera
            .target
            .x
            .clamp(half_width, WORLD_WIDTH as f32 - half_width)
            .round();
        camera.target.y = camera
            .target
            .y
            .clamp(half_height, WORLD_HEIGHT as f32 - half_height)
            .round();

        // First pass: render the tilemap's current camera view into the
        // screen-sized color attachment of the render texture.
        {
            let mut target_draw = rl.begin_texture_mode(&mut render_target);
            target_draw.clear_background(Color::new(8, 11, 18, 255));
            {
                let mut world = target_draw.begin_mode2D(camera);
                draw_tilemap(&mut world, &atlas, &tilemap, &camera);
            }
        } // RaylibTextureMode's drop ends texture mode.

        // Second pass: sample the one-layer render-target texture on screen.
        let mut d = rl.begin_drawing();
        d.clear_background(Color::new(5, 7, 11, 255));
        d.draw_texture_rec(
            &render_target.texture,
            Rectangle::new(0.0, 0.0, SCREEN_WIDTH as f32, SCREEN_HEIGHT as f32),
            Vector2::ZERO,
            Color::WHITE,
        );

        d.draw_rectangle(0, 0, SCREEN_WIDTH, 88, Color::new(6, 10, 16, 225));
        d.draw_text(
            "TEXTURE-ARRAY TILEMAP -> RENDER TEXTURE (FBO)",
            18,
            10,
            20,
            Color::new(241, 244, 250, 255),
        );
        d.draw_text(
            &format!(
                "{}x{} tiles | {}px tiles | {} layers, {}x{} | GL_TEXTURE_2D_ARRAY",
                MAP_COLS, MAP_ROWS, TILE_SIZE, atlas.layer, atlas.width, atlas.height
            ),
            18,
            38,
            16,
            Color::new(180, 205, 235, 255),
        );
        d.draw_text(
            &format!(
                "Arrow keys / WASD: scroll camera   |   camera ({:.0}, {:.0})   |   map {}x{} px",
                camera.target.x, camera.target.y, WORLD_WIDTH, WORLD_HEIGHT
            ),
            18,
            61,
            16,
            Color::WHITE,
        );
        d.draw_fps(SCREEN_WIDTH - 88, 12);
    } // RaylibDrawHandle's drop ends drawing.

    atlas.unload_texture();
    render_target.unload_render_texture();
}
