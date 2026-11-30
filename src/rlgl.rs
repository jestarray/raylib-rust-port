#![allow(unused_variables)]
#![allow(unsafe_op_in_unsafe_fn)]
#![cfg_attr(rustfmt, rustfmt_skip)]
#![allow(clippy::missing_safety_doc, unused_parens, non_snake_case, static_mut_refs)]
#![allow(
    clippy::too_many_arguments,
    clippy::needless_return,
    clippy::manual_range_contains,
    clippy::field_reassign_with_default,
    clippy::manual_map,
    clippy::match_like_matches_macro,
    clippy::upper_case_acronyms,
    clippy::let_and_return
)]
use std::{ffi::{c_char, c_void, CStr, CString}, mem::size_of, ptr::{null, null_mut}};

use crate::types::{Matrix, Vector3};
use gl;
use log::{debug, error, info, warn};
use strum_macros::FromRepr;

// --- Constants ---
// glad constants that raylib uses. defining a constant does not mean the GPU supports that format.
pub const GL_COMPRESSED_RGBA_ASTC_4x4_KHR: u32 = 0x93B0;
pub const GL_COMPRESSED_RGBA_ASTC_8x8_KHR: u32 = 0x93B7;
pub const GL_COMPRESSED_RGB_S3TC_DXT1_EXT: u32 = 0x83F0;
pub const GL_COMPRESSED_RGBA_S3TC_DXT1_EXT: u32 = 0x83F1;
pub const GL_COMPRESSED_RGBA_S3TC_DXT3_EXT: u32 = 0x83F2;
pub const GL_COMPRESSED_RGBA_S3TC_DXT5_EXT: u32 = 0x83F3;
pub const GL_MAX_TEXTURE_MAX_ANISOTROPY_EXT: u32 = 0x84FF;

pub const RL_DEFAULT_BATCH_BUFFER_ELEMENTS: i32 = 8192;
pub const RL_DEFAULT_BATCH_BUFFERS: i32 = 1;
pub const RL_DEFAULT_BATCH_DRAWCALLS: i32 = 256;
pub const RL_DEFAULT_BATCH_MAX_TEXTURE_UNITS: i32 = 4;
pub const RL_MAX_MATRIX_STACK_SIZE: usize = 32;
pub const RL_MAX_SHADER_LOCATIONS: usize = 32;
pub const RL_CULL_DISTANCE_NEAR: f64 = 0.05;
pub const RL_CULL_DISTANCE_FAR: f64 = 4000.0;

pub const RL_TEXTURE_WRAP_S: u32 = 0x2802;
pub const RL_TEXTURE_WRAP_T: u32 = 0x2803;
pub const RL_TEXTURE_MAG_FILTER: u32 = 0x2800;
pub const RL_TEXTURE_MIN_FILTER: u32 = 0x2801;

pub const RL_TEXTURE_FILTER_NEAREST: u32 = 0x2600;
pub const RL_TEXTURE_FILTER_LINEAR: u32 = 0x2601;
pub const RL_TEXTURE_FILTER_MIP_NEAREST: u32 = 0x2700;
pub const RL_TEXTURE_FILTER_NEAREST_MIP_LINEAR: u32 = 0x2702;
pub const RL_TEXTURE_FILTER_LINEAR_MIP_NEAREST: u32 = 0x2701;
pub const RL_TEXTURE_FILTER_MIP_LINEAR: u32 = 0x2703;
pub const RL_TEXTURE_FILTER_ANISOTROPIC: u32 = 0x3000;
pub const RL_TEXTURE_MIPMAP_BIAS_RATIO: u32 = 0x4000;

pub const RL_TEXTURE_WRAP_REPEAT: u32 = 0x2901;
pub const RL_TEXTURE_WRAP_CLAMP: u32 = 0x812F;
pub const RL_TEXTURE_WRAP_MIRROR_REPEAT: u32 = 0x8370;
pub const RL_TEXTURE_WRAP_MIRROR_CLAMP: u32 = 0x8742;

pub const RL_MODELVIEW: i32 = 0x1700;
pub const RL_PROJECTION: i32 = 0x1701;
pub const RL_TEXTURE: i32 = 0x1702;

pub const RL_LINES: i32 = 0x0001;
pub const RL_TRIANGLES: i32 = 0x0004;
pub const RL_QUADS: i32 = 0x0007;

pub const RL_UNSIGNED_BYTE: u32 = 0x1401;
pub const RL_FLOAT: u32 = 0x1406;

pub const RL_STREAM_DRAW: u32 = 0x88E0;
pub const RL_STREAM_READ: u32 = 0x88E1;
pub const RL_STREAM_COPY: u32 = 0x88E2;
pub const RL_STATIC_DRAW: u32 = 0x88E4;
pub const RL_STATIC_READ: u32 = 0x88E5;
pub const RL_STATIC_COPY: u32 = 0x88E6;
pub const RL_DYNAMIC_DRAW: u32 = 0x88E8;
pub const RL_DYNAMIC_READ: u32 = 0x88E9;
pub const RL_DYNAMIC_COPY: u32 = 0x88EA;

pub const RL_FRAGMENT_SHADER: u32 = 0x8B30;
pub const RL_VERTEX_SHADER: u32 = 0x8B31;
pub const RL_COMPUTE_SHADER: u32 = 0x91B9;

pub const RL_ZERO: i32 = 0;
pub const RL_ONE: i32 = 1;
pub const RL_SRC_COLOR: i32 = 0x0300;
pub const RL_ONE_MINUS_SRC_COLOR: i32 = 0x0301;
pub const RL_SRC_ALPHA: i32 = 0x0302;
pub const RL_ONE_MINUS_SRC_ALPHA: i32 = 0x0303;
pub const RL_DST_ALPHA: i32 = 0x0304;
pub const RL_ONE_MINUS_DST_ALPHA: i32 = 0x0305;
pub const RL_DST_COLOR: i32 = 0x0306;
pub const RL_ONE_MINUS_DST_COLOR: i32 = 0x0307;
pub const RL_SRC_ALPHA_SATURATE: i32 = 0x0308;
pub const RL_CONSTANT_COLOR: i32 = 0x8001;
pub const RL_ONE_MINUS_CONSTANT_COLOR: i32 = 0x8002;
pub const RL_CONSTANT_ALPHA: i32 = 0x8003;
pub const RL_ONE_MINUS_CONSTANT_ALPHA: i32 = 0x8004;

pub const RL_FUNC_ADD: i32 = 0x8006;
pub const RL_MIN: i32 = 0x8007;
pub const RL_MAX: i32 = 0x8008;
pub const RL_FUNC_SUBTRACT: i32 = 0x800A;
pub const RL_FUNC_REVERSE_SUBTRACT: i32 = 0x800B;
pub const RL_BLEND_EQUATION: i32 = 0x8009;
pub const RL_BLEND_EQUATION_RGB: i32 = 0x8009;
pub const RL_BLEND_EQUATION_ALPHA: i32 = 0x883D;
pub const RL_BLEND_DST_RGB: i32 = 0x80C8;
pub const RL_BLEND_SRC_RGB: i32 = 0x80C9;
pub const RL_BLEND_DST_ALPHA: i32 = 0x80CA;
pub const RL_BLEND_SRC_ALPHA: i32 = 0x80CB;
pub const RL_BLEND_COLOR: i32 = 0x8005;

pub const RL_READ_FRAMEBUFFER: u32 = 0x8CA8;
pub const RL_DRAW_FRAMEBUFFER: u32 = 0x8CA9;

pub const RL_DEFAULT_SHADER_ATTRIB_LOCATION_POSITION: u32 = 0;
pub const RL_DEFAULT_SHADER_ATTRIB_LOCATION_TEXCOORD: u32 = 1;
pub const RL_DEFAULT_SHADER_ATTRIB_LOCATION_NORMAL: u32 = 2;
pub const RL_DEFAULT_SHADER_ATTRIB_LOCATION_COLOR: u32 = 3;
pub const RL_DEFAULT_SHADER_ATTRIB_LOCATION_TANGENT: u32 = 4;
pub const RL_DEFAULT_SHADER_ATTRIB_LOCATION_TEXCOORD2: u32 = 5;
pub const RL_DEFAULT_SHADER_ATTRIB_LOCATION_INDICES: u32 = 6;
pub const RL_DEFAULT_SHADER_ATTRIB_LOCATION_BONEINDICES: u32 = 7;
pub const RL_DEFAULT_SHADER_ATTRIB_LOCATION_BONEWEIGHTS: u32 = 8;
pub const RL_DEFAULT_SHADER_ATTRIB_LOCATION_INSTANCETRANSFORM: u32 = 9;

// Default shader vertex attribute names to set location points
pub const RL_DEFAULT_SHADER_ATTRIB_NAME_POSITION: &std::ffi::CStr = c"vertexPosition"; // RL_DEFAULT_SHADER_ATTRIB_LOCATION_POSITION
pub const RL_DEFAULT_SHADER_ATTRIB_NAME_TEXCOORD: &std::ffi::CStr = c"vertexTexCoord"; // RL_DEFAULT_SHADER_ATTRIB_LOCATION_TEXCOORD
pub const RL_DEFAULT_SHADER_ATTRIB_NAME_NORMAL: &std::ffi::CStr = c"vertexNormal"; // RL_DEFAULT_SHADER_ATTRIB_LOCATION_NORMAL
pub const RL_DEFAULT_SHADER_ATTRIB_NAME_COLOR: &std::ffi::CStr = c"vertexColor"; // RL_DEFAULT_SHADER_ATTRIB_LOCATION_COLOR
pub const RL_DEFAULT_SHADER_ATTRIB_NAME_TANGENT: &std::ffi::CStr = c"vertexTangent"; // RL_DEFAULT_SHADER_ATTRIB_LOCATION_TANGENT
pub const RL_DEFAULT_SHADER_ATTRIB_NAME_TEXCOORD2: &std::ffi::CStr = c"vertexTexCoord2"; // RL_DEFAULT_SHADER_ATTRIB_LOCATION_TEXCOORD2
pub const RL_DEFAULT_SHADER_ATTRIB_NAME_BONEINDICES: &std::ffi::CStr = c"vertexBoneIndices"; // RL_DEFAULT_SHADER_ATTRIB_LOCATION_BONEINDICES
pub const RL_DEFAULT_SHADER_ATTRIB_NAME_BONEWEIGHTS: &std::ffi::CStr = c"vertexBoneWeights"; // RL_DEFAULT_SHADER_ATTRIB_LOCATION_BONEWEIGHTS

pub const RL_DEFAULT_SHADER_ATTRIB_NAME_INSTANCETRANSFORM: &std::ffi::CStr = c"instanceTransform"; // RL_DEFAULT_SHADER_ATTRIB_LOCATION_INSTANCETRANSFORM

pub const RL_DEFAULT_SHADER_UNIFORM_NAME_MVP: &std::ffi::CStr = c"mvp"; // model-view-projection matrix
pub const RL_DEFAULT_SHADER_UNIFORM_NAME_VIEW: &std::ffi::CStr = c"matView"; // view matrix
pub const RL_DEFAULT_SHADER_UNIFORM_NAME_PROJECTION: &std::ffi::CStr = c"matProjection"; // projection matrix
pub const RL_DEFAULT_SHADER_UNIFORM_NAME_MODEL: &std::ffi::CStr = c"matModel"; // model matrix
pub const RL_DEFAULT_SHADER_UNIFORM_NAME_NORMAL: &std::ffi::CStr = c"matNormal"; // normal matrix
pub const RL_DEFAULT_SHADER_UNIFORM_NAME_COLOR: &std::ffi::CStr = c"colDiffuse"; // diffuse color

pub const RL_DEFAULT_SHADER_SAMPLER2D_NAME_TEXTURE0: &std::ffi::CStr = c"texture0"; // texture slot 0
pub const RL_DEFAULT_SHADER_SAMPLER2D_NAME_TEXTURE1: &std::ffi::CStr = c"texture1"; // texture slot 1
pub const RL_DEFAULT_SHADER_SAMPLER2D_NAME_TEXTURE2: &std::ffi::CStr = c"texture2"; // texture slot 2

pub const RL_DEFAULT_SHADER_UNIFORM_NAME_BONEMATRICES: &std::ffi::CStr = c"boneMatrices"; // GPU skinning

pub const RL_CULL_FACE_FRONT: i32 = 0;
pub const RL_CULL_FACE_BACK: i32 = 1;

pub const RL_FRONT: u32 = 0x0404;
pub const RL_BACK: u32 = 0x0405;
pub const RL_FRONT_AND_BACK: u32 = 0x0408;
pub const GL_TEXTURE_MAX_ANISOTROPY_EXT: u32 = 0x84FE;

#[repr(i32)]
#[derive(Debug, Copy, Clone, Hash, PartialEq, Eq)]
pub enum rlGlVersion {
    RL_OPENGL_SOFTWARE = 0, // Software rendering
    RL_OPENGL_11,           // OpenGL 1.1
    RL_OPENGL_21,           // OpenGL 2.1 (GLSL 120)
    RL_OPENGL_33,           // OpenGL 3.3 (GLSL 330)
    RL_OPENGL_43,           // OpenGL 4.3 (using GLSL 330)
    RL_OPENGL_ES_20,        // OpenGL ES 2.0 (GLSL 100)
    RL_OPENGL_ES_30,        // OpenGL ES 3.0 (GLSL 300 es)
}

#[repr(i32)]
#[derive(Debug, Copy, Clone, Hash, PartialEq, Eq, FromRepr)]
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

#[repr(i32)]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum rlTextureFilter {
    RL_TEXTURE_FILTER_POINT = 0,       // No filter, pixel approximation
    RL_TEXTURE_FILTER_BILINEAR,        // Linear filtering
    RL_TEXTURE_FILTER_TRILINEAR,       // Trilinear filtering (linear with mipmaps)
    RL_TEXTURE_FILTER_ANISOTROPIC_4X,  // Anisotropic filtering 4x
    RL_TEXTURE_FILTER_ANISOTROPIC_8X,  // Anisotropic filtering 8x
    RL_TEXTURE_FILTER_ANISOTROPIC_16X, // Anisotropic filtering 16x
}

#[repr(i32)]
#[derive(Debug, Clone, Copy, PartialEq, Eq, FromRepr)]
pub enum rlBlendMode {
    RL_BLEND_ALPHA = 0,         // Blend textures considering alpha (default)
    RL_BLEND_ADDITIVE,          // Blend textures adding colors
    RL_BLEND_MULTIPLIED,        // Blend textures multiplying colors
    RL_BLEND_ADD_COLORS,        // Blend textures adding colors (alternative)
    RL_BLEND_SUBTRACT_COLORS,   // Blend textures subtracting colors (alternative)
    RL_BLEND_ALPHA_PREMULTIPLY, // Blend premultiplied textures considering alpha
    RL_BLEND_CUSTOM, // Blend textures using custom src/dst factors (use rlSetBlendFactors())
    RL_BLEND_CUSTOM_SEPARATE, // Blend textures using custom src/dst factors (use rlSetBlendFactorsSeparate())
}

#[repr(i32)]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum rlShaderLocationIndex {
    RL_SHADER_LOC_VERTEX_POSITION = 0, // Shader location: vertex attribute: position
    RL_SHADER_LOC_VERTEX_TEXCOORD01,   // Shader location: vertex attribute: texcoord01
    RL_SHADER_LOC_VERTEX_TEXCOORD02,   // Shader location: vertex attribute: texcoord02
    RL_SHADER_LOC_VERTEX_NORMAL,       // Shader location: vertex attribute: normal
    RL_SHADER_LOC_VERTEX_TANGENT,      // Shader location: vertex attribute: tangent
    RL_SHADER_LOC_VERTEX_COLOR,        // Shader location: vertex attribute: color
    RL_SHADER_LOC_MATRIX_MVP,          // Shader location: matrix uniform: model-view-projection
    RL_SHADER_LOC_MATRIX_VIEW,         // Shader location: matrix uniform: view (camera transform)
    RL_SHADER_LOC_MATRIX_PROJECTION,   // Shader location: matrix uniform: projection
    RL_SHADER_LOC_MATRIX_MODEL,        // Shader location: matrix uniform: model (transform)
    RL_SHADER_LOC_MATRIX_NORMAL,       // Shader location: matrix uniform: normal
    RL_SHADER_LOC_VECTOR_VIEW,         // Shader location: vector uniform: view
    RL_SHADER_LOC_COLOR_DIFFUSE,       // Shader location: vector uniform: diffuse color
    RL_SHADER_LOC_COLOR_SPECULAR,      // Shader location: vector uniform: specular color
    RL_SHADER_LOC_COLOR_AMBIENT,       // Shader location: vector uniform: ambient color
    RL_SHADER_LOC_MAP_ALBEDO, // Shader location: sampler2d texture: albedo (same as: RL_SHADER_LOC_MAP_DIFFUSE)
    RL_SHADER_LOC_MAP_METALNESS, // Shader location: sampler2d texture: metalness (same as: RL_SHADER_LOC_MAP_SPECULAR)
    RL_SHADER_LOC_MAP_NORMAL,    // Shader location: sampler2d texture: normal
    RL_SHADER_LOC_MAP_ROUGHNESS, // Shader location: sampler2d texture: roughness
    RL_SHADER_LOC_MAP_OCCLUSION, // Shader location: sampler2d texture: occlusion
    RL_SHADER_LOC_MAP_EMISSION,  // Shader location: sampler2d texture: emission
    RL_SHADER_LOC_MAP_HEIGHT,    // Shader location: sampler2d texture: height
    RL_SHADER_LOC_MAP_CUBEMAP,   // Shader location: samplerCube texture: cubemap
    RL_SHADER_LOC_MAP_IRRADIANCE, // Shader location: samplerCube texture: irradiance
    RL_SHADER_LOC_MAP_PREFILTER, // Shader location: samplerCube texture: prefilter
    RL_SHADER_LOC_MAP_BRDF,      // Shader location: sampler2d texture: brdf
}

pub const RL_SHADER_LOC_MAP_DIFFUSE: i32 = rlShaderLocationIndex::RL_SHADER_LOC_MAP_ALBEDO as i32;
pub const RL_SHADER_LOC_MAP_SPECULAR: i32 =
    rlShaderLocationIndex::RL_SHADER_LOC_MAP_METALNESS as i32;

#[repr(i32)]
#[derive(Debug, Clone, Copy, PartialEq, Eq, FromRepr)]
pub enum rlShaderUniformDataType {
    RL_SHADER_UNIFORM_FLOAT = 0, // Shader uniform type: float
    RL_SHADER_UNIFORM_VEC2,      // Shader uniform type: vec2 (2 float)
    RL_SHADER_UNIFORM_VEC3,      // Shader uniform type: vec3 (3 float)
    RL_SHADER_UNIFORM_VEC4,      // Shader uniform type: vec4 (4 float)
    RL_SHADER_UNIFORM_INT,       // Shader uniform type: int
    RL_SHADER_UNIFORM_IVEC2,     // Shader uniform type: ivec2 (2 int)
    RL_SHADER_UNIFORM_IVEC3,     // Shader uniform type: ivec3 (3 int)
    RL_SHADER_UNIFORM_IVEC4,     // Shader uniform type: ivec4 (4 int)
    RL_SHADER_UNIFORM_UINT,      // Shader uniform type: unsigned int
    RL_SHADER_UNIFORM_UIVEC2,    // Shader uniform type: uivec2 (2 unsigned int)
    RL_SHADER_UNIFORM_UIVEC3,    // Shader uniform type: uivec3 (3 unsigned int)
    RL_SHADER_UNIFORM_UIVEC4,    // Shader uniform type: uivec4 (4 unsigned int)
    RL_SHADER_UNIFORM_SAMPLER2D, // Shader uniform type: sampler2d
}

#[repr(i32)]
#[derive(Debug, Clone, Copy, PartialEq, Eq, FromRepr)]
pub enum rlShaderAttributeDataType {
    RL_SHADER_ATTRIB_FLOAT = 0, // Shader attribute type: float
    RL_SHADER_ATTRIB_VEC2,      // Shader attribute type: vec2 (2 float)
    RL_SHADER_ATTRIB_VEC3,      // Shader attribute type: vec3 (3 float)
    RL_SHADER_ATTRIB_VEC4,      // Shader attribute type: vec4 (4 float)
}

#[repr(i32)]
#[derive(Debug, Clone, Copy, PartialEq, Eq, FromRepr)]
pub enum rlFramebufferAttachType {
    RL_ATTACHMENT_COLOR_CHANNEL0 = 0, // Framebuffer attachment type: color 0
    RL_ATTACHMENT_COLOR_CHANNEL1 = 1, // Framebuffer attachment type: color 1
    RL_ATTACHMENT_COLOR_CHANNEL2 = 2, // Framebuffer attachment type: color 2
    RL_ATTACHMENT_COLOR_CHANNEL3 = 3, // Framebuffer attachment type: color 3
    RL_ATTACHMENT_COLOR_CHANNEL4 = 4, // Framebuffer attachment type: color 4
    RL_ATTACHMENT_COLOR_CHANNEL5 = 5, // Framebuffer attachment type: color 5
    RL_ATTACHMENT_COLOR_CHANNEL6 = 6, // Framebuffer attachment type: color 6
    RL_ATTACHMENT_COLOR_CHANNEL7 = 7, // Framebuffer attachment type: color 7
    RL_ATTACHMENT_DEPTH = 100,        // Framebuffer attachment type: depth
    RL_ATTACHMENT_STENCIL = 200,      // Framebuffer attachment type: stencil
}

#[repr(i32)]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum rlFramebufferAttachTextureType {
    RL_ATTACHMENT_CUBEMAP_POSITIVE_X = 0, // Framebuffer texture attachment type: cubemap, +X side
    RL_ATTACHMENT_CUBEMAP_NEGATIVE_X = 1, // Framebuffer texture attachment type: cubemap, -X side
    RL_ATTACHMENT_CUBEMAP_POSITIVE_Y = 2, // Framebuffer texture attachment type: cubemap, +Y side
    RL_ATTACHMENT_CUBEMAP_NEGATIVE_Y = 3, // Framebuffer texture attachment type: cubemap, -Y side
    RL_ATTACHMENT_CUBEMAP_POSITIVE_Z = 4, // Framebuffer texture attachment type: cubemap, +Z side
    RL_ATTACHMENT_CUBEMAP_NEGATIVE_Z = 5, // Framebuffer texture attachment type: cubemap, -Z side
    RL_ATTACHMENT_TEXTURE2D = 100,        // Framebuffer texture attachment type: texture2d
    RL_ATTACHMENT_RENDERBUFFER = 200,     // Framebuffer texture attachment type: renderbuffer
}

#[repr(i32)]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]

pub enum rlCullMode {
    RL_CULL_FACE_FRONT = 0,
    RL_CULL_FACE_BACK,
}

// --- Types ---

#[derive(Debug, Default, Clone)]
pub struct rlVertexBuffer {
    pub elementCount: i32, // Number of elements in the buffer (QUADS)

    pub vertices: Vec<f32>, // Vertex position (XYZ - 3 components per vertex) (shader-location = 0)
    pub texcoords: Vec<f32>, // Vertex texture coordinates (UV + layer - 3 components per vertex) (shader-location = 1)
    pub normals: Vec<f32>,   // Vertex normal (XYZ - 3 components per vertex) (shader-location = 2)
    pub colors: Vec<u8>,     // Vertex colors (RGBA - 4 components per vertex) (shader-location = 3)

    #[cfg(feature = "GRAPHICS_API_OPENGL_33")]
    pub indices: Vec<u32>, // Vertex indices (in case vertex data comes indexed) (6 indices per quad)
    #[cfg(feature = "GRAPHICS_API_OPENGL_ES2")]
    pub indices: Vec<u16>, // Vertex indices (in case vertex data comes indexed) (6 indices per quad)
    pub vaoId: u32,
    pub vboId: [u32; 5],
}

#[derive(Debug, Clone, Copy, Default)]
// Draw call type
// NOTE: Only texture changes register a new draw, other state-change-related elements are not
// used at this moment (vaoId, shaderId, matrices), raylib forces a batch draw call if any
// of those state-change happens (this is done in core module)
pub struct rlDrawCall {
    pub mode: i32,            // Drawing mode: LINES, TRIANGLES, QUADS
    pub vertexCount: i32,     // Number of vertex of the draw
    pub vertexAlignment: i32, // Number of vertex required for index alignment (LINES, TRIANGLES)
    //unsigned int vaoId;       // Vertex array id to be used on the draw -> Using RLGL.currentBatch->vertexBuffer.vaoId
    //unsigned int shaderId;    // Shader id to be used on the draw -> Using RLGL.currentShaderId
    pub textureTarget: u32, // GL_TEXTURE_2D or GL_TEXTURE_2D_ARRAY
    pub textureId: i32, // Texture id to be used on the draw -> Use to create new draw call if changes

                        //Matrix projection;        // Projection matrix for this draw -> Using RLGL.projection by default
                        //Matrix modelview;         // Modelview matrix for this draw -> Using RLGL.modelview by default
}

#[derive(Debug, Default)]
pub struct rlRenderBatch {
    pub bufferCount: i32,
    pub currentBuffer: i32,
    //pub vertexBuffer: *mut rlVertexBuffer,
    pub vertexBuffer: Vec<rlVertexBuffer>,
    //pub draws: *mut rlDrawCall,
    pub draws: Vec<rlDrawCall>,
    pub drawCounter: i32,
    pub currentDepth: f32,
}

#[derive(Debug)]
pub struct ExtSupported {
    pub vao: bool,
    pub instancing: bool,
    pub texNPOT: bool,
    pub texDepth: bool,
    pub texDepthWebGL: bool,
    pub texFloat32: bool,
    pub texFloat16: bool,
    pub texCompDXT: bool,
    pub texCompETC1: bool,
    pub texCompETC2: bool,
    pub texCompPVRT: bool,
    pub texCompASTC: bool,
    pub texMirrorClamp: bool,
    pub texAnisoFilter: bool,
    pub computeShader: bool,
    pub ssbo: bool,
    pub maxAnisotropyLevel: f32,
    pub maxDepthBits: i32,
}

pub struct rlglState {
    pub vertexCounter: i32,
    pub texcoordx: f32,
    pub texcoordy: f32,
    pub texcoordz: f32,
    pub normalx: f32,
    pub normaly: f32,
    pub normalz: f32,
    pub colorr: u8,
    pub colorg: u8,
    pub colorb: u8,
    pub colora: u8,

    pub currentMatrixMode: i32,
    pub currentMatrix: *mut Matrix,
    pub modelview: Matrix,
    pub projection: Matrix,
    pub transform: Matrix,
    pub transformRequired: bool,
    pub stack: [Matrix; RL_MAX_MATRIX_STACK_SIZE],
    pub stackCounter: i32,

    pub currentTextureTarget: u32,
    pub currentTextureId: u32,
    pub defaultTextureId: u32,
    pub activeTextureTarget: [u32; RL_DEFAULT_BATCH_MAX_TEXTURE_UNITS as usize],
    pub activeTextureId: [u32; RL_DEFAULT_BATCH_MAX_TEXTURE_UNITS as usize],
    pub defaultVShaderId: u32,
    pub defaultFShaderId: u32,
    pub defaultArrayShaderId: u32,
    pub defaultArrayShaderLocs: Vec<i32>,
    pub defaultShaderId: u32,
    pub defaultShaderLocs: Vec<i32>,
    pub currentShaderId: u32,
    pub currentShaderLocs: *mut i32,

    pub stereoRender: bool,            // Stereo rendering flag
    pub projectionStereo: [Matrix; 2], // VR stereo rendering eyes projection matrices
    pub viewOffsetStereo: [Matrix; 2], // VR stereo rendering eyes view offset matrices

    // Blending variables
    pub currentBlendMode: u32,           // Blending mode active
    pub glBlendSrcFactor: u32,           // Blending source factor
    pub glBlendDstFactor: u32,           // Blending destination factor
    pub glBlendEquation: u32,            // Blending equation
    pub glBlendSrcFactorRGB: u32,        // Blending source RGB factor
    pub glBlendDestFactorRGB: u32,       // Blending destination RGB factor
    pub glBlendSrcFactorAlpha: u32,      // Blending source alpha factor
    pub glBlendDestFactorAlpha: u32,     // Blending destination alpha factor
    pub glBlendEquationRGB: u32,         // Blending equation for RGB
    pub glBlendEquationAlpha: u32,       // Blending equation for alpha
    pub glCustomBlendModeModified: bool, // Custom blending factor and equation modification status

    pub framebufferWidth: i32,  // Current framebuffer width
    pub framebufferHeight: i32, // Current framebuffer height
}

pub struct rlglData {
    pub currentBatch: *mut rlRenderBatch,
    pub defaultBatch: rlRenderBatch,
    pub State: rlglState,
    pub ExtSupported: ExtSupported,
}

static mut IS_GPU_READY: bool = false;
pub static mut rlCullDistanceNear: f64 = RL_CULL_DISTANCE_NEAR;
pub static mut rlCullDistanceFar: f64 = RL_CULL_DISTANCE_FAR;

impl rlglState {
    pub const ZERO: Self = Self {
        vertexCounter: 0,
        texcoordx: 0.0,
        texcoordy: 0.0,
        texcoordz: 0.0,
        normalx: 0.0,
        normaly: 0.0,
        normalz: 0.0,
        colorr: 0,
        colorg: 0,
        colorb: 0,
        colora: 0,

        currentMatrixMode: 0,
        currentMatrix: null_mut(),
        modelview: Matrix::ZERO,
        projection: Matrix::ZERO,
        transform: Matrix::ZERO,
        transformRequired: false,
        stack: [Matrix::ZERO; RL_MAX_MATRIX_STACK_SIZE],
        stackCounter: 0,

        currentTextureTarget: gl::TEXTURE_2D,
        currentTextureId: 0,
        defaultTextureId: 0,
        activeTextureTarget: [gl::TEXTURE_2D; RL_DEFAULT_BATCH_MAX_TEXTURE_UNITS as usize],
        activeTextureId: [0; RL_DEFAULT_BATCH_MAX_TEXTURE_UNITS as usize],
        defaultVShaderId: 0,
        defaultFShaderId: 0,
        defaultArrayShaderId: 0,
        defaultArrayShaderLocs: Vec::new(),
        defaultShaderId: 0,
        defaultShaderLocs: Vec::new(),
        currentShaderId: 0,
        currentShaderLocs: null_mut(),

        stereoRender: false,
        projectionStereo: [Matrix::ZERO, Matrix::ZERO],
        viewOffsetStereo: [Matrix::ZERO, Matrix::ZERO],

        currentBlendMode: 0,
        glBlendSrcFactor: 0,
        glBlendDstFactor: 0,
        glBlendEquation: 0,
        glBlendSrcFactorRGB: 0,
        glBlendDestFactorRGB: 0,
        glBlendSrcFactorAlpha: 0,
        glBlendDestFactorAlpha: 0,
        glBlendEquationRGB: 0,
        glBlendEquationAlpha: 0,
        glCustomBlendModeModified: false,

        framebufferWidth: 0,
        framebufferHeight: 0,
    };
}
impl ExtSupported {
    pub const ZERO: Self = Self {
        vao: false,
        instancing: false,
        texNPOT: false,
        texDepth: false,
        texDepthWebGL: false,
        texFloat32: false,
        texFloat16: false,
        texCompDXT: false,
        texCompETC1: false,
        texCompETC2: false,
        texCompPVRT: false,
        texCompASTC: false,
        texMirrorClamp: false,
        texAnisoFilter: false,
        computeShader: false,
        ssbo: false,
        maxAnisotropyLevel: 0.0,
        maxDepthBits: 0,
    };
}

impl Default for rlglData {
    fn default() -> Self {
        Self {
            currentBatch: null_mut(),
            defaultBatch: rlRenderBatch::default(),
            State: rlglState::ZERO,
            ExtSupported: ExtSupported::ZERO,
        }
    }
}

