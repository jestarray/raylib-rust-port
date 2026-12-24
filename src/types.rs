use glam::{Mat4, Vec2, Vec3, Vec4};
use image::ColorType;
use std::marker::PhantomData;
use std::rc::Rc;
use std::sync::atomic::{AtomicBool, Ordering};

use crate::rcore::*;
use crate::rshapes::SetShapesTexture;
use crate::rtext::*;
use crate::rtextures::*;
use crate::safe::core::path_to_str;

use crate::safe::{
    core::{
        get_gamepad_axis_movement, is_gamepad_button_down, is_gamepad_button_pressed,
        is_gamepad_button_released, is_gamepad_button_up, is_key_down, is_key_pressed,
        is_key_pressed_repeat, is_key_released, is_key_up, is_mouse_button_down,
        is_mouse_button_pressed, is_mouse_button_released, is_mouse_button_up, set_exit_key,
    },
    sdl::{get_key_name, set_mouse_cursor},
};

pub type Vector2 = Vec2;
pub type Vector3 = Vec3;
pub type Vector4 = Vec4;
pub type Quaternion = Vec4;
/// Raylib's matrix type.
///
/// Raylib and glam both use column-major, right-handed 4x4 matrices. OpenGL
/// projection constructors must use glam's `camera::rh::proj::opengl` module.
/// Note that glam defaults a matrix to `IDENTITY`; use `Matrix::ZERO` when a
/// zero-initialized matrix is required.
pub type Matrix = Mat4;

pub const RAYLIB_VERSION: &str = "6.1-dev";
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
#[repr(C)]
pub struct Color {
    pub r: u8,
    pub g: u8,
    pub b: u8,
    pub a: u8,
}

impl Color {
    pub const ZERO: Self = Self::new(0, 0, 0, 0);
    pub const TRANS: Self = Self::ZERO;
    pub const LIGHTGRAY: Color = Color::new(200, 200, 200, 255);
    pub const GRAY: Color = Color::new(130, 130, 130, 255);
    pub const DARKGRAY: Color = Color::new(80, 80, 80, 255);
    pub const YELLOW: Color = Color::new(253, 249, 0, 255);
    pub const GOLD: Color = Color::new(255, 203, 0, 255);
    pub const ORANGE: Color = Color::new(255, 161, 0, 255);
    pub const PINK: Color = Color::new(255, 109, 194, 255);
    pub const RED: Color = Color::new(230, 41, 55, 255);
    pub const MAROON: Color = Color::new(190, 33, 55, 255);
    pub const GREEN: Color = Color::new(0, 228, 48, 255);
    pub const LIME: Color = Color::new(0, 158, 47, 255);
    pub const DARKGREEN: Color = Color::new(0, 117, 44, 255);
    pub const SKYBLUE: Color = Color::new(102, 191, 255, 255);
    pub const BLUE: Color = Color::new(0, 121, 241, 255);
    pub const DARKBLUE: Color = Color::new(0, 82, 172, 255);
    pub const PURPLE: Color = Color::new(200, 122, 255, 255);
    pub const VIOLET: Color = Color::new(135, 60, 190, 255);
    pub const DARKPURPLE: Color = Color::new(112, 31, 126, 255);
    pub const BEIGE: Color = Color::new(211, 176, 131, 255);
    pub const BROWN: Color = Color::new(127, 106, 79, 255);
    pub const DARKBROWN: Color = Color::new(76, 63, 47, 255);
    pub const WHITE: Color = Color::new(255, 255, 255, 255);
    pub const BLACK: Color = Color::new(0, 0, 0, 255);
    pub const BLANK: Color = Color::new(0, 0, 0, 0);
    pub const MAGENTA: Color = Color::new(255, 0, 255, 255);
    pub const RAYWHITE: Color = Color::new(245, 245, 245, 255);
    pub const fn new(r: u8, g: u8, b: u8, a: u8) -> Self {
        Self { r, g, b, a }
    }
    #[inline(always)]
    #[must_use]
    pub fn with_a(self, a: u8) -> Self {
        Self {
            r: self.r,
            g: self.g,
            b: self.b,
            a,
        }
    }
    pub const fn int_to_color(color: u32) -> Self {
        Self {
            r: ((color >> 24) & 0xFF) as u8,
            g: ((color >> 16) & 0xFF) as u8,
            b: ((color >> 8) & 0xFF) as u8,
            a: (color & 0xFF) as u8,
        }
    }

    /// Returns this color with its alpha scaled by `alpha`.
    #[must_use]
    pub fn fade(self, alpha: f32) -> Self {
        Fade(self, alpha)
    }

    /// `hue` is in degrees, `saturation` and `value` are in the 0.0..=1.0 range.
    #[must_use]
    pub fn from_hsv(hue: f32, saturation: f32, value: f32) -> Self {
        // Red component
        let mut red = value * (1.0f32 - saturation);
        // Green component
        let mut green = value * (1.0f32 - saturation);
        // Blue component
        let mut blue = value * (1.0f32 - saturation);

        if saturation == 0.0f32 {
            // Achromatic (gray)
            return Self {
                r: (red * 255.0f32) as u8,
                g: (green * 255.0f32) as u8,
                b: (blue * 255.0f32) as u8,
                a: 255,
            };
        }

        let hue = hue / 60.0f32;
        let i = hue.floor() as i32;
        let f = hue - i as f32;
        let p = value * (1.0f32 - saturation);
        let q = value * (1.0f32 - saturation * f);
        let t = value * (1.0f32 - saturation * (1.0f32 - f));

        match i {
            0 => {
                red = value;
                green = t;
                blue = p;
            }
            1 => {
                red = q;
                green = value;
                blue = p;
            }
            2 => {
                red = p;
                green = value;
                blue = t;
            }
            3 => {
                red = p;
                green = q;
                blue = value;
            }
            4 => {
                red = t;
                green = p;
                blue = value;
            }
            5 => {
                red = value;
                green = p;
                blue = q;
            }
            _ => {}
        }

        Self {
            r: (red * 255.0f32) as u8,
            g: (green * 255.0f32) as u8,
            b: (blue * 255.0f32) as u8,
            a: 255,
        }
    }

    #[must_use]
    pub fn lerp(self, other: Self, factor: f32) -> Self {
        fn lerp_channel(start: u8, end: u8, factor: f32) -> u8 {
            (start as f32 + (end as i32 - start as i32) as f32 * factor) as u8
        }

        Self {
            r: lerp_channel(self.r, other.r, factor),
            g: lerp_channel(self.g, other.g, factor),
            b: lerp_channel(self.b, other.b, factor),
            a: lerp_channel(self.a, other.a, factor),
        }
    }
}

#[inline(always)]
#[must_use]
pub const fn rcolor(r: u8, g: u8, b: u8, a: u8) -> Color {
    Color::new(r, g, b, a)
}

#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[derive(Debug, Clone, Copy, PartialEq, Default)]
#[repr(C)]
pub struct Rectangle {
    pub x: f32,
    pub y: f32,
    pub width: f32,
    pub height: f32,
}

impl Rectangle {
    pub const ZERO: Self = Rectangle::new(0.0, 0.0, 0.0, 0.0);
    /// Creates a new rectangle from position and size.
    #[must_use]
    #[inline(always)]
    pub const fn new(x: f32, y: f32, width: f32, height: f32) -> Self {
        Self {
            x,
            y,
            width,
            height,
        }
    }

    /// Creates a rectangle from position and size vectors.
    #[must_use]
    #[inline(always)]
    pub fn v2(pos: Vector2, dims: Vector2) -> Self {
        Self {
            x: pos.x,
            y: pos.y,
            width: dims.x,
            height: dims.y,
        }
    }

    /// Returns the position as a `Vector2`.
    /// Alt name: [Self::pos]
    #[must_use]
    #[inline(always)]
    pub const fn xy(self) -> Vector2 {
        Vector2 {
            x: self.x,
            y: self.y,
        }
    }

    /// Returns the position as a `Vector2`.
    #[must_use]
    #[inline(always)]
    /// Alt name: [Self::xy]
    pub const fn pos(self) -> Vector2 {
        self.xy()
    }

    /// Returns the width & height as a `Vector2`.
    #[must_use]
    #[inline(always)]
    pub const fn size(self) -> Vector2 {
        Vector2 {
            x: self.width,
            y: self.height,
        }
    }

