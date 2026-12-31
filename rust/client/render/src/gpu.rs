// pxl-render/gpu.rs

//! The device layer: WebGPU's calls and what is made directly with them, the draw lists, the
//! pipelines, the surfaces, the textures and tiles. The rays (ray.rs) and the passes (pass.rs)
//! stand on it, the renderer (renderer.rs) over them, and it decides nothing.

pub mod api;
pub mod atlas;
pub mod draw;
pub mod generator;
pub mod image_map;
pub mod material;
pub mod mip;
pub mod pipeline;
pub mod put;
pub mod read;
pub mod surface;
pub mod text;
pub mod tile;
pub mod track;
pub mod upload;