pub static mut RLGL: rlglData = rlglData {
    currentBatch: null_mut(),
    defaultBatch: rlRenderBatch {
        bufferCount: 0,
        currentBuffer: 0,
        vertexBuffer: Vec::new(),
        draws: Vec::new(),
        drawCounter: 0,
        currentDepth: 0.0,
    },
    State: rlglState::ZERO,
    ExtSupported: ExtSupported::ZERO,
};

type rlglLoadProc = unsafe extern "C" fn(*const c_char) -> *mut c_void;
static mut RLGL_LOADER: Option<rlglLoadProc> = None;

//----------------------------------------------------------------------------------
// Module Functions Definition - Matrix operations
//----------------------------------------------------------------------------------

// Choose the current matrix to be transformed
pub unsafe fn rlMatrixMode(mode: i32)
{
    if mode == RL_PROJECTION { RLGL.State.currentMatrix = &raw mut RLGL.State.projection; }
    else if mode == RL_MODELVIEW { RLGL.State.currentMatrix = &raw mut RLGL.State.modelview; }
    //else if (mode == RL_TEXTURE) // Not supported

    RLGL.State.currentMatrixMode = mode;
}

// Push the current matrix into RLGL.State.stack
pub unsafe fn rlPushMatrix()
{
    if RLGL.State.stackCounter >= RL_MAX_MATRIX_STACK_SIZE as i32
    {
        error!("RLGL: Matrix stack overflow (RL_MAX_MATRIX_STACK_SIZE)");
        return;
    }

    if RLGL.State.currentMatrixMode == RL_MODELVIEW
    {
        RLGL.State.transformRequired = true;
        RLGL.State.currentMatrix = &raw mut RLGL.State.transform;
    }

    RLGL.State.stack[RLGL.State.stackCounter as usize] = *RLGL.State.currentMatrix;
    RLGL.State.stackCounter += 1;
}

// Pop latest inserted matrix from RLGL.State.stack
pub unsafe fn rlPopMatrix()
{
    if RLGL.State.stackCounter > 0
    {
        let mat = RLGL.State.stack[(RLGL.State.stackCounter - 1) as usize];
        *RLGL.State.currentMatrix = mat;
        RLGL.State.stackCounter -= 1;
    }

    if (RLGL.State.stackCounter == 0) && (RLGL.State.currentMatrixMode == RL_MODELVIEW)
    {
        RLGL.State.currentMatrix = &raw mut RLGL.State.modelview;
        RLGL.State.transformRequired = false;
    }
}

// Reset current matrix to identity matrix
pub unsafe fn rlLoadIdentity()
{
    *RLGL.State.currentMatrix = rlMatrixIdentity();
}

// Multiply the current matrix by a translation matrix
pub unsafe fn rlTranslatef(x: f32, y: f32, z: f32)
{
    let matTranslation = Matrix::from_translation(Vector3::new(x, y, z));

    // NOTE: Transposing matrix by multiplication order
    *RLGL.State.currentMatrix = rlMatrixMultiply(matTranslation, *RLGL.State.currentMatrix);
}

// Multiply the current matrix by a rotation matrix
// NOTE: The provided angle must be in degrees
pub unsafe fn rlRotatef(angle: f32, mut x: f32, mut y: f32, mut z: f32)
{
    // Axis vector (x, y, z) normalization
    let lengthSquared = x*x + y*y + z*z;
    if (lengthSquared != 1.0) && (lengthSquared != 0.0)
    {
        let inverseLength = 1.0/lengthSquared.sqrt();
        x *= inverseLength;
        y *= inverseLength;
        z *= inverseLength;
    }

    let matRotation = Matrix::from_axis_angle(
        Vector3::new(x, y, z),
        std::f32::consts::PI/180.0*angle,
    );

    // NOTE: Transposing matrix by multiplication order
    *RLGL.State.currentMatrix = rlMatrixMultiply(matRotation, *RLGL.State.currentMatrix);
}

// Multiply the current matrix by a scaling matrix
pub unsafe fn rlScalef(x: f32, y: f32, z: f32)
{
    let matScale = Matrix::from_scale(Vector3::new(x, y, z));

    // NOTE: Transposing matrix by multiplication order
    *RLGL.State.currentMatrix = rlMatrixMultiply(matScale, *RLGL.State.currentMatrix);
}

// Multiply the current matrix by another matrix
pub unsafe fn rlMultMatrixf(matf: *const f32)
{
    // Matrix creation from array
    // Conversion from column-major to row-major memory order
    let mat = Matrix::from_cols_array(&[
        *matf.add(0), *matf.add(1), *matf.add(2), *matf.add(3),
        *matf.add(4), *matf.add(5), *matf.add(6), *matf.add(7),
        *matf.add(8), *matf.add(9), *matf.add(10), *matf.add(11),
        *matf.add(12), *matf.add(13), *matf.add(14), *matf.add(15),
    ]);

    *RLGL.State.currentMatrix = rlMatrixMultiply(mat, *RLGL.State.currentMatrix);
}

// Multiply the current matrix by a perspective matrix generated by parameters
pub unsafe fn rlFrustum(left: f64, right: f64, bottom: f64, top: f64, znear: f64, zfar: f64)
{
    let matFrustum = glam::camera::rh::proj::opengl::frustum(
        left as f32, right as f32, bottom as f32, top as f32, znear as f32, zfar as f32,
    );

    *RLGL.State.currentMatrix = rlMatrixMultiply(*RLGL.State.currentMatrix, matFrustum);
}

// Multiply the current matrix by an orthographic matrix generated by parameters
pub unsafe fn rlOrtho(left: f64, right: f64, bottom: f64, top: f64, znear: f64, zfar: f64)
{
    // NOTE: If left-right and top-botton values are equal it could create a division by zero,
    // response to it is platform/compiler dependent
    let matOrtho = glam::camera::rh::proj::opengl::orthographic(
        left as f32, right as f32, bottom as f32, top as f32, znear as f32, zfar as f32,
    );

    *RLGL.State.currentMatrix = rlMatrixMultiply(*RLGL.State.currentMatrix, matOrtho);
}

// Set the viewport area (transformation from normalized device coordinates to window coordinates)
pub unsafe fn rlViewport(x: i32, y: i32, width: i32, height: i32)
{
    gl::Viewport(x, y, width, height);
}

// Set clip planes distances
pub unsafe fn rlSetClipPlanes(nearPlane: f64, farPlane: f64)
{
    rlCullDistanceNear = nearPlane;
    rlCullDistanceFar = farPlane;
}

// Get cull plane distance near
pub unsafe fn rlGetCullDistanceNear() -> f64
{
    return rlCullDistanceNear;
}

// Get cull plane distance far
pub unsafe fn rlGetCullDistanceFar() -> f64
{
    return rlCullDistanceFar;
}

//----------------------------------------------------------------------------------
// Module Functions Definition - Vertex level operations
//----------------------------------------------------------------------------------
// Initialize drawing mode (how to organize vertex)
pub unsafe fn rlBegin(mode: i32)
{
    rlSetDrawState(mode, RLGL.State.currentTextureTarget, RLGL.State.currentTextureId);
}

// Primitive mode, target and object form the batch key; slice is vertex data.
unsafe fn rlSetDrawState(mode: i32, target: u32, id: u32)
{
    let batch = &mut *RLGL.currentBatch;
    let index = (batch.drawCounter - 1) as usize;
    let draw = batch.draws[index];
    if draw.mode == mode && draw.textureTarget == target && draw.textureId == id as i32 { return; }
    if draw.vertexCount > 0 {
        let alignment = match draw.mode {
            RL_LINES | RL_TRIANGLES => (4 - draw.vertexCount%4)%4,
            _ => 0,
        };
        batch.draws[index].vertexAlignment = alignment;
        if !rlCheckRenderBatchLimit(alignment) {
            RLGL.State.vertexCounter += alignment;
            (*RLGL.currentBatch).drawCounter += 1;
        }
    }
    if (*RLGL.currentBatch).drawCounter >= (*RLGL.currentBatch).draws.len() as i32 {
        rlDrawRenderBatch(RLGL.currentBatch);
    }
    let batch = &mut *RLGL.currentBatch;
    batch.draws[(batch.drawCounter - 1) as usize] = rlDrawCall {
        mode, textureTarget: target, textureId: id as i32, ..Default::default()
    };
}

// Finish vertex providing
pub unsafe fn rlEnd()
{
    // NOTE: Depth increment is dependent on rlOrtho(): z-near and z-far values,
    // as well as depth buffer bit-depth (16bit or 24bit or 32bit)
    // Correct increment formula would be: depthInc = (zfar - znear)/pow(2, bits)
    (*RLGL.currentBatch).currentDepth += 1.0/20000.0;
}

// Define one vertex (position)
// NOTE: Vertex position data is the basic information required for drawing
pub unsafe fn rlVertex3f(x: f32, y: f32, z: f32)
{
    let mut tx = x;
    let mut ty = y;
    let mut tz = z;

    // Transform provided vector if required
    if RLGL.State.transformRequired
    {
        let transformed = RLGL.State.transform.transform_point3(Vector3::new(x, y, z));
        tx = transformed.x;
        ty = transformed.y;
        tz = transformed.z;
    }

    // WARNING: Be careful with primitives breaking when launching a new batch!
    // RL_LINES comes in pairs, RL_TRIANGLES come in groups of 3 vertices and RL_QUADS come in groups of 4 vertices
    // Checking current draw.mode when a new vertex is required and finish the batch only if the draw.mode draw.vertexCount is %2, %3 or %4
    let batch = &mut *RLGL.currentBatch;
    let drawIndex = (batch.drawCounter - 1) as usize;
    if RLGL.State.vertexCounter > (batch.vertexBuffer[batch.currentBuffer as usize].elementCount*4 - 4)
    {
        if (batch.draws[drawIndex].mode == RL_LINES) && (batch.draws[drawIndex].vertexCount%2 == 0)
        {
            // Reached the maximum number of vertices for RL_LINES drawing
            // Launch a draw call but keep current state for next vertices comming
            // NOTE: Adding +1 vertex to the check for some safety
            rlCheckRenderBatchLimit(2 + 1);
        }
        else if (batch.draws[drawIndex].mode == RL_TRIANGLES) && (batch.draws[drawIndex].vertexCount%3 == 0)
        {
            rlCheckRenderBatchLimit(3 + 1);
        }
        else if (batch.draws[drawIndex].mode == RL_QUADS) && (batch.draws[drawIndex].vertexCount%4 == 0)
        {
            rlCheckRenderBatchLimit(4 + 1);
        }
    }

    let batch = &mut *RLGL.currentBatch;
    let vertexBuffer = &mut batch.vertexBuffer[batch.currentBuffer as usize];
    let vertexCounter = RLGL.State.vertexCounter as usize;

    // Add vertices
    vertexBuffer.vertices[3*vertexCounter] = tx;
    vertexBuffer.vertices[3*vertexCounter + 1] = ty;
    vertexBuffer.vertices[3*vertexCounter + 2] = tz;

    // Add current texcoord
    vertexBuffer.texcoords[3*vertexCounter] = RLGL.State.texcoordx;
    vertexBuffer.texcoords[3*vertexCounter + 1] = RLGL.State.texcoordy;

    vertexBuffer.texcoords[3*vertexCounter + 2] = RLGL.State.texcoordz;

    // Add current normal
    vertexBuffer.normals[3*vertexCounter] = RLGL.State.normalx;
    vertexBuffer.normals[3*vertexCounter + 1] = RLGL.State.normaly;
    vertexBuffer.normals[3*vertexCounter + 2] = RLGL.State.normalz;

    // Add current color
    vertexBuffer.colors[4*vertexCounter] = RLGL.State.colorr;
    vertexBuffer.colors[4*vertexCounter + 1] = RLGL.State.colorg;
    vertexBuffer.colors[4*vertexCounter + 2] = RLGL.State.colorb;
    vertexBuffer.colors[4*vertexCounter + 3] = RLGL.State.colora;

    RLGL.State.vertexCounter += 1;
    batch.draws[(batch.drawCounter - 1) as usize].vertexCount += 1;
}

// Define one vertex (position)
pub unsafe fn rlVertex2f(x: f32, y: f32)
{
    rlVertex3f(x, y, (*RLGL.currentBatch).currentDepth);
}

// Define one vertex (position)
pub unsafe fn rlVertex2i(x: i32, y: i32)
{
    rlVertex3f(x as f32, y as f32, (*RLGL.currentBatch).currentDepth);
}

// Define one vertex (texture coordinate)
// NOTE: Texture coordinates are limited to QUADS only
pub unsafe fn rlTexCoord2f(x: f32, y: f32)
{
    rlTexCoord3f(x, y, 0.0);
}

/// Set UV and array slice for subsequent vertices. Slice changes do not split draws.
pub unsafe fn rlTexCoord3f(x: f32, y: f32, layer: f32)
{
    RLGL.State.texcoordz = layer;
    RLGL.State.texcoordx = x;
    RLGL.State.texcoordy = y;
}

// Define one vertex (normal)
// NOTE: Normals limited to TRIANGLES only?
pub unsafe fn rlNormal3f(x: f32, y: f32, z: f32)
{
    let mut normalx = x;
    let mut normaly = y;
    let mut normalz = z;
    if RLGL.State.transformRequired
    {
        let transformed = RLGL.State.transform.transform_vector3(Vector3::new(x, y, z));
        normalx = transformed.x;
        normaly = transformed.y;
        normalz = transformed.z;
    }

    // NOTE: Default behavior assumes the normal vector is in the correct space for what the shader expects,
    // it could be not normalized to 0.0f..1.0f, magnitud can be useed for some effects
    /*
    // WARNING: Vector normalization if required
    float length = sqrtf(normalx*normalx + normaly*normaly + normalz*normalz);
    if (length != 0.0f)
    {
        float ilength = 1.0f/length;
        normalx *= ilength;
        normaly *= ilength;
        normalz *= ilength;
    }
    */
    RLGL.State.normalx = normalx;
    RLGL.State.normaly = normaly;
    RLGL.State.normalz = normalz;
}

// Define one vertex (color)
pub unsafe fn rlColor4ub(x: u8, y: u8, z: u8, w: u8)
{
    RLGL.State.colorr = x;
    RLGL.State.colorg = y;
    RLGL.State.colorb = z;
    RLGL.State.colora = w;
}

// Define one vertex (color)
pub unsafe fn rlColor4f(r: f32, g: f32, b: f32, a: f32)
{
    rlColor4ub((r*255.0) as u8, (g*255.0) as u8, (b*255.0) as u8, (a*255.0) as u8);
}

// Define one vertex (color)
pub unsafe fn rlColor3f(x: f32, y: f32, z: f32)
{
    rlColor4ub((x*255.0) as u8, (y*255.0) as u8, (z*255.0) as u8, 255);
}

//--------------------------------------------------------------------------------------
// Module Functions Definition - OpenGL style functions (common to 1.1, 3.3+, ES2)
//--------------------------------------------------------------------------------------

// Set current texture to use
pub unsafe fn rlSetTexture(id: u32)
{
    rlSetTextureTarget(id, gl::TEXTURE_2D);
}

/// Whether the configured backend supports arrays. GPU operations also require a ready context.
pub const fn rlIsTextureArraySupported() -> bool
{
    cfg!(any(feature = "GRAPHICS_API_OPENGL_33", feature = "GRAPHICS_API_OPENGL_ES3"))
}

pub unsafe fn rlSetTextureArray(id: u32)
{
    if !rlIsTextureArraySupported() { warn!("GL: Texture arrays require OpenGL 3.3 or ES3"); return; }
    rlSetTextureTarget(id, gl::TEXTURE_2D_ARRAY);
}

unsafe fn rlSetTextureTarget(id: u32, target: u32)
{
    RLGL.State.currentTextureId = if id == 0 { RLGL.State.defaultTextureId } else { id };
    RLGL.State.currentTextureTarget = if id == 0 { gl::TEXTURE_2D } else { target };
    // Ending a sprite does not split the record. The next begin/texture selection does.
    if id != 0 && !RLGL.currentBatch.is_null() {
        let batch = &*RLGL.currentBatch;
        let mode = batch.draws[(batch.drawCounter - 1) as usize].mode;
        rlSetDrawState(mode, target, id);
    }
}

// Resource mutations must finish queued draws before changing sampled data or state.
unsafe fn rlFlushTextureCommands()
{
    if !RLGL.currentBatch.is_null() && RLGL.State.vertexCounter > 0 { rlDrawRenderBatch(RLGL.currentBatch); }
}

// Select and active a texture slot
pub unsafe fn rlActiveTextureSlot(slot: i32)
{
    gl::ActiveTexture(gl::TEXTURE0 + slot as u32);
}

// Enable texture
pub unsafe fn rlEnableTexture(id: u32)
{
    gl::BindTexture(gl::TEXTURE_2D, id);
}

// Disable texture
pub unsafe fn rlDisableTexture()
{
    gl::BindTexture(gl::TEXTURE_2D, 0);
}

pub unsafe fn rlEnableTextureArray(id: u32)
{
    if rlIsTextureArraySupported() { gl::BindTexture(gl::TEXTURE_2D_ARRAY, id); }
}
pub unsafe fn rlDisableTextureArray()
{
    if rlIsTextureArraySupported() { gl::BindTexture(gl::TEXTURE_2D_ARRAY, 0); }
}

// Enable texture cubemap
pub unsafe fn rlEnableTextureCubemap(id: u32)
{
    gl::BindTexture(gl::TEXTURE_CUBE_MAP, id);
}

// Disable texture cubemap
pub unsafe fn rlDisableTextureCubemap()
{
    gl::BindTexture(gl::TEXTURE_CUBE_MAP, 0);
}

// Set texture parameters (wrap mode/filter mode)
pub unsafe fn rlTextureParameters(id: u32, param: i32, value: i32)
{
    rlTextureParametersTarget(gl::TEXTURE_2D, id, param, value);
}

pub unsafe fn rlTextureParametersArray(id: u32, param: i32, value: i32)
{
    rlTextureParametersTarget(gl::TEXTURE_2D_ARRAY, id, param, value);
}

pub unsafe fn rlTextureParametersTarget(target: u32, id: u32, param: i32, value: i32)
{
    if !IS_GPU_READY || id == 0 || (target == gl::TEXTURE_2D_ARRAY && !rlIsTextureArraySupported()) { return; }
    rlFlushTextureCommands();
    gl::BindTexture(target, id);

    match param as u32
    {
        RL_TEXTURE_WRAP_S | RL_TEXTURE_WRAP_T =>
        {
            if value as u32 == RL_TEXTURE_WRAP_MIRROR_CLAMP
            {
                if RLGL.ExtSupported.texMirrorClamp { gl::TexParameteri(target, param as u32, value); }
                else { warn!("GL: Clamp mirror wrap mode not supported (GL_MIRROR_CLAMP_EXT)"); }
            }
            else { gl::TexParameteri(target, param as u32, value); }
        },
        RL_TEXTURE_MAG_FILTER | RL_TEXTURE_MIN_FILTER => gl::TexParameteri(target, param as u32, value),
        RL_TEXTURE_FILTER_ANISOTROPIC =>
        {
            // Reset anisotropy filter, in case it was set
            gl::TexParameterf(target, GL_TEXTURE_MAX_ANISOTROPY_EXT, 1.0);

            if value as f32 <= RLGL.ExtSupported.maxAnisotropyLevel { gl::TexParameterf(target, GL_TEXTURE_MAX_ANISOTROPY_EXT, value as f32); }
            else if RLGL.ExtSupported.maxAnisotropyLevel > 0.0
            {
                warn!("GL: Maximum anisotropic filter level supported is {}X", RLGL.ExtSupported.maxAnisotropyLevel as i32);
                gl::TexParameterf(target, GL_TEXTURE_MAX_ANISOTROPY_EXT, value as f32);
            }
            else { warn!("GL: Anisotropic filtering not supported"); }
        },
        #[cfg(feature = "GRAPHICS_API_OPENGL_33")]
        RL_TEXTURE_MIPMAP_BIAS_RATIO => gl::TexParameterf(target, gl::TEXTURE_LOD_BIAS, value as f32/100.0),
        _ => { }
    }

    gl::BindTexture(target, 0);
}

// Set cubemap parameters (wrap mode/filter mode)
pub unsafe fn rlCubemapParameters(id: u32, param: i32, value: i32)
{
    gl::BindTexture(gl::TEXTURE_CUBE_MAP, id);

    // Reset anisotropy filter, in case it was set
    gl::TexParameterf(gl::TEXTURE_CUBE_MAP, GL_TEXTURE_MAX_ANISOTROPY_EXT, 1.0);

    match param as u32
    {
        RL_TEXTURE_WRAP_S | RL_TEXTURE_WRAP_T =>
        {
            if value as u32 == RL_TEXTURE_WRAP_MIRROR_CLAMP
            {
                if RLGL.ExtSupported.texMirrorClamp { gl::TexParameteri(gl::TEXTURE_CUBE_MAP, param as u32, value); }
                else { warn!("GL: Clamp mirror wrap mode not supported (GL_MIRROR_CLAMP_EXT)"); }
            }
            else { gl::TexParameteri(gl::TEXTURE_CUBE_MAP, param as u32, value); }
        },
        RL_TEXTURE_MAG_FILTER | RL_TEXTURE_MIN_FILTER => gl::TexParameteri(gl::TEXTURE_CUBE_MAP, param as u32, value),
        RL_TEXTURE_FILTER_ANISOTROPIC =>
        {
            if value as f32 <= RLGL.ExtSupported.maxAnisotropyLevel { gl::TexParameterf(gl::TEXTURE_CUBE_MAP, GL_TEXTURE_MAX_ANISOTROPY_EXT, value as f32); }
            else if RLGL.ExtSupported.maxAnisotropyLevel > 0.0
            {
                warn!("GL: Maximum anisotropic filter level supported is {}X", RLGL.ExtSupported.maxAnisotropyLevel as i32);
                gl::TexParameterf(gl::TEXTURE_CUBE_MAP, GL_TEXTURE_MAX_ANISOTROPY_EXT, value as f32);
            }
            else { warn!("GL: Anisotropic filtering not supported"); }
        },
        #[cfg(feature = "GRAPHICS_API_OPENGL_33")]
        RL_TEXTURE_MIPMAP_BIAS_RATIO => gl::TexParameterf(gl::TEXTURE_CUBE_MAP, gl::TEXTURE_LOD_BIAS, value as f32/100.0),
        _ => { }
    }

    gl::BindTexture(gl::TEXTURE_CUBE_MAP, 0);
}

// Enable shader program
pub unsafe fn rlEnableShader(id: u32)
{
    gl::UseProgram(id);
}

// Disable shader program
pub unsafe fn rlDisableShader()
{
    gl::UseProgram(0);
}

// Enable rendering to texture (fbo)
pub unsafe fn rlEnableFramebuffer(id: u32)
{
    gl::BindFramebuffer(gl::FRAMEBUFFER, id);
}

// return the active render texture (fbo)
pub unsafe fn rlGetActiveFramebuffer() -> u32
{
    let mut fboId = 0;
    gl::GetIntegerv(gl::DRAW_FRAMEBUFFER_BINDING, &mut fboId);
    return fboId as u32;
}

// Disable rendering to texture
pub unsafe fn rlDisableFramebuffer()
{
    gl::BindFramebuffer(gl::FRAMEBUFFER, 0);
}

// Blit active framebuffer to main framebuffer
pub unsafe fn rlBlitFramebuffer(srcX: i32, srcY: i32, srcWidth: i32, srcHeight: i32, dstX: i32, dstY: i32, dstWidth: i32, dstHeight: i32, bufferMask: i32)
{
    #[cfg(any(feature = "GRAPHICS_API_OPENGL_33", feature = "GRAPHICS_API_OPENGL_ES3"))]
    {
        gl::BlitFramebuffer(srcX, srcY, srcWidth, srcHeight, dstX, dstY, dstWidth, dstHeight, bufferMask as u32, gl::NEAREST);
    }
}

// Bind framebuffer object (fbo)
pub unsafe fn rlBindFramebuffer(target: u32, framebuffer: u32)
{
    gl::BindFramebuffer(target, framebuffer);
}

// Activate multiple draw color buffers
// NOTE: One color buffer is always active by default
pub unsafe fn rlActiveDrawBuffers(count: i32)
{
    #[cfg(any(feature = "GRAPHICS_API_OPENGL_33", feature = "GRAPHICS_API_OPENGL_ES3"))]
    {
        // NOTE: Maximum number of draw buffers supported is implementation dependent,
        // it can be queried with glGet*() but it must be at least 8
        //GLint maxDrawBuffers = 0;
        //glGetIntegerv(GL_MAX_DRAW_BUFFERS, &maxDrawBuffers);

        if count > 0
        {
            if count > 8 { warn!("GL: Max color buffers limited to 8"); }
            else
            {
                let buffers = [
                    gl::COLOR_ATTACHMENT0,
                    gl::COLOR_ATTACHMENT1,
                    gl::COLOR_ATTACHMENT2,
                    gl::COLOR_ATTACHMENT3,
                    gl::COLOR_ATTACHMENT4,
                    gl::COLOR_ATTACHMENT5,
                    gl::COLOR_ATTACHMENT6,
                    gl::COLOR_ATTACHMENT7,
                ];

                gl::DrawBuffers(count, buffers.as_ptr());
            }
        }
        else { warn!("GL: One color buffer active by default"); }
    }
}

//----------------------------------------------------------------------------------
// General render state configuration
//----------------------------------------------------------------------------------

// Enable color blending
pub unsafe fn rlEnableColorBlend() { gl::Enable(gl::BLEND); }

// Disable color blending
pub unsafe fn rlDisableColorBlend() { gl::Disable(gl::BLEND); }

// Enable depth test
pub unsafe fn rlEnableDepthTest() { gl::Enable(gl::DEPTH_TEST); }

// Disable depth test
pub unsafe fn rlDisableDepthTest() { gl::Disable(gl::DEPTH_TEST); }

// Enable depth write
pub unsafe fn rlEnableDepthMask() { gl::DepthMask(gl::TRUE); }

// Disable depth write
pub unsafe fn rlDisableDepthMask() { gl::DepthMask(gl::FALSE); }

// Enable backface culling
pub unsafe fn rlEnableBackfaceCulling() { gl::Enable(gl::CULL_FACE); }

// Disable backface culling
pub unsafe fn rlDisableBackfaceCulling() { gl::Disable(gl::CULL_FACE); }

// Set color mask active for screen read/draw
pub unsafe fn rlColorMask(r: bool, g: bool, b: bool, a: bool) { gl::ColorMask(r as u8, g as u8, b as u8, a as u8); }

// Set face culling mode
pub unsafe fn rlSetCullFace(mode: i32)
{
    match mode
    {
        RL_CULL_FACE_BACK => gl::CullFace(gl::BACK),
        RL_CULL_FACE_FRONT => gl::CullFace(gl::FRONT),
        _ => { }
    }
}

// Enable scissor test
pub unsafe fn rlEnableScissorTest() { gl::Enable(gl::SCISSOR_TEST); }

// Disable scissor test
pub unsafe fn rlDisableScissorTest() { gl::Disable(gl::SCISSOR_TEST); }

// Scissor test
pub unsafe fn rlScissor(x: i32, y: i32, width: i32, height: i32) { gl::Scissor(x, y, width, height); }

// Enable wire mode
pub unsafe fn rlEnableWireMode()
{
    #[cfg(feature = "GRAPHICS_API_OPENGL_33")]
    {
        // NOTE: glPolygonMode() not available on OpenGL ES
        gl::PolygonMode(gl::FRONT_AND_BACK, gl::LINE);
    }
}

// Disable wire mode
pub unsafe fn rlDisableWireMode()
{
    #[cfg(feature = "GRAPHICS_API_OPENGL_33")]
    {
        // NOTE: glPolygonMode() not available on OpenGL ES
        gl::PolygonMode(gl::FRONT_AND_BACK, gl::FILL);
    }
}

// Enable point mode
pub unsafe fn rlEnablePointMode()
{
    #[cfg(feature = "GRAPHICS_API_OPENGL_33")]
    {
        // NOTE: glPolygonMode() not available on OpenGL ES
        gl::PolygonMode(gl::FRONT_AND_BACK, gl::POINT);
        gl::Enable(gl::PROGRAM_POINT_SIZE);
    }
}

// Disable point mode
pub unsafe fn rlDisablePointMode()
{
    #[cfg(feature = "GRAPHICS_API_OPENGL_33")]
    {
        // NOTE: glPolygonMode() not available on OpenGL ES
        gl::PolygonMode(gl::FRONT_AND_BACK, gl::FILL);
    }
}

// Set the line drawing width
pub unsafe fn rlSetLineWidth(width: f32) { gl::LineWidth(width); }

// Get the line drawing width
pub unsafe fn rlGetLineWidth() -> f32
{
    let mut width = 0.0;
    gl::GetFloatv(gl::LINE_WIDTH, &mut width);
    return width;
}

// Set the point drawing size
pub fn rlSetPointSize(size: f32)
{
}

// Get the point drawing size
pub fn rlGetPointSize() -> f32
{
    let size = 1.0;
    return size;

}

// Enable line aliasing
pub unsafe fn rlEnableSmoothLines()
{
    #[cfg(feature = "GRAPHICS_API_OPENGL_33")]
    {
        gl::Enable(gl::LINE_SMOOTH);
    }
}

// Disable line aliasing
pub unsafe fn rlDisableSmoothLines()
{
    #[cfg(feature = "GRAPHICS_API_OPENGL_33")]
    {
        gl::Disable(gl::LINE_SMOOTH);
    }
}

// Enable stereo rendering
pub unsafe fn rlEnableStereoRender()
{
    RLGL.State.stereoRender = true;
}

// Disable stereo rendering
pub unsafe fn rlDisableStereoRender()
{
    RLGL.State.stereoRender = false;
}

// Check if stereo render is enabled
pub unsafe fn rlIsStereoRenderEnabled() -> bool
{
    return RLGL.State.stereoRender;
}

// Clear color buffer with color
pub unsafe fn rlClearColor(r: u8, g: u8, b: u8, a: u8)
{
    // Color values clamp to 0.0f(0) and 1.0f(255)
    let cr = r as f32/255.0;
    let cg = g as f32/255.0;
    let cb = b as f32/255.0;
    let ca = a as f32/255.0;

    gl::ClearColor(cr, cg, cb, ca);
}

// Clear used screen buffers (color and depth)
pub unsafe fn rlClearScreenBuffers()
{
    gl::Clear(gl::COLOR_BUFFER_BIT | gl::DEPTH_BUFFER_BIT);     // Clear used buffers: Color and Depth (Depth is used for 3D)
    //glClear(GL_COLOR_BUFFER_BIT | GL_DEPTH_BUFFER_BIT | GL_STENCIL_BUFFER_BIT);     // Stencil buffer not used...
}

// Check and log OpenGL error codes
pub unsafe fn rlCheckErrors()
{
    let mut check = true;
    while check
    {
        let err = gl::GetError();
        match err
        {
            gl::NO_ERROR => check = false,
            0x0500 => warn!("GL: Error detected: GL_INVALID_ENUM"),
            0x0501 => warn!("GL: Error detected: GL_INVALID_VALUE"),
            0x0502 => warn!("GL: Error detected: GL_INVALID_OPERATION"),
            0x0503 => warn!("GL: Error detected: GL_STACK_OVERFLOW"),
            0x0504 => warn!("GL: Error detected: GL_STACK_UNDERFLOW"),
            0x0505 => warn!("GL: Error detected: GL_OUT_OF_MEMORY"),
            0x0506 => warn!("GL: Error detected: GL_INVALID_FRAMEBUFFER_OPERATION"),
            _ => warn!("GL: Error detected: Unknown error code: {:x}", err)
        }
    }
}