    /// Returns the bottom right corner by adding x&y to w&h
    #[must_use]
    #[inline(always)]
    pub const fn max(self) -> Vector2 {
        Vector2 {
            x: self.x + self.width,
            y: self.y + self.height,
        }
    }

    #[must_use]
    #[inline(always)]
    /// Returns the half the width & height as a `Vector2`.
    pub fn half_size(self) -> Vector2 {
        self.size() / 2.0
    }

    /// Returns a copy with changed x & y given the vector
    #[must_use]
    #[inline(always)]
    pub fn with_pos(self, pos: Vector2) -> Self {
        Self {
            x: pos.x,
            y: pos.y,
            width: self.width,
            height: self.height,
        }
    }
    /// Returns a copy with the given `x` and `y`.
    #[must_use]
    #[inline(always)]
    pub const fn with_xy(self, x: f32, y: f32) -> Self {
        Self {
            x,
            y,
            width: self.width,
            height: self.height,
        }
    }

    /// Returns a copy with changed width & height given the vector
    #[must_use]
    #[inline(always)]
    pub fn with_size(self, size: Vector2) -> Self {
        Self {
            x: self.x,
            y: self.y,
            width: size.x,
            height: size.y,
        }
    }

    /// Returns a copy with the given `width` and `height`.
    #[must_use]
    #[inline(always)]
    pub const fn with_wh(self, width: f32, height: f32) -> Self {
        Self {
            x: self.x,
            y: self.y,
            width,
            height,
        }
    }

    /// Check collision between two rectangles
    /// Shorter alias name: [Self::overlap]
    #[inline(always)]
    #[must_use]
    pub fn check_collision_recs(self, other: Rectangle) -> bool {
        //unsafe { ffi::CheckCollisionRecs(self.into(), other.into()) }
        let rec1 = self;
        let rec2 = other;
        (rec1.x < (rec2.x + rec2.width) && (rec1.x + rec1.width) > rec2.x)
            && (rec1.y < (rec2.y + rec2.height) && (rec1.y + rec1.height) > rec2.y)
    }

    /// Check collision between two rectangles
    /// Alias of [Self::check_collision_recs]
    /// Use [Self::get_overlap_area] if you want the region of collision
    #[inline(always)]
    #[must_use]
    pub fn overlap(self, other: Rectangle) -> bool {
        self.check_collision_recs(other)
    }

    /// Checks collision between circle and rectangle.
    /// Shorter alias name: [Self::overlaps_circle]
    #[inline(always)]
    #[must_use]
    pub fn check_collision_circle_rec(self, center: Vector2, radius: f32) -> bool {
        //unsafe { ffi::CheckCollisionCircleRec(center.into(), radius, self.into()) }
        let rec = self;
        let collision;

        let rec_center_x = rec.x + rec.width / 2.0;
        let rec_center_y = rec.y + rec.height / 2.0;

        let dx = (center.x - rec_center_x).abs();
        let dy = (center.y - rec_center_y).abs();

        if dx > (rec.width / 2.0 + radius) {
            return false;
        }
        if dy > (rec.height / 2.0 + radius) {
            return false;
        }

        if dx <= (rec.width / 2.0) {
            return true;
        }
        if dy <= (rec.height / 2.0) {
            return true;
        }

        let corner_distance_sq = (dx - rec.width / 2.0) * (dx - rec.width / 2.0)
            + (dy - rec.height / 2.0) * (dy - rec.height / 2.0);

        collision = corner_distance_sq <= (radius * radius);

        return collision;
    }

    #[inline(always)]
    #[must_use]
    /// Checks collision between circle and rectangle.
    /// alias for [Self::check_collision_circle_rec]
    pub fn overlaps_circle(self, center: Vector2, radius: f32) -> bool {
        self.check_collision_circle_rec(center, radius)
    }

    /// Checks if point is inside rectangle.
    /// Shorter alias name: [Self::contains_point]
    #[inline(always)]
    #[must_use]
    pub fn check_collision_point_rec(self, point: Vector2) -> bool {
        (point.x >= self.x)
            && (point.x < (self.x + self.width))
            && (point.y >= self.y)
            && (point.y < (self.y + self.height))
    }

    /// Checks if point is inside rectangle.
    /// alias for [Self::check_collision_point_rec]
    #[inline(always)]
    #[must_use]
    pub fn contains_point(self, point: Vector2) -> bool {
        self.check_collision_point_rec(point)
    }
    /// Gets the overlap between two colliding rectangles.
    /// Shorter alias name: [Self::get_overlap_area]
    /// ```rust
    /// use raylib::types::Rectangle;
    /// let r1 = Rectangle::new(0.0, 0.0, 10.0, 10.0);
    /// let r2 = Rectangle::new(20.0, 20.0, 10.0, 10.0);
    /// assert_eq!(None, r1.get_collision_rec(r2));
    /// assert_eq!(Some(r1), r1.get_collision_rec(r1));
    /// ```
    #[inline]
    #[must_use]
    pub fn get_collision_rec(self, other: Rectangle) -> Option<Self> {
        //unsafe { ffi::GetCollisionRec(self.into(), other.into()) }
        let rec1 = self;
        let rec2 = other;

        let left = if rec1.x > rec2.x { rec1.x } else { rec2.x };
        let right1 = rec1.x + rec1.width;
        let right2 = rec2.x + rec2.width;
        let right = if right1 < right2 { right1 } else { right2 };
        let top = if rec1.y > rec2.y { rec1.y } else { rec2.y };
        let bottom1 = rec1.y + rec1.height;
        let bottom2 = rec2.y + rec2.height;
        let bottom = if bottom1 < bottom2 { bottom1 } else { bottom2 };

        if (left < right) && (top < bottom) {
            let overlap = Rectangle::new(left, top, right - left, bottom - top);
            return Some(overlap);
        }
        return None;
    }
    #[inline]
    #[must_use]
    /// Gets the overlap between two colliding rectangles.
    /// Shorter alias name: [Self::get_collision_rec]
    /// Use [Self::overlap] if you don't care about the overlap area
    pub fn get_overlap_area(self, other: Rectangle) -> Option<Self> {
        self.get_collision_rec(other)
    }
}

#[must_use]
#[inline(always)]
/// Shorthand for creating a rectangle [Rectangle]
pub const fn rectf(x: f32, y: f32, width: f32, height: f32) -> Rectangle {
    Rectangle {
        x,
        y,
        width,
        height,
    }
}

#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[derive(Debug, Clone, PartialEq, Eq)]
#[repr(C)]
pub struct Image {
    pub data: Vec<u8>,
    pub width: i32,
    pub height: i32,
    pub mipmaps: i32,
    pub format: i32,
}

impl Default for Image {
    fn default() -> Self {
        Self {
            data: Vec::new(),
            width: 0,
            height: 0,
            mipmaps: 1,
            format: 0,
        }
    }
}

impl Image {
    #[must_use]
    pub fn new(data: Vec<u8>, width: i32, height: i32, mipmaps: i32, format: i32) -> Self {
        Self {
            data,
            width,
            height,
            mipmaps,
            format,
        }
    }
    #[must_use]
    pub fn is_data_null(&self) -> bool {
        self.data.is_empty()
    }
    pub fn gen_image_color(width: i32, height: i32, color: Color) -> Image {
        let format = PixelFormat::PIXELFORMAT_UNCOMPRESSED_R8G8B8A8;
        let dims = usize::try_from(width)
            .ok()
            .and_then(|w| usize::try_from(height).ok().and_then(|h| w.checked_mul(h)))
            .and_then(|pixels| pixels.checked_mul(4))
            .expect("image dimensions exceed addressable memory");
        let mut data = Vec::with_capacity(dims);
        for _ in 0..(dims / 4) {
            data.push(color.r);
            data.push(color.g);
            data.push(color.b);
            data.push(color.a);
        }
        Self {
            width,
            height,
            data,
            mipmaps: 1,
            format: format as i32,
        }
    }
    pub fn export_image_to_memory(&self, file_ext: &str) -> Option<Vec<u8>> {
        ExportImageToMemory(self, file_ext)
    }

    #[must_use]
    pub fn image_from_image(&self, rec: Rectangle) -> Image {
        unsafe { ImageFromImage(self, rec) }
    }

