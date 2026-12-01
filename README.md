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
<<<<<<< HEAD
```
=======
```

## Texture arrays

`Texture` represents both ordinary 2D textures and 2D texture arrays. Arrays require
desktop OpenGL 3.3/4.3 or OpenGL ES3. ES2 builds compile the same API, but array
creation returns an invalid default texture with a warning.

```rust,no_run
use raylib::{textures, types::{Color, TextureKind}};

// Open the window/context first. All files must decode to matching dimensions,
// pixel formats and mipmap counts.
let mut floors = textures::load_texture_array(&[
    "raylib-examples/resources/floors/floors_16.png",
    "raylib-examples/resources/floors/floors_17.png",
]);
assert_eq!(floors.kind, TextureKind::Texture2DArray { slices: 2 });
// Between begin_drawing() and end_drawing():
textures::draw_texture_array(&floors, 0, 0, 0, Color::WHITE);
textures::draw_texture_array(&floors, 1, 32, 0, Color::WHITE);
// Unload before closing the graphics context.
floors.unload_texture();
```

`Texture::load_texture_array_from_images(&images)` also uploads existing images.
Slices must use an uncompressed format supported by the backend. Each image must
contain all bytes for its declared mip levels; invalid or mismatched input fails
before upload. Array layers use zero-based `i32` indices.

The `draw_texture_array`, `_v`, `_ex`, `_rec`, `_pro` and `_n_patch` functions and
`RaylibDraw` methods take `&Texture`, then `layer`, then the ordinary drawing
arguments. Consecutive sprites from the same array share a draw record even when
their layers differ. Switching objects, targets or primitive modes splits records;
capacity limits and renderer state changes can flush a batch.

Use `update_texture_layer` or `update_texture_layer_rec` for array updates. Ordinary
updates, readback, shape textures and font atlases accept 2D textures only. Drawing
with the wrong helper or an invalid layer returns without drawing. Filtering,
wrapping, mipmap generation, validity queries and unloading work with both kinds.
Updates and texture state changes flush queued drawing before changing the resource.
Mipmap generation retains the slice count; update base pixels before regenerating
mipmaps if mipmapped sampling should reflect the update.

Run from the `raylib-examples` directory:

```text
cd raylib-examples
cargo run --example texture_array_floors
cargo run --example texture_array_batching
```

The gallery covers all drawing helpers, cropping, flips, rotation, layer updates,
grayscale and mixed drawing. SPACE changes its patch color. The stress test starts
with 25,000 sprites; SPACE switches to separate 2D textures, and UP/DOWN adjusts the
count. Both explicitly convert the mixed grayscale/RGB/RGBA floor PNGs to RGBA
before creating the full array. The gallery also loads a matching grayscale subset
through the path API. The source PNGs remain unchanged.

For finite runs and GPU validation (example commands run from `raylib-examples`;
the test runs from the repository root):

```text
cd raylib-examples
cargo run --example texture_array_floors -- --frames=3 --screenshot=target/texture-array-floors.png
cargo run --example texture_array_batching -- --frames=3
cargo run --example texture_array_batching -- --frames=3 --2d

cd ..
cargo test --test texture_array_gpu -- --ignored
```

### Layout and shader compatibility

`Texture` retains `#[repr(C)]` and its original fields, with an appended `kind:
TextureKind`. This changes its binary layout and serialized representation. Update
struct literals to specify `kind` (or use `..Texture::default()`) and rebuild binary
consumers. `Texture2D`, `TextureCubemap` and `RaylibTexture2D` remain compatibility
names and do not constrain kind. Cloning/copying a texture still shares a GPU object;
unload it only once. `RenderTexture.depth` retains its explicit renderbuffer metadata
and deletion path.

Low-level `rlVertexBuffer.texcoords` now stores three floats per vertex: `(u, v,
layer)`. `rlTexCoord3f` specifies all three; `rlTexCoord2f` supplies layer zero.
`rlDrawCall.textureTarget` records `GL_TEXTURE_2D` or `GL_TEXTURE_2D_ARRAY`. Code that
reads or constructs batch buffers must update its allocations, indexing and vertex
attribute sizes. Mesh UV layouts remain unchanged.

The desktop/ES3 default vertex shader takes `vec3 vertexTexCoord`, passes the
existing `vec2 fragTexCoord` and `vec4 fragColor`, and adds `flat out float fragLayer`.
Existing custom shaders taking `vec2 vertexTexCoord` remain compatible with batch
attributes. The renderer chooses its ordinary or array default fragment program per
draw record. Explicit custom shaders remain selected; to draw arrays they must use
a compatible `sampler2DArray texture0` and layer input. `Shader::set_shader_value_texture`
also accepts arrays for additional sampler slots and binds their correct target.

Compressed array uploads, array readback, array framebuffer attachments and expanded
cubemap modeling are not implemented.
>>>>>>> 8a13483 (minor: add hsv tests and update AGENTS.md & README.md)