// Set blend mode
pub unsafe fn rlSetBlendMode(mode: i32)
{
    if (RLGL.State.currentBlendMode != mode as u32) || (((mode == rlBlendMode::RL_BLEND_CUSTOM as i32) || (mode == rlBlendMode::RL_BLEND_CUSTOM_SEPARATE as i32)) && RLGL.State.glCustomBlendModeModified)
    {
        rlDrawRenderBatch(RLGL.currentBatch);

        match rlBlendMode::from_repr(mode)
        {
            Some(rlBlendMode::RL_BLEND_ALPHA) => { gl::BlendFunc(gl::SRC_ALPHA, gl::ONE_MINUS_SRC_ALPHA); gl::BlendEquation(gl::FUNC_ADD); },
            Some(rlBlendMode::RL_BLEND_ADDITIVE) => { gl::BlendFunc(gl::SRC_ALPHA, gl::ONE); gl::BlendEquation(gl::FUNC_ADD); },
            Some(rlBlendMode::RL_BLEND_MULTIPLIED) => { gl::BlendFunc(gl::DST_COLOR, gl::ONE_MINUS_SRC_ALPHA); gl::BlendEquation(gl::FUNC_ADD); },
            Some(rlBlendMode::RL_BLEND_ADD_COLORS) => { gl::BlendFunc(gl::ONE, gl::ONE); gl::BlendEquation(gl::FUNC_ADD); },
            Some(rlBlendMode::RL_BLEND_SUBTRACT_COLORS) => { gl::BlendFunc(gl::ONE, gl::ONE); gl::BlendEquation(gl::FUNC_SUBTRACT); },
            Some(rlBlendMode::RL_BLEND_ALPHA_PREMULTIPLY) => { gl::BlendFunc(gl::ONE, gl::ONE_MINUS_SRC_ALPHA); gl::BlendEquation(gl::FUNC_ADD); },
            Some(rlBlendMode::RL_BLEND_CUSTOM) =>
            {
                // NOTE: Using GL blend src/dst factors and GL equation configured with rlSetBlendFactors()
                gl::BlendFunc(RLGL.State.glBlendSrcFactor, RLGL.State.glBlendDstFactor); gl::BlendEquation(RLGL.State.glBlendEquation);
            },
            Some(rlBlendMode::RL_BLEND_CUSTOM_SEPARATE) =>
            {
                // NOTE: Using GL blend src/dst factors and GL equation configured with rlSetBlendFactorsSeparate()
                gl::BlendFuncSeparate(RLGL.State.glBlendSrcFactorRGB, RLGL.State.glBlendDestFactorRGB, RLGL.State.glBlendSrcFactorAlpha, RLGL.State.glBlendDestFactorAlpha);
                gl::BlendEquationSeparate(RLGL.State.glBlendEquationRGB, RLGL.State.glBlendEquationAlpha);
            },
            _ => { }
        }

        RLGL.State.currentBlendMode = mode as u32;
        RLGL.State.glCustomBlendModeModified = false;
    }
}

// Set blending mode factor and equation
pub unsafe fn rlSetBlendFactors(glSrcFactor: i32, glDstFactor: i32, glEquation: i32)
{
    if (RLGL.State.glBlendSrcFactor != glSrcFactor as u32) ||
        (RLGL.State.glBlendDstFactor != glDstFactor as u32) ||
        (RLGL.State.glBlendEquation != glEquation as u32)
    {
        RLGL.State.glBlendSrcFactor = glSrcFactor as u32;
        RLGL.State.glBlendDstFactor = glDstFactor as u32;
        RLGL.State.glBlendEquation = glEquation as u32;

        RLGL.State.glCustomBlendModeModified = true;
    }
}

// Set blending mode factor and equation separately for RGB and alpha
pub unsafe fn rlSetBlendFactorsSeparate(glSrcRGB: i32, glDstRGB: i32, glSrcAlpha: i32, glDstAlpha: i32, glEqRGB: i32, glEqAlpha: i32)
{
    if (RLGL.State.glBlendSrcFactorRGB != glSrcRGB as u32) ||
        (RLGL.State.glBlendDestFactorRGB != glDstRGB as u32) ||
        (RLGL.State.glBlendSrcFactorAlpha != glSrcAlpha as u32) ||
        (RLGL.State.glBlendDestFactorAlpha != glDstAlpha as u32) ||
        (RLGL.State.glBlendEquationRGB != glEqRGB as u32) ||
        (RLGL.State.glBlendEquationAlpha != glEqAlpha as u32)
    {
        RLGL.State.glBlendSrcFactorRGB = glSrcRGB as u32;
        RLGL.State.glBlendDestFactorRGB = glDstRGB as u32;
        RLGL.State.glBlendSrcFactorAlpha = glSrcAlpha as u32;
        RLGL.State.glBlendDestFactorAlpha = glDstAlpha as u32;
        RLGL.State.glBlendEquationRGB = glEqRGB as u32;
        RLGL.State.glBlendEquationAlpha = glEqAlpha as u32;

        RLGL.State.glCustomBlendModeModified = true;
    }
}

//----------------------------------------------------------------------------------
// Module Functions Definition - OpenGL Debug
//----------------------------------------------------------------------------------
#[allow(clippy::not_unsafe_ptr_arg_deref)] //otherwise we get compile error
pub extern "system" fn rlDebugMessageCallback(source: u32, type_: u32, id: u32, severity: u32, length: i32, message: *const c_char, userParam: *mut c_void)
{
    // Ignore non-significant error/warning codes (NVidia drivers)
    // NOTE: Here there are the details with a sample output:
    // - #131169 - Framebuffer detailed info: The driver allocated storage for renderbuffer 2. (severity: low)
    // - #131185 - Buffer detailed info: Buffer object 1 (bound to GL_ELEMENT_ARRAY_BUFFER_ARB, usage hint is GL_ENUM_88e4)
    //             will use VIDEO memory as the source for buffer object operations. (severity: low)
    // - #131218 - Program/shader state performance warning: Vertex shader in program 7 is being recompiled based on GL state. (severity: medium)
    // - #131204 - Texture state usage warning: The texture object (0) bound to texture image unit 0 does not have
    //             a defined base level and cannot be used for texture mapping. (severity: low)
    if (id == 131169) || (id == 131185) || (id == 131218) || (id == 131204) { return; }

    let msgSource = match source
    {
        gl::DEBUG_SOURCE_API => "API",
        gl::DEBUG_SOURCE_WINDOW_SYSTEM => "WINDOW_SYSTEM",
        gl::DEBUG_SOURCE_SHADER_COMPILER => "SHADER_COMPILER",
        gl::DEBUG_SOURCE_THIRD_PARTY => "THIRD_PARTY",
        gl::DEBUG_SOURCE_APPLICATION => "APPLICATION",
        gl::DEBUG_SOURCE_OTHER => "OTHER",
        _ => "UNKNOWN"
    };

    let msgType = match type_
    {
        gl::DEBUG_TYPE_ERROR => "ERROR",
        gl::DEBUG_TYPE_DEPRECATED_BEHAVIOR => "DEPRECATED_BEHAVIOR",
        gl::DEBUG_TYPE_UNDEFINED_BEHAVIOR => "UNDEFINED_BEHAVIOR",
        gl::DEBUG_TYPE_PORTABILITY => "PORTABILITY",
        gl::DEBUG_TYPE_PERFORMANCE => "PERFORMANCE",
        gl::DEBUG_TYPE_MARKER => "MARKER",
        gl::DEBUG_TYPE_PUSH_GROUP => "PUSH_GROUP",
        gl::DEBUG_TYPE_POP_GROUP => "POP_GROUP",
        gl::DEBUG_TYPE_OTHER => "OTHER",
        _ => "UNKNOWN"
    };

    let msgSeverity = match severity
    {
        gl::DEBUG_SEVERITY_LOW => "LOW",
        gl::DEBUG_SEVERITY_MEDIUM => "MEDIUM",
        gl::DEBUG_SEVERITY_HIGH => "HIGH",
        gl::DEBUG_SEVERITY_NOTIFICATION => "NOTIFICATION",
        _ => "DEFAULT"
    };

    unsafe {
        let message = if message.is_null() { "".into() } else { CStr::from_ptr(message).to_string_lossy() }; 
        warn!("GL: OpenGL debug message: {}", message);
        warn!("    > Type: {}", msgType);
        warn!("    > Source = {}", msgSource);
        warn!("    > Severity = {}", msgSeverity);
    }
}

//----------------------------------------------------------------------------------
// Module Functions Definition - rlgl functionality
//----------------------------------------------------------------------------------

// Initialize rlgl: OpenGL extensions, default buffers/shaders/textures, OpenGL states
pub unsafe fn rlglInit(width: i32, height: i32)
{
    IS_GPU_READY = true;

    // Init default white texture
    let pixels: [u8; 4] = [ 255, 255, 255, 255 ];   // 1 pixel RGBA (4 bytes)
    RLGL.State.defaultTextureId = rlLoadTexture(&pixels, 1, 1, PixelFormat::PIXELFORMAT_UNCOMPRESSED_R8G8B8A8 as i32, 1);
    RLGL.State.currentTextureId = RLGL.State.defaultTextureId;

    if RLGL.State.defaultTextureId != 0 { info!("TEXTURE: [ID {}] Default texture loaded successfully", RLGL.State.defaultTextureId); }
    else { warn!("TEXTURE: Failed to load default texture"); }

    // Init default Shader (customized for GL 3.3 and ES2)
    // Loaded: RLGL.State.defaultShaderId + RLGL.State.defaultShaderLocs
    rlLoadShaderDefault();
    RLGL.State.currentShaderId = RLGL.State.defaultShaderId;
    RLGL.State.currentShaderLocs = RLGL.State.defaultShaderLocs.as_mut_ptr();

    // Init default vertex arrays buffers
    // Simulate that the default shader has the location RL_SHADER_LOC_VERTEX_NORMAL to bind the normal buffer for the default render batch
    *RLGL.State.currentShaderLocs.add(rlShaderLocationIndex::RL_SHADER_LOC_VERTEX_NORMAL as usize) = RL_DEFAULT_SHADER_ATTRIB_LOCATION_NORMAL as i32;
    RLGL.defaultBatch = rlLoadRenderBatch(RL_DEFAULT_BATCH_BUFFERS, RL_DEFAULT_BATCH_BUFFER_ELEMENTS);
    *RLGL.State.currentShaderLocs.add(rlShaderLocationIndex::RL_SHADER_LOC_VERTEX_NORMAL as usize) = -1;
    RLGL.currentBatch = &raw mut RLGL.defaultBatch;

    // Init stack matrices (emulating OpenGL 1.1)
    for i in 0..RL_MAX_MATRIX_STACK_SIZE { RLGL.State.stack[i] = rlMatrixIdentity(); }

    // Init internal matrices
    RLGL.State.transform = rlMatrixIdentity();
    RLGL.State.projection = rlMatrixIdentity();
    RLGL.State.modelview = rlMatrixIdentity();
    RLGL.State.currentMatrix = &raw mut RLGL.State.modelview;


    // Initialize OpenGL default states
    //----------------------------------------------------------
    // Init state: Depth test
    gl::DepthFunc(gl::LEQUAL);                                 // Type of depth testing to apply
    gl::Disable(gl::DEPTH_TEST);                               // Disable depth testing for 2D (only used for 3D)

    // Init state: Blending mode
    gl::BlendFunc(gl::SRC_ALPHA, gl::ONE_MINUS_SRC_ALPHA);      // Color blending function (how colors are mixed)
    gl::Enable(gl::BLEND);                                     // Enable color blending (required to work with transparencies)

    // Init state: Culling
    // NOTE: All shapes/models triangles are drawn CCW
    gl::CullFace(gl::BACK);                                    // Cull the back face (default)
    gl::FrontFace(gl::CCW);                                    // Front face are defined counter clockwise (default)
    gl::Enable(gl::CULL_FACE);                                 // Enable backface culling

    #[cfg(feature = "GRAPHICS_API_OPENGL_33")]
    {
        // Init state: Cubemap seamless
        gl::Enable(gl::TEXTURE_CUBE_MAP_SEAMLESS);                 // Seamless cubemaps (not supported on OpenGL ES 2.0)
    }
    // Store screen size into global variables
    RLGL.State.framebufferWidth = width;
    RLGL.State.framebufferHeight = height;

    // Init state: Color/Depth buffers clear
    gl::ClearColor(0.0, 0.0, 0.0, 1.0);                   // Set clear color (black)
    #[cfg(feature = "GRAPHICS_API_OPENGL_ES2")]
    gl::ClearDepthf(1.0);
    #[cfg(not(feature = "GRAPHICS_API_OPENGL_ES2"))]
    gl::ClearDepth(1.0);                                  // Set clear depth value (default)
    gl::Clear(gl::COLOR_BUFFER_BIT | gl::DEPTH_BUFFER_BIT);     // Clear color and depth buffers (depth buffer required for 3D)

    info!("RLGL: Default OpenGL state initialized successfully");
    //----------------------------------------------------------
}

// Vertex Buffer Object deinitialization (memory free)
pub unsafe fn rlglClose()
{
    let batch = std::mem::take(&mut RLGL.defaultBatch);
    rlUnloadRenderBatch(batch);

    rlUnloadShaderDefault(); // Unload default shader

    gl::DeleteTextures(1, &RLGL.State.defaultTextureId); // Unload default texture
    info!("TEXTURE: [ID {}] Default texture unloaded successfully", RLGL.State.defaultTextureId);

    IS_GPU_READY = false;
}

// Load OpenGL extensions
// NOTE: External loader function must be provided
pub unsafe fn rlLoadExtensions(loader: *mut c_void)
{
    if !loader.is_null()
    {
        let loadProc: rlglLoadProc = std::mem::transmute(loader);
        RLGL_LOADER = Some(loadProc);
        gl::load_with(|name|
        {
            let procName = CString::new(name).unwrap();
            loadProc(procName.as_ptr()) as *const c_void
        });
        info!("GLAD: OpenGL extensions loaded successfully");
    }
    else { warn!("GLAD: Cannot load OpenGL extensions"); }

    #[cfg(feature = "GRAPHICS_API_OPENGL_33")]
    {
        // Get number of supported extensions
        let mut numExt = 0;
        if gl::GetIntegerv::is_loaded() { gl::GetIntegerv(gl::NUM_EXTENSIONS, &mut numExt); }
        info!("GL: Supported extensions count: {}", numExt);

        #[cfg(feature = "RLGL_SHOW_GL_DETAILS_INFO")]
        {
            // Get supported extensions list
            // WARNING: glGetStringi() not available on OpenGL 2.1
            info!("GL: OpenGL extensions:");
            for i in 0..numExt
            {
                let ext = gl::GetStringi(gl::EXTENSIONS, i as u32);
                if !ext.is_null() { info!("    {}", CStr::from_ptr(ext as *const c_char).to_string_lossy()); }
            }
        }

        // Register supported extensions flags
        // OpenGL 3.3 extensions supported by default (core)
        RLGL.ExtSupported.vao = true;
        RLGL.ExtSupported.instancing = true;
        RLGL.ExtSupported.texNPOT = true;
        RLGL.ExtSupported.texFloat32 = true;
        RLGL.ExtSupported.texFloat16 = true;
        RLGL.ExtSupported.texDepth = true;
        RLGL.ExtSupported.maxDepthBits = 32;
        RLGL.ExtSupported.texAnisoFilter = true;
        RLGL.ExtSupported.texMirrorClamp = true;

        // Optional OpenGL 3.3 extensions
        let mut texCompASTCHdr = false;
        let mut texCompASTCLdr = false;
        for i in 0..numExt
        {
            let ext = gl::GetStringi(gl::EXTENSIONS, i as u32);
            if ext.is_null() { continue; }
            let ext = CStr::from_ptr(ext as *const c_char).to_bytes();
            if ext == b"GL_EXT_texture_compression_s3tc" { RLGL.ExtSupported.texCompDXT = true; }
            if ext == b"GL_ARB_ES3_compatibility" { RLGL.ExtSupported.texCompETC2 = true; }
            if ext == b"GL_KHR_texture_compression_astc_hdr" { texCompASTCHdr = true; }
            if ext == b"GL_KHR_texture_compression_astc_ldr" { texCompASTCLdr = true; }
            #[cfg(feature = "GRAPHICS_API_OPENGL_43")]
            {
                if ext == b"GL_ARB_compute_shader" { RLGL.ExtSupported.computeShader = true; }
                if ext == b"GL_ARB_shader_storage_buffer_object" { RLGL.ExtSupported.ssbo = true; }
            }
        }
        RLGL.ExtSupported.texCompASTC = texCompASTCHdr && texCompASTCLdr;
    }

    #[cfg(feature = "GRAPHICS_API_OPENGL_ES3")]
    {
        // Register supported extensions flags
        // OpenGL ES 3.0 extensions supported by default (or it should be)
        RLGL.ExtSupported.vao = true;
        RLGL.ExtSupported.instancing = true;
        RLGL.ExtSupported.texNPOT = true;
        RLGL.ExtSupported.texFloat32 = true;
        RLGL.ExtSupported.texFloat16 = true;
        RLGL.ExtSupported.texDepth = true;
        RLGL.ExtSupported.texDepthWebGL = true;
        RLGL.ExtSupported.maxDepthBits = 24;
        RLGL.ExtSupported.texAnisoFilter = true;
        RLGL.ExtSupported.texMirrorClamp = true;
    }

    #[cfg(all(feature = "GRAPHICS_API_OPENGL_ES2", not(feature = "GRAPHICS_API_OPENGL_ES3"), not(feature = "GRAPHICS_API_OPENGL_33")))]
    {
        // Get supported extensions list
        let extensions = gl::GetString(gl::EXTENSIONS);
        let extensions = if extensions.is_null() { "".into() } else { CStr::from_ptr(extensions as *const c_char).to_string_lossy() };
        let extList: Vec<&str> = extensions.split_whitespace().collect();

        info!("GL: Supported extensions count: {}", extList.len());

        #[cfg(feature = "RLGL_SHOW_GL_DETAILS_INFO")]
        {
            info!("GL: OpenGL extensions:");
            for extension in &extList { info!("    {}", extension); }
        }

        // Check required extensions
        for extension in extList
        {
            // Check VAO support
            // NOTE: Only check on OpenGL ES, OpenGL 3.3 has VAO support as core feature
            if extension == "GL_OES_vertex_array_object" { RLGL.ExtSupported.vao = gl::GenVertexArrays::is_loaded() && gl::BindVertexArray::is_loaded() && gl::DeleteVertexArrays::is_loaded(); }

            // Check instanced rendering support
            if extension.contains("instanced_arrays") || extension.contains("draw_instanced")
            {
                RLGL.ExtSupported.instancing = gl::DrawArraysInstanced::is_loaded() && gl::DrawElementsInstanced::is_loaded() && gl::VertexAttribDivisor::is_loaded();
            }

            // Check NPOT textures support
            if extension == "GL_OES_texture_npot" { RLGL.ExtSupported.texNPOT = true; }

            // Check texture float support
            if extension == "GL_OES_texture_float" { RLGL.ExtSupported.texFloat32 = true; }
            if extension == "GL_OES_texture_half_float" { RLGL.ExtSupported.texFloat16 = true; }

            // Check depth texture support
            if extension == "GL_OES_depth_texture" { RLGL.ExtSupported.texDepth = true; }
            if extension == "GL_WEBGL_depth_texture" { RLGL.ExtSupported.texDepthWebGL = true; }
            if RLGL.ExtSupported.texDepthWebGL { RLGL.ExtSupported.texDepth = true; }

            if extension == "GL_OES_depth24" { RLGL.ExtSupported.maxDepthBits = 24; }
            if extension == "GL_OES_depth32" { RLGL.ExtSupported.maxDepthBits = 32; }

            // Check texture compression support: DXT
            if (extension == "GL_EXT_texture_compression_s3tc") ||
                (extension == "GL_WEBGL_compressed_texture_s3tc") ||
                (extension == "GL_WEBKIT_WEBGL_compressed_texture_s3tc") { RLGL.ExtSupported.texCompDXT = true; }

            // Check texture compression support: ETC1
            if (extension == "GL_OES_compressed_ETC1_RGB8_texture") ||
                (extension == "GL_WEBGL_compressed_texture_etc1") { RLGL.ExtSupported.texCompETC1 = true; }

            // Check texture compression support: ETC2/EAC
            if extension == "GL_ARB_ES3_compatibility" { RLGL.ExtSupported.texCompETC2 = true; }

            // Check texture compression support: PVR
            if extension == "GL_IMG_texture_compression_pvrtc" { RLGL.ExtSupported.texCompPVRT = true; }

            // Check texture compression support: ASTC
            if extension == "GL_KHR_texture_compression_astc_hdr" { RLGL.ExtSupported.texCompASTC = true; }

            // Check anisotropic texture filter support
            if extension == "GL_EXT_texture_filter_anisotropic" { RLGL.ExtSupported.texAnisoFilter = true; }

            // Check clamp mirror wrap mode support
            if extension == "GL_EXT_texture_mirror_clamp" { RLGL.ExtSupported.texMirrorClamp = true; }
        }
    }

    // Check OpenGL information and capabilities
    //------------------------------------------------------------------------------
    // Show current OpenGL and GLSL version
    info!("GL: OpenGL device information:");
    if gl::GetString::is_loaded()
    {
        for (label, name) in [("Vendor", gl::VENDOR), ("Renderer", gl::RENDERER), ("Version", gl::VERSION), ("GLSL", gl::SHADING_LANGUAGE_VERSION)]
        {
            let value = gl::GetString(name);
            if !value.is_null() { info!("    > {:<8} {}", format!("{}:", label), CStr::from_ptr(value as *const c_char).to_string_lossy()); }
        }
    }

    // NOTE: Anisotropy levels capability is an extension
    if gl::GetFloatv::is_loaded() { gl::GetFloatv(GL_MAX_TEXTURE_MAX_ANISOTROPY_EXT, &mut RLGL.ExtSupported.maxAnisotropyLevel); }

    #[cfg(feature = "RLGL_SHOW_GL_DETAILS_INFO")]
    {
        // Show some OpenGL GPU capabilities
        info!("GL: OpenGL capabilities:");
        let mut capability = 0;
        gl::GetIntegerv(gl::MAX_TEXTURE_SIZE, &mut capability);
        info!("    GL_MAX_TEXTURE_SIZE: {}", capability);
        gl::GetIntegerv(gl::MAX_CUBE_MAP_TEXTURE_SIZE, &mut capability);
        info!("    GL_MAX_CUBE_MAP_TEXTURE_SIZE: {}", capability);
        gl::GetIntegerv(gl::MAX_TEXTURE_IMAGE_UNITS, &mut capability);
        info!("    GL_MAX_TEXTURE_IMAGE_UNITS: {}", capability);
        gl::GetIntegerv(gl::MAX_VERTEX_ATTRIBS, &mut capability);
        info!("    GL_MAX_VERTEX_ATTRIBS: {}", capability);
        #[cfg(not(feature = "GRAPHICS_API_OPENGL_ES2"))]
        {
            gl::GetIntegerv(gl::MAX_UNIFORM_BLOCK_SIZE, &mut capability);
            info!("    GL_MAX_UNIFORM_BLOCK_SIZE: {}", capability);
            gl::GetIntegerv(gl::MAX_DRAW_BUFFERS, &mut capability);
            info!("    GL_MAX_DRAW_BUFFERS: {}", capability);
            if RLGL.ExtSupported.texAnisoFilter { info!("    GL_MAX_TEXTURE_MAX_ANISOTROPY: {:.0}", RLGL.ExtSupported.maxAnisotropyLevel); }
        }
        gl::GetIntegerv(gl::NUM_COMPRESSED_TEXTURE_FORMATS, &mut capability);
        info!("    GL_NUM_COMPRESSED_TEXTURE_FORMATS: {}", capability);
        let mut compFormats = vec![0i32; capability.max(0) as usize];
        gl::GetIntegerv(gl::COMPRESSED_TEXTURE_FORMATS, compFormats.as_mut_ptr());
        for format in compFormats { info!("        {}", CStr::from_ptr(rlGetCompressedFormatName(format)).to_string_lossy()); }

        #[cfg(feature = "GRAPHICS_API_OPENGL_43")]
        {
            gl::GetIntegerv(gl::MAX_VERTEX_ATTRIB_BINDINGS, &mut capability);
            info!("    GL_MAX_VERTEX_ATTRIB_BINDINGS: {}", capability);
            gl::GetIntegerv(gl::MAX_UNIFORM_LOCATIONS, &mut capability);
            info!("    GL_MAX_UNIFORM_LOCATIONS: {}", capability);
        }
    }

    #[cfg(not(feature = "RLGL_SHOW_GL_DETAILS_INFO"))]
    {
        // Show some basic info about GL supported features
        if RLGL.ExtSupported.vao { info!("GL: VAO extension detected, VAO functions loaded successfully"); }
        else { warn!("GL: VAO extension not found, VAO not supported"); }
        if RLGL.ExtSupported.texNPOT { info!("GL: NPOT textures extension detected, full NPOT textures supported"); }
        else { warn!("GL: NPOT textures extension not found, limited NPOT support (no-mipmaps, no-repeat)"); }
        if RLGL.ExtSupported.texCompDXT { info!("GL: DXT compressed textures supported"); }
        if RLGL.ExtSupported.texCompETC1 { info!("GL: ETC1 compressed textures supported"); }
        if RLGL.ExtSupported.texCompETC2 { info!("GL: ETC2/EAC compressed textures supported"); }
        if RLGL.ExtSupported.texCompPVRT { info!("GL: PVRT compressed textures supported"); }
        if RLGL.ExtSupported.texCompASTC { info!("GL: ASTC compressed textures supported"); }
        if RLGL.ExtSupported.computeShader { info!("GL: Compute shaders supported"); }
        if RLGL.ExtSupported.ssbo { info!("GL: Shader storage buffer objects supported"); }
    }
    // Enable OpenGL debug context if requested (and supported)
    let mut windowEnabledDebugHint = 0;
    gl::GetIntegerv(gl::CONTEXT_FLAGS, &mut windowEnabledDebugHint);
    if (windowEnabledDebugHint & gl::CONTEXT_FLAG_DEBUG_BIT as i32) != 0 {
        if gl::DebugMessageCallback::is_loaded() && gl::DebugMessageControl::is_loaded()
        {
            gl::DebugMessageCallback(Some(rlDebugMessageCallback), null());
            gl::DebugMessageControl(gl::DONT_CARE, gl::DONT_CARE, gl::DONT_CARE, 0, std::ptr::null(), gl::TRUE); // show everything
            //gl::DebugMessageControl(gl::DEBUG_SOURCE_API, gl::DEBUG_TYPE_ERROR, gl::DEBUG_SEVERITY_HIGH, 0, std::ptr::null(), gl::TRUE); // only show high severity and errors

            // Debug context options:
            //  - GL_DEBUG_OUTPUT - Faster version but not useful for breakpoints
            //  - GL_DEBUG_OUTPUT_SYNCHRONUS - Callback is in sync with errors, so a breakpoint can be placed on the callback in order to get a stacktrace for the GL error
            gl::Enable(gl::DEBUG_OUTPUT);
            gl::Enable(gl::DEBUG_OUTPUT_SYNCHRONOUS);
        }
    }
}

// Get OpenGL procedure address
pub unsafe fn rlGetProcAddress(procName: *const c_char) -> *mut c_void
{
    let mut func = null_mut();
    if let Some(loader) = RLGL_LOADER { func = loader(procName); }
    return func;
}

// Get current OpenGL version
pub fn rlGetVersion() -> rlGlVersion
{
    let mut glVersion = rlGlVersion::RL_OPENGL_SOFTWARE;

    #[cfg(feature = "GRAPHICS_API_OPENGL_43")]
    { glVersion = rlGlVersion::RL_OPENGL_43; }
    #[cfg(all(feature = "GRAPHICS_API_OPENGL_33", not(feature = "GRAPHICS_API_OPENGL_43")))]
    { glVersion = rlGlVersion::RL_OPENGL_33; }
    #[cfg(feature = "GRAPHICS_API_OPENGL_ES3")]
    { glVersion = rlGlVersion::RL_OPENGL_ES_30; }
    #[cfg(all(feature = "GRAPHICS_API_OPENGL_ES2", not(feature = "GRAPHICS_API_OPENGL_ES3")))]
    { glVersion = rlGlVersion::RL_OPENGL_ES_20; }

    return glVersion;
}

// Set current framebuffer width
pub unsafe fn rlSetFramebufferWidth(width: i32)
{
    RLGL.State.framebufferWidth = width;
}

// Set current framebuffer height
pub unsafe fn rlSetFramebufferHeight(height: i32)
{
    RLGL.State.framebufferHeight = height;
}

// Get default framebuffer width
pub unsafe fn rlGetFramebufferWidth() -> i32
{
    let mut width = 0;
    width = RLGL.State.framebufferWidth;
    return width;
}

// Get default framebuffer height
pub unsafe fn rlGetFramebufferHeight() -> i32
{
    let mut height = 0;
    height = RLGL.State.framebufferHeight;
    return height;
}

// Get default internal texture (white texture)
// NOTE: Default texture is a 1x1 pixel UNCOMPRESSED_R8G8B8A8
pub unsafe fn rlGetTextureIdDefault() -> u32
{
    let mut id = 0;
    id = RLGL.State.defaultTextureId;
    return id;
}

// Get default shader id
pub unsafe fn rlGetShaderIdDefault() -> u32
{
    let mut id = 0;
    id = RLGL.State.defaultShaderId;
    return id;
}

// Get default shader locs
pub unsafe fn rlGetShaderLocsDefault() -> *mut i32
{
    let mut locs = null_mut();
    locs = RLGL.State.defaultShaderLocs.as_mut_ptr();
    return locs;
}