    #[must_use]
    pub fn load_image_colors(&self) -> Vec<Color> {
        LoadImageColors(self)
    }

    #[must_use]
    pub fn is_image_valid(&self) -> bool {
        IsImageValid(self)
    }

    pub fn unload_image(&mut self) {
        UnloadImage(self);
    }

    pub fn export_image<P: AsRef<std::path::Path>>(&self, path: P) {
        if let Some(path) = path_to_str(path.as_ref()) {
            ExportImage(self, path);
        }
    }

    #[must_use]
    pub fn load_texture_from_image(&self) -> Texture {
        LoadTextureFromImage(self)
    }

    #[must_use]
    pub fn load_font_from_image(&self, key: Color, first_char: i32) -> Font {
        unsafe { LoadFontFromImage(self, key, first_char) }
    }
}

#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(C)]
/// Texture Array
pub struct Texture {
    pub id: u32,
    pub width: i32,
    pub height: i32,
    pub mipmaps: i32,
    pub format: i32,
    /// count of how many layers this texture has
    pub layer: i32,
}
pub type Texture2D = Texture;
pub type TextureCubemap = Texture;

impl Default for Texture {
    fn default() -> Self {
        Self {
            id: 0,
            width: 0,
            height: 0,
            mipmaps: 1,
            format: 0,
            layer: 1,
        }
    }
}

impl Texture {
    /// Allocate GPU storage for a 2D texture array without uploading pixel data.
    ///
    /// Every layer and mip level starts with unspecified contents. Populate the
    /// array later with [`Self::update_texture_layer`] or
    /// [`Self::update_texture_layer_from_image`] and call
    /// [`Self::gen_texture_mipmaps`] after filling the base level if mipmaps are
    /// needed. Unlike [`crate::textures::load_texture_array_from_images`], this
    /// constructor never uploads image contents.
    ///
    /// Invalid dimensions, format, mipmap count, or layer count return an
    /// invalid texture (id 0) before any GL call. A layer count above the
    /// context's `MAX_ARRAY_TEXTURE_LAYERS` also produces an invalid texture.
    #[must_use]
    pub fn gen_texture_array(
        width: i32,
        height: i32,
        format: PixelFormat,
        mipmaps: i32,
        layers: i32,
    ) -> Texture {
        LoadTextureArray(width, height, format as i32, mipmaps, layers)
    }

    #[must_use]
    pub fn is_texture_valid(&self) -> bool {
        IsTextureValid(*self)
    }

    pub fn unload_texture(&mut self) {
        UnloadTexture(self);
    }

    /// Read back layer 0 as a single 2D image.
    #[must_use]
    pub fn load_image_from_texture(&self) -> Image {
        unsafe { LoadImageFromTexture(*self) }
    }

    /// Read back a selected 2D-array layer as a single 2D image.
    /// Invalid layers return an empty image without calling GL.
    #[must_use]
    pub fn load_image_from_texture_layer(&self, layer: i32) -> Image {
        unsafe { LoadImageFromTextureLayer(*self, layer) }
    }

    /// Update one complete base level for every layer of the texture.
    /// The input is layer-contiguous: layer 0's base level, then layer 1's, etc.
    pub fn update_texture(&self, pixels: &[u8]) {
        unsafe { UpdateTexture(*self, pixels) }
    }

    /// Update one complete base level for a selected array layer.
    pub fn update_texture_layer(&self, layer: i32, pixels: &[u8]) {
        unsafe { UpdateTextureLayer(*self, layer, pixels) }
    }

    /// Upload the base level of an image into one layer of this texture.
    ///
    /// The image must be valid and match this texture's width, height, and
    /// pixel format. Other layers and mip levels are left untouched. Returns
    /// false without calling GL if the layer or image does not match.
    pub fn update_texture_layer_from_image(&self, layer: i32, image: &Image) -> bool {
        UpdateTextureLayerFromImage(*self, layer, image)
    }

    /// Update a rectangle in layer 0.
    pub fn update_texture_rec(&self, rec: Rectangle, pixels: &[u8]) {
        unsafe { UpdateTextureRec(*self, rec, pixels) }
    }

    /// Update a rectangle in a selected array layer.
    pub fn update_texture_rec_layer(&self, layer: i32, rec: Rectangle, pixels: &[u8]) {
        unsafe { UpdateTextureRecLayer(*self, layer, rec, pixels) }
    }

    pub fn gen_texture_mipmaps(&mut self) {
        unsafe { GenTextureMipmaps(self) }
    }

    pub fn set_texture_filter(&self, filter: TextureFilter) {
        unsafe { SetTextureFilter(*self, filter as i32) }
    }

    pub fn set_texture_wrap(&self, wrap: TextureWrap) {
        unsafe { SetTextureWrap(*self, wrap as i32) }
    }

    pub fn set_shapes_texture(&self, rec: Rectangle) {
        unsafe { SetShapesTexture(*self, rec) }
    }
    #[must_use]
    /// produces the width and height
    pub fn wh(&self) -> Vector2 {
        Vector2::new(self.width as f32, self.height as f32)
    }
}

impl AsRef<Texture2D> for Texture {
    fn as_ref(&self) -> &Texture2D {
        self
    }
}

impl AsMut<Texture2D> for Texture {
    fn as_mut(&mut self) -> &mut Texture2D {
        self
    }
}

impl RaylibTexture2D for Texture {}

impl AsRef<Texture2D> for RenderTexture {
    fn as_ref(&self) -> &Texture2D {
        &self.texture
    }
}

impl AsMut<Texture2D> for RenderTexture {
    fn as_mut(&mut self) -> &mut Texture2D {
        &mut self.texture
    }
}

impl RaylibTexture2D for RenderTexture {}

impl RenderTexture {
    /// Shared reference to the color buffer texture.
    #[inline]
    #[must_use]
    pub fn texture(&self) -> &Texture2D {
        &self.texture
    }

    /// Mutable reference to the color buffer texture.
    #[inline]
    pub fn texture_mut(&mut self) -> &mut Texture2D {
        &mut self.texture
    }

    #[must_use]
    pub fn is_render_texture_valid(&self) -> bool {
        IsRenderTextureValid(self.clone())
    }

    pub fn unload_render_texture(self) {
        unsafe { UnloadRenderTexture(self) }
    }
}

#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[derive(Debug, Clone, PartialEq, Eq)]
#[repr(C)]
pub struct RenderTexture {
    pub id: u32,
    pub texture: Texture,
    pub depth: Texture,
}
pub type RenderTexture2D = RenderTexture;
pub trait RaylibTexture2D: AsRef<Texture2D> + AsMut<Texture2D> {
    /// Texture base width
    #[inline]
    #[must_use]
    fn width(&self) -> i32 {
        self.as_ref().width
    }

    /// Texture base height
    #[inline]
    #[must_use]
    fn height(&self) -> i32 {
        self.as_ref().height
    }

    /// Mipmap levels, 1 by default
    #[inline]
    #[must_use]
    fn mipmaps(&self) -> i32 {
        self.as_ref().mipmaps
    }

    /// Data format (PixelFormat type)
    #[inline]
    #[must_use]
    fn format(&self) -> i32 {
        self.as_ref().format
    }

    /// Updates GPU texture with layer-contiguous base-level data for all layers.
    #[inline]
    fn update_texture(&mut self, pixels: &[u8]) {
        self.as_ref().update_texture(pixels);
    }

    /// Update a layer-0 GPU texture rectangle with new data
    fn update_texture_rec(&mut self, rec: Rectangle, pixels: &[u8]) {
        self.as_ref().update_texture_rec(rec, pixels);
    }

    /// Number of 2D array layers (ordinary textures have one).
    #[inline]
    #[must_use]
    fn layer(&self) -> i32 {
        self.as_ref().layer
    }

    /// Update one complete base level for a selected array layer.
    fn update_texture_layer(&mut self, layer: i32, pixels: &[u8]) {
        self.as_ref().update_texture_layer(layer, pixels);
    }

    /// Upload the base level of an image into one array layer after validation.
    fn update_texture_layer_from_image(&mut self, layer: i32, image: &Image) -> bool {
        self.as_ref().update_texture_layer_from_image(layer, image)
    }

    /// Update a rectangle in a selected array layer.
    fn update_texture_rec_layer(&mut self, layer: i32, rec: Rectangle, pixels: &[u8]) {
        self.as_ref().update_texture_rec_layer(layer, rec, pixels);
    }

