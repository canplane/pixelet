// pxl-spec/asset/material.spec.rs
//
// GENERATED from spec/spec/asset/material.json5 (xpute-gen data.rs)
//
// The materials: what a cube's face is made of, which every face is lit by the same way. A cube names one beside its color (color.json5), and the color is the cube's: a material's images give only how that color varies over the face, how rough it is and which way it leans. Each list below is row for row with `material`, but `sources` and `span_u`, which are row for row with the tiles.

/// The materials' variation of color, one image of `tile_size`-pixel tiles, `column_cnt` a row, a tile each of `sources`: a texel is the color over the tile's mean, a quarter of it, so a tile's mean is a quarter in linear light.
pub const COLOR: u16 = 0;

/// The materials' surface, laid out as `color` is: the normal's way along the image and up it, and the roughness.
pub const SURFACE: u16 = 1;

/// A tile's side, in pixels.
pub const TILE_SIZE: u32 = 512;

/// Tiles a row of both images.
pub const COLUMN_CNT: u32 = 4;

/// The most a color may stand over its tile's mean, which a texel's whole range spans.
pub const COLOR_RANGE: f64 = 4.0;

/// Each material.
#[derive(Clone, Copy, Debug)]
pub struct MaterialRecord {
    pub name: &'static str,
}

pub const MATERIAL: [MaterialRecord; 21] = [
    MaterialRecord { name: "asphalt" },
    MaterialRecord {
        name: "old_asphalt",
    },
    MaterialRecord { name: "paving" },
    MaterialRecord { name: "concrete" },
    MaterialRecord { name: "plaster" },
    MaterialRecord { name: "brick" },
    MaterialRecord { name: "grass" },
    MaterialRecord {
        name: "undergrowth",
    },
    MaterialRecord { name: "soil" },
    MaterialRecord { name: "sand" },
    MaterialRecord { name: "gravel" },
    MaterialRecord { name: "rock" },
    MaterialRecord {
        name: "plaster_facade",
    },
    MaterialRecord {
        name: "brick_facade",
    },
    MaterialRecord {
        name: "concrete_facade",
    },
    MaterialRecord {
        name: "apartment_facade",
    },
    MaterialRecord {
        name: "glass_facade",
    },
    MaterialRecord {
        name: "metal_facade",
    },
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
    /// Laid brick, its joints showing.
    Brick = 5,
    /// A lawn.
    Grass = 6,
    /// Moss, leaves and earth under trees.
    Undergrowth = 7,
    Soil = 8,
    Sand = 9,
    Gravel = 10,
    Rock = 11,
    /// A painted wall with windows, which the shader draws (`opening_w`), as on each facade below.
    PlasterFacade = 12,
    /// A brick wall, its windows narrow.
    BrickFacade = 13,
    /// A concrete wall, its windows wide.
    ConcreteFacade = 14,
    /// A painted wall, its windows wide and near one another.
    ApartmentFacade = 15,
    /// A wall of glass from floor to floor.
    GlassFacade = 16,
    /// Metal panels, a band of windows high on each story.
    MetalFacade = 17,
    Water = 18,
    /// A rail.
    Steel = 19,
    Snow = 20,
}

impl Material {
    /// Every member, in its source's own order.
    pub const ALL: [Material; 21] = [
        Material::Asphalt,
        Material::OldAsphalt,
        Material::Paving,
        Material::Concrete,
        Material::Plaster,
        Material::Brick,
        Material::Grass,
        Material::Undergrowth,
        Material::Soil,
        Material::Sand,
        Material::Gravel,
        Material::Rock,
        Material::PlasterFacade,
        Material::BrickFacade,
        Material::ConcreteFacade,
        Material::ApartmentFacade,
        Material::GlassFacade,
        Material::MetalFacade,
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
            5 => Some(Material::Brick),
            6 => Some(Material::Grass),
            7 => Some(Material::Undergrowth),
            8 => Some(Material::Soil),
            9 => Some(Material::Sand),
            10 => Some(Material::Gravel),
            11 => Some(Material::Rock),
            12 => Some(Material::PlasterFacade),
            13 => Some(Material::BrickFacade),
            14 => Some(Material::ConcreteFacade),
            15 => Some(Material::ApartmentFacade),
            16 => Some(Material::GlassFacade),
            17 => Some(Material::MetalFacade),
            18 => Some(Material::Water),
            19 => Some(Material::Steel),
            20 => Some(Material::Snow),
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
            Material::Brick => "brick",
            Material::Grass => "grass",
            Material::Undergrowth => "undergrowth",
            Material::Soil => "soil",
            Material::Sand => "sand",
            Material::Gravel => "gravel",
            Material::Rock => "rock",
            Material::PlasterFacade => "plaster_facade",
            Material::BrickFacade => "brick_facade",
            Material::ConcreteFacade => "concrete_facade",
            Material::ApartmentFacade => "apartment_facade",
            Material::GlassFacade => "glass_facade",
            Material::MetalFacade => "metal_facade",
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
    "Bricks105",
    "Grass001",
    "Ground037",
    "Ground048",
    "Ground080",
    "Gravel043",
    "Rock058",
];

/// The tile it wears, by its place among `sources`, or -1 for none: a face is then its color all over.
pub const TILE: [i32; 21] = [
    0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 4, 5, 3, 4, -1, -1, -1, -1, -1,
];

/// Units a tile spans, a power of two, so a face finds its place in the tile from its position's low bits.
pub const SPAN_U: [f64; 12] = [4.0, 4.0, 2.0, 2.0, 2.0, 1.0, 2.0, 4.0, 2.0, 2.0, 2.0, 4.0];

/// How rough it is, from a mirror's 0 to 1: a material with a tile takes the tile's times this.
pub const ROUGHNESS: [f64; 21] = [
    1.0, 1.0, 1.0, 1.0, 1.0, 1.0, 1.0, 1.0, 1.0, 1.0, 1.0, 1.0, 1.0, 1.0, 1.0, 1.0, 0.3, 0.5, 0.08,
    0.35, 0.6,
];

/// The share of its light it mirrors in its own color, as a metal does.
pub const METALNESS: [f64; 21] = [
    0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0,
    1.0, 0.0,
];

/// The share of a cell its windows' opening takes across, 0 where it has none and 1 where they run in a band.
pub const OPENING_W: [f64; 21] = [
    0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.6, 0.5, 0.8, 0.76, 1.0, 1.0, 0.0,
    0.0, 0.0,
];

/// Where in a story the opening begins, over the slab, as a share of the story.
pub const OPENING_LOW: [f64; 21] = [
    0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.32, 0.36, 0.28, 0.38, 0.12, 0.66,
    0.0, 0.0, 0.0,
];

/// Where in a story the opening ends, as a share of the story.
pub const OPENING_HIGH: [f64; 21] = [
    0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.86, 0.84, 0.88, 0.84, 0.97, 0.84,
    0.0, 0.0, 0.0,
];

/// The share of its rooms with a curtain drawn.
pub const CURTAIN_SHARE: [f64; 21] = [
    0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.3, 0.3, 0.15, 0.5, 0.05, 0.0,
    0.0, 0.0, 0.0,
];