// Render batch management
//------------------------------------------------------------------------------------------------
// Load render batch
pub unsafe fn rlLoadRenderBatch(numBuffers: i32, bufferElements: i32) -> rlRenderBatch
{
    let mut batch = rlRenderBatch::default();
    if !IS_GPU_READY { warn!("GL: GPU is not ready to load data, trying to load before InitWindow()?"); return batch; }

    // Initialize CPU (RAM) vertex buffers (position, texcoord, color data and indexes)
    //--------------------------------------------------------------------------------------------
    batch.vertexBuffer = Vec::with_capacity(numBuffers as usize);

    for _i in 0..numBuffers
    {
        let mut vertexBuffer = rlVertexBuffer::default();
        vertexBuffer.elementCount = bufferElements;

        vertexBuffer.vertices = vec![0.0; (bufferElements*3*4) as usize];     // 3 float by vertex, 4 vertex by quad
        vertexBuffer.texcoords = vec![0.0; (bufferElements*3*4) as usize];    // 3 float by texcoord, 4 texcoord by quad
        vertexBuffer.normals = vec![0.0; (bufferElements*3*4) as usize];      // 3 float by vertex, 4 vertex by quad
        vertexBuffer.colors = vec![0; (bufferElements*4*4) as usize];   // 4 float by color, 4 colors by quad
        #[cfg(feature = "GRAPHICS_API_OPENGL_33")]
        { vertexBuffer.indices = vec![0; (bufferElements*6) as usize]; }      // 6 int by quad (indices)
        #[cfg(all(feature = "GRAPHICS_API_OPENGL_ES2", not(feature = "GRAPHICS_API_OPENGL_33")))]
        { vertexBuffer.indices = vec![0; (bufferElements*6) as usize]; }      // 6 int by quad (indices)


        // Indices can be initialized right now
        #[cfg(any(feature = "GRAPHICS_API_OPENGL_33", feature = "GRAPHICS_API_OPENGL_ES2"))]
        for (k, j) in (0..(6*bufferElements)).step_by(6).enumerate()
        {
            vertexBuffer.indices[j as usize] = (4*k) as _;
            vertexBuffer.indices[(j + 1) as usize] = (4*k + 1) as _;
            vertexBuffer.indices[(j + 2) as usize] = (4*k + 2) as _;
            vertexBuffer.indices[(j + 3) as usize] = (4*k) as _;
            vertexBuffer.indices[(j + 4) as usize] = (4*k + 2) as _;
            vertexBuffer.indices[(j + 5) as usize] = (4*k + 3) as _;

        }

        batch.vertexBuffer.push(vertexBuffer);
        RLGL.State.vertexCounter = 0;
    }

    info!("RLGL: Render batch vertex buffers loaded successfully in RAM (CPU)");
    //--------------------------------------------------------------------------------------------

    // Upload to GPU (VRAM) vertex data and initialize VAOs/VBOs
    //--------------------------------------------------------------------------------------------
    for i in 0..numBuffers as usize
    {
        let vertexBuffer = &mut batch.vertexBuffer[i];
        if RLGL.ExtSupported.vao
        {
            // Initialize Quads VAO
            gl::GenVertexArrays(1, &mut vertexBuffer.vaoId);
            gl::BindVertexArray(vertexBuffer.vaoId);
        }

        // Quads - Vertex buffers binding and attributes enable
        // Vertex position buffer (shader-location = 0)
        gl::GenBuffers(1, &mut vertexBuffer.vboId[0]);
        gl::BindBuffer(gl::ARRAY_BUFFER, vertexBuffer.vboId[0]);
        gl::BufferData(gl::ARRAY_BUFFER, (bufferElements as usize*3*4*size_of::<f32>()) as isize, vertexBuffer.vertices.as_ptr() as *const c_void, gl::DYNAMIC_DRAW);
        let locPosition = *RLGL.State.currentShaderLocs.add(rlShaderLocationIndex::RL_SHADER_LOC_VERTEX_POSITION as usize);
        gl::EnableVertexAttribArray(locPosition as u32);
        gl::VertexAttribPointer(locPosition as u32, 3, gl::FLOAT, gl::FALSE, 0, null());

        // Vertex texcoord buffer (shader-location = 1)
        gl::GenBuffers(1, &mut vertexBuffer.vboId[1]);
        gl::BindBuffer(gl::ARRAY_BUFFER, vertexBuffer.vboId[1]);
        gl::BufferData(gl::ARRAY_BUFFER, (bufferElements as usize*3*4*size_of::<f32>()) as isize, vertexBuffer.texcoords.as_ptr() as *const c_void, gl::DYNAMIC_DRAW);
        let locTexcoord = *RLGL.State.currentShaderLocs.add(rlShaderLocationIndex::RL_SHADER_LOC_VERTEX_TEXCOORD01 as usize);
        gl::EnableVertexAttribArray(locTexcoord as u32);
        gl::VertexAttribPointer(locTexcoord as u32, 3, gl::FLOAT, gl::FALSE, 0, null());

        // Vertex normal buffer (shader-location = 2)
        gl::GenBuffers(1, &mut vertexBuffer.vboId[2]);
        gl::BindBuffer(gl::ARRAY_BUFFER, vertexBuffer.vboId[2]);
        gl::BufferData(gl::ARRAY_BUFFER, (bufferElements as usize*3*4*size_of::<f32>()) as isize, vertexBuffer.normals.as_ptr() as *const c_void, gl::DYNAMIC_DRAW);
        let locNormal = *RLGL.State.currentShaderLocs.add(rlShaderLocationIndex::RL_SHADER_LOC_VERTEX_NORMAL as usize);
        if locNormal >= 0 { gl::EnableVertexAttribArray(locNormal as u32); }
        if locNormal >= 0 { gl::VertexAttribPointer(locNormal as u32, 3, gl::FLOAT, gl::FALSE, 0, null()); }

        // Vertex color buffer (shader-location = 3)
        gl::GenBuffers(1, &mut vertexBuffer.vboId[3]);
        gl::BindBuffer(gl::ARRAY_BUFFER, vertexBuffer.vboId[3]);
        gl::BufferData(gl::ARRAY_BUFFER, (bufferElements as usize*4*4*size_of::<u8>()) as isize, vertexBuffer.colors.as_ptr() as *const c_void, gl::DYNAMIC_DRAW);
        let locColor = *RLGL.State.currentShaderLocs.add(rlShaderLocationIndex::RL_SHADER_LOC_VERTEX_COLOR as usize);
        gl::EnableVertexAttribArray(locColor as u32);
        gl::VertexAttribPointer(locColor as u32, 4, gl::UNSIGNED_BYTE, gl::TRUE, 0, null());

        // Fill index buffer
        gl::GenBuffers(1, &mut vertexBuffer.vboId[4]);
        gl::BindBuffer(gl::ELEMENT_ARRAY_BUFFER, vertexBuffer.vboId[4]);
        #[cfg(feature = "GRAPHICS_API_OPENGL_33")]
        gl::BufferData(gl::ELEMENT_ARRAY_BUFFER, (bufferElements as usize*6*size_of::<u32>()) as isize, vertexBuffer.indices.as_ptr() as *const c_void, gl::STATIC_DRAW);
        #[cfg(all(feature = "GRAPHICS_API_OPENGL_ES2", not(feature = "GRAPHICS_API_OPENGL_33")))]
        gl::BufferData(gl::ELEMENT_ARRAY_BUFFER, (bufferElements as usize*6*size_of::<u16>()) as isize, vertexBuffer.indices.as_ptr() as *const c_void, gl::STATIC_DRAW);
    }

    info!("RLGL: Render batch vertex buffers loaded successfully in VRAM (GPU)");

    // Unbind the current VAO
    if RLGL.ExtSupported.vao { gl::BindVertexArray(0); }
    //--------------------------------------------------------------------------------------------

    // Init draw calls tracking system
    //--------------------------------------------------------------------------------------------
    batch.draws = vec![rlDrawCall::default(); RL_DEFAULT_BATCH_DRAWCALLS as usize];

    for i in 0..RL_DEFAULT_BATCH_DRAWCALLS as usize
    {
        batch.draws[i].mode = RL_QUADS;
        batch.draws[i].vertexCount = 0;
        batch.draws[i].vertexAlignment = 0;
        //batch.draws[i].vaoId = 0;
        //batch.draws[i].shaderId = 0;
        batch.draws[i].textureTarget = gl::TEXTURE_2D;
        batch.draws[i].textureId = RLGL.State.defaultTextureId as i32;
        //batch.draws[i].RLGL.State.projection = rlMatrixIdentity();
        //batch.draws[i].RLGL.State.modelview = rlMatrixIdentity();
    }

    batch.bufferCount = numBuffers;    // Record buffer count
    batch.drawCounter = 1;             // Reset draws counter
    batch.currentDepth = -1.0;         // Reset depth value
    //--------------------------------------------------------------------------------------------

    return batch;
}

// Unload default internal buffers vertex data from CPU and GPU
pub unsafe fn rlUnloadRenderBatch(batch: rlRenderBatch)
{
    // Unbind everything
    gl::BindBuffer(gl::ARRAY_BUFFER, 0);
    gl::BindBuffer(gl::ELEMENT_ARRAY_BUFFER, 0);

    // Unload all vertex buffers data
    for i in 0..batch.bufferCount as usize
    {
        // Unbind VAO attribs data
        if RLGL.ExtSupported.vao
        {
            gl::BindVertexArray(batch.vertexBuffer[i].vaoId);
            gl::DisableVertexAttribArray(RL_DEFAULT_SHADER_ATTRIB_LOCATION_POSITION);
            gl::DisableVertexAttribArray(RL_DEFAULT_SHADER_ATTRIB_LOCATION_TEXCOORD);
            gl::DisableVertexAttribArray(RL_DEFAULT_SHADER_ATTRIB_LOCATION_NORMAL);
            gl::DisableVertexAttribArray(RL_DEFAULT_SHADER_ATTRIB_LOCATION_COLOR);
            gl::BindVertexArray(0);
        }

        // Delete VBOs from GPU (VRAM)
        gl::DeleteBuffers(1, &batch.vertexBuffer[i].vboId[0]);
        gl::DeleteBuffers(1, &batch.vertexBuffer[i].vboId[1]);
        gl::DeleteBuffers(1, &batch.vertexBuffer[i].vboId[2]);
        gl::DeleteBuffers(1, &batch.vertexBuffer[i].vboId[3]);
        gl::DeleteBuffers(1, &batch.vertexBuffer[i].vboId[4]);

        // Delete VAOs from GPU (VRAM)
        if RLGL.ExtSupported.vao { gl::DeleteVertexArrays(1, &batch.vertexBuffer[i].vaoId); }

        // Vertex arrays memory from CPU (RAM) is released by Vec
    }
}

// Draw render batch
// NOTE: Batch is reseted and current buffer is updated (for multi-buffer config)
pub unsafe fn rlDrawRenderBatch(batch: *mut rlRenderBatch)
{
    let batch = &mut *batch;

    // Update batch vertex buffers
    //------------------------------------------------------------------------------------------------------------
    // NOTE: If there is not vertex data, buffers doesn't need to be updated (vertexCount > 0)
    if RLGL.State.vertexCounter > 0 && IS_GPU_READY
    {
        let vertexBuffer = &batch.vertexBuffer[batch.currentBuffer as usize];
        // Activate elements VAO
        if RLGL.ExtSupported.vao { gl::BindVertexArray(vertexBuffer.vaoId); }

        // TODO: If no data changed on the CPU arrays there is no need to re-upload data to GPU,
        // a flag can be used to detect changes but it would imply keeping a copy buffer and memcmp() both, does it worth it?

        // Vertex positions buffer
        gl::BindBuffer(gl::ARRAY_BUFFER, vertexBuffer.vboId[0]);
        gl::BufferSubData(gl::ARRAY_BUFFER, 0, (RLGL.State.vertexCounter as usize*3*size_of::<f32>()) as isize, vertexBuffer.vertices.as_ptr() as *const c_void);
        //glBufferData(GL_ARRAY_BUFFER, sizeof(float)*3*4*batch->vertexBuffer[batch->currentBuffer].elementCount, batch->vertexBuffer[batch->currentBuffer].vertices, GL_DYNAMIC_DRAW);  // Update all buffer

        // Texture coordinates buffer
        gl::BindBuffer(gl::ARRAY_BUFFER, vertexBuffer.vboId[1]);
        gl::BufferSubData(gl::ARRAY_BUFFER, 0, (RLGL.State.vertexCounter as usize*3*size_of::<f32>()) as isize, vertexBuffer.texcoords.as_ptr() as *const c_void);
        //glBufferData(GL_ARRAY_BUFFER, sizeof(float)*2*4*batch->vertexBuffer[batch->currentBuffer].elementCount, batch->vertexBuffer[batch->currentBuffer].texcoords, GL_DYNAMIC_DRAW); // Update all buffer

        // Normals buffer
        gl::BindBuffer(gl::ARRAY_BUFFER, vertexBuffer.vboId[2]);
        gl::BufferSubData(gl::ARRAY_BUFFER, 0, (RLGL.State.vertexCounter as usize*3*size_of::<f32>()) as isize, vertexBuffer.normals.as_ptr() as *const c_void);
        //glBufferData(GL_ARRAY_BUFFER, sizeof(float)*3*4*batch->vertexBuffer[batch->currentBuffer].elementCount, batch->vertexBuffer[batch->currentBuffer].normals, GL_DYNAMIC_DRAW); // Update all buffer

        // Colors buffer
        gl::BindBuffer(gl::ARRAY_BUFFER, vertexBuffer.vboId[3]);
        gl::BufferSubData(gl::ARRAY_BUFFER, 0, (RLGL.State.vertexCounter as usize*4*size_of::<u8>()) as isize, vertexBuffer.colors.as_ptr() as *const c_void);
        //glBufferData(GL_ARRAY_BUFFER, sizeof(float)*4*4*batch->vertexBuffer[batch->currentBuffer].elementCount, batch->vertexBuffer[batch->currentBuffer].colors, GL_DYNAMIC_DRAW);    // Update all buffer

        // NOTE: glMapBuffer() causes sync issue
        // If GPU is working with this buffer, glMapBuffer() will wait(stall) until GPU to finish its job
        // To avoid waiting (idle), glBufferData() can be called first with NULL pointer before glMapBuffer()
        // Doing that, the previous data in PBO will be discarded and glMapBuffer() returns a new
        // allocated pointer immediately even if GPU is still working with the previous data

        // Unbind the current VAO
        if RLGL.ExtSupported.vao { gl::BindVertexArray(0); }
    }
    //------------------------------------------------------------------------------------------------------------

    // Draw batch vertex buffers (considering VR stereo if required)
    //------------------------------------------------------------------------------------------------------------
    let matProjection = RLGL.State.projection;
    let matModelView = RLGL.State.modelview;

    let mut eyeCount = 1;
    if RLGL.State.stereoRender { eyeCount = 2; }

    for eye in 0..eyeCount
    {
        if eyeCount == 2
        {
            // Setup current eye viewport (half screen width)
            rlViewport(eye*RLGL.State.framebufferWidth/2, 0, RLGL.State.framebufferWidth/2, RLGL.State.framebufferHeight);

            // Set current eye view offset to modelview matrix
            rlSetMatrixModelview(rlMatrixMultiply(matModelView, RLGL.State.viewOffsetStereo[eye as usize]));
            // Set current eye projection matrix
            rlSetMatrixProjection(RLGL.State.projectionStereo[eye as usize]);
        }

        // Draw buffers
        if RLGL.State.vertexCounter > 0 && IS_GPU_READY
        {
            // Set current shader and upload current MVP matrix
            gl::UseProgram(RLGL.State.currentShaderId);

            // Create modelview-projection matrix and upload to shader
            let matMVP = rlMatrixMultiply(RLGL.State.modelview, RLGL.State.projection);
            gl::UniformMatrix4fv(*RLGL.State.currentShaderLocs.add(rlShaderLocationIndex::RL_SHADER_LOC_MATRIX_MVP as usize), 1, gl::FALSE, rlMatrixToFloatV(matMVP).as_ptr());

            let locProjection = *RLGL.State.currentShaderLocs.add(rlShaderLocationIndex::RL_SHADER_LOC_MATRIX_PROJECTION as usize);
            if locProjection != -1
            {
                gl::UniformMatrix4fv(locProjection, 1, gl::FALSE, rlMatrixToFloatV(RLGL.State.projection).as_ptr());
            }

            // WARNING: For the following setup of the view, model, and normal matrices, it is expected that
            // transformations and rendering occur between rlPushMatrix() and rlPopMatrix()

            let locView = *RLGL.State.currentShaderLocs.add(rlShaderLocationIndex::RL_SHADER_LOC_MATRIX_VIEW as usize);
            if locView != -1
            {
                gl::UniformMatrix4fv(locView, 1, gl::FALSE, rlMatrixToFloatV(RLGL.State.modelview).as_ptr());
            }

            let locModel = *RLGL.State.currentShaderLocs.add(rlShaderLocationIndex::RL_SHADER_LOC_MATRIX_MODEL as usize);
            if locModel != -1
            {
                gl::UniformMatrix4fv(locModel, 1, gl::FALSE, rlMatrixToFloatV(RLGL.State.transform).as_ptr());
            }

            let locNormal = *RLGL.State.currentShaderLocs.add(rlShaderLocationIndex::RL_SHADER_LOC_MATRIX_NORMAL as usize);
            if locNormal != -1
            {
                gl::UniformMatrix4fv(locNormal, 1, gl::FALSE, rlMatrixToFloatV(rlMatrixTranspose(rlMatrixInvert(RLGL.State.transform))).as_ptr());
            }

            let vertexBuffer = &batch.vertexBuffer[batch.currentBuffer as usize];
            if RLGL.ExtSupported.vao { gl::BindVertexArray(vertexBuffer.vaoId); }
            else
            {
                // Bind vertex attrib: position (shader-location = 0)
                gl::BindBuffer(gl::ARRAY_BUFFER, vertexBuffer.vboId[0]);
                let locPosition = *RLGL.State.currentShaderLocs.add(rlShaderLocationIndex::RL_SHADER_LOC_VERTEX_POSITION as usize);
                gl::VertexAttribPointer(locPosition as u32, 3, gl::FLOAT, gl::FALSE, 0, null());
                gl::EnableVertexAttribArray(locPosition as u32);

                // Bind vertex attrib: texcoord (shader-location = 1)
                gl::BindBuffer(gl::ARRAY_BUFFER, vertexBuffer.vboId[1]);
                let locTexcoord = *RLGL.State.currentShaderLocs.add(rlShaderLocationIndex::RL_SHADER_LOC_VERTEX_TEXCOORD01 as usize);
                gl::VertexAttribPointer(locTexcoord as u32, 3, gl::FLOAT, gl::FALSE, 0, null());
                gl::EnableVertexAttribArray(locTexcoord as u32);

                // Bind vertex attrib: normal (shader-location = 2)
                gl::BindBuffer(gl::ARRAY_BUFFER, vertexBuffer.vboId[2]);
                let locNormal = *RLGL.State.currentShaderLocs.add(rlShaderLocationIndex::RL_SHADER_LOC_VERTEX_NORMAL as usize);
                if locNormal >= 0 { gl::VertexAttribPointer(locNormal as u32, 3, gl::FLOAT, gl::FALSE, 0, null()); }
                if locNormal >= 0 { gl::EnableVertexAttribArray(locNormal as u32); }

                // Bind vertex attrib: color (shader-location = 3)
                gl::BindBuffer(gl::ARRAY_BUFFER, vertexBuffer.vboId[3]);
                let locColor = *RLGL.State.currentShaderLocs.add(rlShaderLocationIndex::RL_SHADER_LOC_VERTEX_COLOR as usize);
                gl::VertexAttribPointer(locColor as u32, 4, gl::UNSIGNED_BYTE, gl::TRUE, 0, null());
                gl::EnableVertexAttribArray(locColor as u32);

                gl::BindBuffer(gl::ELEMENT_ARRAY_BUFFER, vertexBuffer.vboId[4]);
            }

            // Setup some default shader values
            gl::Uniform4f(*RLGL.State.currentShaderLocs.add(rlShaderLocationIndex::RL_SHADER_LOC_COLOR_DIFFUSE as usize), 1.0, 1.0, 1.0, 1.0);
            gl::Uniform1i(*RLGL.State.currentShaderLocs.add(RL_SHADER_LOC_MAP_DIFFUSE as usize), 0);  // Active default sampler2D: texture0

            // Activate additional sampler textures
            // Those additional textures will be common for all draw calls of the batch
            for i in 0..RL_DEFAULT_BATCH_MAX_TEXTURE_UNITS as usize
            {
                if RLGL.State.activeTextureId[i] > 0
                {
                    gl::ActiveTexture(gl::TEXTURE0 + 1 + i as u32);
                    gl::BindTexture(RLGL.State.activeTextureTarget[i], RLGL.State.activeTextureId[i]);
                }
            }

            // Activate default sampler2D texture0 (one texture is always active for default batch shader)
            // NOTE: Batch system accumulates calls by texture0 changes, additional textures are enabled for all the draw calls
            gl::ActiveTexture(gl::TEXTURE0);

            let mut vertexOffset = 0;
            for i in 0..batch.drawCounter as usize
            {
                // Bind current draw call texture, activated as GL_TEXTURE0 and bound to sampler2D texture0 by default
                let draw = batch.draws[i];
                if RLGL.State.currentShaderId == RLGL.State.defaultShaderId {
                    let (program, locs) = if draw.textureTarget == gl::TEXTURE_2D_ARRAY {
                        (RLGL.State.defaultArrayShaderId, &RLGL.State.defaultArrayShaderLocs)
                    } else { (RLGL.State.defaultShaderId, &RLGL.State.defaultShaderLocs) };
                    gl::UseProgram(program);
                    gl::UniformMatrix4fv(locs[rlShaderLocationIndex::RL_SHADER_LOC_MATRIX_MVP as usize], 1, gl::FALSE, rlMatrixToFloatV(matMVP).as_ptr());
                    gl::Uniform4f(locs[rlShaderLocationIndex::RL_SHADER_LOC_COLOR_DIFFUSE as usize], 1.0, 1.0, 1.0, 1.0);
                    gl::Uniform1i(locs[RL_SHADER_LOC_MAP_DIFFUSE as usize], 0);
                }
                gl::BindTexture(draw.textureTarget, draw.textureId as u32);

                if (batch.draws[i].mode == RL_LINES) || (batch.draws[i].mode == RL_TRIANGLES) { gl::DrawArrays(batch.draws[i].mode as u32, vertexOffset, batch.draws[i].vertexCount); }
                else
                {
                    #[cfg(feature = "GRAPHICS_API_OPENGL_33")]
                    {
                        // The number of indices to be processed needs to be defined: elementCount*6
                        // NOTE: The final parameter tells the GPU the offset in bytes from the
                        // start of the index buffer to the location of the first index to process
                        gl::DrawElements(gl::TRIANGLES, batch.draws[i].vertexCount/4*6, gl::UNSIGNED_INT, (vertexOffset as usize/4*6*size_of::<u32>()) as *const c_void);
                    }
                    #[cfg(all(feature = "GRAPHICS_API_OPENGL_ES2", not(feature = "GRAPHICS_API_OPENGL_33")))]
                    gl::DrawElements(gl::TRIANGLES, batch.draws[i].vertexCount/4*6, gl::UNSIGNED_SHORT, (vertexOffset as usize/4*6*size_of::<u16>()) as *const c_void);
                }

                vertexOffset += batch.draws[i].vertexCount + batch.draws[i].vertexAlignment;
            }

            if !RLGL.ExtSupported.vao
            {
                gl::BindBuffer(gl::ARRAY_BUFFER, 0);
                gl::BindBuffer(gl::ELEMENT_ARRAY_BUFFER, 0);
            }

            gl::BindTexture(gl::TEXTURE_2D, 0);
            if rlIsTextureArraySupported() { gl::BindTexture(gl::TEXTURE_2D_ARRAY, 0); }
        }

        if IS_GPU_READY && RLGL.ExtSupported.vao { gl::BindVertexArray(0); } // Unbind VAO

        if IS_GPU_READY { gl::UseProgram(0); }    // Unbind shader program
    }

    // Restore viewport to default measures
    if eyeCount == 2 { rlViewport(0, 0, RLGL.State.framebufferWidth, RLGL.State.framebufferHeight); }
    //------------------------------------------------------------------------------------------------------------

    // Reset batch buffers
    //------------------------------------------------------------------------------------------------------------
    // Reset vertex counter for next frame
    RLGL.State.vertexCounter = 0;

    // Reset depth for next draw
    batch.currentDepth = -1.0;

    // Restore projection/modelview matrices
    RLGL.State.projection = matProjection;
    RLGL.State.modelview = matModelView;

    rlResetBatchDraws(batch);

    // Change to next buffer in the list (in case of multi-buffering)
    batch.currentBuffer += 1;
    if batch.currentBuffer >= batch.bufferCount { batch.currentBuffer = 0; }
}

fn rlResetBatchDraws(batch: &mut rlRenderBatch)
{
    let mut last = batch.draws[(batch.drawCounter - 1) as usize];
    last.vertexCount = 0;
    last.vertexAlignment = 0;
    batch.draws.fill(rlDrawCall::default());
    batch.draws[0] = last;
    batch.drawCounter = 1;
}

// Set the active render batch for rlgl
pub unsafe fn rlSetRenderBatchActive(batch: *mut rlRenderBatch)
{
    let previous = &*RLGL.currentBatch;
    let mode = previous.draws[(previous.drawCounter - 1) as usize].mode;
    rlDrawRenderBatch(RLGL.currentBatch);

    if !batch.is_null() { RLGL.currentBatch = batch; }
    else { RLGL.currentBatch = &raw mut RLGL.defaultBatch; }
    let batch = &mut *RLGL.currentBatch;
    batch.draws[0].mode = mode;
    batch.draws[0].textureTarget = RLGL.State.currentTextureTarget;
    batch.draws[0].textureId = RLGL.State.currentTextureId as i32;
}

// Update and draw internal render batch
pub unsafe fn rlDrawRenderBatchActive()
{
    rlDrawRenderBatch(RLGL.currentBatch);    // NOTE: Stereo rendering is checked inside
}

// Check internal buffer overflow for a given number of vertex
// and force a rlRenderBatch draw call if required
pub unsafe fn rlCheckRenderBatchLimit(vCount: i32) -> bool
{
    let mut overflow = false;

    let batch = &mut *RLGL.currentBatch;
    if (RLGL.State.vertexCounter + vCount) >=
        (batch.vertexBuffer[batch.currentBuffer as usize].elementCount*4)
    {
        overflow = true;

        // Store current primitive drawing mode and texture id
        let drawIndex = (batch.drawCounter - 1) as usize;
        let currentMode = batch.draws[drawIndex].mode;
        let currentTexture = batch.draws[drawIndex].textureId;
        let currentTarget = batch.draws[drawIndex].textureTarget;

        rlDrawRenderBatch(RLGL.currentBatch);    // NOTE: Stereo rendering is checked inside

        // Restore state of last batch so new vertices can be added
        let batch = &mut *RLGL.currentBatch;
        let drawIndex = (batch.drawCounter - 1) as usize;
        batch.draws[drawIndex].mode = currentMode;
        batch.draws[drawIndex].textureId = currentTexture;
        batch.draws[drawIndex].textureTarget = currentTarget;
    }

    return overflow;
}

// Textures data management
//-----------------------------------------------------------------------------------------
/// Checked storage for one image level, including block rounding for compressed images.
pub(crate) fn texture_level_size(width: i32, height: i32, format: i32) -> Option<usize>
{
    if width <= 0 || height <= 0 { return None; }
    let (w, h) = (width as usize, height as usize);
    let bytes = match PixelFormat::from_repr(format)? {
        PixelFormat::PIXELFORMAT_UNCOMPRESSED_GRAYSCALE => w.checked_mul(h)?,
        PixelFormat::PIXELFORMAT_UNCOMPRESSED_GRAY_ALPHA | PixelFormat::PIXELFORMAT_UNCOMPRESSED_R5G6B5
        | PixelFormat::PIXELFORMAT_UNCOMPRESSED_R5G5B5A1 | PixelFormat::PIXELFORMAT_UNCOMPRESSED_R4G4B4A4
        | PixelFormat::PIXELFORMAT_UNCOMPRESSED_R16 => w.checked_mul(h)?.checked_mul(2)?,
        PixelFormat::PIXELFORMAT_UNCOMPRESSED_R8G8B8 => w.checked_mul(h)?.checked_mul(3)?,
        PixelFormat::PIXELFORMAT_UNCOMPRESSED_R8G8B8A8 | PixelFormat::PIXELFORMAT_UNCOMPRESSED_R32 => w.checked_mul(h)?.checked_mul(4)?,
        PixelFormat::PIXELFORMAT_UNCOMPRESSED_R16G16B16 => w.checked_mul(h)?.checked_mul(6)?,
        PixelFormat::PIXELFORMAT_UNCOMPRESSED_R16G16B16A16 => w.checked_mul(h)?.checked_mul(8)?,
        PixelFormat::PIXELFORMAT_UNCOMPRESSED_R32G32B32 => w.checked_mul(h)?.checked_mul(12)?,
        PixelFormat::PIXELFORMAT_UNCOMPRESSED_R32G32B32A32 => w.checked_mul(h)?.checked_mul(16)?,
        PixelFormat::PIXELFORMAT_COMPRESSED_DXT1_RGB | PixelFormat::PIXELFORMAT_COMPRESSED_DXT1_RGBA
        | PixelFormat::PIXELFORMAT_COMPRESSED_ETC1_RGB | PixelFormat::PIXELFORMAT_COMPRESSED_ETC2_RGB =>
            w.div_ceil(4).checked_mul(h.div_ceil(4))?.checked_mul(8)?,
        PixelFormat::PIXELFORMAT_COMPRESSED_PVRT_RGB | PixelFormat::PIXELFORMAT_COMPRESSED_PVRT_RGBA =>
            w.max(8).checked_mul(h.max(8))?.checked_div(2)?,
        PixelFormat::PIXELFORMAT_COMPRESSED_ASTC_8x8_RGBA => w.div_ceil(8).checked_mul(h.div_ceil(8))?.checked_mul(16)?,
        _ => w.div_ceil(4).checked_mul(h.div_ceil(4))?.checked_mul(16)?,
    };
    (bytes <= isize::MAX as usize).then_some(bytes)
}

pub(crate) fn texture_mip_chain_size(width: i32, height: i32, format: i32, mipmaps: i32) -> Option<usize>
{
    if width <= 0 || height <= 0 || mipmaps <= 0 || mipmaps > 32 - width.max(height).leading_zeros() as i32 { return None; }
    let (mut w, mut h, mut bytes) = (width, height, 0usize);
    for _ in 0..mipmaps {
        bytes = bytes.checked_add(texture_level_size(w, h, format)?)?;
        w = (w/2).max(1);
        h = (h/2).max(1);
    }
    (bytes <= isize::MAX as usize).then_some(bytes)
}

/// Upload complete supplied mip levels for matching uncompressed array slices.
pub unsafe fn rlLoadTextureArray(layers: &[&[u8]], width: i32, height: i32, format: i32, mipmapCount: i32) -> u32
{
    if !rlIsTextureArraySupported() || !IS_GPU_READY {
        warn!("GL: Texture arrays require a ready OpenGL 3.3 or ES3 context");
        return 0;
    }
    let Some(bytes) = texture_mip_chain_size(width, height, format, mipmapCount) else { return 0; };
    if format >= PixelFormat::PIXELFORMAT_COMPRESSED_DXT1_RGB as i32 || layers.is_empty()
        || layers.len() > i32::MAX as usize || layers.iter().any(|data| data.len() < bytes)
        || bytes.checked_mul(layers.len()).is_none_or(|size| size > isize::MAX as usize) { return 0; }
    let (mut maxSize, mut maxLayers) = (0, 0);
    gl::GetIntegerv(gl::MAX_TEXTURE_SIZE, &mut maxSize);
    gl::GetIntegerv(gl::MAX_ARRAY_TEXTURE_LAYERS, &mut maxLayers);
    if width > maxSize || height > maxSize || layers.len() > maxLayers.max(0) as usize {
        warn!("GL: Array exceeds texture size or layer limits");
        return 0;
    }
    let (mut internal, mut external, mut ty) = (0, 0, 0);
    rlGetGlTextureFormats(format, &mut internal, &mut external, &mut ty);
    if internal == 0 { warn!("GL: Unsupported array pixel format"); return 0; }
    rlFlushTextureCommands();
    let mut id = 0;
    gl::GenTextures(1, &mut id);
    if id == 0 { return 0; }
    gl::BindTexture(gl::TEXTURE_2D_ARRAY, id);
    gl::PixelStorei(gl::UNPACK_ALIGNMENT, 1);
    let (mut w, mut h, mut offset) = (width, height, 0usize);
    for mip in 0..mipmapCount {
        gl::TexImage3D(gl::TEXTURE_2D_ARRAY, mip, internal as i32, w, h, layers.len() as i32, 0, external, ty, null());
        for (layer, data) in layers.iter().enumerate() {
            gl::TexSubImage3D(gl::TEXTURE_2D_ARRAY, mip, 0, 0, layer as i32, w, h, 1, external, ty, data.as_ptr().add(offset).cast());
        }
        offset += texture_level_size(w, h, format).unwrap();
        w = (w/2).max(1);
        h = (h/2).max(1);
    }
    rlTextureSwizzle(gl::TEXTURE_2D_ARRAY, format);
    gl::TexParameteri(gl::TEXTURE_2D_ARRAY, gl::TEXTURE_WRAP_S, gl::REPEAT as i32);
    gl::TexParameteri(gl::TEXTURE_2D_ARRAY, gl::TEXTURE_WRAP_T, gl::REPEAT as i32);
    gl::TexParameteri(gl::TEXTURE_2D_ARRAY, gl::TEXTURE_MAG_FILTER, gl::NEAREST as i32);
    gl::TexParameteri(gl::TEXTURE_2D_ARRAY, gl::TEXTURE_MIN_FILTER, gl::NEAREST as i32);
    gl::TexParameteri(gl::TEXTURE_2D_ARRAY, gl::TEXTURE_BASE_LEVEL, 0);
    gl::TexParameteri(gl::TEXTURE_2D_ARRAY, gl::TEXTURE_MAX_LEVEL, mipmapCount - 1);
    let error = gl::GetError();
    gl::BindTexture(gl::TEXTURE_2D_ARRAY, 0);
    if error != gl::NO_ERROR {
        gl::DeleteTextures(1, &id);
        warn!("GL: Failed to upload texture array (error {})", error);
        return 0;
    }
    info!("TEXTURE: [ID {}] Array loaded ({}x{}, {} slices, {} mipmaps)", id, width, height, layers.len(), mipmapCount);
    id
}

