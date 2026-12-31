// pxl-spec/asset/material.spec.rs
//
// GENERATED from spec/spec/asset/material.json5 (xpute-gen data.rs)
//
// The materials: what a cube's face is made of, which every face is lit by the same way. A cube names one beside its color (color.json5), and the color is the cube's: a material's images give only how that color varies over the face, how rough it is and which way it leans. Each list below is row for row with `material`.

/// The materials' variation of color, one image of `tile_size`-pixel tiles, `column_cnt` a row, a tile each material that has images: a texel is the color over the tile's mean, a quarter of it, so a tile's mean is a quarter in linear light.
pub const COLOR: u16 = 0;

/// The materials' surface, laid out as `color` is: the normal's way along the image and up it, and the roughness.
pub const SURFACE: u16 = 1;

/// A tile's side, in pixels.
pub const TILE_SIZE: u32 = 512;

/// Tiles a row of both images.
pub const COLUMN_CNT: u32 = 4;

/// The most a color may stand over its tile's mean, which a texel's whole range spans.
pub const COLOR_RANGE: f64 = 4.0;

/// Each material. The first `sources`' length of them have a tile of the images, in their order.
#[derive(Clone, Copy, Debug)]
pub struct MaterialRecord {
    pub name: &'static str,
}

pub const MATERIAL: [MaterialRecord; 15] = [
    MaterialRecord { name: "asphalt" },
    MaterialRecord {
        name: "old_asphalt",
    },
    MaterialRecord { name: "paving" },
    MaterialRecord { name: "concrete" },
    MaterialRecord { name: "plaster" },
    MaterialRecord { name: "grass" },
    MaterialRecord {
        name: "undergrowth",
    },
    MaterialRecord { name: "soil" },
    MaterialRecord { name: "sand" },
    MaterialRecord { name: "gravel" },
    MaterialRecord { name: "rock" },
    MaterialRecord { name: "facade" },
    MaterialRecord { name: "water" },
    MaterialRecord { name: "steel" },
    MaterialRecord { name: "snow" },
];

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[repr(u8)]
pub enum Material {
    /// A wide road's: dark and fine.
    Asphalt = 0,
    /// A narrow road's and a car park's: worn, its stones showing.
    OldAsphalt = 1,
    /// Setts, where people walk.
    Paving = 2,
    /// Cast concrete, its boards' marks on it.
    Concrete = 3,
    /// A painted wall.
    Plaster = 4,
    /// A lawn.
    Grass = 5,
    /// Moss, leaves and earth under trees.
    Undergrowth = 6,
    Soil = 7,
    Sand = 8,
    Gravel = 9,
    Rock = 10,
    /// A building: painted walls with windows, which the shader draws, and a painted roof.
    Facade = 11,
    Water = 12,
    /// A rail.
    Steel = 13,
    Snow = 14,
}

impl Material {
    /// Every member, in its source's own order.
    pub const ALL: [Material; 15] = [
        Material::Asphalt,
        Material::OldAsphalt,
        Material::Paving,
        Material::Concrete,
        Material::Plaster,
        Material::Grass,
        Material::Undergrowth,
        Material::Soil,
        Material::Sand,
        Material::Gravel,
        Material::Rock,
        Material::Facade,
        Material::Water,
        Material::Steel,
        Material::Snow,
    ];

    /// The member `val` is, or none for a number no member has.
    pub const fn of(val: u8) -> Option<Material> {
        match val {
            0 => Some(Material::Asphalt),
            1 => Some(Material::OldAsphalt),
            2 => Some(Material::Paving),
            3 => Some(Material::Concrete),
            4 => Some(Material::Plaster),
            5 => Some(Material::Grass),
            6 => Some(Material::Undergrowth),
            7 => Some(Material::Soil),
            8 => Some(Material::Sand),
            9 => Some(Material::Gravel),
            10 => Some(Material::Rock),
            11 => Some(Material::Facade),
            12 => Some(Material::Water),
            13 => Some(Material::Steel),
            14 => Some(Material::Snow),
            _ => None,
        }
    }

    /// The member's name, as its source spells it.
    pub const fn name(self) -> &'static str {
        match self {
            Material::Asphalt => "asphalt",
            Material::OldAsphalt => "old_asphalt",
            Material::Paving => "paving",
            Material::Concrete => "concrete",
            Material::Plaster => "plaster",
            Material::Grass => "grass",
            Material::Undergrowth => "undergrowth",
            Material::Soil => "soil",
            Material::Sand => "sand",
            Material::Gravel => "gravel",
            Material::Rock => "rock",
            Material::Facade => "facade",
            Material::Water => "water",
            Material::Steel => "steel",
            Material::Snow => "snow",
        }
    }
}

/// Where a tile is made from, an ambientCG material (CC0) by its id, which `make download-material` fetches.
pub const SOURCES: &[&str] = &[
    "Asphalt028A",
    "Asphalt033",
    "PavingStones150",
    "Concrete048",
    "PaintedPlaster017",
    "Grass001",
    "Ground037",
    "Ground048",
    "Ground080",
    "Gravel043",
    "Rock058",
];

/// Units a tile spans, a power of two, so a face finds its place in the tile from its position's low bits.
pub const SPAN_U: [f64; 15] = [
    4.0, 4.0, 2.0, 2.0, 2.0, 2.0, 4.0, 2.0, 2.0, 2.0, 4.0, 2.0, 1.0, 1.0, 1.0,
];

/// How rough it is, from a mirror's 0 to 1: a material with a tile takes the tile's times this.
pub const ROUGHNESS: [f64; 15] = [
    1.0, 1.0, 1.0, 1.0, 1.0, 1.0, 1.0, 1.0, 1.0, 1.0, 1.0, 1.0, 0.08, 0.35, 0.6,
];

/// The share of its light it mirrors in its own color, as a metal does.
pub const METALNESS: [f64; 15] = [
    0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 1.0, 0.0,
];