    /// Read back a selected array layer as a single 2D image.
    fn load_image_layer(&self, layer: i32) -> Image {
        self.as_ref().load_image_from_texture_layer(layer)
    }

    /// Gets layer-0 pixel data from the GPU texture and returns an `Image`.
    /// Fairly sure this would never fail. If it does wrap in result.
    #[inline]
    #[must_use]
    fn load_image(&self) -> Image {
        self.as_ref().load_image_from_texture()
    }

    /// Generates GPU mipmaps for a `texture`.
    #[inline]
    fn gen_texture_mipmaps(&mut self) {
        self.as_mut().gen_texture_mipmaps();
    }

    /// Sets global `texture` scaling filter mode.
    #[inline]
    fn set_texture_filter(&self, filter_mode: TextureFilter) {
        self.as_ref().set_texture_filter(filter_mode);
    }

    /// Sets global texture wrapping mode.
    #[inline]
    fn set_texture_wrap(&self, wrap_mode: TextureWrap) {
        self.as_ref().set_texture_wrap(wrap_mode);
    }

    // Check if a texture is valid (loaded in GPU)
    //#[inline]
    //fn is_texture_valid(&self) -> bool {
    //    is_texture_valid(self.texture)
    //}
}
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(C)]
pub enum CameraProjection {
    CAMERA_PERSPECTIVE = 0,
    CAMERA_ORTHOGRAPHIC,
}

#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(C)]
pub enum CameraMode {
    CAMERA_CUSTOM = 0,
    CAMERA_FREE,
    CAMERA_ORBITAL,
    CAMERA_FIRST_PERSON,
    CAMERA_THIRD_PERSON,
}

#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[derive(Debug, Clone, Copy, PartialEq)]
#[repr(C)]
pub struct Camera3D {
    pub position: Vector3,
    pub target: Vector3,
    pub up: Vector3,
    pub fovy: f32,
    pub projection: i32,
}
pub type Camera = Camera3D;

impl Camera3D {
    #[must_use]
    pub fn get_camera_matrix(self) -> Matrix {
        GetCameraMatrix(self)
    }

    #[must_use]
    pub fn get_screen_to_world_ray(self, position: Vector2) -> Ray {
        unsafe { GetScreenToWorldRay(position, self) }
    }

    #[must_use]
    pub fn get_screen_to_world_ray_ex(self, position: Vector2, width: i32, height: i32) -> Ray {
        unsafe { GetScreenToWorldRayEx(position, self, width, height) }
    }

    #[must_use]
    pub fn get_world_to_screen(self, position: Vector3) -> Vector2 {
        unsafe { GetWorldToScreen(position, self) }
    }

    #[must_use]
    pub fn get_world_to_screen_ex(self, position: Vector3, width: i32, height: i32) -> Vector2 {
        unsafe { GetWorldToScreenEx(position, self, width, height) }
    }

    /// Updates this camera using raylib's built-in camera controls.
    ///
    /// This reads process-global mouse and keyboard state, so it must be called
    /// from the main thread while a raylib window is active.
    pub fn update(&mut self, mode: CameraMode) {
        unsafe { crate::rcamera::UpdateCamera(self, mode as i32) }
    }
}

#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[derive(Debug, Clone, Copy, PartialEq, Default)]
#[repr(C)]
pub struct Camera2D {
    pub offset: Vector2,
    pub target: Vector2,
    pub rotation: f32,
    pub zoom: f32,
}

impl Camera2D {
    #[must_use]
    pub fn get_camera_matrix_2d(self) -> Matrix {
        GetCameraMatrix2D(self)
    }

    pub fn get_world_to_screen_2d(&self, position: Vector2) -> Vector2 {
        GetWorldToScreen2D(position, *self)
    }

    #[must_use]
    pub fn get_screen_to_world_2d(self, position: Vector2) -> Vector2 {
        GetScreenToWorld2D(position, self)
    }
}

#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[repr(C)]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum NPatchLayout {
    NinePatch = 0,        // Npatch layout: 3x3 tiles
    ThreePatchVertical,   // Npatch layout: 1x3 tiles
    ThreePatchHorizontal, // Npatch layout: 3x1 tiles
}

#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[repr(C)]
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct NPatchInfo {
    pub source: Rectangle, // Texture source rectangle
    pub left: i32,         // Left border offset
    pub top: i32,          // Top border offset
    pub right: i32,        // Right border offset
    pub bottom: i32,       // Bottom border offset
    pub layout: i32,       // Layout of the n-patch: 3x3, 1x3 or 3x1
}

#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[repr(C)]
#[derive(Debug, Clone, Default)]
pub struct GlyphInfo {
    pub value: i32,
    pub offset_x: i32,
    pub offset_y: i32,
    pub advance_x: i32,
    pub image: Image,
}

#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[repr(C)]
#[derive(Debug, Clone)]
pub struct Font {
    pub baseSize: i32,
    pub glyphCount: i32,
    pub glyphPadding: i32,
    pub texture: Texture,
    pub recs: Vec<Rectangle>,
    pub glyphs: Vec<GlyphInfo>,
}
impl Font {
    #[must_use]
    pub fn measure_text(&self, text: &str, font_size: f32, spacing: f32) -> Vector2 {
        self.measure_text_ex(text, font_size, spacing)
    }

    #[must_use]
    pub fn measure_text_ex(&self, text: &str, font_size: f32, spacing: f32) -> Vector2 {
        MeasureTextEx(self, text, font_size, spacing)
    }

    pub fn unload_font(&mut self) {
        UnloadFont(self);
    }

    #[must_use]
    pub fn is_font_valid(&self) -> bool {
        IsFontValid(self)
    }

    #[must_use]
    pub fn get_glyph_index(&self, codepoint: i32) -> usize {
        GetGlyphIndex(self, codepoint)
    }

    #[must_use]
    pub fn get_glyph_info(&self, codepoint: i32) -> &GlyphInfo {
        GetGlyphInfo(self, codepoint)
    }

    #[must_use]
    pub fn get_glyph_atlas_rec(&self, codepoint: i32) -> Rectangle {
        GetGlyphAtlasRec(self, codepoint)
    }

    #[must_use]
    pub fn measure_text_codepoints(
        &self,
        codepoints: &[i32],
        font_size: f32,
        spacing: f32,
    ) -> Vector2 {
        MeasureTextCodepoints(self, codepoints, font_size, spacing)
    }
}

#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[repr(u32)]
#[derive(Debug, Copy, Clone, Hash, PartialEq, Eq)]
#[rustfmt::skip]
pub enum ConfigFlags {
    FLAG_FULLSCREEN_MODE            = 0x00000002,   // Set to run program in fullscreen
    FLAG_WINDOW_RESIZABLE            = 0x00000004,   // Set to allow resizable window
    FLAG_WINDOW_UNDECORATED          = 0x00000008,   // Set to disable window decoration (frame and buttons)
    FLAG_WINDOW_TRANSPARENT          = 0x00000010,   // Set to allow transparent framebuffer
    FLAG_MSAA_4X_HINT                = 0x00000020,   // Set to try enabling MSAA 4X
    FLAG_VSYNC_HINT                  = 0x00000040,   // Set to try enabling V-Sync on GPU
    FLAG_WINDOW_HIDDEN               = 0x00000080,   // Set to hide window
    FLAG_WINDOW_ALWAYS_RUN            = 0x00000100,   // Set to allow windows running while minimized
    FLAG_WINDOW_MINIMIZED             = 0x00000200,   // Set to minimize window (iconify)
    FLAG_WINDOW_MAXIMIZED             = 0x00000400,   // Set to maximize window (expanded to monitor)
    FLAG_WINDOW_UNFOCUSED             = 0x00000800,   // Set to window non focused
    FLAG_WINDOW_TOPMOST               = 0x00001000,   // Set to window always on top
    FLAG_WINDOW_HIGHDPI               = 0x00002000,   // Set to support HighDPI
    FLAG_WINDOW_MOUSE_PASSTHROUGH    = 0x00004000,   // Set to support mouse passthrough, only supported when FLAG_WINDOW_UNDECORATED
    FLAG_BORDERLESS_WINDOWED_MODE     = 0x00008000,   // Set to run program in borderless windowed mode
    FLAG_INTERLACED_HINT              = 0x00010000,   // Set to try enabling interlaced video format (for V3D)
    FLAG_GL_CONTEXT_DEBUG                 = 0x00020000,
}
impl ConfigFlags {
    #[must_use]
    pub fn is_window_state(self) -> bool {
        unsafe { IsWindowState(self as u32) }
    }
}
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[repr(u32)]
#[derive(Debug, Copy, Clone, Hash, PartialEq, Eq, Default)]
pub enum TraceLogLevel {
    #[default]
    LOG_ALL = 0,
    LOG_TRACE = 1,
    LOG_DEBUG = 2,
    LOG_INFO = 3,
    LOG_WARNING = 4,
    LOG_ERROR = 5,
    LOG_FATAL = 6,
    LOG_NONE = 7,
}
impl TraceLogLevel {
    pub fn set_trace_log_level(self) {
        unsafe { SetTraceLogLevel(self as i32) }
    }