unsafe fn rlTextureSwizzle(target: u32, format: i32)
{
    if !rlIsTextureArraySupported() { return; }
    let alpha = if format == PixelFormat::PIXELFORMAT_UNCOMPRESSED_GRAY_ALPHA as i32 { gl::GREEN } else { gl::ONE };
    if format == PixelFormat::PIXELFORMAT_UNCOMPRESSED_GRAYSCALE as i32 || format == PixelFormat::PIXELFORMAT_UNCOMPRESSED_GRAY_ALPHA as i32 {
        for (param, value) in [(gl::TEXTURE_SWIZZLE_R, gl::RED), (gl::TEXTURE_SWIZZLE_G, gl::RED),
            (gl::TEXTURE_SWIZZLE_B, gl::RED), (gl::TEXTURE_SWIZZLE_A, alpha)] {
            gl::TexParameteri(target, param, value as i32);
        }
    }
}

// Convert image data to OpenGL texture (returns OpenGL valid Id)
pub unsafe fn rlLoadTexture(data: &[u8], width: i32, height: i32, format: i32, mipmapCount: i32) -> u32
{
    let mut id = 0;
    if !IS_GPU_READY { warn!("GL: GPU is not ready to load data, trying to load before InitWindow()?"); return id; }

    let Some(required) = texture_mip_chain_size(width, height, format, mipmapCount) else { return 0; };
    if !data.is_empty() && data.len() < required { warn!("GL: Incomplete texture mip chain"); return 0; }
    rlFlushTextureCommands();
    gl::BindTexture(gl::TEXTURE_2D, 0);    // Free any old binding

    // Check texture format support by OpenGL 1.1 (compressed textures not supported)
    if (!RLGL.ExtSupported.texCompDXT) && ((format == PixelFormat::PIXELFORMAT_COMPRESSED_DXT1_RGB as i32) || (format == PixelFormat::PIXELFORMAT_COMPRESSED_DXT1_RGBA as i32) ||
        (format == PixelFormat::PIXELFORMAT_COMPRESSED_DXT3_RGBA as i32) || (format == PixelFormat::PIXELFORMAT_COMPRESSED_DXT5_RGBA as i32))
    {
        warn!("GL: DXT compressed texture format not supported");
        return id;
    }
    if (!RLGL.ExtSupported.texCompETC1) && (format == PixelFormat::PIXELFORMAT_COMPRESSED_ETC1_RGB as i32)
    {
        warn!("GL: ETC1 compressed texture format not supported");
        return id;
    }

    if (!RLGL.ExtSupported.texCompETC2) && ((format == PixelFormat::PIXELFORMAT_COMPRESSED_ETC2_RGB as i32) || (format == PixelFormat::PIXELFORMAT_COMPRESSED_ETC2_EAC_RGBA as i32))
    {
        warn!("GL: ETC2 compressed texture format not supported");
        return id;
    }

    if (!RLGL.ExtSupported.texCompPVRT) && ((format == PixelFormat::PIXELFORMAT_COMPRESSED_PVRT_RGB as i32) || (format == PixelFormat::PIXELFORMAT_COMPRESSED_PVRT_RGBA as i32))
    {
        warn!("GL: PVRT compressed texture format not supported");
        return id;
    }

    if (!RLGL.ExtSupported.texCompASTC) && ((format == PixelFormat::PIXELFORMAT_COMPRESSED_ASTC_4x4_RGBA as i32) || (format == PixelFormat::PIXELFORMAT_COMPRESSED_ASTC_8x8_RGBA as i32))
    {
        warn!("GL: ASTC compressed texture format not supported");
        return id;
    }

    gl::PixelStorei(gl::UNPACK_ALIGNMENT, 1);

    gl::GenTextures(1, &mut id);              // Generate texture id

    gl::BindTexture(gl::TEXTURE_2D, id);

    let mut mipWidth = width;
    let mut mipHeight = height;
    let mut mipOffset = 0;          // Mipmap data offset, only used for tracelog

    // NOTE: Added pointer math separately from function to avoid UBSAN complaining
    // DO NOT CHANGE THIS, WE HAVE TO PASS dataPtr as null in the gl:: calls! You will segfault otherwise
    let mut dataPtr = if !data.is_empty() { data.as_ptr() } else { std::ptr::null_mut() };

    // Load the different mipmap levels
    for i in 0..mipmapCount
    {
        let mipSize = texture_level_size(mipWidth, mipHeight, format).unwrap();

        let mut glInternalFormat = 0;
        let mut glFormat = 0;
        let mut glType = 0;
        rlGetGlTextureFormats(format, &mut glInternalFormat, &mut glFormat, &mut glType);

        debug!("TEXTURE: Load mipmap level {} ({} x {}), size: {}, offset: {}", i, mipWidth, mipHeight, mipSize, mipOffset);

        if glInternalFormat != 0
        {
            if format < PixelFormat::PIXELFORMAT_COMPRESSED_DXT1_RGB as i32 { gl::TexImage2D(gl::TEXTURE_2D, i, glInternalFormat as i32, mipWidth, mipHeight, 0, glFormat, glType, dataPtr as *const c_void); }
            else { gl::CompressedTexImage2D(gl::TEXTURE_2D, i, glInternalFormat, mipWidth, mipHeight, 0, mipSize as i32, dataPtr as *const c_void); }

            rlTextureSwizzle(gl::TEXTURE_2D, format);
        }

        mipWidth /= 2;
        mipHeight /= 2;
        mipOffset += mipSize; // Increment offset position to next mipmap
        if !dataPtr.is_null() { dataPtr = dataPtr.add(mipSize as usize) }; // Increment data pointer to next mipmap

        // Security check for NPOT textures
        if mipWidth < 1 { mipWidth = 1; }
        if mipHeight < 1 { mipHeight = 1; }
    }

    // Texture parameters configuration
    // NOTE: glTexParameteri does NOT affect texture uploading
    #[cfg(feature = "GRAPHICS_API_OPENGL_ES2")]
    {
        // Check if texture is power-of-two (POT)
        let texIsPOT = ((width > 0) && ((width & (width - 1)) == 0)) &&
            ((height > 0) && ((height & (height - 1)) == 0));

        // NOTE: OpenGL ES 2.0 with no GL_OES_texture_npot support (i.e. WebGL) has limited NPOT support, so CLAMP_TO_EDGE must be used
        if texIsPOT || RLGL.ExtSupported.texNPOT
        {
            gl::TexParameteri(gl::TEXTURE_2D, gl::TEXTURE_WRAP_S, gl::REPEAT as i32);       // Set texture to repeat on x-axis
            gl::TexParameteri(gl::TEXTURE_2D, gl::TEXTURE_WRAP_T, gl::REPEAT as i32);       // Set texture to repeat on y-axis
        }
        else
        {
            // NOTE: If using negative texture coordinates (LoadOBJ()), it does not work!
            gl::TexParameteri(gl::TEXTURE_2D, gl::TEXTURE_WRAP_S, gl::CLAMP_TO_EDGE as i32);       // Set texture to clamp on x-axis
            gl::TexParameteri(gl::TEXTURE_2D, gl::TEXTURE_WRAP_T, gl::CLAMP_TO_EDGE as i32);       // Set texture to clamp on y-axis
        }
    }
    #[cfg(not(feature = "GRAPHICS_API_OPENGL_ES2"))]
    {
        gl::TexParameteri(gl::TEXTURE_2D, gl::TEXTURE_WRAP_S, gl::REPEAT as i32);       // Set texture to repeat on x-axis
        gl::TexParameteri(gl::TEXTURE_2D, gl::TEXTURE_WRAP_T, gl::REPEAT as i32);       // Set texture to repeat on y-axis
    }

    // Magnification and minification filters
    gl::TexParameteri(gl::TEXTURE_2D, gl::TEXTURE_MAG_FILTER, gl::NEAREST as i32);  // Alternative: GL_LINEAR
    gl::TexParameteri(gl::TEXTURE_2D, gl::TEXTURE_MIN_FILTER, gl::NEAREST as i32);  // Alternative: GL_LINEAR

    #[cfg(feature = "GRAPHICS_API_OPENGL_33")]
    {
        if mipmapCount > 1
        {
            // Activate trilinear filtering if mipmaps are available
            gl::TexParameteri(gl::TEXTURE_2D, gl::TEXTURE_MAG_FILTER, gl::LINEAR as i32);
            gl::TexParameteri(gl::TEXTURE_2D, gl::TEXTURE_MIN_FILTER, gl::LINEAR_MIPMAP_LINEAR as i32);

            // Define the maximum number of mipmap levels to be used, 0 is base texture size
            gl::TexParameteri(gl::TEXTURE_2D, gl::TEXTURE_BASE_LEVEL, 0);
            gl::TexParameteri(gl::TEXTURE_2D, gl::TEXTURE_MAX_LEVEL, mipmapCount - 1);
        }
    }

    // At this point texture is loaded in GPU and texture parameters configured

    // NOTE: If mipmaps were not in data, they are not generated automatically

    // Unbind current texture
    gl::BindTexture(gl::TEXTURE_2D, 0);

    if id > 0 { info!("TEXTURE: [ID {}] Texture loaded successfully ({}x{} | {} | {} mipmaps)", id, width, height, CStr::from_ptr(rlGetPixelFormatName(format as u32)).to_string_lossy(), mipmapCount); }
    else { warn!("TEXTURE: Failed to load texture"); }

    return id;
}

// Load depth texture/renderbuffer (to be attached to fbo)
// WARNING: OpenGL ES 2.0 requires GL_OES_depth_texture and WebGL requires WEBGL_depth_texture extensions
pub unsafe fn rlLoadTextureDepth(width: i32, height: i32, mut useRenderBuffer: bool) -> u32
{
    let mut id = 0;
    if !IS_GPU_READY { warn!("GL: GPU is not ready to load data, trying to load before InitWindow()?"); return id; }

    // In case depth textures were not supported, force renderbuffer usage
    if !RLGL.ExtSupported.texDepth { useRenderBuffer = true; }

    // NOTE: Letting the implementation to choose the best bit-depth
    // Possible formats: GL_DEPTH_COMPONENT16, GL_DEPTH_COMPONENT24, GL_DEPTH_COMPONENT32 and GL_DEPTH_COMPONENT32F
    #[allow(unused_mut)] // mut is conditionally needed for gles2+
    let mut glInternalFormat = gl::DEPTH_COMPONENT;

    #[cfg(feature = "GRAPHICS_API_OPENGL_ES2")]
    {
        // WARNING: WebGL platform requires unsized internal format definition (GL_DEPTH_COMPONENT)
        // while other platforms using OpenGL ES 2.0 require/support sized internal formats depending on the GPU capabilities
        if !RLGL.ExtSupported.texDepthWebGL || useRenderBuffer
        {
            if RLGL.ExtSupported.maxDepthBits == 32 { glInternalFormat = 0x81A7; } // GL_DEPTH_COMPONENT32_OES
            else if RLGL.ExtSupported.maxDepthBits == 24 { glInternalFormat = 0x81A6; } // GL_DEPTH_COMPONENT24_OES
            else { glInternalFormat = gl::DEPTH_COMPONENT16; }
        }
    }
    #[cfg(feature = "GRAPHICS_API_OPENGL_ES3")]
    {
        // NOTE: This sized internal format should also work for WebGL 2.0
        // WARNING: Specification only allows GL_DEPTH_COMPONENT32F for GL_FLOAT type
        // REF: https://registry.khronos.org/OpenGL-Refpages/es3.0/html/glTexImage2D.xhtml
        if RLGL.ExtSupported.maxDepthBits == 24 { glInternalFormat = gl::DEPTH_COMPONENT24; }
        else { glInternalFormat = gl::DEPTH_COMPONENT16; }
    }

    if !useRenderBuffer && RLGL.ExtSupported.texDepth
    {
        gl::GenTextures(1, &mut id);
        gl::BindTexture(gl::TEXTURE_2D, id);
        gl::TexImage2D(gl::TEXTURE_2D, 0, glInternalFormat as i32, width, height, 0, gl::DEPTH_COMPONENT, gl::UNSIGNED_INT, null());

        gl::TexParameteri(gl::TEXTURE_2D, gl::TEXTURE_MIN_FILTER, gl::NEAREST as i32);
        gl::TexParameteri(gl::TEXTURE_2D, gl::TEXTURE_MAG_FILTER, gl::NEAREST as i32);
        gl::TexParameteri(gl::TEXTURE_2D, gl::TEXTURE_WRAP_S, gl::CLAMP_TO_EDGE as i32);
        gl::TexParameteri(gl::TEXTURE_2D, gl::TEXTURE_WRAP_T, gl::CLAMP_TO_EDGE as i32);

        gl::BindTexture(gl::TEXTURE_2D, 0);

        info!("TEXTURE: Depth texture loaded successfully");
    }
    else
    {
        // Create the renderbuffer that will serve as the depth attachment for the framebuffer
        // NOTE: A renderbuffer is simpler than a texture and could offer better performance on embedded devices
        gl::GenRenderbuffers(1, &mut id);
        gl::BindRenderbuffer(gl::RENDERBUFFER, id);
        gl::RenderbufferStorage(gl::RENDERBUFFER, glInternalFormat, width, height);

        gl::BindRenderbuffer(gl::RENDERBUFFER, 0);

        info!("TEXTURE: [ID {}] Depth renderbuffer loaded successfully ({} bits)", id, if RLGL.ExtSupported.maxDepthBits >= 24 { RLGL.ExtSupported.maxDepthBits } else { 16 });
    }

    return id;
}

// Load texture cubemap
// NOTE: Cubemap data is expected to be 6 images in a single data array (one after the other),
// expected the following convention: +X, -X, +Y, -Y, +Z, -Z
pub unsafe fn rlLoadTextureCubemap(data: *const c_void, size: i32, format: i32, mipmapCount: i32) -> u32
{
    let mut id = 0;
    if !IS_GPU_READY { warn!("GL: GPU is not ready to load data, trying to load before InitWindow()?"); return id; }

    let mut mipSize = size;

    // NOTE: Added pointer math separately from function to avoid UBSAN complaining
    let mut dataPtr = null();
    if !data.is_null() { dataPtr = data as *const u8; }

    let mut dataSize = rlGetPixelDataSize(size, size, format) as u32;

    gl::GenTextures(1, &mut id);
    gl::BindTexture(gl::TEXTURE_CUBE_MAP, id);

    let mut glInternalFormat = 0;
    let mut glFormat = 0;
    let mut glType = 0;
    rlGetGlTextureFormats(format, &mut glInternalFormat, &mut glFormat, &mut glType);

    if glInternalFormat != 0
    {
        // Load cubemap faces/mipmaps
        for i in 0..6*mipmapCount
        {
            let mipmapLevel = i/6;
            let face = i%6;

            if data.is_null()
            {
                if format < PixelFormat::PIXELFORMAT_COMPRESSED_DXT1_RGB as i32
                {
                    if (format == PixelFormat::PIXELFORMAT_UNCOMPRESSED_R32 as i32) ||
                        (format == PixelFormat::PIXELFORMAT_UNCOMPRESSED_R32G32B32A32 as i32) ||
                        (format == PixelFormat::PIXELFORMAT_UNCOMPRESSED_R16 as i32) ||
                        (format == PixelFormat::PIXELFORMAT_UNCOMPRESSED_R16G16B16A16 as i32) { warn!("TEXTURES: Cubemap requested format not supported"); }
                    else { gl::TexImage2D(gl::TEXTURE_CUBE_MAP_POSITIVE_X + face as u32, mipmapLevel, glInternalFormat as i32, mipSize, mipSize, 0, glFormat, glType, null()); }
                }
                else { warn!("TEXTURES: Empty cubemap creation does not support compressed format"); }
            }
            else
            {
                if format < PixelFormat::PIXELFORMAT_COMPRESSED_DXT1_RGB as i32 { gl::TexImage2D(gl::TEXTURE_CUBE_MAP_POSITIVE_X + face as u32, mipmapLevel, glInternalFormat as i32, mipSize, mipSize, 0, glFormat, glType, dataPtr.add(face as usize*dataSize as usize) as *const c_void); }
                else { gl::CompressedTexImage2D(gl::TEXTURE_CUBE_MAP_POSITIVE_X + face as u32, mipmapLevel, glInternalFormat, mipSize, mipSize, 0, dataSize as i32, dataPtr.add(face as usize*dataSize as usize) as *const c_void); }
            }

            #[cfg(feature = "GRAPHICS_API_OPENGL_33")]
            {
                if format == PixelFormat::PIXELFORMAT_UNCOMPRESSED_GRAYSCALE as i32
                {
                    let swizzleMask = [ gl::RED as i32, gl::RED as i32, gl::RED as i32, gl::ONE as i32 ];
                    gl::TexParameteriv(gl::TEXTURE_CUBE_MAP, gl::TEXTURE_SWIZZLE_RGBA, swizzleMask.as_ptr());
                }
                else if format == PixelFormat::PIXELFORMAT_UNCOMPRESSED_GRAY_ALPHA as i32
                {
                    let swizzleMask = [ gl::RED as i32, gl::RED as i32, gl::RED as i32, gl::GREEN as i32 ];
                    gl::TexParameteriv(gl::TEXTURE_CUBE_MAP, gl::TEXTURE_SWIZZLE_RGBA, swizzleMask.as_ptr());
                }
            }
            if face == 5
            {
                mipSize /= 2;
                if !data.is_null() { dataPtr = dataPtr.add((dataSize*6) as usize); } // Increment data pointer to next mipmap

                // Security check for NPOT textures
                if mipSize < 1 { mipSize = 1; }

                dataSize = rlGetPixelDataSize(mipSize, mipSize, format) as u32;
            }
        }
    }

    // Set cubemap texture sampling parameters
    if mipmapCount > 1 { gl::TexParameteri(gl::TEXTURE_CUBE_MAP, gl::TEXTURE_MIN_FILTER, gl::LINEAR_MIPMAP_LINEAR as i32); }
    else { gl::TexParameteri(gl::TEXTURE_CUBE_MAP, gl::TEXTURE_MIN_FILTER, gl::LINEAR as i32); }

    gl::TexParameteri(gl::TEXTURE_CUBE_MAP, gl::TEXTURE_MAG_FILTER, gl::LINEAR as i32);
    gl::TexParameteri(gl::TEXTURE_CUBE_MAP, gl::TEXTURE_WRAP_S, gl::CLAMP_TO_EDGE as i32);
    gl::TexParameteri(gl::TEXTURE_CUBE_MAP, gl::TEXTURE_WRAP_T, gl::CLAMP_TO_EDGE as i32);
    #[cfg(feature = "GRAPHICS_API_OPENGL_33")]
    gl::TexParameteri(gl::TEXTURE_CUBE_MAP, gl::TEXTURE_WRAP_R, gl::CLAMP_TO_EDGE as i32);  // Flag not supported on OpenGL ES 2.0

    gl::BindTexture(gl::TEXTURE_CUBE_MAP, 0);

    if id > 0 { info!("TEXTURE: [ID {}] Cubemap texture loaded successfully ({}x{})", id, size, size); }
    else { warn!("TEXTURE: Failed to load cubemap texture"); }

    return id;
}

// Update already loaded texture in GPU with new data
// WARNING: Not possible to know safely if internal texture format is the expected one...
pub unsafe fn rlUpdateTexture(id: u32, offsetX: i32, offsetY: i32, width: i32, height: i32, format: i32, data: *const c_void)
{
    if !IS_GPU_READY || id == 0 { return; }
    rlFlushTextureCommands();
    gl::BindTexture(gl::TEXTURE_2D, id);

    let mut glInternalFormat = 0;
    let mut glFormat = 0;
    let mut glType = 0;
    rlGetGlTextureFormats(format, &mut glInternalFormat, &mut glFormat, &mut glType);

    if (glInternalFormat != 0) && (format < PixelFormat::PIXELFORMAT_COMPRESSED_DXT1_RGB as i32)
    {
        gl::PixelStorei(gl::UNPACK_ALIGNMENT, 1);
        gl::TexSubImage2D(gl::TEXTURE_2D, 0, offsetX, offsetY, width, height, glFormat, glType, data);
    }
    else { warn!("TEXTURE: [ID {}] Failed to update for current texture format ({})", id, format); }
}

pub unsafe fn rlUpdateTextureArray(id: u32, layer: i32, x: i32, y: i32, width: i32, height: i32, format: i32, data: *const c_void)
{
    if !rlIsTextureArraySupported() || !IS_GPU_READY || id == 0 || layer < 0 || x < 0 || y < 0
        || width <= 0 || height <= 0 || data.is_null() || format >= PixelFormat::PIXELFORMAT_COMPRESSED_DXT1_RGB as i32 { return; }
    let (mut internal, mut external, mut ty) = (0, 0, 0);
    rlGetGlTextureFormats(format, &mut internal, &mut external, &mut ty);
    if internal == 0 { return; }
    rlFlushTextureCommands();
    gl::BindTexture(gl::TEXTURE_2D_ARRAY, id);
    gl::PixelStorei(gl::UNPACK_ALIGNMENT, 1);
    gl::TexSubImage3D(gl::TEXTURE_2D_ARRAY, 0, x, y, layer, width, height, 1, external, ty, data);
    gl::BindTexture(gl::TEXTURE_2D_ARRAY, 0);
}

// Get OpenGL internal formats and data type from raylib PixelFormat
pub unsafe fn rlGetGlTextureFormats(format: i32, glInternalFormat: *mut u32, glFormat: *mut u32, glType: *mut u32)
{
    *glInternalFormat = 0;
    *glFormat = 0;
    *glType = 0;

    #[cfg(any(feature = "GRAPHICS_API_OPENGL_33", feature = "GRAPHICS_API_OPENGL_ES3"))]
    match PixelFormat::from_repr(format)
    {
        Some(PixelFormat::PIXELFORMAT_UNCOMPRESSED_GRAYSCALE) => { *glInternalFormat = gl::R8; *glFormat = gl::RED; *glType = gl::UNSIGNED_BYTE; },
        Some(PixelFormat::PIXELFORMAT_UNCOMPRESSED_GRAY_ALPHA) => { *glInternalFormat = gl::RG8; *glFormat = gl::RG; *glType = gl::UNSIGNED_BYTE; },
        Some(PixelFormat::PIXELFORMAT_UNCOMPRESSED_R5G6B5) => { *glInternalFormat = gl::RGB565; *glFormat = gl::RGB; *glType = gl::UNSIGNED_SHORT_5_6_5; },
        Some(PixelFormat::PIXELFORMAT_UNCOMPRESSED_R8G8B8) => { *glInternalFormat = gl::RGB8; *glFormat = gl::RGB; *glType = gl::UNSIGNED_BYTE; },
        Some(PixelFormat::PIXELFORMAT_UNCOMPRESSED_R5G5B5A1) => { *glInternalFormat = gl::RGB5_A1; *glFormat = gl::RGBA; *glType = gl::UNSIGNED_SHORT_5_5_5_1; },
        Some(PixelFormat::PIXELFORMAT_UNCOMPRESSED_R4G4B4A4) => { *glInternalFormat = gl::RGBA4; *glFormat = gl::RGBA; *glType = gl::UNSIGNED_SHORT_4_4_4_4; },
        Some(PixelFormat::PIXELFORMAT_UNCOMPRESSED_R8G8B8A8) => { *glInternalFormat = gl::RGBA8; *glFormat = gl::RGBA; *glType = gl::UNSIGNED_BYTE; },
        Some(PixelFormat::PIXELFORMAT_UNCOMPRESSED_R32) => { if RLGL.ExtSupported.texFloat32 { *glInternalFormat = gl::R32F; } *glFormat = gl::RED; *glType = gl::FLOAT; },
        Some(PixelFormat::PIXELFORMAT_UNCOMPRESSED_R32G32B32) => { if RLGL.ExtSupported.texFloat32 { *glInternalFormat = gl::RGB32F; } *glFormat = gl::RGB; *glType = gl::FLOAT; },
        Some(PixelFormat::PIXELFORMAT_UNCOMPRESSED_R32G32B32A32) => { if RLGL.ExtSupported.texFloat32 { *glInternalFormat = gl::RGBA32F; } *glFormat = gl::RGBA; *glType = gl::FLOAT; },
        Some(PixelFormat::PIXELFORMAT_UNCOMPRESSED_R16) => { if RLGL.ExtSupported.texFloat16 { *glInternalFormat = gl::R16F; } *glFormat = gl::RED; *glType = gl::HALF_FLOAT; },
        Some(PixelFormat::PIXELFORMAT_UNCOMPRESSED_R16G16B16) => { if RLGL.ExtSupported.texFloat16 { *glInternalFormat = gl::RGB16F; } *glFormat = gl::RGB; *glType = gl::HALF_FLOAT; },
        Some(PixelFormat::PIXELFORMAT_UNCOMPRESSED_R16G16B16A16) => { if RLGL.ExtSupported.texFloat16 { *glInternalFormat = gl::RGBA16F; } *glFormat = gl::RGBA; *glType = gl::HALF_FLOAT; },
        Some(PixelFormat::PIXELFORMAT_COMPRESSED_DXT1_RGB) => if RLGL.ExtSupported.texCompDXT { *glInternalFormat = GL_COMPRESSED_RGB_S3TC_DXT1_EXT; },
        Some(PixelFormat::PIXELFORMAT_COMPRESSED_DXT1_RGBA) => if RLGL.ExtSupported.texCompDXT { *glInternalFormat = GL_COMPRESSED_RGBA_S3TC_DXT1_EXT; },
        Some(PixelFormat::PIXELFORMAT_COMPRESSED_DXT3_RGBA) => if RLGL.ExtSupported.texCompDXT { *glInternalFormat = GL_COMPRESSED_RGBA_S3TC_DXT3_EXT; },
        Some(PixelFormat::PIXELFORMAT_COMPRESSED_DXT5_RGBA) => if RLGL.ExtSupported.texCompDXT { *glInternalFormat = GL_COMPRESSED_RGBA_S3TC_DXT5_EXT; },
        Some(PixelFormat::PIXELFORMAT_COMPRESSED_ETC1_RGB) => if RLGL.ExtSupported.texCompETC1 { *glInternalFormat = 0x8D64; }, // GL_ETC1_RGB8_OES
        Some(PixelFormat::PIXELFORMAT_COMPRESSED_ETC2_RGB) => if RLGL.ExtSupported.texCompETC2 { *glInternalFormat = gl::COMPRESSED_RGB8_ETC2; },
        Some(PixelFormat::PIXELFORMAT_COMPRESSED_ETC2_EAC_RGBA) => if RLGL.ExtSupported.texCompETC2 { *glInternalFormat = gl::COMPRESSED_RGBA8_ETC2_EAC; },
        Some(PixelFormat::PIXELFORMAT_COMPRESSED_PVRT_RGB) => if RLGL.ExtSupported.texCompPVRT { *glInternalFormat = 0x8C00; }, // GL_COMPRESSED_RGB_PVRTC_4BPPV1_IMG
        Some(PixelFormat::PIXELFORMAT_COMPRESSED_PVRT_RGBA) => if RLGL.ExtSupported.texCompPVRT { *glInternalFormat = 0x8C02; }, // GL_COMPRESSED_RGBA_PVRTC_4BPPV1_IMG
        Some(PixelFormat::PIXELFORMAT_COMPRESSED_ASTC_4x4_RGBA) => if RLGL.ExtSupported.texCompASTC { *glInternalFormat = GL_COMPRESSED_RGBA_ASTC_4x4_KHR; },
        Some(PixelFormat::PIXELFORMAT_COMPRESSED_ASTC_8x8_RGBA) => if RLGL.ExtSupported.texCompASTC { *glInternalFormat = GL_COMPRESSED_RGBA_ASTC_8x8_KHR; },
        _ => warn!("TEXTURE: Current format not supported ({})", format)
    }

    #[cfg(all(feature = "GRAPHICS_API_OPENGL_ES2", not(feature = "GRAPHICS_API_OPENGL_ES3"), not(feature = "GRAPHICS_API_OPENGL_33")))]
    match PixelFormat::from_repr(format)
    {
        // NOTE: on OpenGL ES 2.0 (WebGL), internalFormat must match format and options allowed are: GL_LUMINANCE, GL_RGB, GL_RGBA
        Some(PixelFormat::PIXELFORMAT_UNCOMPRESSED_GRAYSCALE) => { *glInternalFormat = 0x1909; *glFormat = 0x1909; *glType = gl::UNSIGNED_BYTE; }, // GL_LUMINANCE
        Some(PixelFormat::PIXELFORMAT_UNCOMPRESSED_GRAY_ALPHA) => { *glInternalFormat = 0x190A; *glFormat = 0x190A; *glType = gl::UNSIGNED_BYTE; }, // GL_LUMINANCE_ALPHA
        Some(PixelFormat::PIXELFORMAT_UNCOMPRESSED_R5G6B5) => { *glInternalFormat = gl::RGB; *glFormat = gl::RGB; *glType = gl::UNSIGNED_SHORT_5_6_5; },
        Some(PixelFormat::PIXELFORMAT_UNCOMPRESSED_R8G8B8) => { *glInternalFormat = gl::RGB; *glFormat = gl::RGB; *glType = gl::UNSIGNED_BYTE; },
        Some(PixelFormat::PIXELFORMAT_UNCOMPRESSED_R5G5B5A1) => { *glInternalFormat = gl::RGBA; *glFormat = gl::RGBA; *glType = gl::UNSIGNED_SHORT_5_5_5_1; },
        Some(PixelFormat::PIXELFORMAT_UNCOMPRESSED_R4G4B4A4) => { *glInternalFormat = gl::RGBA; *glFormat = gl::RGBA; *glType = gl::UNSIGNED_SHORT_4_4_4_4; },
        Some(PixelFormat::PIXELFORMAT_UNCOMPRESSED_R8G8B8A8) => { *glInternalFormat = gl::RGBA; *glFormat = gl::RGBA; *glType = gl::UNSIGNED_BYTE; },
        Some(PixelFormat::PIXELFORMAT_UNCOMPRESSED_R32) =>
        {
            #[cfg(feature = "GRAPHICS_API_OPENGL_ES3")]
            { if RLGL.ExtSupported.texFloat32 { *glInternalFormat = gl::R32F; } *glFormat = gl::RED; }
            #[cfg(not(feature = "GRAPHICS_API_OPENGL_ES3"))]
            { if RLGL.ExtSupported.texFloat32 { *glInternalFormat = 0x1909; } *glFormat = 0x1909; }
            *glType = gl::FLOAT;
        },
        Some(PixelFormat::PIXELFORMAT_UNCOMPRESSED_R32G32B32) =>
        {
            #[cfg(feature = "GRAPHICS_API_OPENGL_ES3")]
            { if RLGL.ExtSupported.texFloat32 { *glInternalFormat = gl::RGB32F; } }
            #[cfg(not(feature = "GRAPHICS_API_OPENGL_ES3"))]
            { if RLGL.ExtSupported.texFloat32 { *glInternalFormat = gl::RGB; } }
            *glFormat = gl::RGB; *glType = gl::FLOAT;
        },
        Some(PixelFormat::PIXELFORMAT_UNCOMPRESSED_R32G32B32A32) =>
        {
            #[cfg(feature = "GRAPHICS_API_OPENGL_ES3")]
            { if RLGL.ExtSupported.texFloat32 { *glInternalFormat = gl::RGBA32F; } }
            #[cfg(not(feature = "GRAPHICS_API_OPENGL_ES3"))]
            { if RLGL.ExtSupported.texFloat32 { *glInternalFormat = gl::RGBA; } }
            *glFormat = gl::RGBA; *glType = gl::FLOAT;
        },
        Some(PixelFormat::PIXELFORMAT_UNCOMPRESSED_R16) =>
        {
            #[cfg(feature = "GRAPHICS_API_OPENGL_ES3")]
            { if RLGL.ExtSupported.texFloat16 { *glInternalFormat = gl::R16F; } *glFormat = gl::RED; *glType = gl::HALF_FLOAT; }
            #[cfg(not(feature = "GRAPHICS_API_OPENGL_ES3"))]
            { if RLGL.ExtSupported.texFloat16 { *glInternalFormat = 0x1909; } *glFormat = 0x1909; *glType = 0x8D61; }
        },
        Some(PixelFormat::PIXELFORMAT_UNCOMPRESSED_R16G16B16) =>
        {
            #[cfg(feature = "GRAPHICS_API_OPENGL_ES3")]
            { if RLGL.ExtSupported.texFloat16 { *glInternalFormat = gl::RGB16F; } *glType = gl::HALF_FLOAT; }
            #[cfg(not(feature = "GRAPHICS_API_OPENGL_ES3"))]
            { if RLGL.ExtSupported.texFloat16 { *glInternalFormat = gl::RGB; } *glType = 0x8D61; }
            *glFormat = gl::RGB;
        },
        Some(PixelFormat::PIXELFORMAT_UNCOMPRESSED_R16G16B16A16) =>
        {
            #[cfg(feature = "GRAPHICS_API_OPENGL_ES3")]
            { if RLGL.ExtSupported.texFloat16 { *glInternalFormat = gl::RGBA16F; } *glType = gl::HALF_FLOAT; }
            #[cfg(not(feature = "GRAPHICS_API_OPENGL_ES3"))]
            { if RLGL.ExtSupported.texFloat16 { *glInternalFormat = gl::RGBA; } *glType = 0x8D61; }
            *glFormat = gl::RGBA;
        },
        Some(PixelFormat::PIXELFORMAT_COMPRESSED_DXT1_RGB) => if RLGL.ExtSupported.texCompDXT { *glInternalFormat = GL_COMPRESSED_RGB_S3TC_DXT1_EXT; },
        Some(PixelFormat::PIXELFORMAT_COMPRESSED_DXT1_RGBA) => if RLGL.ExtSupported.texCompDXT { *glInternalFormat = GL_COMPRESSED_RGBA_S3TC_DXT1_EXT; },
        Some(PixelFormat::PIXELFORMAT_COMPRESSED_DXT3_RGBA) => if RLGL.ExtSupported.texCompDXT { *glInternalFormat = GL_COMPRESSED_RGBA_S3TC_DXT3_EXT; },
        Some(PixelFormat::PIXELFORMAT_COMPRESSED_DXT5_RGBA) => if RLGL.ExtSupported.texCompDXT { *glInternalFormat = GL_COMPRESSED_RGBA_S3TC_DXT5_EXT; },
        Some(PixelFormat::PIXELFORMAT_COMPRESSED_ETC1_RGB) => if RLGL.ExtSupported.texCompETC1 { *glInternalFormat = 0x8D64; }, // NOTE: Requires OpenGL ES 2.0 or OpenGL 4.3
        Some(PixelFormat::PIXELFORMAT_COMPRESSED_ETC2_RGB) => if RLGL.ExtSupported.texCompETC2 { *glInternalFormat = gl::COMPRESSED_RGB8_ETC2; }, // NOTE: Requires OpenGL ES 3.0 or OpenGL 4.3
        Some(PixelFormat::PIXELFORMAT_COMPRESSED_ETC2_EAC_RGBA) => if RLGL.ExtSupported.texCompETC2 { *glInternalFormat = gl::COMPRESSED_RGBA8_ETC2_EAC; },
        Some(PixelFormat::PIXELFORMAT_COMPRESSED_PVRT_RGB) => if RLGL.ExtSupported.texCompPVRT { *glInternalFormat = 0x8C00; }, // NOTE: Requires PowerVR GPU
        Some(PixelFormat::PIXELFORMAT_COMPRESSED_PVRT_RGBA) => if RLGL.ExtSupported.texCompPVRT { *glInternalFormat = 0x8C02; },
        Some(PixelFormat::PIXELFORMAT_COMPRESSED_ASTC_4x4_RGBA) => if RLGL.ExtSupported.texCompASTC { *glInternalFormat = GL_COMPRESSED_RGBA_ASTC_4x4_KHR; },
        Some(PixelFormat::PIXELFORMAT_COMPRESSED_ASTC_8x8_RGBA) => if RLGL.ExtSupported.texCompASTC { *glInternalFormat = GL_COMPRESSED_RGBA_ASTC_8x8_KHR; },
        _ => warn!("TEXTURE: Current format not supported ({})", format)
    }
}

