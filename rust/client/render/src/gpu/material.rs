// pxl-render/gpu/material.rs

//! The materials (`spec/spec/asset/material.json5`) as the GPU reads them: their variation of
//! color and their surface, each one 2D array texture with its mip chain (`mip.rs`), a layer a
//! tile; and the table of what each material is. A material with no tile, and every one until
//! its images arrive, is as its row says all over.

use pxl_gpu_link::enums::{AddressMode, FilterMode, MipmapFilterMode};
use pxl_spec::asset::material::{
    COLUMN_CNT, CURTAIN_SHARE, METALNESS, Material, OPENING_HIGH, OPENING_LOW, OPENING_W,
    ROUGHNESS, SOURCES, SPAN_U, TILE, TILE_SIZE,
};

use crate::gpu::api::{Format, Gpu, Image, buffer_usage, bytes, place, release, texture_usage};
use crate::gpu::mip::{MipPass, mip_cnt};
use crate::gpu::pipeline::PipelineCache;

const TILE_CNT: u32 = SOURCES.len() as u32;

/// Each material's row (paint.wgsl `materials`): its tile, or -1 for none, the units the tile
/// spans, its roughness and its metalness; then its windows' opening, the share of a cell it
/// takes across, where in a story it begins and ends, and the share of rooms with a curtain drawn.
fn table(tiled: bool) -> Vec<[f32; 8]> {
    (0..Material::ALL.len())
        .map(|k| {
            let tile = if tiled { TILE[k] } else { -1 };
            [
                f64::from(tile),
                usize::try_from(tile).map_or(1.0, |t| SPAN_U[t]),
                ROUGHNESS[k],
                METALNESS[k],
                OPENING_W[k],
                OPENING_LOW[k],
                OPENING_HIGH[k],
                CURTAIN_SHARE[k],
            ]
            .map(|v| v as f32)
        })
        .collect()
}

/// One of the materials' images, laid out a tile a layer.
struct TileArray {
    tex: u32,
    view: u32,
    loaded: bool,
}

impl TileArray {
    fn new(g: &Gpu, format: Format) -> TileArray {
        let mip_cnt = mip_cnt(TILE_SIZE, TILE_SIZE);
        let usage = texture_usage::TEXTURE_BINDING
            | texture_usage::COPY_DST
            | texture_usage::RENDER_ATTACHMENT;
        let tex = g.texture(TILE_SIZE, TILE_SIZE, TILE_CNT, format, mip_cnt, usage);
        TileArray {
            tex,
            view: g.view(tex, true, 0, mip_cnt, 0, TILE_CNT),
            loaded: false,
        }
    }

    /// Copies the image's tiles into their layers and builds their mips, the first time it
    /// arrives. Returns whether it arrived this frame.
    fn step(&mut self, g: &Gpu, mip: &MipPass, image: Option<Image>) -> bool {
        if self.loaded {
            return false;
        }
        let Some(texture) = image.and_then(|(image, file)| g.image(image, file)) else {
            return false;
        };
        let encoder = g.encoder();
        for tile in 0..TILE_CNT {
            let at = [tile % COLUMN_CNT, tile / COLUMN_CNT].map(|k| k * TILE_SIZE);
            g.copy_texture(
                encoder,
                &place(texture, [at[0], at[1], 0]),
                &place(self.tex, [0, 0, tile]),
                [TILE_SIZE, TILE_SIZE, 1],
            );
        }
        g.submit(encoder);
        release(texture);
        let mip_cnt = mip_cnt(TILE_SIZE, TILE_SIZE);
        mip.build(g, self.tex, mip_cnt, 0, TILE_CNT);
        self.loaded = true;
        true
    }
}

pub struct Materials {
    color: TileArray,
    surface: TileArray,
    /// The surface's mips are linear, where every other image's are sRGB.
    surface_mip: MipPass,
    pub table: u32,
    pub sampler: u32,
}

impl Materials {
    pub fn new(g: &Gpu, pipelines: &mut PipelineCache) -> Materials {
        // The sampler filters anisotropically, at 4x, as the ground is mostly seen at a
        // grazing angle, where an isotropic mip blurs the tile along the view.
        let sampler = g.sampler(
            FilterMode::Linear,
            FilterMode::Linear,
            MipmapFilterMode::Linear,
            AddressMode::Repeat,
            None,
            4,
        );
        let blank = table(false);
        let table = g.buf(
            size_of_val(&blank[..]) as u32,
            buffer_usage::STORAGE | buffer_usage::COPY_DST,
        );
        g.write_buf(table, 0, bytes(&blank));
        Materials {
            color: TileArray::new(g, Format::Rgba8unormSrgb),
            surface: TileArray::new(g, Format::Rgba8unorm),
            surface_mip: MipPass::new(g, pipelines, Format::Rgba8unorm),
            table,
            sampler,
        }
    }

    /// The views of the color and of the surface.
    pub fn views(&self) -> [u32; 2] {
        [self.color.view, self.surface.view]
    }

    /// Takes each image as it arrives, and writes the table once both have. Returns whether
    /// what is drawn changed this frame.
    pub fn step(
        &mut self,
        g: &Gpu,
        srgb_mip: &MipPass,
        [color, surface]: [Option<Image>; 2],
    ) -> bool {
        let arrived = [
            self.color.step(g, srgb_mip, color),
            self.surface.step(g, &self.surface_mip, surface),
        ];
        let changed = arrived.contains(&true) && self.color.loaded && self.surface.loaded;
        if changed {
            g.write_buf(self.table, 0, bytes(&table(true)));
        }
        changed
    }
}