    pub fn trace_log(self, text: std::fmt::Arguments<'_>) {
        TraceLog(self as i32, text);
    }
}
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[repr(u32)]
#[derive(Debug, Copy, Clone, Hash, PartialEq, Eq, strum_macros::FromRepr)]
pub enum KeyboardKey {
    KEY_NULL = 0,
    KEY_APOSTROPHE = 39,
    KEY_COMMA = 44,
    KEY_MINUS = 45,
    KEY_PERIOD = 46,
    KEY_SLASH = 47,
    KEY_ZERO = 48,
    KEY_ONE = 49,
    KEY_TWO = 50,
    KEY_THREE = 51,
    KEY_FOUR = 52,
    KEY_FIVE = 53,
    KEY_SIX = 54,
    KEY_SEVEN = 55,
    KEY_EIGHT = 56,
    KEY_NINE = 57,
    KEY_SEMICOLON = 59,
    KEY_EQUAL = 61,
    KEY_A = 65,
    KEY_B = 66,
    KEY_C = 67,
    KEY_D = 68,
    KEY_E = 69,
    KEY_F = 70,
    KEY_G = 71,
    KEY_H = 72,
    KEY_I = 73,
    KEY_J = 74,
    KEY_K = 75,
    KEY_L = 76,
    KEY_M = 77,
    KEY_N = 78,
    KEY_O = 79,
    KEY_P = 80,
    KEY_Q = 81,
    KEY_R = 82,
    KEY_S = 83,
    KEY_T = 84,
    KEY_U = 85,
    KEY_V = 86,
    KEY_W = 87,
    KEY_X = 88,
    KEY_Y = 89,
    KEY_Z = 90,
    KEY_LEFT_BRACKET = 91,
    KEY_BACKSLASH = 92,
    KEY_RIGHT_BRACKET = 93,
    KEY_GRAVE = 96,
    KEY_SPACE = 32,
    KEY_ESCAPE = 256,
    KEY_ENTER = 257,
    KEY_TAB = 258,
    KEY_BACKSPACE = 259,
    KEY_INSERT = 260,
    KEY_DELETE = 261,
    KEY_RIGHT = 262,
    KEY_LEFT = 263,
    KEY_DOWN = 264,
    KEY_UP = 265,
    KEY_PAGE_UP = 266,
    KEY_PAGE_DOWN = 267,
    KEY_HOME = 268,
    KEY_END = 269,
    KEY_CAPS_LOCK = 280,
    KEY_SCROLL_LOCK = 281,
    KEY_NUM_LOCK = 282,
    KEY_PRINT_SCREEN = 283,
    KEY_PAUSE = 284,
    KEY_F1 = 290,
    KEY_F2 = 291,
    KEY_F3 = 292,
    KEY_F4 = 293,
    KEY_F5 = 294,
    KEY_F6 = 295,
    KEY_F7 = 296,
    KEY_F8 = 297,
    KEY_F9 = 298,
    KEY_F10 = 299,
    KEY_F11 = 300,
    KEY_F12 = 301,
    KEY_LEFT_SHIFT = 340,
    KEY_LEFT_CONTROL = 341,
    KEY_LEFT_ALT = 342,
    KEY_LEFT_SUPER = 343,
    KEY_RIGHT_SHIFT = 344,
    KEY_RIGHT_CONTROL = 345,
    KEY_RIGHT_ALT = 346,
    KEY_RIGHT_SUPER = 347,
    KEY_KB_MENU = 348,
    KEY_KP_0 = 320,
    KEY_KP_1 = 321,
    KEY_KP_2 = 322,
    KEY_KP_3 = 323,
    KEY_KP_4 = 324,
    KEY_KP_5 = 325,
    KEY_KP_6 = 326,
    KEY_KP_7 = 327,
    KEY_KP_8 = 328,
    KEY_KP_9 = 329,
    KEY_KP_DECIMAL = 330,
    KEY_KP_DIVIDE = 331,
    KEY_KP_MULTIPLY = 332,
    KEY_KP_SUBTRACT = 333,
    KEY_KP_ADD = 334,
    KEY_KP_ENTER = 335,
    KEY_KP_EQUAL = 336,
    KEY_BACK = 4,
    KEY_MENU = 5,
    KEY_VOLUME_UP = 24,
    KEY_VOLUME_DOWN = 25,
}
impl KeyboardKey {
    #[must_use]
    pub fn is_key_pressed(self) -> bool {
        is_key_pressed(self)
    }

    #[must_use]
    pub fn is_key_pressed_repeat(self) -> bool {
        is_key_pressed_repeat(self)
    }

    #[must_use]
    pub fn is_key_down(self) -> bool {
        is_key_down(self)
    }

    #[must_use]
    pub fn is_key_released(self) -> bool {
        is_key_released(self)
    }

    #[must_use]
    pub fn is_key_up(self) -> bool {
        is_key_up(self)
    }

    pub fn set_exit_key(self) {
        set_exit_key(self);
    }

    #[must_use]
    pub fn get_key_name(self) -> String {
        get_key_name(self)
    }
}
impl From<KeyboardKey> for i32 {
    fn from(val: KeyboardKey) -> Self {
        val as i32
    }
}
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[repr(u32)]
#[derive(Debug, Copy, Clone, Hash, PartialEq, Eq)]
pub enum MouseButton {
    MOUSE_BUTTON_LEFT = 0,
    MOUSE_BUTTON_RIGHT = 1,
    MOUSE_BUTTON_MIDDLE = 2,
    MOUSE_BUTTON_SIDE = 3,
    MOUSE_BUTTON_EXTRA = 4,
    MOUSE_BUTTON_FORWARD = 5,
    MOUSE_BUTTON_BACK = 6,
}
impl MouseButton {
    #[must_use]
    pub fn is_mouse_button_pressed(self) -> bool {
        is_mouse_button_pressed(self)
    }

    #[must_use]
    pub fn is_mouse_button_down(self) -> bool {
        is_mouse_button_down(self)
    }

    #[must_use]
    pub fn is_mouse_button_released(self) -> bool {
        is_mouse_button_released(self)
    }