// Unload texture from GPU memory
pub unsafe fn rlUnloadTexture(id: u32)
{
    if id == 0 || !IS_GPU_READY { return; }
    rlFlushTextureCommands();
    gl::DeleteTextures(1, &id);
}

// Generate mipmap data for selected texture
// NOTE: Only supports GPU mipmap generation
pub unsafe fn rlGenTextureMipmaps(id: u32, width: i32, height: i32, format: i32, mipmaps: *mut i32)
{
    rlGenTextureMipmapsTarget(gl::TEXTURE_2D, id, width, height, format, mipmaps);
}

pub unsafe fn rlGenTextureMipmapsArray(id: u32, width: i32, height: i32, format: i32, mipmaps: *mut i32)
{
    rlGenTextureMipmapsTarget(gl::TEXTURE_2D_ARRAY, id, width, height, format, mipmaps);
}

pub unsafe fn rlGenTextureMipmapsTarget(target: u32, id: u32, width: i32, height: i32, format: i32, mipmaps: *mut i32)
{
    if !IS_GPU_READY { warn!("GL: GPU is not ready to load data, trying to load before InitWindow()?"); return; }

    if id == 0 || (target == gl::TEXTURE_2D_ARRAY && !rlIsTextureArraySupported())
        || texture_mip_chain_size(width, height, format, 1).is_none() { return; }
    rlFlushTextureCommands();
    gl::BindTexture(target, id);
    if rlIsTextureArraySupported() {
        gl::TexParameteri(target, gl::TEXTURE_MAX_LEVEL, 31 - width.max(height).leading_zeros() as i32);
    }

    // Check if texture is power-of-two (POT)
    let texIsPOT = ((width > 0) && ((width & (width - 1)) == 0)) &&
        ((height > 0) && ((height & (height - 1)) == 0));

    if rlIsTextureArraySupported() || texIsPOT || RLGL.ExtSupported.texNPOT
    {
        //glHint(GL_GENERATE_MIPMAP_HINT, GL_DONT_CARE);   // Hint for mipmaps generation algorithm: GL_FASTEST, GL_NICEST, GL_DONT_CARE
        gl::GenerateMipmap(target);    // Generate mipmaps automatically

        *mipmaps = 1 + ((width.max(height) as f32).ln()/2.0_f32.ln()).floor() as i32;
        info!("TEXTURE: [ID {}] Mipmaps generated automatically, total: {}", id, *mipmaps);
    }
    else { warn!("TEXTURE: [ID {}] Failed to generate mipmaps", id); }

    gl::BindTexture(target, 0);
}

// Read texture pixel data
pub unsafe fn rlReadTexturePixels(id: u32, width: i32, height: i32, format: i32) -> Vec<u8>
{
    let mut pixels = Vec::new();

    #[cfg(feature = "GRAPHICS_API_OPENGL_33")]
    {
        gl::BindTexture(gl::TEXTURE_2D, id);

        // NOTE: Using texture id, some texture info can be retrieved (but not on OpenGL ES 2.0)
        // Possible texture info: GL_TEXTURE_RED_SIZE, GL_TEXTURE_GREEN_SIZE, GL_TEXTURE_BLUE_SIZE, GL_TEXTURE_ALPHA_SIZE
        //int width, height, format;
        //glGetTexLevelParameteriv(GL_TEXTURE_2D, 0, GL_TEXTURE_WIDTH, &width);
        //glGetTexLevelParameteriv(GL_TEXTURE_2D, 0, GL_TEXTURE_HEIGHT, &height);
        //glGetTexLevelParameteriv(GL_TEXTURE_2D, 0, GL_TEXTURE_INTERNAL_FORMAT, &format);

        // NOTE: Each row written to or read from by OpenGL pixel operations like glGetTexImage are aligned to a 4 byte boundary by default, which may add some padding
        // Use glPixelStorei to modify padding with the GL_[UN]PACK_ALIGNMENT setting
        // GL_PACK_ALIGNMENT affects operations that read from OpenGL memory (glReadPixels, glGetTexImage, etc.)
        // GL_UNPACK_ALIGNMENT affects operations that write to OpenGL memory (glTexImage, etc.)
        gl::PixelStorei(gl::PACK_ALIGNMENT, 1);

        let mut glInternalFormat = 0;
        let mut glFormat = 0;
        let mut glType = 0;
        rlGetGlTextureFormats(format, &mut glInternalFormat, &mut glFormat, &mut glType);
        let size = rlGetPixelDataSize(width, height, format) as usize;

        if (glInternalFormat != 0) && (format < PixelFormat::PIXELFORMAT_COMPRESSED_DXT1_RGB as i32)
        {
            pixels = vec![0; size];
            gl::GetTexImage(gl::TEXTURE_2D, 0, glFormat, glType, pixels.as_mut_ptr() as *mut c_void);
        }
        else { warn!("TEXTURE: [ID {}] Data retrieval not suported for pixel format ({})", id, format); }

        gl::BindTexture(gl::TEXTURE_2D, 0);
    }

    #[cfg(all(feature = "GRAPHICS_API_OPENGL_ES2", not(feature = "GRAPHICS_API_OPENGL_33")))]
    {
        // glGetTexImage() is not available on OpenGL ES 2.0
        // Texture width and height are required on OpenGL ES 2.0, there is no way to get it from texture id
        let fboId = rlLoadFramebuffer();

        gl::BindFramebuffer(gl::FRAMEBUFFER, fboId);
        gl::BindTexture(gl::TEXTURE_2D, 0);

        // Attach our texture to FBO
        gl::FramebufferTexture2D(gl::FRAMEBUFFER, gl::COLOR_ATTACHMENT0, gl::TEXTURE_2D, id, 0);

        pixels = vec![0; rlGetPixelDataSize(width, height, format) as usize];
        let mut glInternalFormat = 0;
        let mut glFormat = 0;
        let mut glType = 0;
        rlGetGlTextureFormats(format, &mut glInternalFormat, &mut glFormat, &mut glType);
        gl::ReadPixels(0, 0, width, height, glFormat, glType, pixels.as_mut_ptr() as *mut c_void);

        gl::BindFramebuffer(gl::FRAMEBUFFER, 0);

        // Clean up temporal fbo
        rlUnloadFramebuffer(fboId);
    }

    return pixels;
}

// Copy framebuffer pixel data to internal buffer
pub fn rlCopyFramebuffer(x: i32, y: i32, width: i32, height: i32, format: i32, pixels: *mut c_void)
{
}

// Resize internal framebuffer
pub fn rlResizeFramebuffer(width: i32, height: i32)
{
}

// Read screen pixel data (color buffer)
pub unsafe fn rlReadScreenPixels(width: i32, height: i32) -> Vec<u8>
{
    let mut imgData = vec![0;(width*height*4) as usize];

    // NOTE: Buffer retrieved is GL_FRONT in single-buffered configurations
    // and GL_BACK in double-buffered configurations, make sure to call it at the end of frame
    //glReadBuffer(GL_BACK);

    // NOTE: glReadPixels() returns image flipped vertically -> (0,0) is the bottom left corner of the framebuffer
    // WARNING: Getting alpha channel! Be careful, it can be transparent if not cleared properly!
    gl::ReadPixels(0, 0, width, height, gl::RGBA, gl::UNSIGNED_BYTE, imgData.as_mut_ptr() as *mut c_void);

    // Flip image vertically
    // NOTE: Alpha value has already been applied to RGB in framebuffer, not needed anymore
    for y in (height/2..height).rev()
    {
        for x in (0..width*4).step_by(4)
        {
            let s = (((height - 1) - y)*width*4 + x) as usize;
            let e = (y*width*4 + x) as usize;

            let r = imgData[s];
            let g = imgData[s + 1];
            let b = imgData[s + 2];

            imgData[s] = imgData[e];
            imgData[s + 1] = imgData[e + 1];
            imgData[s + 2] = imgData[e + 2];
            imgData[s + 3] = 255; // Set alpha component value to 255 (no trasparent image retrieval)

            imgData[e] = r;
            imgData[e + 1] = g;
            imgData[e + 2] = b;
            imgData[e + 3] = 255; // Ditto
        }
    }

    return imgData;     // NOTE: image data should be freed
}

// Framebuffer management (fbo)
//-----------------------------------------------------------------------------------------
// Load a framebuffer to be used for rendering
// NOTE: No textures attached
pub unsafe fn rlLoadFramebuffer() -> u32
{
    let mut fboId = 0;
    if !IS_GPU_READY { warn!("GL: GPU is not ready to load data, trying to load before InitWindow()?"); return fboId; }

    gl::GenFramebuffers(1, &mut fboId);         // Create the framebuffer object
    gl::BindFramebuffer(gl::FRAMEBUFFER, 0); // Unbind any framebuffer

    return fboId;
}

// Attach color buffer texture to a framebuffer object (unloads previous attachment)
// NOTE: Attach type: 0-Color, 1-Depth renderbuffer, 2-Depth texture
pub unsafe fn rlFramebufferAttach(id: u32, texId: u32, attachType: i32, texType: i32, mipLevel: i32)
{
    gl::BindFramebuffer(gl::FRAMEBUFFER, id);

    match rlFramebufferAttachType::from_repr(attachType)
    {
        Some(rlFramebufferAttachType::RL_ATTACHMENT_COLOR_CHANNEL0) |
        Some(rlFramebufferAttachType::RL_ATTACHMENT_COLOR_CHANNEL1) |
        Some(rlFramebufferAttachType::RL_ATTACHMENT_COLOR_CHANNEL2) |
        Some(rlFramebufferAttachType::RL_ATTACHMENT_COLOR_CHANNEL3) |
        Some(rlFramebufferAttachType::RL_ATTACHMENT_COLOR_CHANNEL4) |
        Some(rlFramebufferAttachType::RL_ATTACHMENT_COLOR_CHANNEL5) |
        Some(rlFramebufferAttachType::RL_ATTACHMENT_COLOR_CHANNEL6) |
        Some(rlFramebufferAttachType::RL_ATTACHMENT_COLOR_CHANNEL7) =>
        {
            if texType == rlFramebufferAttachTextureType::RL_ATTACHMENT_TEXTURE2D as i32 { gl::FramebufferTexture2D(gl::FRAMEBUFFER, gl::COLOR_ATTACHMENT0 + attachType as u32, gl::TEXTURE_2D, texId, mipLevel); }
            else if texType == rlFramebufferAttachTextureType::RL_ATTACHMENT_RENDERBUFFER as i32 { gl::FramebufferRenderbuffer(gl::FRAMEBUFFER, gl::COLOR_ATTACHMENT0 + attachType as u32, gl::RENDERBUFFER, texId); }
            else if texType >= rlFramebufferAttachTextureType::RL_ATTACHMENT_CUBEMAP_POSITIVE_X as i32 { gl::FramebufferTexture2D(gl::FRAMEBUFFER, gl::COLOR_ATTACHMENT0 + attachType as u32, gl::TEXTURE_CUBE_MAP_POSITIVE_X + texType as u32, texId, mipLevel); }
        },
        Some(rlFramebufferAttachType::RL_ATTACHMENT_DEPTH) =>
        {
            if texType == rlFramebufferAttachTextureType::RL_ATTACHMENT_TEXTURE2D as i32 { gl::FramebufferTexture2D(gl::FRAMEBUFFER, gl::DEPTH_ATTACHMENT, gl::TEXTURE_2D, texId, mipLevel); }
            else if texType == rlFramebufferAttachTextureType::RL_ATTACHMENT_RENDERBUFFER as i32 { gl::FramebufferRenderbuffer(gl::FRAMEBUFFER, gl::DEPTH_ATTACHMENT, gl::RENDERBUFFER, texId); }
        },
        Some(rlFramebufferAttachType::RL_ATTACHMENT_STENCIL) =>
        {
            if texType == rlFramebufferAttachTextureType::RL_ATTACHMENT_TEXTURE2D as i32 { gl::FramebufferTexture2D(gl::FRAMEBUFFER, gl::STENCIL_ATTACHMENT, gl::TEXTURE_2D, texId, mipLevel); }
            else if texType == rlFramebufferAttachTextureType::RL_ATTACHMENT_RENDERBUFFER as i32 { gl::FramebufferRenderbuffer(gl::FRAMEBUFFER, gl::STENCIL_ATTACHMENT, gl::RENDERBUFFER, texId); }
        },
        _ => { }
    }

    gl::BindFramebuffer(gl::FRAMEBUFFER, 0);
}

// Verify render texture is complete
pub unsafe fn rlFramebufferComplete(id: u32) -> bool
{
    let mut result = false;

    gl::BindFramebuffer(gl::FRAMEBUFFER, id);

    let status = gl::CheckFramebufferStatus(gl::FRAMEBUFFER);

    if status != gl::FRAMEBUFFER_COMPLETE
    {
        match status
        {
            gl::FRAMEBUFFER_UNSUPPORTED => warn!("FBO: [ID {}] Framebuffer is unsupported", id),
            gl::FRAMEBUFFER_INCOMPLETE_ATTACHMENT => warn!("FBO: [ID {}] Framebuffer has incomplete attachment", id),
            #[cfg(feature = "GRAPHICS_API_OPENGL_ES2")]
            0x8CD9 => warn!("FBO: [ID {}] Framebuffer has incomplete dimensions", id), // GL_FRAMEBUFFER_INCOMPLETE_DIMENSIONS
            gl::FRAMEBUFFER_INCOMPLETE_MISSING_ATTACHMENT => warn!("FBO: [ID {}] Framebuffer has a missing attachment", id),
            _ => { }
        }
    }

    gl::BindFramebuffer(gl::FRAMEBUFFER, 0);

    result = status == gl::FRAMEBUFFER_COMPLETE;

    return result;
}

// Unload framebuffer from GPU memory
// NOTE: All attached textures/cubemaps/renderbuffers are also deleted
pub unsafe fn rlUnloadFramebuffer(id: u32)
{
    // Query depth attachment to automatically delete texture/renderbuffer
    let mut depthType = 0;
    gl::BindFramebuffer(gl::FRAMEBUFFER, id);   // Bind framebuffer to query depth texture type
    gl::GetFramebufferAttachmentParameteriv(gl::FRAMEBUFFER, gl::DEPTH_ATTACHMENT, gl::FRAMEBUFFER_ATTACHMENT_OBJECT_TYPE, &mut depthType);

    // WARNING: WebGL: INVALID_ENUM: getFramebufferAttachmentParameter: invalid parameter name
    // REF: https://registry.khronos.org/webgl/specs/latest/1.0/
    let mut depthId = 0;
    gl::GetFramebufferAttachmentParameteriv(gl::FRAMEBUFFER, gl::DEPTH_ATTACHMENT, gl::FRAMEBUFFER_ATTACHMENT_OBJECT_NAME, &mut depthId);

    let depthIdU = depthId as u32;
    if depthType as u32 == gl::RENDERBUFFER { gl::DeleteRenderbuffers(1, &depthIdU); }
    else if depthType as u32 == gl::TEXTURE { gl::DeleteTextures(1, &depthIdU); }

    // NOTE: If a texture object is deleted while its image is attached to the *currently bound* framebuffer,
    // the texture image is automatically detached from the currently bound framebuffer

    gl::BindFramebuffer(gl::FRAMEBUFFER, 0);
    gl::DeleteFramebuffers(1, &id);

    info!("FBO: [ID {}] Unloaded framebuffer from VRAM (GPU)", id);
}

// Vertex data management
//-----------------------------------------------------------------------------------------
// Load a new attributes buffer
pub unsafe fn rlLoadVertexBuffer(buffer: *const c_void, size: i32, dynamic: bool) -> u32
{
    let mut id = 0;
    if !IS_GPU_READY { warn!("GL: GPU is not ready to load data, trying to load before InitWindow()?"); return id; }

    gl::GenBuffers(1, &mut id);
    gl::BindBuffer(gl::ARRAY_BUFFER, id);
    gl::BufferData(gl::ARRAY_BUFFER, size as isize, buffer, if dynamic { gl::DYNAMIC_DRAW } else { gl::STATIC_DRAW });

    return id;
}

// Load a new attributes element buffer
pub unsafe fn rlLoadVertexBufferElement(buffer: *const c_void, size: i32, dynamic: bool) -> u32
{
    let mut id = 0;
    if !IS_GPU_READY { warn!("GL: GPU is not ready to load data, trying to load before InitWindow()?"); return id; }

    gl::GenBuffers(1, &mut id);
    gl::BindBuffer(gl::ELEMENT_ARRAY_BUFFER, id);
    gl::BufferData(gl::ELEMENT_ARRAY_BUFFER, size as isize, buffer, if dynamic { gl::DYNAMIC_DRAW } else { gl::STATIC_DRAW });

    return id;
}

// Enable vertex buffer (VBO)
pub unsafe fn rlEnableVertexBuffer(id: u32)
{
    gl::BindBuffer(gl::ARRAY_BUFFER, id);
}

// Disable vertex buffer (VBO)
pub unsafe fn rlDisableVertexBuffer()
{
    gl::BindBuffer(gl::ARRAY_BUFFER, 0);
}

// Enable vertex buffer element (VBO element)
pub unsafe fn rlEnableVertexBufferElement(id: u32)
{
    gl::BindBuffer(gl::ELEMENT_ARRAY_BUFFER, id);
}

// Disable vertex buffer element (VBO element)
pub unsafe fn rlDisableVertexBufferElement()
{
    gl::BindBuffer(gl::ELEMENT_ARRAY_BUFFER, 0);
}

// Update vertex buffer with new data
// NOTE: dataSize and offset must be provided in bytes
pub unsafe fn rlUpdateVertexBuffer(id: u32, data: *const c_void, dataSize: i32, offset: i32)
{
    gl::BindBuffer(gl::ARRAY_BUFFER, id);
    gl::BufferSubData(gl::ARRAY_BUFFER, offset as isize, dataSize as isize, data);
}

// Update vertex buffer elements with new data
// NOTE: dataSize and offset must be provided in bytes
pub unsafe fn rlUpdateVertexBufferElements(id: u32, data: *const c_void, dataSize: i32, offset: i32)
{
    gl::BindBuffer(gl::ELEMENT_ARRAY_BUFFER, id);
    gl::BufferSubData(gl::ELEMENT_ARRAY_BUFFER, offset as isize, dataSize as isize, data);
}

// Enable vertex array object (VAO)
pub unsafe fn rlEnableVertexArray(vaoId: u32) -> bool
{
    let mut result = false;
    if RLGL.ExtSupported.vao
    {
        gl::BindVertexArray(vaoId);
        result = true;
    }
    return result;
}

// Disable vertex array object (VAO)
pub unsafe fn rlDisableVertexArray()
{
    if RLGL.ExtSupported.vao { gl::BindVertexArray(0); }
}

// Enable vertex attribute index
pub unsafe fn rlEnableVertexAttribute(index: u32)
{
    gl::EnableVertexAttribArray(index);
}

// Disable vertex attribute index
pub unsafe fn rlDisableVertexAttribute(index: u32)
{
    gl::DisableVertexAttribArray(index);
}

// Draw vertex array
pub unsafe fn rlDrawVertexArray(offset: i32, count: i32)
{
    gl::DrawArrays(gl::TRIANGLES, offset, count);
}

// Draw vertex array elements
pub unsafe fn rlDrawVertexArrayElements(offset: i32, count: i32, buffer: *const c_void)
{
    // NOTE: Added pointer math separately from function to avoid UBSAN complaining
    let mut bufferPtr = buffer as *const u16;
    if offset > 0 { bufferPtr = bufferPtr.add(offset as usize); }

    gl::DrawElements(gl::TRIANGLES, count, gl::UNSIGNED_SHORT, bufferPtr as *const c_void);
}

// Draw vertex array instanced
pub unsafe fn rlDrawVertexArrayInstanced(offset: i32, count: i32, instances: i32)
{
    gl::DrawArraysInstanced(gl::TRIANGLES, offset, count, instances);
}

// Draw vertex array elements instanced
pub unsafe fn rlDrawVertexArrayElementsInstanced(offset: i32, count: i32, buffer: *const c_void, instances: i32)
{
    // NOTE: Added pointer math separately from function to avoid UBSAN complaining
    let mut bufferPtr = buffer as *const u16;
    if offset > 0 { bufferPtr = bufferPtr.add(offset as usize); }

    gl::DrawElementsInstanced(gl::TRIANGLES, count, gl::UNSIGNED_SHORT, bufferPtr as *const c_void, instances);
}

// Enable vertex state pointer
pub fn rlEnableStatePointer(vertexAttribType: i32, buffer: *mut c_void)
{
}

// Disable vertex state pointer
pub fn rlDisableStatePointer(vertexAttribType: i32)
{
}

// Load vertex array object (VAO)
pub unsafe fn rlLoadVertexArray() -> u32
{
    let mut vaoId = 0;
    if !IS_GPU_READY { warn!("GL: GPU is not ready to load data, trying to load before InitWindow()?"); return vaoId; }

    if RLGL.ExtSupported.vao { gl::GenVertexArrays(1, &mut vaoId); }

    return vaoId;
}

// Set vertex attribute
pub unsafe fn rlSetVertexAttribute(index: u32, compSize: i32, type_: i32, normalized: bool, stride: i32, offset: i32)
{
    // NOTE: Data type could be: GL_BYTE, GL_UNSIGNED_BYTE, GL_SHORT, GL_UNSIGNED_SHORT, GL_INT, GL_UNSIGNED_INT
    // Additional types (depends on OpenGL version or extensions):
    //  - GL_HALF_FLOAT, GL_FLOAT, GL_DOUBLE, GL_FIXED,
    //  - GL_INT_2_10_10_10_REV, GL_UNSIGNED_INT_2_10_10_10_REV, GL_UNSIGNED_INT_10F_11F_11F_REV

    let offsetNative = offset as usize;
    gl::VertexAttribPointer(index, compSize, type_ as u32, normalized as u8, stride, offsetNative as *const c_void);
}

// Set vertex attribute divisor
pub unsafe fn rlSetVertexAttributeDivisor(index: u32, divisor: i32)
{
    gl::VertexAttribDivisor(index, divisor as u32);
}

// Unload vertex array object (VAO)
pub unsafe fn rlUnloadVertexArray(vaoId: u32)
{
    if RLGL.ExtSupported.vao
    {
        gl::BindVertexArray(0);
        gl::DeleteVertexArrays(1, &vaoId);
        info!("VAO: [ID {}] Unloaded vertex array data from VRAM (GPU)", vaoId);
    }
}

// Unload vertex buffer (VBO)
pub unsafe fn rlUnloadVertexBuffer(vboId: u32)
{
    gl::DeleteBuffers(1, &vboId);
    //TRACELOG(RL_LOG_INFO, "VBO: Unloaded vertex data from VRAM (GPU)");
}

// Shaders management
//-----------------------------------------------------------------------------------------------
// Load (compile) shader and return shader id
pub unsafe fn rlLoadShader(code: *const c_char, type_: i32) -> u32
{
    let mut shaderId = 0;

    shaderId = gl::CreateShader(type_ as u32);
    gl::ShaderSource(shaderId, 1, &code, null());

    let mut success = 0;
    gl::CompileShader(shaderId);
    gl::GetShaderiv(shaderId, gl::COMPILE_STATUS, &mut success);

    if success == gl::FALSE as i32
    {
        match type_ as u32
        {
            gl::VERTEX_SHADER => warn!("SHADER: [ID {}] Failed to compile vertex shader code", shaderId),
            gl::FRAGMENT_SHADER => warn!("SHADER: [ID {}] Failed to compile fragment shader code", shaderId),
            //case GL_GEOMETRY_SHADER:
            #[cfg(feature = "GRAPHICS_API_OPENGL_43")]
            gl::COMPUTE_SHADER => warn!("SHADER: [ID {}] Failed to compile compute shader code", shaderId),
            #[cfg(all(feature = "GRAPHICS_API_OPENGL_33", not(feature = "GRAPHICS_API_OPENGL_43")))]
            gl::COMPUTE_SHADER => warn!("SHADER: Compute shaders not enabled. Define GRAPHICS_API_OPENGL_43"),
            _ => { }
        }

        let mut maxLength = 0;
        gl::GetShaderiv(shaderId, gl::INFO_LOG_LENGTH, &mut maxLength);

        if maxLength > 0
        {
            let mut length = 0;
            let mut log = vec![0u8; maxLength as usize];
            gl::GetShaderInfoLog(shaderId, maxLength, &mut length, log.as_mut_ptr() as *mut c_char);
            warn!("SHADER: [ID {}] Compile error: {}", shaderId, CStr::from_ptr(log.as_ptr() as *const c_char).to_string_lossy());
        }

        // Unload object allocated by glCreateShader(),
        // despite failing in the compilation process
        gl::DeleteShader(shaderId);
        shaderId = 0;
    }
    else
    {
        match type_ as u32
        {
            gl::VERTEX_SHADER => info!("SHADER: [ID {}] Vertex shader compiled successfully", shaderId),
            gl::FRAGMENT_SHADER => info!("SHADER: [ID {}] Fragment shader compiled successfully", shaderId),
            //case GL_GEOMETRY_SHADER:
            #[cfg(feature = "GRAPHICS_API_OPENGL_43")]
            gl::COMPUTE_SHADER => info!("SHADER: [ID {}] Compute shader compiled successfully", shaderId),
            #[cfg(all(feature = "GRAPHICS_API_OPENGL_33", not(feature = "GRAPHICS_API_OPENGL_43")))]
            gl::COMPUTE_SHADER => warn!("SHADER: Compute shaders not enabled. Define GRAPHICS_API_OPENGL_43"),
            _ => { }
        }
    }

    return shaderId;
}

// Load shader program from code strings
// NOTE: If shader string is NULL, using default vertex/fragment shaders
pub unsafe fn rlLoadShaderProgram(vsCode: *const c_char, fsCode: *const c_char) -> u32
{
    let mut id = 0; // Shader program id
    if !IS_GPU_READY { warn!("GL: GPU is not ready to load data, trying to load before InitWindow()?"); return id; }

    // Compile vertex shader (if provided)
    // NOTE: If not vertex shader is provided, use default one
    let vertexShaderId = if !vsCode.is_null() { rlLoadShader(vsCode, gl::VERTEX_SHADER as i32) } else { RLGL.State.defaultVShaderId };

    // Compile fragment shader (if provided)
    // NOTE: If not vertex shader is provided, use default one
    let fragmentShaderId = if !fsCode.is_null() { rlLoadShader(fsCode, gl::FRAGMENT_SHADER as i32) } else { RLGL.State.defaultFShaderId };

    // In case vertex and fragment shader are the default ones, no need to recompile, assign the default shader program id
    if (vertexShaderId == RLGL.State.defaultVShaderId) && (fragmentShaderId == RLGL.State.defaultFShaderId) { id = RLGL.State.defaultShaderId; }
    else if (vertexShaderId > 0) && (fragmentShaderId > 0)
    {
        // One of or both shader are new, a new shader program needs to be compiled
        id = rlLoadShaderProgramEx(vertexShaderId, fragmentShaderId);

        // Detaching and deleting vertex/fragment shaders (if not default ones)
        // WARNING: Detach shader before deletion to make sure memory is freed
        if vertexShaderId != RLGL.State.defaultVShaderId
        {
            // WARNING: Shader program linkage could fail and returned id is 0
            if id > 0 { gl::DetachShader(id, vertexShaderId); }
            gl::DeleteShader(vertexShaderId);
        }
        if fragmentShaderId != RLGL.State.defaultFShaderId
        {
            // WARNING: Shader program linkage could fail and returned id is 0
            if id > 0 { gl::DetachShader(id, fragmentShaderId); }
            gl::DeleteShader(fragmentShaderId);
        }

        // In case shader program loading failed, assign default shader
        if id == 0
        {
            // In case shader loading fails, reassigning default shader
            warn!("SHADER: Failed to load custom shader code, using default shader");
            id = RLGL.State.defaultShaderId;
        }
    }

    return id;
}

