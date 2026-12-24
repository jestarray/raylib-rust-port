# raylib-rust-port

Raylib ported to rust!

## features:
- SDL3 supported **only**, because it runs on any platform.
- Requires Opengl3.3 and Opengles2/3(es3 is a superset of es2 so you can't support just es3). No software rendering

## running examples:

The examples live in a standalone `raylib-examples` crate that depends on this
library by path (`raylib = { package = "raylib-rs", path = ".." }`):

```
cd raylib-examples
cargo run --example texture_demo
```

# 2D texture arrays are the canonical 2D texture representation

Every sampled 2D texture owned by the renderer (file/memory textures, font and shape
textures, default/missing textures, render-target color textures, and texture-backed
depth attachments) is backed by `GL_TEXTURE_2D_ARRAY`. An ordinary texture is one
layer. `Texture.layer` is the positive layer count; `Texture::default()` has one
layer, ordinary loaders set 1, and `textures::load_texture_array_from_images` sets
the number of supplied images. Deserializing a `Texture` payload that predates the
`layer` field also yields 1. `IsTextureValid` rejects `layer <= 0`.

Raw array data is mip-major: all layers of mip 0, then all layers of mip 1, and so
on. Each layer must have identical dimensions, pixel format, and mip count. A single
image's mip chain is the same layout with one layer. The shared checked layout helper
(`src/texture_layout.rs`) owns mip sizes, byte offsets, layer/rectangle checks, and
overflow rejection used by validation and pointer advancement.

To allocate an array without uploading pixels, use
`textures::load_texture_array_empty(width, height, format, mipmaps, layers)` or
`Texture::gen_texture_array(...)`. Its initial contents are unspecified; populate it
later with `Texture::update_texture_layer`, `Texture::update_texture_layer_from_image`
(validated against the array's dimensions and format), `Texture::update_texture_rec_layer`,
or `Texture::update_texture` for all base-level layers. Call `Texture::gen_texture_mipmaps`
after populating the base level to fill the mip chain. The
[texture_array_late_upload](rexamples/examples/texture_array_late_upload.rs) example
allocates an empty array and uploads its layers over time.

The third vertex texture coordinate is an unnormalized layer index: `(u, v, layer)`.
`rlVertexBuffer.texcoords` is three `f32` per vertex and the built-in `vertexTexCoord`
attribute is `vec3`. `rlTexCoord2f` explicitly selects layer 0; use `rlTexCoord3f` for
an explicit layer. Generic vertex layouts that still supply two components leave the
layer at zero but cannot select other layers. The five ordinary draw functions keep
their signatures and draw layer 0; their `draw_texture_array*` counterparts
(`draw_texture_array`, `draw_texture_array_v`, `draw_texture_array_ex`,
`draw_texture_array_rec`, and `draw_texture_array_pro`) take `layer` directly after
the texture argument, and `RaylibDraw` exposes the same methods.

**Breaking shader migration:** custom shaders that sample an ordinary 2D texture must
declare `in vec3 fragTexCoord` (or the ES2 `varying vec3`), declare a 2D-array sampler
such as `uniform sampler2DArray texture0`, and sample with all three coordinates:
`texture(texture0, fragTexCoord)`. Names, texture slots, `rlSetUniformSampler` units,
and integer sampler uploads are unchanged. There is deliberately no `sampler2D`
fallback. Cubemaps are not arrays: they keep `GL_TEXTURE_CUBE_MAP`, face APIs, and
`samplerCube` shaders. Renderbuffers remain renderbuffers. `draw_texture_n_patch` keeps
its API and draws layer 0.

OpenGL 3.3/4.3 and GLES3 use core array textures and `FramebufferTextureLayer`. A pure
OpenGL ES 2.0 build requires `GL_NV_texture_array` with `TexImage3DNV`,
`TexSubImage3DNV`, `CompressedTexImage3DNV`, `CompressedTexSubImage3DNV`, and
`FramebufferTextureLayerNV`; its default shaders use the extension enable,
`sampler2DArrayNV`, and `texture2DArrayNV`. A context without that usable extension
fails `init_window` before default GL objects are created, rolls back the SDL
window/context, and leaves `is_window_ready()` false. Applications can report the
requirement with `core::is_texture_array_supported()` (or the low-level
`rlgl::rlIsTextureArraySupported()`), including after failed initialization.