    #[must_use]
    pub fn is_mouse_button_up(self) -> bool {
        is_mouse_button_up(self)
    }
}
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[repr(u32)]
#[derive(Debug, Copy, Clone, Hash, PartialEq, Eq)]
pub enum MouseCursor {
    MOUSE_CURSOR_DEFAULT = 0,
    MOUSE_CURSOR_ARROW = 1,
    MOUSE_CURSOR_IBEAM = 2,
    MOUSE_CURSOR_CROSSHAIR = 3,
    MOUSE_CURSOR_POINTING_HAND = 4,
    MOUSE_CURSOR_RESIZE_EW = 5,
    MOUSE_CURSOR_RESIZE_NS = 6,
    MOUSE_CURSOR_RESIZE_NWSE = 7,
    MOUSE_CURSOR_RESIZE_NESW = 8,
    MOUSE_CURSOR_RESIZE_ALL = 9,
    MOUSE_CURSOR_NOT_ALLOWED = 10,
}
impl MouseCursor {
    pub fn set_mouse_cursor(self) {
        set_mouse_cursor(self);
    }
}
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[repr(u32)]
#[derive(Debug, Copy, Clone, Hash, PartialEq, Eq)]
pub enum GamepadButton {
    GAMEPAD_BUTTON_UNKNOWN = 0,      // Unknown button, for error checking
    GAMEPAD_BUTTON_LEFT_FACE_UP,     // Gamepad left DPAD up button
    GAMEPAD_BUTTON_LEFT_FACE_RIGHT,  // Gamepad left DPAD right button
    GAMEPAD_BUTTON_LEFT_FACE_DOWN,   // Gamepad left DPAD down button
    GAMEPAD_BUTTON_LEFT_FACE_LEFT,   // Gamepad left DPAD left button
    GAMEPAD_BUTTON_RIGHT_FACE_UP,    // Gamepad right button up (i.e. PS3: Triangle, Xbox: Y)
    GAMEPAD_BUTTON_RIGHT_FACE_RIGHT, // Gamepad right button right (i.e. PS3: Circle, Xbox: B)
    GAMEPAD_BUTTON_RIGHT_FACE_DOWN,  // Gamepad right button down (i.e. PS3: Cross, Xbox: A)
    GAMEPAD_BUTTON_RIGHT_FACE_LEFT,  // Gamepad right button left (i.e. PS3: Square, Xbox: X)
    GAMEPAD_BUTTON_LEFT_TRIGGER_1, // Gamepad top/back trigger left (first), it could be a trailing button
    GAMEPAD_BUTTON_LEFT_TRIGGER_2, // Gamepad top/back trigger left (second), it could be a trailing button
    GAMEPAD_BUTTON_RIGHT_TRIGGER_1, // Gamepad top/back trigger right (first), it could be a trailing button
    GAMEPAD_BUTTON_RIGHT_TRIGGER_2, // Gamepad top/back trigger right (second), it could be a trailing button
    GAMEPAD_BUTTON_MIDDLE_LEFT,     // Gamepad center buttons, left one (i.e. PS3: Select)
    GAMEPAD_BUTTON_MIDDLE,          // Gamepad center buttons, middle one (i.e. PS3: PS, Xbox: XBOX)
    GAMEPAD_BUTTON_MIDDLE_RIGHT,    // Gamepad center buttons, right one (i.e. PS3: Start)
    GAMEPAD_BUTTON_LEFT_THUMB,      // Gamepad joystick pressed button left
    GAMEPAD_BUTTON_RIGHT_THUMB,     // Gamepad joystick pressed button right
}
impl GamepadButton {
    #[must_use]
    pub fn is_gamepad_button_pressed(self, gamepad: i32) -> bool {
        is_gamepad_button_pressed(gamepad, self)
    }

    #[must_use]
    pub fn is_gamepad_button_down(self, gamepad: i32) -> bool {
        is_gamepad_button_down(gamepad, self)
    }

    #[must_use]
    pub fn is_gamepad_button_released(self, gamepad: i32) -> bool {
        is_gamepad_button_released(gamepad, self)
    }

    #[must_use]
    pub fn is_gamepad_button_up(self, gamepad: i32) -> bool {
        is_gamepad_button_up(gamepad, self)
    }
}
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[repr(u32)]
#[derive(Debug, Copy, Clone, Hash, PartialEq, Eq)]
pub enum GamepadAxis {
    GAMEPAD_AXIS_LEFT_X = 0,
    GAMEPAD_AXIS_LEFT_Y = 1,
    GAMEPAD_AXIS_RIGHT_X = 2,
    GAMEPAD_AXIS_RIGHT_Y = 3,
    GAMEPAD_AXIS_LEFT_TRIGGER = 4,
    GAMEPAD_AXIS_RIGHT_TRIGGER = 5,
}
impl GamepadAxis {
    #[must_use]
    pub fn get_gamepad_axis_movement(self, gamepad: i32) -> f32 {
        get_gamepad_axis_movement(gamepad, self)
    }
}
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[repr(u32)]
#[derive(Debug, Copy, Clone, Hash, PartialEq, Eq)]
pub enum MaterialMapIndex {
    MATERIAL_MAP_ALBEDO = 0,
    MATERIAL_MAP_METALNESS = 1,
    MATERIAL_MAP_NORMAL = 2,
    MATERIAL_MAP_ROUGHNESS = 3,
    MATERIAL_MAP_OCCLUSION = 4,
    MATERIAL_MAP_EMISSION = 5,
    MATERIAL_MAP_HEIGHT = 6,
    MATERIAL_MAP_CUBEMAP = 7,
    MATERIAL_MAP_IRRADIANCE = 8,
    MATERIAL_MAP_PREFILTER = 9,
    MATERIAL_MAP_BRDF = 10,
}
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[repr(u32)]
#[derive(Debug, Copy, Clone, Hash, PartialEq, Eq)]
pub enum ShaderLocationIndex {
    SHADER_LOC_VERTEX_POSITION = 0,
    SHADER_LOC_VERTEX_TEXCOORD01 = 1,
    SHADER_LOC_VERTEX_TEXCOORD02 = 2,
    SHADER_LOC_VERTEX_NORMAL = 3,
    SHADER_LOC_VERTEX_TANGENT = 4,
    SHADER_LOC_VERTEX_COLOR = 5,
    SHADER_LOC_MATRIX_MVP = 6,
    SHADER_LOC_MATRIX_VIEW = 7,
    SHADER_LOC_MATRIX_PROJECTION = 8,
    SHADER_LOC_MATRIX_MODEL = 9,
    SHADER_LOC_MATRIX_NORMAL = 10,
    SHADER_LOC_VECTOR_VIEW = 11,
    SHADER_LOC_COLOR_DIFFUSE = 12,
    SHADER_LOC_COLOR_SPECULAR = 13,
    SHADER_LOC_COLOR_AMBIENT = 14,
    SHADER_LOC_MAP_ALBEDO = 15,
    SHADER_LOC_MAP_METALNESS = 16,
    SHADER_LOC_MAP_NORMAL = 17,
    SHADER_LOC_MAP_ROUGHNESS = 18,
    SHADER_LOC_MAP_OCCLUSION = 19,
    SHADER_LOC_MAP_EMISSION = 20,
    SHADER_LOC_MAP_HEIGHT = 21,
    SHADER_LOC_MAP_CUBEMAP = 22,
    SHADER_LOC_MAP_IRRADIANCE = 23,
    SHADER_LOC_MAP_PREFILTER = 24,
    SHADER_LOC_MAP_BRDF = 25,
    SHADER_LOC_VERTEX_BONEIDS = 26,
    SHADER_LOC_VERTEX_BONEWEIGHTS = 27,
    SHADER_LOC_MATRIX_BONETRANSFORMS = 28,
    SHADER_LOC_VERTEX_INSTANCETRANSFORM = 29,
}
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[repr(u32)]
#[derive(Debug, Copy, Clone, Hash, PartialEq, Eq)]
pub enum ShaderUniformDataType {
    SHADER_UNIFORM_FLOAT = 0,
    SHADER_UNIFORM_VEC2 = 1,
    SHADER_UNIFORM_VEC3 = 2,
    SHADER_UNIFORM_VEC4 = 3,
    SHADER_UNIFORM_INT = 4,
    SHADER_UNIFORM_IVEC2 = 5,
    SHADER_UNIFORM_IVEC3 = 6,
    SHADER_UNIFORM_IVEC4 = 7,
    SHADER_UNIFORM_UINT = 8,
    SHADER_UNIFORM_UIVEC2 = 9,
    SHADER_UNIFORM_UIVEC3 = 10,
    SHADER_UNIFORM_UIVEC4 = 11,
    SHADER_UNIFORM_SAMPLER2D = 12,
}

mod shader_uniform_sealed {
    pub trait Sealed {}
}

/// A value whose layout matches a shader uniform type.
pub trait ShaderUniformValue: Copy + shader_uniform_sealed::Sealed {
    const UNIFORM_TYPE: ShaderUniformDataType;
}

macro_rules! impl_shader_uniform_value {
    ($ty:ty, $uniform_type:ident) => {
        impl shader_uniform_sealed::Sealed for $ty {}
        impl ShaderUniformValue for $ty {
            const UNIFORM_TYPE: ShaderUniformDataType = ShaderUniformDataType::$uniform_type;
        }
    };
}