// Load shader program from already loaded shader ids
pub unsafe fn rlLoadShaderProgramEx(vsId: u32, fsId: u32) -> u32
{
    let mut programId = 0;
    if !IS_GPU_READY { warn!("GL: GPU is not ready to load data, trying to load before InitWindow()?"); return programId; }

    let mut success = 0;
    programId = gl::CreateProgram();

    gl::AttachShader(programId, vsId);
    gl::AttachShader(programId, fsId);

    // Default attribute shader locations must be bound before linking
    // NOTE: There is no problem with binding a generic attribute index to an attribute variable name
    // that is never used; if some attrib name is no found on the shader, it locations becomes -1
    gl::BindAttribLocation(programId, RL_DEFAULT_SHADER_ATTRIB_LOCATION_POSITION, RL_DEFAULT_SHADER_ATTRIB_NAME_POSITION.as_ptr());
    gl::BindAttribLocation(programId, RL_DEFAULT_SHADER_ATTRIB_LOCATION_TEXCOORD, RL_DEFAULT_SHADER_ATTRIB_NAME_TEXCOORD.as_ptr());
    gl::BindAttribLocation(programId, RL_DEFAULT_SHADER_ATTRIB_LOCATION_NORMAL, RL_DEFAULT_SHADER_ATTRIB_NAME_NORMAL.as_ptr());
    gl::BindAttribLocation(programId, RL_DEFAULT_SHADER_ATTRIB_LOCATION_COLOR, RL_DEFAULT_SHADER_ATTRIB_NAME_COLOR.as_ptr());
    gl::BindAttribLocation(programId, RL_DEFAULT_SHADER_ATTRIB_LOCATION_TANGENT, RL_DEFAULT_SHADER_ATTRIB_NAME_TANGENT.as_ptr());
    gl::BindAttribLocation(programId, RL_DEFAULT_SHADER_ATTRIB_LOCATION_TEXCOORD2, RL_DEFAULT_SHADER_ATTRIB_NAME_TEXCOORD2.as_ptr());
    gl::BindAttribLocation(programId, RL_DEFAULT_SHADER_ATTRIB_LOCATION_INSTANCETRANSFORM, RL_DEFAULT_SHADER_ATTRIB_NAME_INSTANCETRANSFORM.as_ptr());
    gl::BindAttribLocation(programId, RL_DEFAULT_SHADER_ATTRIB_LOCATION_BONEINDICES, RL_DEFAULT_SHADER_ATTRIB_NAME_BONEINDICES.as_ptr());
    gl::BindAttribLocation(programId, RL_DEFAULT_SHADER_ATTRIB_LOCATION_BONEWEIGHTS, RL_DEFAULT_SHADER_ATTRIB_NAME_BONEWEIGHTS.as_ptr());

    gl::LinkProgram(programId);

    // NOTE: All uniform variables are intitialised to 0 when a program links

    gl::GetProgramiv(programId, gl::LINK_STATUS, &mut success);

    if success == gl::FALSE as i32
    {
        warn!("SHADER: [ID {}] Failed to link shader program", programId);

        let mut maxLength = 0;
        gl::GetProgramiv(programId, gl::INFO_LOG_LENGTH, &mut maxLength);

        if maxLength > 0
        {
            let mut length = 0;
            let mut log = vec![0u8; maxLength as usize];
            gl::GetProgramInfoLog(programId, maxLength, &mut length, log.as_mut_ptr() as *mut c_char);
            warn!("SHADER: [ID {}] Link error: {}", programId, CStr::from_ptr(log.as_ptr() as *const c_char).to_string_lossy());
        }

        gl::DeleteProgram(programId);

        programId = 0;
    }
    else
    {
        // Get the size of compiled shader program (not available on OpenGL ES 2.0)
        // NOTE: If GL_LINK_STATUS is GL_FALSE, program binary length is zero
        //GLint binarySize = 0;
        //glGetProgramiv(id, GL_PROGRAM_BINARY_LENGTH, &binarySize);

        info!("SHADER: [ID {}] Program shader loaded successfully", programId);
    }
    return programId;
}

// Load compute shader program
pub unsafe fn rlLoadShaderProgramCompute(csId: u32) -> u32
{
    #[allow(unused_mut)]
    let mut programId = 0;

    #[cfg(feature = "GRAPHICS_API_OPENGL_43")]
    {
        let mut success = 0;
        programId = gl::CreateProgram();

        gl::AttachShader(programId, csId);

        gl::LinkProgram(programId);

        // NOTE: All uniform variables are intitialised to 0 when a program links

        gl::GetProgramiv(programId, gl::LINK_STATUS, &mut success);

        if success == gl::FALSE as i32
        {
            warn!("SHADER: [ID {}] Failed to link compute shader program", programId);

            let mut maxLength = 0;
            gl::GetProgramiv(programId, gl::INFO_LOG_LENGTH, &mut maxLength);

            if maxLength > 0
            {
                let mut length = 0;
                let mut log = vec![0u8; maxLength as usize];
                gl::GetProgramInfoLog(programId, maxLength, &mut length, log.as_mut_ptr() as *mut c_char);
                warn!("SHADER: [ID {}] Link error: {}", programId, CStr::from_ptr(log.as_ptr() as *const c_char).to_string_lossy());
            }

            gl::DeleteProgram(programId);

            programId = 0;
        }
        else { info!("SHADER: [ID {}] Compute shader program loaded successfully", programId); }
    }
    #[cfg(not(feature = "GRAPHICS_API_OPENGL_43"))]
    warn!("SHADER: Compute shaders not supported, enable GRAPHICS_API_OPENGL_43");

    return programId;
}

// Delete shader
pub unsafe fn rlUnloadShader(id: u32)
{
    gl::DeleteShader(id);

    info!("SHADER: [ID {}] Unloaded shader data from VRAM (GPU)", id);
}

// Unload shader program
pub unsafe fn rlUnloadShaderProgram(id: u32)
{
    gl::DeleteProgram(id);

    info!("SHADER: [ID {}] Unloaded shader program data from VRAM (GPU)", id);
}

// Get shader location uniform
// NOTE: First parameter refers to shader program id
pub unsafe fn rlGetLocationUniform(id: u32, uniformName: *const c_char) -> i32
{
    let mut location = -1;
    location = gl::GetUniformLocation(id, uniformName);
    return location;
}

// Get shader location attribute
// NOTE: First parameter refers to shader program id
pub unsafe fn rlGetLocationAttrib(id: u32, attribName: *const c_char) -> i32
{
    let mut location = -1;
    location = gl::GetAttribLocation(id, attribName);
    return location;
}

// Set shader value uniform
pub unsafe fn rlSetUniform(locIndex: i32, value: *const c_void, uniformType: i32, count: i32)
{
    match rlShaderUniformDataType::from_repr(uniformType)
    {
        Some(rlShaderUniformDataType::RL_SHADER_UNIFORM_FLOAT) => gl::Uniform1fv(locIndex, count, value as *const f32),
        Some(rlShaderUniformDataType::RL_SHADER_UNIFORM_VEC2) => gl::Uniform2fv(locIndex, count, value as *const f32),
        Some(rlShaderUniformDataType::RL_SHADER_UNIFORM_VEC3) => gl::Uniform3fv(locIndex, count, value as *const f32),
        Some(rlShaderUniformDataType::RL_SHADER_UNIFORM_VEC4) => gl::Uniform4fv(locIndex, count, value as *const f32),
        Some(rlShaderUniformDataType::RL_SHADER_UNIFORM_INT) => gl::Uniform1iv(locIndex, count, value as *const i32),
        Some(rlShaderUniformDataType::RL_SHADER_UNIFORM_IVEC2) => gl::Uniform2iv(locIndex, count, value as *const i32),
        Some(rlShaderUniformDataType::RL_SHADER_UNIFORM_IVEC3) => gl::Uniform3iv(locIndex, count, value as *const i32),
        Some(rlShaderUniformDataType::RL_SHADER_UNIFORM_IVEC4) => gl::Uniform4iv(locIndex, count, value as *const i32),
        #[cfg(not(feature = "GRAPHICS_API_OPENGL_ES2"))]
        Some(rlShaderUniformDataType::RL_SHADER_UNIFORM_UINT) => gl::Uniform1uiv(locIndex, count, value as *const u32),
        #[cfg(not(feature = "GRAPHICS_API_OPENGL_ES2"))]
        Some(rlShaderUniformDataType::RL_SHADER_UNIFORM_UIVEC2) => gl::Uniform2uiv(locIndex, count, value as *const u32),
        #[cfg(not(feature = "GRAPHICS_API_OPENGL_ES2"))]
        Some(rlShaderUniformDataType::RL_SHADER_UNIFORM_UIVEC3) => gl::Uniform3uiv(locIndex, count, value as *const u32),
        #[cfg(not(feature = "GRAPHICS_API_OPENGL_ES2"))]
        Some(rlShaderUniformDataType::RL_SHADER_UNIFORM_UIVEC4) => gl::Uniform4uiv(locIndex, count, value as *const u32),
        Some(rlShaderUniformDataType::RL_SHADER_UNIFORM_SAMPLER2D) => gl::Uniform1iv(locIndex, count, value as *const i32),
        _ => warn!("SHADER: Failed to set uniform value, data type not recognized")
    }
}

// Set shader value attribute
pub unsafe fn rlSetVertexAttributeDefault(locIndex: i32, value: *const c_void, attribType: i32, count: i32)
{
    match rlShaderAttributeDataType::from_repr(attribType)
    {
        Some(rlShaderAttributeDataType::RL_SHADER_ATTRIB_FLOAT) => if count == 1 { gl::VertexAttrib1fv(locIndex as u32, value as *const f32); },
        Some(rlShaderAttributeDataType::RL_SHADER_ATTRIB_VEC2) => if count == 2 { gl::VertexAttrib2fv(locIndex as u32, value as *const f32); },
        Some(rlShaderAttributeDataType::RL_SHADER_ATTRIB_VEC3) => if count == 3 { gl::VertexAttrib3fv(locIndex as u32, value as *const f32); },
        Some(rlShaderAttributeDataType::RL_SHADER_ATTRIB_VEC4) => if count == 4 { gl::VertexAttrib4fv(locIndex as u32, value as *const f32); },
        _ => warn!("SHADER: Failed to set attrib default value, data type not recognized")
    }
}

// Set shader value uniform matrix
pub unsafe fn rlSetUniformMatrix(locIndex: i32, mat: Matrix)
{
    gl::UniformMatrix4fv(locIndex, 1, gl::FALSE, rlMatrixToFloatV(mat).as_ptr());
}

// Set shader value uniform matrix
pub unsafe fn rlSetUniformMatrices(locIndex: i32, matrices: *const Matrix, count: i32)
{
    #[cfg(feature = "GRAPHICS_API_OPENGL_33")]
    gl::UniformMatrix4fv(locIndex, count, gl::TRUE, matrices as *const f32);
    #[cfg(all(feature = "GRAPHICS_API_OPENGL_ES2", not(feature = "GRAPHICS_API_OPENGL_33")))]
    {
        // WARNING: WebGL does not support Matrix transpose ("true" parameter)
        // REF: https://developer.mozilla.org/en-US/docs/Web/API/WebGLRenderingContext/uniformMatrix
    gl::UniformMatrix4fv(locIndex, count, gl::FALSE, matrices as *const f32);
    }
}

// Set shader value uniform sampler
pub unsafe fn rlSetUniformSampler(locIndex: i32, textureId: u32)
{
    rlSetUniformSamplerTarget(locIndex, textureId, gl::TEXTURE_2D);
}

pub unsafe fn rlSetUniformSamplerArray(locIndex: i32, textureId: u32)
{
    rlSetUniformSamplerTarget(locIndex, textureId, gl::TEXTURE_2D_ARRAY);
}

pub unsafe fn rlSetUniformSamplerTarget(locIndex: i32, textureId: u32, target: u32)
{
    if textureId == 0 || (target == gl::TEXTURE_2D_ARRAY && !rlIsTextureArraySupported()) { return; }
    // Check if texture is already active
    for i in 0..RL_DEFAULT_BATCH_MAX_TEXTURE_UNITS as usize
    {
        if RLGL.State.activeTextureId[i] == textureId && RLGL.State.activeTextureTarget[i] == target
        {
            gl::Uniform1i(locIndex, 1 + i as i32);
            return;
        }
    }

    // Register a new active texture for the internal batch system
    // NOTE: Default texture is always activated as GL_TEXTURE0
    for i in 0..RL_DEFAULT_BATCH_MAX_TEXTURE_UNITS as usize
    {
        if RLGL.State.activeTextureId[i] == 0
        {
            gl::Uniform1i(locIndex, 1 + i as i32);              // Activate new texture unit
            RLGL.State.activeTextureTarget[i] = target;
            RLGL.State.activeTextureId[i] = textureId; // Save texture id for binding on drawing
            break;
        }
    }
}

// Set shader currently active (id and locations)
pub unsafe fn rlSetShader(id: u32, locs: *mut i32)
{
    if RLGL.State.currentShaderId != id
    {
        rlDrawRenderBatch(RLGL.currentBatch);
        RLGL.State.activeTextureId.fill(0);
        RLGL.State.currentShaderId = id;
        RLGL.State.currentShaderLocs = locs;
    }
}

// Dispatch compute shader (equivalent to *draw* for graphics pilepine)
pub unsafe fn rlComputeShaderDispatch(groupX: u32, groupY: u32, groupZ: u32)
{
    #[cfg(feature = "GRAPHICS_API_OPENGL_43")]
    gl::DispatchCompute(groupX, groupY, groupZ);
}

// Load shader storage buffer object (SSBO)
pub unsafe fn rlLoadShaderBuffer(size: u32, data: *const c_void, usageHint: i32) -> u32
{
    #[allow(unused_mut)]
    let mut ssbo = 0;

    #[cfg(feature = "GRAPHICS_API_OPENGL_43")]
    {
        gl::GenBuffers(1, &mut ssbo);
        gl::BindBuffer(gl::SHADER_STORAGE_BUFFER, ssbo);
        gl::BufferData(gl::SHADER_STORAGE_BUFFER, size as isize, data, if usageHint != 0 { usageHint as u32 } else { RL_STREAM_COPY });
        if data.is_null() { gl::ClearBufferData(gl::SHADER_STORAGE_BUFFER, gl::R8UI, gl::RED_INTEGER, gl::UNSIGNED_BYTE, null()); }    // Clear buffer data to 0
        gl::BindBuffer(gl::SHADER_STORAGE_BUFFER, 0);
    }
    #[cfg(not(feature = "GRAPHICS_API_OPENGL_43"))]
    warn!("SSBO: SSBO not enabled. Define GRAPHICS_API_OPENGL_43");

    return ssbo;
}

// Unload shader storage buffer object (SSBO)
pub unsafe fn rlUnloadShaderBuffer(ssboId: u32)
{
    #[cfg(feature = "GRAPHICS_API_OPENGL_43")]
    gl::DeleteBuffers(1, &ssboId);
    #[cfg(not(feature = "GRAPHICS_API_OPENGL_43"))]
    warn!("SSBO: SSBO not enabled. Define GRAPHICS_API_OPENGL_43");
}

// Update SSBO buffer data
pub unsafe fn rlUpdateShaderBuffer(id: u32, data: *const c_void, dataSize: u32, offset: u32)
{
    #[cfg(feature = "GRAPHICS_API_OPENGL_43")]
    {
        gl::BindBuffer(gl::SHADER_STORAGE_BUFFER, id);
        gl::BufferSubData(gl::SHADER_STORAGE_BUFFER, offset as isize, dataSize as isize, data);
    }
}

// Get SSBO buffer size
pub unsafe fn rlGetShaderBufferSize(id: u32) -> u32
{
    #[allow(unused_mut)]
    let mut result = 0;
    #[cfg(feature = "GRAPHICS_API_OPENGL_43")]
    {
        let mut size = 0i64;
        gl::BindBuffer(gl::SHADER_STORAGE_BUFFER, id);
        gl::GetBufferParameteri64v(gl::SHADER_STORAGE_BUFFER, gl::BUFFER_SIZE, &mut size);
        if size > 0 { result = size as u32; }
    }
    return result;
}

// Read SSBO buffer data (GPU->CPU)
pub unsafe fn rlReadShaderBuffer(id: u32, dest: *mut c_void, count: u32, offset: u32)
{
    #[cfg(feature = "GRAPHICS_API_OPENGL_43")]
    {
        gl::BindBuffer(gl::SHADER_STORAGE_BUFFER, id);
        gl::GetBufferSubData(gl::SHADER_STORAGE_BUFFER, offset as isize, count as isize, dest);
    }
}

// Bind SSBO buffer
pub unsafe fn rlBindShaderBuffer(id: u32, index: u32)
{
    #[cfg(feature = "GRAPHICS_API_OPENGL_43")]
    gl::BindBufferBase(gl::SHADER_STORAGE_BUFFER, index, id);
}

// Copy SSBO buffer data
pub unsafe fn rlCopyShaderBuffer(destId: u32, srcId: u32, destOffset: u32, srcOffset: u32, count: u32)
{
    #[cfg(feature = "GRAPHICS_API_OPENGL_43")]
    {
        gl::BindBuffer(gl::COPY_READ_BUFFER, srcId);
        gl::BindBuffer(gl::COPY_WRITE_BUFFER, destId);
        gl::CopyBufferSubData(gl::COPY_READ_BUFFER, gl::COPY_WRITE_BUFFER, srcOffset as isize, destOffset as isize, count as isize);
    }
}

// Bind image texture
pub unsafe fn rlBindImageTexture(id: u32, index: u32, format: i32, readonly: bool)
{
    #[cfg(feature = "GRAPHICS_API_OPENGL_43")]
    {
        let mut glInternalFormat = 0;
        let mut glFormat = 0;
        let mut glType = 0;

        rlGetGlTextureFormats(format, &mut glInternalFormat, &mut glFormat, &mut glType);
        gl::BindImageTexture(index, id, 0, gl::FALSE, 0, if readonly { gl::READ_ONLY } else { gl::READ_WRITE }, glInternalFormat);
    }
    #[cfg(not(feature = "GRAPHICS_API_OPENGL_43"))]
    warn!("TEXTURE: Image texture binding not enabled. Define GRAPHICS_API_OPENGL_43");
}

// Matrix state management
//-----------------------------------------------------------------------------------------
// Get internal modelview matrix
pub unsafe fn rlGetMatrixModelview() -> Matrix
{
    let mut matrix = rlMatrixIdentity();
    matrix = RLGL.State.modelview;
    return matrix;
}

// Get internal projection matrix
pub unsafe fn rlGetMatrixProjection() -> Matrix
{
    return RLGL.State.projection;
}

// Get internal accumulated transform matrix
pub unsafe fn rlGetMatrixTransform() -> Matrix
{
    let mut mat = rlMatrixIdentity();
    // TODO: Consider possible transform matrices in the RLGL.State.stack
    //Matrix matStackTransform = rlMatrixIdentity();
    //for (int i = RLGL.State.stackCounter; i > 0; i--) matStackTransform = rlMatrixMultiply(RLGL.State.stack[i], matStackTransform);

    mat = RLGL.State.transform;
    return mat;
}

// Get internal projection matrix for stereo render (selected eye)
pub unsafe fn rlGetMatrixProjectionStereo(eye: i32) -> Matrix
{
    let mut mat = rlMatrixIdentity();
    mat = RLGL.State.projectionStereo[eye as usize];
    return mat;
}

// Get internal view offset matrix for stereo render (selected eye)
pub unsafe fn rlGetMatrixViewOffsetStereo(eye: i32) -> Matrix
{
    let mut mat = rlMatrixIdentity();
    mat = RLGL.State.viewOffsetStereo[eye as usize];
    return mat;
}

// Set a custom modelview matrix (replaces internal modelview matrix)
pub unsafe fn rlSetMatrixModelview(view: Matrix)
{
    RLGL.State.modelview = view;
}

// Set a custom projection matrix (replaces internal projection matrix)
pub unsafe fn rlSetMatrixProjection(projection: Matrix)
{
    RLGL.State.projection = projection;
}

// Set eyes projection matrices for stereo rendering
pub unsafe fn rlSetMatrixProjectionStereo(right: Matrix, left: Matrix)
{
    RLGL.State.projectionStereo[0] = right;
    RLGL.State.projectionStereo[1] = left;
}

// Set eyes view offsets matrices for stereo rendering
pub unsafe fn rlSetMatrixViewOffsetStereo(right: Matrix, left: Matrix)
{
    RLGL.State.viewOffsetStereo[0] = right;
    RLGL.State.viewOffsetStereo[1] = left;
}

// Load and draw a quad in NDC
pub unsafe fn rlLoadDrawQuad()
{
    let mut quadVAO = 0;
    let mut quadVBO = 0;

    let vertices: [f32; 20] = [
         // Positions         Texcoords
        -1.0,  1.0, 0.0,   0.0, 1.0,
        -1.0, -1.0, 0.0,   0.0, 0.0,
         1.0,  1.0, 0.0,   1.0, 1.0,
         1.0, -1.0, 0.0,   1.0, 0.0,
    ];

    // Gen VAO to contain VBO
    gl::GenVertexArrays(1, &mut quadVAO);
    gl::BindVertexArray(quadVAO);

    // Gen and fill vertex buffer (VBO)
    gl::GenBuffers(1, &mut quadVBO);
    gl::BindBuffer(gl::ARRAY_BUFFER, quadVBO);
    gl::BufferData(gl::ARRAY_BUFFER, size_of::<[f32; 20]>() as isize, vertices.as_ptr() as *const c_void, gl::STATIC_DRAW);

    // Bind vertex attributes (position, texcoords)
    gl::EnableVertexAttribArray(RL_DEFAULT_SHADER_ATTRIB_LOCATION_POSITION);
    gl::VertexAttribPointer(RL_DEFAULT_SHADER_ATTRIB_LOCATION_POSITION, 3, gl::FLOAT, gl::FALSE, (5*size_of::<f32>()) as i32, null()); // Positions
    gl::EnableVertexAttribArray(RL_DEFAULT_SHADER_ATTRIB_LOCATION_TEXCOORD);
    gl::VertexAttribPointer(RL_DEFAULT_SHADER_ATTRIB_LOCATION_TEXCOORD, 2, gl::FLOAT, gl::FALSE, (5*size_of::<f32>()) as i32, (3*size_of::<f32>()) as *const c_void); // Texcoords

    // Draw quad
    gl::BindVertexArray(quadVAO);
    gl::DrawArrays(gl::TRIANGLE_STRIP, 0, 4);
    gl::BindVertexArray(0);

    // Delete buffers (VBO and VAO)
    gl::DeleteBuffers(1, &quadVBO);
    gl::DeleteVertexArrays(1, &quadVAO);
}

// Load and draw a cube in NDC
pub unsafe fn rlLoadDrawCube()
{
    let mut cubeVAO = 0;
    let mut cubeVBO = 0;

    let vertices: [f32; 288] = [
         // Positions          Normals               Texcoords
        -1.0, -1.0, -1.0,   0.0,  0.0, -1.0,   0.0, 0.0,
         1.0,  1.0, -1.0,   0.0,  0.0, -1.0,   1.0, 1.0,
         1.0, -1.0, -1.0,   0.0,  0.0, -1.0,   1.0, 0.0,
         1.0,  1.0, -1.0,   0.0,  0.0, -1.0,   1.0, 1.0,
        -1.0, -1.0, -1.0,   0.0,  0.0, -1.0,   0.0, 0.0,
        -1.0,  1.0, -1.0,   0.0,  0.0, -1.0,   0.0, 1.0,
        -1.0, -1.0,  1.0,   0.0,  0.0,  1.0,   0.0, 0.0,
         1.0, -1.0,  1.0,   0.0,  0.0,  1.0,   1.0, 0.0,
         1.0,  1.0,  1.0,   0.0,  0.0,  1.0,   1.0, 1.0,
         1.0,  1.0,  1.0,   0.0,  0.0,  1.0,   1.0, 1.0,
        -1.0,  1.0,  1.0,   0.0,  0.0,  1.0,   0.0, 1.0,
        -1.0, -1.0,  1.0,   0.0,  0.0,  1.0,   0.0, 0.0,
        -1.0,  1.0,  1.0,  -1.0,  0.0,  0.0,   1.0, 0.0,
        -1.0,  1.0, -1.0,  -1.0,  0.0,  0.0,   1.0, 1.0,
        -1.0, -1.0, -1.0,  -1.0,  0.0,  0.0,   0.0, 1.0,
        -1.0, -1.0, -1.0,  -1.0,  0.0,  0.0,   0.0, 1.0,
        -1.0, -1.0,  1.0,  -1.0,  0.0,  0.0,   0.0, 0.0,
        -1.0,  1.0,  1.0,  -1.0,  0.0,  0.0,   1.0, 0.0,
         1.0,  1.0,  1.0,   1.0,  0.0,  0.0,   1.0, 0.0,
         1.0, -1.0, -1.0,   1.0,  0.0,  0.0,   0.0, 1.0,
         1.0,  1.0, -1.0,   1.0,  0.0,  0.0,   1.0, 1.0,
         1.0, -1.0, -1.0,   1.0,  0.0,  0.0,   0.0, 1.0,
         1.0,  1.0,  1.0,   1.0,  0.0,  0.0,   1.0, 0.0,
         1.0, -1.0,  1.0,   1.0,  0.0,  0.0,   0.0, 0.0,
        -1.0, -1.0, -1.0,   0.0, -1.0,  0.0,   0.0, 1.0,
         1.0, -1.0, -1.0,   0.0, -1.0,  0.0,   1.0, 1.0,
         1.0, -1.0,  1.0,   0.0, -1.0,  0.0,   1.0, 0.0,
         1.0, -1.0,  1.0,   0.0, -1.0,  0.0,   1.0, 0.0,
        -1.0, -1.0,  1.0,   0.0, -1.0,  0.0,   0.0, 0.0,
        -1.0, -1.0, -1.0,   0.0, -1.0,  0.0,   0.0, 1.0,
        -1.0,  1.0, -1.0,   0.0,  1.0,  0.0,   0.0, 1.0,
         1.0,  1.0,  1.0,   0.0,  1.0,  0.0,   1.0, 0.0,
         1.0,  1.0, -1.0,   0.0,  1.0,  0.0,   1.0, 1.0,
         1.0,  1.0,  1.0,   0.0,  1.0,  0.0,   1.0, 0.0,
        -1.0,  1.0, -1.0,   0.0,  1.0,  0.0,   0.0, 1.0,
        -1.0,  1.0,  1.0,   0.0,  1.0,  0.0,   0.0, 0.0
    ];

    // Gen VAO to contain VBO
    gl::GenVertexArrays(1, &mut cubeVAO);
    gl::BindVertexArray(cubeVAO);

    // Gen and fill vertex buffer (VBO)
    gl::GenBuffers(1, &mut cubeVBO);
    gl::BindBuffer(gl::ARRAY_BUFFER, cubeVBO);
    gl::BufferData(gl::ARRAY_BUFFER, size_of::<[f32; 288]>() as isize, vertices.as_ptr() as *const c_void, gl::STATIC_DRAW);

    // Bind vertex attributes (position, normals, texcoords)
    gl::BindVertexArray(cubeVAO);
    gl::EnableVertexAttribArray(RL_DEFAULT_SHADER_ATTRIB_LOCATION_POSITION);
    gl::VertexAttribPointer(RL_DEFAULT_SHADER_ATTRIB_LOCATION_POSITION, 3, gl::FLOAT, gl::FALSE, (8*size_of::<f32>()) as i32, null()); // Positions
    gl::EnableVertexAttribArray(RL_DEFAULT_SHADER_ATTRIB_LOCATION_NORMAL);
    gl::VertexAttribPointer(RL_DEFAULT_SHADER_ATTRIB_LOCATION_NORMAL, 3, gl::FLOAT, gl::FALSE, (8*size_of::<f32>()) as i32, (3*size_of::<f32>()) as *const c_void); // Normals
    gl::EnableVertexAttribArray(RL_DEFAULT_SHADER_ATTRIB_LOCATION_TEXCOORD);
    gl::VertexAttribPointer(RL_DEFAULT_SHADER_ATTRIB_LOCATION_TEXCOORD, 2, gl::FLOAT, gl::FALSE, (8*size_of::<f32>()) as i32, (6*size_of::<f32>()) as *const c_void); // Texcoords
    gl::BindBuffer(gl::ARRAY_BUFFER, 0);
    gl::BindVertexArray(0);

    // Draw cube
    gl::BindVertexArray(cubeVAO);
    gl::DrawArrays(gl::TRIANGLES, 0, 36);
    gl::BindVertexArray(0);

    // Delete VBO and VAO
    gl::DeleteBuffers(1, &cubeVBO);
    gl::DeleteVertexArrays(1, &cubeVAO);
}

// Get name string for pixel format
pub fn rlGetPixelFormatName(format: u32) -> *const c_char
{
    match PixelFormat::from_repr(format as i32)
    {
        Some(PixelFormat::PIXELFORMAT_UNCOMPRESSED_GRAYSCALE) => c"GRAYSCALE".as_ptr(),         // 8 bit per pixel (no alpha)
        Some(PixelFormat::PIXELFORMAT_UNCOMPRESSED_GRAY_ALPHA) => c"GRAY_ALPHA".as_ptr(),       // 8*2 bpp (2 channels)
        Some(PixelFormat::PIXELFORMAT_UNCOMPRESSED_R5G6B5) => c"R5G6B5".as_ptr(),               // 16 bpp
        Some(PixelFormat::PIXELFORMAT_UNCOMPRESSED_R8G8B8) => c"R8G8B8".as_ptr(),               // 24 bpp
        Some(PixelFormat::PIXELFORMAT_UNCOMPRESSED_R5G5B5A1) => c"R5G5B5A1".as_ptr(),           // 16 bpp (1 bit alpha)
        Some(PixelFormat::PIXELFORMAT_UNCOMPRESSED_R4G4B4A4) => c"R4G4B4A4".as_ptr(),           // 16 bpp (4 bit alpha)
        Some(PixelFormat::PIXELFORMAT_UNCOMPRESSED_R8G8B8A8) => c"R8G8B8A8".as_ptr(),           // 32 bpp
        Some(PixelFormat::PIXELFORMAT_UNCOMPRESSED_R32) => c"R32".as_ptr(),                     // 32 bpp (1 channel - float)
        Some(PixelFormat::PIXELFORMAT_UNCOMPRESSED_R32G32B32) => c"R32G32B32".as_ptr(),         // 32*3 bpp (3 channels - float)
        Some(PixelFormat::PIXELFORMAT_UNCOMPRESSED_R32G32B32A32) => c"R32G32B32A32".as_ptr(),   // 32*4 bpp (4 channels - float)
        Some(PixelFormat::PIXELFORMAT_UNCOMPRESSED_R16) => c"R16".as_ptr(),                     // 16 bpp (1 channel - half float)
        Some(PixelFormat::PIXELFORMAT_UNCOMPRESSED_R16G16B16) => c"R16G16B16".as_ptr(),         // 16*3 bpp (3 channels - half float)
        Some(PixelFormat::PIXELFORMAT_UNCOMPRESSED_R16G16B16A16) => c"R16G16B16A16".as_ptr(),   // 16*4 bpp (4 channels - half float)
        Some(PixelFormat::PIXELFORMAT_COMPRESSED_DXT1_RGB) => c"DXT1_RGB".as_ptr(),             // 4 bpp (no alpha)
        Some(PixelFormat::PIXELFORMAT_COMPRESSED_DXT1_RGBA) => c"DXT1_RGBA".as_ptr(),           // 4 bpp (1 bit alpha)
        Some(PixelFormat::PIXELFORMAT_COMPRESSED_DXT3_RGBA) => c"DXT3_RGBA".as_ptr(),           // 8 bpp
        Some(PixelFormat::PIXELFORMAT_COMPRESSED_DXT5_RGBA) => c"DXT5_RGBA".as_ptr(),           // 8 bpp
        Some(PixelFormat::PIXELFORMAT_COMPRESSED_ETC1_RGB) => c"ETC1_RGB".as_ptr(),             // 4 bpp
        Some(PixelFormat::PIXELFORMAT_COMPRESSED_ETC2_RGB) => c"ETC2_RGB".as_ptr(),             // 4 bpp
        Some(PixelFormat::PIXELFORMAT_COMPRESSED_ETC2_EAC_RGBA) => c"ETC2_RGBA".as_ptr(),       // 8 bpp
        Some(PixelFormat::PIXELFORMAT_COMPRESSED_PVRT_RGB) => c"PVRT_RGB".as_ptr(),             // 4 bpp
        Some(PixelFormat::PIXELFORMAT_COMPRESSED_PVRT_RGBA) => c"PVRT_RGBA".as_ptr(),           // 4 bpp
        Some(PixelFormat::PIXELFORMAT_COMPRESSED_ASTC_4x4_RGBA) => c"ASTC_4x4_RGBA".as_ptr(),   // 8 bpp
        Some(PixelFormat::PIXELFORMAT_COMPRESSED_ASTC_8x8_RGBA) => c"ASTC_8x8_RGBA".as_ptr(),   // 2 bpp
        _ => c"UNKNOWN".as_ptr()
    }
}