impl_shader_uniform_value!(f32, SHADER_UNIFORM_FLOAT);
impl_shader_uniform_value!([f32; 2], SHADER_UNIFORM_VEC2);
impl_shader_uniform_value!([f32; 3], SHADER_UNIFORM_VEC3);
impl_shader_uniform_value!([f32; 4], SHADER_UNIFORM_VEC4);
impl_shader_uniform_value!(i32, SHADER_UNIFORM_INT);
impl_shader_uniform_value!([i32; 2], SHADER_UNIFORM_IVEC2);
impl_shader_uniform_value!([i32; 3], SHADER_UNIFORM_IVEC3);
impl_shader_uniform_value!([i32; 4], SHADER_UNIFORM_IVEC4);
impl_shader_uniform_value!(u32, SHADER_UNIFORM_UINT);
impl_shader_uniform_value!([u32; 2], SHADER_UNIFORM_UIVEC2);
impl_shader_uniform_value!([u32; 3], SHADER_UNIFORM_UIVEC3);
impl_shader_uniform_value!([u32; 4], SHADER_UNIFORM_UIVEC4);
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[repr(u32)]
#[derive(Debug, Copy, Clone, Hash, PartialEq, Eq)]
pub enum ShaderAttributeDataType {
    SHADER_ATTRIB_FLOAT = 0,
    SHADER_ATTRIB_VEC2 = 1,
    SHADER_ATTRIB_VEC3 = 2,
    SHADER_ATTRIB_VEC4 = 3,
}
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[repr(u32)]
#[derive(Debug, Copy, Clone, Hash, PartialEq, Eq)]
pub enum PixelFormat {
    PIXELFORMAT_UNCOMPRESSED_GRAYSCALE = 1,
    PIXELFORMAT_UNCOMPRESSED_GRAY_ALPHA = 2,
    PIXELFORMAT_UNCOMPRESSED_R5G6B5 = 3,
    PIXELFORMAT_UNCOMPRESSED_R8G8B8 = 4,
    PIXELFORMAT_UNCOMPRESSED_R5G5B5A1 = 5,
    PIXELFORMAT_UNCOMPRESSED_R4G4B4A4 = 6,
    PIXELFORMAT_UNCOMPRESSED_R8G8B8A8 = 7,
    PIXELFORMAT_UNCOMPRESSED_R32 = 8,
    PIXELFORMAT_UNCOMPRESSED_R32G32B32 = 9,
    PIXELFORMAT_UNCOMPRESSED_R32G32B32A32 = 10,
    PIXELFORMAT_UNCOMPRESSED_R16 = 11,
    PIXELFORMAT_UNCOMPRESSED_R16G16B16 = 12,
    PIXELFORMAT_UNCOMPRESSED_R16G16B16A16 = 13,
    PIXELFORMAT_COMPRESSED_DXT1_RGB = 14,
    PIXELFORMAT_COMPRESSED_DXT1_RGBA = 15,
    PIXELFORMAT_COMPRESSED_DXT3_RGBA = 16,
    PIXELFORMAT_COMPRESSED_DXT5_RGBA = 17,
    PIXELFORMAT_COMPRESSED_ETC1_RGB = 18,
    PIXELFORMAT_COMPRESSED_ETC2_RGB = 19,
    PIXELFORMAT_COMPRESSED_ETC2_EAC_RGBA = 20,
    PIXELFORMAT_COMPRESSED_PVRT_RGB = 21,
    PIXELFORMAT_COMPRESSED_PVRT_RGBA = 22,
    PIXELFORMAT_COMPRESSED_ASTC_4x4_RGBA = 23,
    PIXELFORMAT_COMPRESSED_ASTC_8x8_RGBA = 24,
}
impl PixelFormat {
    #[must_use]
    pub fn get_pixel_data_size(self, width: i32, height: i32) -> i32 {
        GetPixelDataSize(width, height, self as i32)
    }
}
impl PixelFormat {
    #[must_use]
    pub fn to_color_type(self) -> Option<ColorType> {
        match self {
            Self::PIXELFORMAT_UNCOMPRESSED_GRAYSCALE => Some(ColorType::L8),
            Self::PIXELFORMAT_UNCOMPRESSED_GRAY_ALPHA => Some(ColorType::La8),
            Self::PIXELFORMAT_UNCOMPRESSED_R8G8B8 => Some(ColorType::Rgb8),
            Self::PIXELFORMAT_UNCOMPRESSED_R8G8B8A8 => Some(ColorType::Rgba8),
            Self::PIXELFORMAT_UNCOMPRESSED_R16 => Some(ColorType::L16),
            Self::PIXELFORMAT_UNCOMPRESSED_R16G16B16 => Some(ColorType::Rgb16),
            Self::PIXELFORMAT_UNCOMPRESSED_R16G16B16A16 => Some(ColorType::Rgba16),
            Self::PIXELFORMAT_UNCOMPRESSED_R32G32B32 => Some(ColorType::Rgb32F),
            Self::PIXELFORMAT_UNCOMPRESSED_R32G32B32A32 => Some(ColorType::Rgba32F),

            _ => None,
        }
    }
    #[must_use]
    pub fn from_color_type(color_type: ColorType) -> Option<PixelFormat> {
        match color_type {
            ColorType::L8 => Some(Self::PIXELFORMAT_UNCOMPRESSED_GRAYSCALE),
            ColorType::La8 => Some(Self::PIXELFORMAT_UNCOMPRESSED_GRAY_ALPHA),
            ColorType::Rgb8 => Some(Self::PIXELFORMAT_UNCOMPRESSED_R8G8B8),
            ColorType::Rgba8 => Some(Self::PIXELFORMAT_UNCOMPRESSED_R8G8B8A8),
            ColorType::L16 => Some(Self::PIXELFORMAT_UNCOMPRESSED_R16),
            ColorType::Rgb16 => Some(Self::PIXELFORMAT_UNCOMPRESSED_R16G16B16),
            ColorType::Rgba16 => Some(Self::PIXELFORMAT_UNCOMPRESSED_R16G16B16A16),
            ColorType::Rgb32F => Some(Self::PIXELFORMAT_UNCOMPRESSED_R32G32B32),
            ColorType::Rgba32F => Some(Self::PIXELFORMAT_UNCOMPRESSED_R32G32B32A32),
            _ => None,
        }
    }
}
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[repr(u32)]
#[derive(Debug, Copy, Clone, Hash, PartialEq, Eq)]
pub enum TextureFilter {
    TEXTURE_FILTER_POINT = 0,
    TEXTURE_FILTER_BILINEAR = 1,
    TEXTURE_FILTER_TRILINEAR = 2,
    TEXTURE_FILTER_ANISOTROPIC_4X = 3,
    TEXTURE_FILTER_ANISOTROPIC_8X = 4,
    TEXTURE_FILTER_ANISOTROPIC_16X = 5,
}
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[repr(u32)]
#[derive(Debug, Copy, Clone, Hash, PartialEq, Eq)]
pub enum TextureWrap {
    TEXTURE_WRAP_REPEAT = 0,
    TEXTURE_WRAP_CLAMP = 1,
    TEXTURE_WRAP_MIRROR_REPEAT = 2,
    TEXTURE_WRAP_MIRROR_CLAMP = 3,
}
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[repr(u32)]
#[derive(Debug, Copy, Clone, Hash, PartialEq, Eq)]
pub enum CubemapLayout {
    CUBEMAP_LAYOUT_AUTO_DETECT = 0,
    CUBEMAP_LAYOUT_LINE_VERTICAL = 1,
    CUBEMAP_LAYOUT_LINE_HORIZONTAL = 2,
    CUBEMAP_LAYOUT_CROSS_THREE_BY_FOUR = 3,
    CUBEMAP_LAYOUT_CROSS_FOUR_BY_THREE = 4,
}
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[repr(u32)]
#[derive(Debug, Copy, Clone, Hash, PartialEq, Eq)]
pub enum FontType {
    FONT_DEFAULT = 0,
    FONT_BITMAP = 1,
    FONT_SDF = 2,
}
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[repr(u32)]
#[derive(Debug, Copy, Clone, Hash, PartialEq, Eq)]
pub enum BlendMode {
    BLEND_ALPHA = 0,
    BLEND_ADDITIVE = 1,
    BLEND_MULTIPLIED = 2,
    BLEND_ADD_COLORS = 3,
    BLEND_SUBTRACT_COLORS = 4,
    BLEND_ALPHA_PREMULTIPLY = 5,
    BLEND_CUSTOM = 6,
    BLEND_CUSTOM_SEPARATE = 7,
}
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[repr(u32)]
#[derive(Debug, Copy, Clone, Hash, PartialEq, Eq)]
pub enum Gesture {
    GESTURE_NONE = 0,
    GESTURE_TAP = 1,
    GESTURE_DOUBLETAP = 2,
    GESTURE_HOLD = 4,
    GESTURE_DRAG = 8,
    GESTURE_SWIPE_RIGHT = 16,
    GESTURE_SWIPE_LEFT = 32,
    GESTURE_SWIPE_UP = 64,
    GESTURE_SWIPE_DOWN = 128,
    GESTURE_PINCH_IN = 256,
    GESTURE_PINCH_OUT = 512,
}

#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[repr(C)]
#[derive(Debug, Clone, PartialEq, Default)]
pub struct Shader {
    pub id: u32,
    pub locs: Vec<i32>,
}

impl Shader {
    #[must_use]
    pub fn is_shader_valid(&self) -> bool {
        IsShaderValid(self.clone())
    }

    pub fn unload_shader(&mut self) {
        unsafe { UnloadShader(self) }
    }

    #[must_use]
    pub fn get_shader_location(&self, uniform_name: &str) -> i32 {
        unsafe { GetShaderLocation(self, uniform_name) }
    }

    #[must_use]
    pub fn get_shader_location_attrib(&self, attrib_name: &str) -> i32 {
        unsafe { GetShaderLocationAttrib(self.clone(), attrib_name) }
    }

    /// Sets one uniform value. `uniform_type` must match the value's Rust type.
    pub fn set_shader_value<T: ShaderUniformValue>(
        &mut self,
        loc_index: i32,
        value: T,
        uniform_type: ShaderUniformDataType,
    ) {
        assert!(
            uniform_type == T::UNIFORM_TYPE
                || (uniform_type == ShaderUniformDataType::SHADER_UNIFORM_SAMPLER2D
                    && T::UNIFORM_TYPE == ShaderUniformDataType::SHADER_UNIFORM_INT),
            "shader uniform type does not match the value"
        );
        let value = std::ptr::from_ref(&value).cast();
        unsafe { SetShaderValue(self, loc_index, value, uniform_type as i32) }
    }

    /// Sets multiple uniform values. Each element must match `uniform_type`.
    pub fn set_shader_value_v<T: ShaderUniformValue>(
        &mut self,
        loc_index: i32,
        value: &[T],
        uniform_type: ShaderUniformDataType,
    ) {
        assert!(
            uniform_type == T::UNIFORM_TYPE
                || (uniform_type == ShaderUniformDataType::SHADER_UNIFORM_SAMPLER2D
                    && T::UNIFORM_TYPE == ShaderUniformDataType::SHADER_UNIFORM_INT),
            "shader uniform type does not match the values"
        );
        let count = i32::try_from(value.len()).expect("too many shader uniform values");
        unsafe {
            SetShaderValueV(
                self,
                loc_index,
                value.as_ptr().cast(),
                uniform_type as i32,
                count,
            )
        }
    }

    pub fn set_shader_value_matrix(&self, loc_index: i32, mat: Matrix) {
        unsafe { SetShaderValueMatrix(self.clone(), loc_index, mat) }
    }

    pub fn set_shader_value_texture(&self, loc_index: i32, texture: Texture2D) {
        unsafe { SetShaderValueTexture(self.clone(), loc_index, texture) }
    }
}

// VrDeviceInfo, Head-Mounted-Display device parameters
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[repr(C)]
#[allow(non_snake_case)]
pub struct VrDeviceInfo {
    pub hResolution: i32,               // Horizontal resolution in pixels
    pub vResolution: i32,               // Vertical resolution in pixels
    pub hScreenSize: f32,               // Horizontal size in meters
    pub vScreenSize: f32,               // Vertical size in meters
    pub eyeToScreenDistance: f32,       // Distance between eye and display in meters
    pub lensSeparationDistance: f32,    // Lens separation distance in meters
    pub interpupillaryDistance: f32,    // IPD (distance between pupils) in meters
    pub lensDistortionValues: [f32; 4], // Lens distortion constant parameters
    pub chromaAbCorrection: [f32; 4],   // Chromatic aberration correction parameters
}

impl VrDeviceInfo {
    #[must_use]
    pub fn load_vr_stereo_config(self) -> VrStereoConfig {
        unsafe { LoadVrStereoConfig(self) }
    }
}

// VrStereoConfig, VR stereo rendering configuration for simulator
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[repr(C)]
#[allow(non_snake_case)]
#[derive(Clone)]
pub struct VrStereoConfig {
    pub projection: [Matrix; 2],     // VR projection matrices (per eye)
    pub viewOffset: [Matrix; 2],     // VR view offset matrices (per eye)
    pub leftLensCenter: [f32; 2],    // VR left lens center
    pub rightLensCenter: [f32; 2],   // VR right lens center
    pub leftScreenCenter: [f32; 2],  // VR left screen center
    pub rightScreenCenter: [f32; 2], // VR right screen center
    pub scale: [f32; 2],             // VR distortion scale
    pub scaleIn: [f32; 2],           // VR distortion scale in
}

impl VrStereoConfig {
    pub fn unload_vr_stereo_config(self) {
        UnloadVrStereoConfig(self);
    }
}

#[repr(C)]
#[allow(non_snake_case)]
pub struct FilePathList {
    pub count: u32,                        // Filepaths entries count
    pub paths: *mut *mut std::ffi::c_char, // Filepaths entries
}

// Automation event
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[repr(C)]
#[allow(non_snake_case)]
#[derive(Copy, Clone, Default)]
pub struct AutomationEvent {
    pub frame: u32,       // Event frame
    pub type_: u32,       // Event type (AutomationEventType)
    pub params: [i32; 4], // Event parameters (if required)
}

impl AutomationEvent {
    pub fn play_automation_event(self) {
        unsafe { PlayAutomationEvent(self) }
    }
}

// Automation event list
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[repr(C)]
#[allow(non_snake_case)]
#[derive(Clone)]
pub struct AutomationEventList {
    pub capacity: u32,                // Events max entries (MAX_AUTOMATION_EVENTS)
    pub count: u32,                   // Events entries count
    pub events: Vec<AutomationEvent>, // Events entries
}
impl AutomationEventList {
    pub fn with_capacity(cap: u32) -> Self {
        Self {
            capacity: cap,
            count: 0,
            events: vec![AutomationEvent::default(); cap as usize],
        }
    }

    pub fn unload_automation_event_list(&mut self) {
        UnloadAutomationEventList(self);
    }

    pub fn export_automation_event_list<P: AsRef<std::path::Path>>(self, file_name: P) -> bool {
        match path_to_str(file_name.as_ref()) {
            Some(file_name) => unsafe { ExportAutomationEventList(self, file_name) },
            None => false,
        }
    }

    /// Registers this list for recording. Dropping the guard stops recording.
    pub fn set_automation_event_list(&mut self) -> AutomationEventListRegistration<'_> {
        assert!(
            !AUTOMATION_LIST_REGISTERED.swap(true, Ordering::AcqRel),
            "an automation event list is already registered"
        );
        unsafe { SetAutomationEventList(self) }
        AutomationEventListRegistration {
            list: self,
            _not_send: PhantomData,
        }
    }
}

static AUTOMATION_LIST_REGISTERED: AtomicBool = AtomicBool::new(false);

/// Keeps a registered automation list alive until the registration is dropped.
pub struct AutomationEventListRegistration<'a> {
    list: &'a mut AutomationEventList,
    _not_send: PhantomData<Rc<()>>,
}

impl AutomationEventListRegistration<'_> {
    pub fn count(&self) -> u32 {
        self.list.count
    }

    /// Copies the current events without exposing a reference that recording could invalidate.
    pub fn snapshot(&self) -> AutomationEventList {
        self.list.clone()
    }
}

impl Drop for AutomationEventListRegistration<'_> {
    fn drop(&mut self) {
        unsafe {
            StopAutomationEventRecording();
            SetAutomationEventList(std::ptr::null_mut());
        }
        AUTOMATION_LIST_REGISTERED.store(false, Ordering::Release);
    }
}

#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[repr(C)]
pub struct Ray {
    pub position: Vector3,  // Ray position (origin)
    pub direction: Vector3, // Ray direction (normalized)
}