#[cfg(feature = "RLGL_SHOW_GL_DETAILS_INFO")]
// Get compressed format official GL identifier name
pub fn rlGetCompressedFormatName(format: i32) -> *const c_char
{
    match format
    {
        // GL_EXT_texture_compression_s3tc
        0x83F0 => c"GL_COMPRESSED_RGB_S3TC_DXT1_EXT".as_ptr(),
        0x83F1 => c"GL_COMPRESSED_RGBA_S3TC_DXT1_EXT".as_ptr(),
        0x83F2 => c"GL_COMPRESSED_RGBA_S3TC_DXT3_EXT".as_ptr(),
        0x83F3 => c"GL_COMPRESSED_RGBA_S3TC_DXT5_EXT".as_ptr(),
        // GL_3DFX_texture_compression_FXT1
        0x86B0 => c"GL_COMPRESSED_RGB_FXT1_3DFX".as_ptr(),
        0x86B1 => c"GL_COMPRESSED_RGBA_FXT1_3DFX".as_ptr(),
        // GL_IMG_texture_compression_pvrtc
        0x8C00 => c"GL_COMPRESSED_RGB_PVRTC_4BPPV1_IMG".as_ptr(),
        0x8C01 => c"GL_COMPRESSED_RGB_PVRTC_2BPPV1_IMG".as_ptr(),
        0x8C02 => c"GL_COMPRESSED_RGBA_PVRTC_4BPPV1_IMG".as_ptr(),
        0x8C03 => c"GL_COMPRESSED_RGBA_PVRTC_2BPPV1_IMG".as_ptr(),
        // GL_OES_compressed_ETC1_RGB8_texture
        0x8D64 => c"GL_ETC1_RGB8_OES".as_ptr(),
        // GL_ARB_texture_compression_rgtc
        0x8DBB => c"GL_COMPRESSED_RED_RGTC1".as_ptr(),
        0x8DBC => c"GL_COMPRESSED_SIGNED_RED_RGTC1".as_ptr(),
        0x8DBD => c"GL_COMPRESSED_RG_RGTC2".as_ptr(),
        0x8DBE => c"GL_COMPRESSED_SIGNED_RG_RGTC2".as_ptr(),
        // GL_ARB_texture_compression_bptc
        0x8E8C => c"GL_COMPRESSED_RGBA_BPTC_UNORM_ARB".as_ptr(),
        0x8E8D => c"GL_COMPRESSED_SRGB_ALPHA_BPTC_UNORM_ARB".as_ptr(),
        0x8E8E => c"GL_COMPRESSED_RGB_BPTC_SIGNED_FLOAT_ARB".as_ptr(),
        0x8E8F => c"GL_COMPRESSED_RGB_BPTC_UNSIGNED_FLOAT_ARB".as_ptr(),
        // GL_ARB_ES3_compatibility
        0x9274 => c"GL_COMPRESSED_RGB8_ETC2".as_ptr(),
        0x9275 => c"GL_COMPRESSED_SRGB8_ETC2".as_ptr(),
        0x9276 => c"GL_COMPRESSED_RGB8_PUNCHTHROUGH_ALPHA1_ETC2".as_ptr(),
        0x9277 => c"GL_COMPRESSED_SRGB8_PUNCHTHROUGH_ALPHA1_ETC2".as_ptr(),
        0x9278 => c"GL_COMPRESSED_RGBA8_ETC2_EAC".as_ptr(),
        0x9279 => c"GL_COMPRESSED_SRGB8_ALPHA8_ETC2_EAC".as_ptr(),
        0x9270 => c"GL_COMPRESSED_R11_EAC".as_ptr(),
        0x9271 => c"GL_COMPRESSED_SIGNED_R11_EAC".as_ptr(),
        0x9272 => c"GL_COMPRESSED_RG11_EAC".as_ptr(),
        0x9273 => c"GL_COMPRESSED_SIGNED_RG11_EAC".as_ptr(),
        // GL_KHR_texture_compression_astc_hdr
        0x93B0 => c"GL_COMPRESSED_RGBA_ASTC_4x4_KHR".as_ptr(),
        0x93B1 => c"GL_COMPRESSED_RGBA_ASTC_5x4_KHR".as_ptr(),
        0x93B2 => c"GL_COMPRESSED_RGBA_ASTC_5x5_KHR".as_ptr(),
        0x93B3 => c"GL_COMPRESSED_RGBA_ASTC_6x5_KHR".as_ptr(),
        0x93B4 => c"GL_COMPRESSED_RGBA_ASTC_6x6_KHR".as_ptr(),
        0x93B5 => c"GL_COMPRESSED_RGBA_ASTC_8x5_KHR".as_ptr(),
        0x93B6 => c"GL_COMPRESSED_RGBA_ASTC_8x6_KHR".as_ptr(),
        0x93B7 => c"GL_COMPRESSED_RGBA_ASTC_8x8_KHR".as_ptr(),
        0x93B8 => c"GL_COMPRESSED_RGBA_ASTC_10x5_KHR".as_ptr(),
        0x93B9 => c"GL_COMPRESSED_RGBA_ASTC_10x6_KHR".as_ptr(),
        0x93BA => c"GL_COMPRESSED_RGBA_ASTC_10x8_KHR".as_ptr(),
        0x93BB => c"GL_COMPRESSED_RGBA_ASTC_10x10_KHR".as_ptr(),
        0x93BC => c"GL_COMPRESSED_RGBA_ASTC_12x10_KHR".as_ptr(),
        0x93BD => c"GL_COMPRESSED_RGBA_ASTC_12x12_KHR".as_ptr(),
        0x93D0 => c"GL_COMPRESSED_SRGB8_ALPHA8_ASTC_4x4_KHR".as_ptr(),
        0x93D1 => c"GL_COMPRESSED_SRGB8_ALPHA8_ASTC_5x4_KHR".as_ptr(),
        0x93D2 => c"GL_COMPRESSED_SRGB8_ALPHA8_ASTC_5x5_KHR".as_ptr(),
        0x93D3 => c"GL_COMPRESSED_SRGB8_ALPHA8_ASTC_6x5_KHR".as_ptr(),
        0x93D4 => c"GL_COMPRESSED_SRGB8_ALPHA8_ASTC_6x6_KHR".as_ptr(),
        0x93D5 => c"GL_COMPRESSED_SRGB8_ALPHA8_ASTC_8x5_KHR".as_ptr(),
        0x93D6 => c"GL_COMPRESSED_SRGB8_ALPHA8_ASTC_8x6_KHR".as_ptr(),
        0x93D7 => c"GL_COMPRESSED_SRGB8_ALPHA8_ASTC_8x8_KHR".as_ptr(),
        0x93D8 => c"GL_COMPRESSED_SRGB8_ALPHA8_ASTC_10x5_KHR".as_ptr(),
        0x93D9 => c"GL_COMPRESSED_SRGB8_ALPHA8_ASTC_10x6_KHR".as_ptr(),
        0x93DA => c"GL_COMPRESSED_SRGB8_ALPHA8_ASTC_10x8_KHR".as_ptr(),
        0x93DB => c"GL_COMPRESSED_SRGB8_ALPHA8_ASTC_10x10_KHR".as_ptr(),
        0x93DC => c"GL_COMPRESSED_SRGB8_ALPHA8_ASTC_12x10_KHR".as_ptr(),
        0x93DD => c"GL_COMPRESSED_SRGB8_ALPHA8_ASTC_12x12_KHR".as_ptr(),
        _ => c"GL_COMPRESSED_UNKNOWN".as_ptr()
    }
}

//----------------------------------------------------------------------------------
// Module Functions Definition
//----------------------------------------------------------------------------------
// Load default shader (just vertex positioning and texture coloring)
// NOTE: This shader program is used for internal buffers
// NOTE: Loaded: RLGL.State.defaultShaderId, RLGL.State.defaultShaderLocs
pub unsafe fn rlLoadShaderDefault()
{
    RLGL.State.defaultShaderLocs = vec![-1; RL_MAX_SHADER_LOCATIONS];

    // Vertex shader directly defined, no external file required
    #[cfg(feature = "GRAPHICS_API_OPENGL_33")]
    let defaultVShaderCode = c"#version 330                       \n\
in vec3 vertexPosition;            \n\
in vec3 vertexTexCoord;            \n\
in vec4 vertexColor;               \n\
flat out float fragLayer;          \n\
out vec2 fragTexCoord;             \n\
out vec4 fragColor;                \n\
uniform mat4 mvp;                  \n\
void main()                        \n\
{                                  \n\
    fragTexCoord = vertexTexCoord.xy; \n\
    fragLayer = vertexTexCoord.z; \n\
    fragColor = vertexColor;       \n\
    gl_Position = mvp*vec4(vertexPosition, 1.0); \n\
}                                  \n";

    #[cfg(all(feature = "GRAPHICS_API_OPENGL_ES3", not(feature = "GRAPHICS_API_OPENGL_33")))]
    let defaultVShaderCode = c"#version 300 es                    \n\
precision mediump float;           \n\
in vec3 vertexPosition;            \n\
in vec3 vertexTexCoord;            \n\
in vec4 vertexColor;               \n\
flat out float fragLayer;          \n\
out vec2 fragTexCoord;             \n\
out vec4 fragColor;                \n\
uniform mat4 mvp;                  \n\
void main()                        \n\
{                                  \n\
    fragTexCoord = vertexTexCoord.xy; \n\
    fragLayer = vertexTexCoord.z; \n\
    fragColor = vertexColor;       \n\
    gl_Position = mvp*vec4(vertexPosition, 1.0); \n\
}                                  \n";

    #[cfg(all(feature = "GRAPHICS_API_OPENGL_ES2", not(feature = "GRAPHICS_API_OPENGL_ES3"), not(feature = "GRAPHICS_API_OPENGL_33")))]
    let defaultVShaderCode = c"#version 100                       \n\
precision mediump float;           \n\
attribute vec3 vertexPosition;     \n\
attribute vec2 vertexTexCoord;     \n\
attribute vec4 vertexColor;        \n\
varying vec2 fragTexCoord;         \n\
varying vec4 fragColor;            \n\
uniform mat4 mvp;                  \n\
void main()                        \n\
{                                  \n\
    fragTexCoord = vertexTexCoord; \n\
    fragColor = vertexColor;       \n\
    gl_Position = mvp*vec4(vertexPosition, 1.0); \n\
}                                  \n";

    #[cfg(not(any(feature = "GRAPHICS_API_OPENGL_33", feature = "GRAPHICS_API_OPENGL_ES2", feature = "GRAPHICS_API_OPENGL_ES3")))]
    let defaultVShaderCode = c"";

    // Fragment shader directly defined, no external file required
    #[cfg(feature = "GRAPHICS_API_OPENGL_33")]
    let defaultFShaderCode = c"#version 330       \n\
in vec2 fragTexCoord;              \n\
in vec4 fragColor;                 \n\
out vec4 finalColor;               \n\
uniform sampler2D texture0;        \n\
uniform vec4 colDiffuse;           \n\
void main()                        \n\
{                                  \n\
    vec4 texelColor = texture(texture0, fragTexCoord);   \n\
    finalColor = texelColor*colDiffuse*fragColor;        \n\
}                                  \n";

    #[cfg(all(feature = "GRAPHICS_API_OPENGL_ES3", not(feature = "GRAPHICS_API_OPENGL_33")))]
    let defaultFShaderCode = c"#version 300 es                    \n\
precision mediump float;           \n\
in vec2 fragTexCoord;              \n\
in vec4 fragColor;                 \n\
out vec4 finalColor;               \n\
uniform sampler2D texture0;        \n\
uniform vec4 colDiffuse;           \n\
void main()                        \n\
{                                  \n\
    vec4 texelColor = texture(texture0, fragTexCoord);   \n\
    finalColor = texelColor*colDiffuse*fragColor;        \n\
}                                  \n";

    #[cfg(all(feature = "GRAPHICS_API_OPENGL_ES2", not(feature = "GRAPHICS_API_OPENGL_ES3"), not(feature = "GRAPHICS_API_OPENGL_33")))]
    let defaultFShaderCode = c"#version 100                       \n\
precision mediump float;           \n\
varying vec2 fragTexCoord;         \n\
varying vec4 fragColor;            \n\
uniform sampler2D texture0;        \n\
uniform vec4 colDiffuse;           \n\
void main()                        \n\
{                                  \n\
    vec4 texelColor = texture2D(texture0, fragTexCoord); \n\
    gl_FragColor = texelColor*colDiffuse*fragColor;      \n\
}                                  \n";

    #[cfg(not(any(feature = "GRAPHICS_API_OPENGL_33", feature = "GRAPHICS_API_OPENGL_ES2", feature = "GRAPHICS_API_OPENGL_ES3")))]
    let defaultFShaderCode = c"";

    // Fragment shader used for texture arrays, defined in full so the flat layer
    // varying and the sampler2DArray type are visible where the shader is declared
    #[cfg(feature = "GRAPHICS_API_OPENGL_33")]
    let defaultArrayFShaderCode = c"#version 330       \n\
flat in float fragLayer;           \n\
in vec2 fragTexCoord;              \n\
in vec4 fragColor;                 \n\
out vec4 finalColor;               \n\
uniform highp sampler2DArray texture0; \n\
uniform vec4 colDiffuse;           \n\
void main()                        \n\
{                                  \n\
    vec4 texelColor = texture(texture0, vec3(fragTexCoord, fragLayer)); \n\
    finalColor = texelColor*colDiffuse*fragColor;        \n\
}                                  \n";

    #[cfg(all(feature = "GRAPHICS_API_OPENGL_ES3", not(feature = "GRAPHICS_API_OPENGL_33")))]
    let defaultArrayFShaderCode = c"#version 300 es                    \n\
precision mediump float;           \n\
flat in float fragLayer;           \n\
in vec2 fragTexCoord;              \n\
in vec4 fragColor;                 \n\
out vec4 finalColor;               \n\
uniform highp sampler2DArray texture0; \n\
uniform vec4 colDiffuse;           \n\
void main()                        \n\
{                                  \n\
    vec4 texelColor = texture(texture0, vec3(fragTexCoord, fragLayer)); \n\
    finalColor = texelColor*colDiffuse*fragColor;        \n\
}                                  \n";

    // NOTE: Compiled vertex/fragment shaders are not deleted,
    // they are kept for re-use as default shaders in case some shader loading fails
    RLGL.State.defaultVShaderId = rlLoadShader(defaultVShaderCode.as_ptr(), gl::VERTEX_SHADER as i32);     // Compile default vertex shader
    RLGL.State.defaultFShaderId = rlLoadShader(defaultFShaderCode.as_ptr(), gl::FRAGMENT_SHADER as i32);   // Compile default fragment shader

    RLGL.State.defaultShaderId = rlLoadShaderProgramEx(RLGL.State.defaultVShaderId, RLGL.State.defaultFShaderId);

    if RLGL.State.defaultShaderId > 0
    {
        info!("SHADER: [ID {}] Default shader loaded successfully", RLGL.State.defaultShaderId);

        // Set default shader locations: attributes locations
        RLGL.State.defaultShaderLocs[rlShaderLocationIndex::RL_SHADER_LOC_VERTEX_POSITION as usize] = gl::GetAttribLocation(RLGL.State.defaultShaderId, RL_DEFAULT_SHADER_ATTRIB_NAME_POSITION.as_ptr());
        RLGL.State.defaultShaderLocs[rlShaderLocationIndex::RL_SHADER_LOC_VERTEX_TEXCOORD01 as usize] = gl::GetAttribLocation(RLGL.State.defaultShaderId, RL_DEFAULT_SHADER_ATTRIB_NAME_TEXCOORD.as_ptr());
        RLGL.State.defaultShaderLocs[rlShaderLocationIndex::RL_SHADER_LOC_VERTEX_COLOR as usize] = gl::GetAttribLocation(RLGL.State.defaultShaderId, RL_DEFAULT_SHADER_ATTRIB_NAME_COLOR.as_ptr());

        // Set default shader locations: uniform locations
        RLGL.State.defaultShaderLocs[rlShaderLocationIndex::RL_SHADER_LOC_MATRIX_MVP as usize] = gl::GetUniformLocation(RLGL.State.defaultShaderId, RL_DEFAULT_SHADER_UNIFORM_NAME_MVP.as_ptr());
        RLGL.State.defaultShaderLocs[rlShaderLocationIndex::RL_SHADER_LOC_COLOR_DIFFUSE as usize] = gl::GetUniformLocation(RLGL.State.defaultShaderId, RL_DEFAULT_SHADER_UNIFORM_NAME_COLOR.as_ptr());
        RLGL.State.defaultShaderLocs[RL_SHADER_LOC_MAP_DIFFUSE as usize] = gl::GetUniformLocation(RLGL.State.defaultShaderId, RL_DEFAULT_SHADER_SAMPLER2D_NAME_TEXTURE0.as_ptr());
    }
    else { warn!("SHADER: [ID {}] Failed to load default shader", RLGL.State.defaultShaderId); }
    if rlIsTextureArraySupported() {
        let fragment = rlLoadShader(defaultArrayFShaderCode.as_ptr(), gl::FRAGMENT_SHADER as i32);
        RLGL.State.defaultArrayShaderId = rlLoadShaderProgramEx(RLGL.State.defaultVShaderId, fragment);
        gl::DeleteShader(fragment);
        RLGL.State.defaultArrayShaderLocs = RLGL.State.defaultShaderLocs.clone();
        let id = RLGL.State.defaultArrayShaderId;
        for (slot, name) in [
            (rlShaderLocationIndex::RL_SHADER_LOC_MATRIX_MVP as usize, RL_DEFAULT_SHADER_UNIFORM_NAME_MVP),
            (rlShaderLocationIndex::RL_SHADER_LOC_COLOR_DIFFUSE as usize, RL_DEFAULT_SHADER_UNIFORM_NAME_COLOR),
            (RL_SHADER_LOC_MAP_DIFFUSE as usize, RL_DEFAULT_SHADER_SAMPLER2D_NAME_TEXTURE0),
        ] { RLGL.State.defaultArrayShaderLocs[slot] = gl::GetUniformLocation(id, name.as_ptr()); }
    }

}

// Unload default shader
// NOTE: Unloads: RLGL.State.defaultShaderId, RLGL.State.defaultShaderLocs
pub unsafe fn rlUnloadShaderDefault()
{
    gl::UseProgram(0);

    gl::DetachShader(RLGL.State.defaultShaderId, RLGL.State.defaultVShaderId);
    gl::DetachShader(RLGL.State.defaultShaderId, RLGL.State.defaultFShaderId);
    gl::DeleteShader(RLGL.State.defaultVShaderId);
    gl::DeleteShader(RLGL.State.defaultFShaderId);

    gl::DeleteProgram(RLGL.State.defaultShaderId);
    if RLGL.State.defaultArrayShaderId != 0 { gl::DeleteProgram(RLGL.State.defaultArrayShaderId); }
    RLGL.State.defaultArrayShaderLocs.clear();

    RLGL.State.defaultShaderLocs.clear();
    RLGL.State.currentShaderLocs = null_mut();

    info!("SHADER: [ID {}] Default shader unloaded successfully", RLGL.State.defaultShaderId);
}

// Get pixel data size in bytes (image or texture)
// NOTE: Size depends on pixel format
pub fn rlGetPixelDataSize(width: i32, height: i32, format: i32) -> i32
{
    let mut dataSize = 0;       // Size in bytes
    let mut bpp = 0;            // Bits per pixel

    match PixelFormat::from_repr(format)
    {
        Some(PixelFormat::PIXELFORMAT_UNCOMPRESSED_GRAYSCALE) => bpp = 8,
        Some(PixelFormat::PIXELFORMAT_UNCOMPRESSED_GRAY_ALPHA) |
        Some(PixelFormat::PIXELFORMAT_UNCOMPRESSED_R5G6B5) |
        Some(PixelFormat::PIXELFORMAT_UNCOMPRESSED_R5G5B5A1) |
        Some(PixelFormat::PIXELFORMAT_UNCOMPRESSED_R4G4B4A4) => bpp = 16,
        Some(PixelFormat::PIXELFORMAT_UNCOMPRESSED_R8G8B8A8) => bpp = 32,
        Some(PixelFormat::PIXELFORMAT_UNCOMPRESSED_R8G8B8) => bpp = 24,
        Some(PixelFormat::PIXELFORMAT_UNCOMPRESSED_R32) => bpp = 32,
        Some(PixelFormat::PIXELFORMAT_UNCOMPRESSED_R32G32B32) => bpp = 32*3,
        Some(PixelFormat::PIXELFORMAT_UNCOMPRESSED_R32G32B32A32) => bpp = 32*4,
        Some(PixelFormat::PIXELFORMAT_UNCOMPRESSED_R16) => bpp = 16,
        Some(PixelFormat::PIXELFORMAT_UNCOMPRESSED_R16G16B16) => bpp = 16*3,
        Some(PixelFormat::PIXELFORMAT_UNCOMPRESSED_R16G16B16A16) => bpp = 16*4,
        Some(PixelFormat::PIXELFORMAT_COMPRESSED_DXT1_RGB) |
        Some(PixelFormat::PIXELFORMAT_COMPRESSED_DXT1_RGBA) |
        Some(PixelFormat::PIXELFORMAT_COMPRESSED_ETC1_RGB) |
        Some(PixelFormat::PIXELFORMAT_COMPRESSED_ETC2_RGB) |
        Some(PixelFormat::PIXELFORMAT_COMPRESSED_PVRT_RGB) |
        Some(PixelFormat::PIXELFORMAT_COMPRESSED_PVRT_RGBA) => // 8 bytes per each 4x4 block
        {
            let blockWidth = (width + 3)/4;
            let blockHeight = (height + 3)/4;
            let dataSizeBytes = blockWidth as u64*blockHeight as u64*8;
            if dataSizeBytes < i32::MAX as u64 { dataSize = dataSizeBytes as i32; }
        },
        Some(PixelFormat::PIXELFORMAT_COMPRESSED_DXT3_RGBA) |
        Some(PixelFormat::PIXELFORMAT_COMPRESSED_DXT5_RGBA) |
        Some(PixelFormat::PIXELFORMAT_COMPRESSED_ETC2_EAC_RGBA) |
        Some(PixelFormat::PIXELFORMAT_COMPRESSED_ASTC_4x4_RGBA) => // 16 bytes per each 4x4 block
        {
            let blockWidth = (width + 3)/4;
            let blockHeight = (height + 3)/4;
            let dataSizeBytes = blockWidth as u64*blockHeight as u64*16;
            if dataSizeBytes < i32::MAX as u64 { dataSize = dataSizeBytes as i32; }
        },
        Some(PixelFormat::PIXELFORMAT_COMPRESSED_ASTC_8x8_RGBA) => // 4 bytes per each 4x4 block
        {
            let blockWidth = (width + 3)/4;
            let blockHeight = (height + 3)/4;
            let dataSizeBytes = blockWidth as u64*blockHeight as u64*4;
            if dataSizeBytes < i32::MAX as u64 { dataSize = dataSizeBytes as i32; }
        },
        _ => { }
    }

    // Compute dataSize for uncompressed texture data (no blocks)
    if (format >= PixelFormat::PIXELFORMAT_UNCOMPRESSED_GRAYSCALE as i32) &&
        (format <= PixelFormat::PIXELFORMAT_UNCOMPRESSED_R16G16B16A16 as i32)
    {
        let dataSizeBytes = ((width as u64*height as u64*bpp as u64) >> 3);  // Get size in bytes (dividing by 8)
        if dataSizeBytes < i32::MAX as u64 { dataSize = dataSizeBytes as i32; }
    }

    if dataSize == 0 { warn!("Requested image size is larger than 2GB, it can not be allocated"); }

    return dataSize;
}

// Auxiliar math functions
//-------------------------------------------------------------------------------
// Get identity matrix
pub fn rlMatrixIdentity() -> Matrix
{
    return Matrix::IDENTITY;
}

// Get float array of matrix data
// Explicit conversion to column-major memory layout
pub fn rlMatrixToFloatV(mat: Matrix) -> [f32; 16]
{
    return mat.to_cols_array();
}

// Get two matrix multiplication
// NOTE: When multiplying matrices... the order matters!
pub fn rlMatrixMultiply(left: Matrix, right: Matrix) -> Matrix
{
    // Preserve raymath's historical argument order. Its implementation named
    // the operands `left` and `right`, but computes right * left in standard
    // column-vector notation.
    return right * left;
}

// Transposes provided matrix
pub fn rlMatrixTranspose(mat: Matrix) -> Matrix
{
    return mat.transpose();
}

// Invert provided matrix
pub fn rlMatrixInvert(mat: Matrix) -> Matrix
{
    return mat.inverse();
}

#[cfg(test)]
mod array_batch_tests {
    use super::*;
    use crate::types::TextureKind;

    #[test]
    fn checked_texture_storage_handles_mipmaps_blocks_and_overflow() {
        assert_eq!(texture_mip_chain_size(4, 2, 7, 3), Some(44));
        assert_eq!(texture_mip_chain_size(4, 2, 7, 4), None);
        assert_eq!(texture_mip_chain_size(4, 2, 7, i32::MAX), None);
        assert_eq!(texture_mip_chain_size(i32::MAX, i32::MAX, 10, 1), None);
        assert_eq!(texture_level_size(1, 8, 14), Some(16));
        assert_eq!(texture_level_size(0, 2, 7), None);
    }

    // All global batch-state checks are in one test; no live GL context is needed.
    #[test]
    fn array_layers_batch_together_and_state_survives_every_rollover() {
        unsafe {
            struct Restore { state: Option<rlglState>, batch: *mut rlRenderBatch }
            impl Drop for Restore {
                fn drop(&mut self) { unsafe {
                    RLGL.State = self.state.take().unwrap();
                    RLGL.currentBatch = self.batch;
                } }
            }
            let previous = std::mem::replace(&mut RLGL.State, rlglState::ZERO);
            let _restore = Restore { state: Some(previous), batch: RLGL.currentBatch };
            let mut batch = rlRenderBatch { bufferCount: 1, drawCounter: 1,
                vertexBuffer: vec![rlVertexBuffer { elementCount: 2, vertices: vec![0.0; 24],
                    texcoords: vec![0.0; 24], normals: vec![0.0; 24], colors: vec![0; 32], ..Default::default() }],
                draws: vec![rlDrawCall::default(); 4], ..Default::default() };
            RLGL.currentBatch = &mut batch;
            let target = gl::TEXTURE_2D_ARRAY;
            if rlIsTextureArraySupported() {
                let texture = crate::types::Texture { id: 42, width: 2, height: 2, mipmaps: 1, format: 7,
                    kind: TextureKind::Texture2DArray { slices: 2 } };
                for layer in 0..2 {
                    crate::rtextures::DrawTextureArray(&texture, layer, 0, 0, crate::types::Color::WHITE);
                }
                assert_eq!(batch.drawCounter, 1);
                assert_eq!(batch.draws[0].vertexCount, 8);
                assert_eq!(batch.draws[0].textureTarget, target);
                assert_eq!(batch.vertexBuffer[0].texcoords[2], 0.0);
                assert_eq!(batch.vertexBuffer[0].texcoords[14], 1.0);
                assert!(rlCheckRenderBatchLimit(1));
            }
            rlSetDrawState(RL_QUADS, target, 42);
            rlTexCoord3f(0.25, 0.5, 3.0);
            rlVertex3f(0.0, 0.0, 0.0);
            rlTexCoord3f(0.5, 0.75, 7.0);
            rlVertex3f(1.0, 0.0, 0.0);
            assert_eq!(batch.drawCounter, 1);
            assert_eq!(batch.draws[0].vertexCount, 2);
            assert_eq!(&batch.vertexBuffer[0].texcoords[..6], &[0.25, 0.5, 3.0, 0.5, 0.75, 7.0]);
            // Capacity overflow flushes and retains the last target, object and coordinate.
            assert!(rlCheckRenderBatchLimit(6));
            assert_eq!(batch.draws[0].textureTarget, target);
            assert_eq!(batch.draws[0].textureId, 42);
            assert_eq!(RLGL.State.texcoordz, 7.0);
            rlVertex3f(1.0, 0.0, 0.0);
            assert_eq!(batch.vertexBuffer[0].texcoords[2], 7.0);
            // Switching objects or targets creates distinct records even for the same id.
            rlSetDrawState(RL_QUADS, target, 43);
            assert_eq!(batch.drawCounter, 2);
            rlVertex3f(0.0, 0.0, 0.0);
            rlSetDrawState(RL_QUADS, gl::TEXTURE_2D, 43);
            assert_eq!(batch.drawCounter, 3);
            rlVertex3f(0.0, 0.0, 0.0);
            rlSetDrawState(RL_TRIANGLES, target, 44);
            assert_eq!(batch.drawCounter, 1); // draw-record rollover
            assert_eq!(batch.draws[0].mode, RL_TRIANGLES);
            assert_eq!(batch.draws[0].textureTarget, target);
            assert_eq!(batch.draws[0].textureId, 44);
            assert_eq!(RLGL.State.texcoordz, 7.0);
            rlTexCoord2f(0.0, 1.0);
            assert_eq!(RLGL.State.texcoordz, 0.0);
            // Switching active buffers preserves the selected array and current layer.
            let mut other = rlRenderBatch { bufferCount: 1, drawCounter: 1,
                vertexBuffer: vec![rlVertexBuffer::default()], draws: vec![rlDrawCall::default(); 4], ..Default::default() };
            RLGL.State.currentTextureTarget = target;
            RLGL.State.currentTextureId = 44;
            rlTexCoord3f(0.0, 0.0, 5.0);
            rlSetRenderBatchActive(&mut other);
            assert_eq!(other.draws[0].textureTarget, target);
            assert_eq!(other.draws[0].textureId, 44);
            assert_eq!(other.draws[0].mode, RL_TRIANGLES);
            assert_eq!(RLGL.State.texcoordz, 5.0);
        }
    }
}
