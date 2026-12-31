// pxl-spec/asset/decor.spec.rs
//
// GENERATED from spec/spec/asset/decor.json5 (pxl-tool spec/asset.rs)
//
// The decors, the cube catalog's sibling: drawn as a model, not a cell the rays meet.
//
// A decor's id is its place in `decors`, over the decor kind (id.json5). A
// placed one is stored as that id, so a decor already here keeps its place
// and a new one goes at the end.
//
// Each decor is said here once: its models, and how the ground generates it
// on its own. A decor's `seed` names its scatter, so changing it reshuffles
// every one the ground generates; `density` is the chance a cell of its holds
// one, the mean of a tree of hashes of the cells (pxl-content scatter.rs);
// `on` the ground asset ids it may stand on; `orient` a random heading, or
// along the road or rail its cell lies on. `packs` are the model packs it is
// drawn from, in the order its variants are numbered: a pack's `skin` is its
// one colormap, kept outside the glb, and its `variants` its models.
//
// A variant's `size` is the box it claims, in its decor's cells: every cell
// of it is the decor's. Its model is drawn as made, a glb unit a unit, its
// origin at the middle of the box's base, where it stands: no origin is
// moved, and glTF fixes none, so a model must be made with it there. It may
// reach a little past the box. Its `footprint` is how wide it stands at its base,
// in units, about the same middle: a tree's trunk, a car's body. What drives
// is stopped by it. A decor's cell is a unit, a z24 cell. The
// ground generates a decor only on its own ground asset ids, and no two decors share one, so
// two decors' boxes never meet.
//
// A decor thing carries `meta`, the fields its id gives it beside where it
// stands: which variant of its decor and its heading in quarter turns (an
// odd one swaps its box's sides). The ground evaluates them from its cell; a
// placed one's are the placement's.

use crate::asset::catalog::Slot;
use crate::asset::id::{AssetId, Kind, asset_id};
use crate::ground::GroundId;

/// The most variants a decor has.
pub const VARIANT_CAP: usize = 7;

/// The words of a row's `on`, a bit for each ground asset id.
pub const ON_WORDS: usize = (GroundId::MAX as usize + 1) / u32::BITS as usize;

/// How a decor the ground generates faces: any way, or along the road or rail its
/// cell lies on.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[repr(u32)]
pub enum Orientation {
    Random = 0,
    AlongTransport = 1,
}

impl Orientation {
    /// Every member, in its source's own order.
    pub const ALL: [Orientation; 2] = [Orientation::Random, Orientation::AlongTransport];

    /// The member `val` is, or none for a number no member has.
    pub const fn of(val: u32) -> Option<Orientation> {
        match val {
            0 => Some(Orientation::Random),
            1 => Some(Orientation::AlongTransport),
            _ => None,
        }
    }

    /// The member's name, as its source spells it.
    pub const fn name(self) -> &'static str {
        match self {
            Orientation::Random => "random",
            Orientation::AlongTransport => "along_transport",
        }
    }
}

/// A decor as the ground generates it, in 32-bit words alone, laid out as a
/// GPU reads the table from a buffer of these words.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(C)]
pub struct Row {
    /// Its scatter: changing it reshuffles every one the ground generates.
    pub seed: u32,
    /// The chance a cell of its holds one, over 2^32: a cell's mean
    /// (pxl-content scatter.rs `cnt`).
    pub chance: u32,
    pub orient: Orientation,
    /// The ground asset ids it may stand on, a bit each.
    pub on: [u32; ON_WORDS],
    pub variant_cnt: u32,
    /// Each variant's box, in its decor's cells; none past `variant_cnt`.
    pub sizes: [[u32; 3]; VARIANT_CAP],
}

#[rustfmt::skip]
pub const ROWS: [Row; 4] = [
    // tree
    Row {
        seed: 0x7902530c,
        chance: 107374182,
        orient: Orientation::Random,
        on: [0x00000902, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000],
        variant_cnt: 7,
        sizes: [[2, 2, 5], [2, 2, 4], [2, 2, 4], [2, 2, 3], [2, 2, 5], [2, 2, 5], [2, 2, 4]],
    },
    // boat
    Row {
        seed: 0xb0a5802d,
        chance: 4294967,
        orient: Orientation::Random,
        on: [0x00000000, 0x00000001, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000],
        variant_cnt: 4,
        sizes: [[3, 2, 1], [2, 4, 3], [2, 4, 5], [2, 3, 2], [0, 0, 0], [0, 0, 0], [0, 0, 0]],
    },
    // car
    Row {
        seed: 0x0ca63010,
        chance: 12884902,
        orient: Orientation::AlongTransport,
        on: [0x00000000, 0x0001e800, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000],
        variant_cnt: 6,
        sizes: [[1, 3, 1], [1, 3, 1], [1, 3, 1], [1, 3, 1], [1, 3, 1], [1, 3, 1], [0, 0, 0]],
    },
    // train
    Row {
        seed: 0x7ba5802d,
        chance: 6442451,
        orient: Orientation::AlongTransport,
        on: [0x00000000, 0x007c0000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000],
        variant_cnt: 4,
        sizes: [[1, 3, 2], [1, 3, 2], [1, 3, 2], [1, 3, 2], [0, 0, 0], [0, 0, 0], [0, 0, 0]],
    },
];

/// A model and its pack's colormap, each a slot the catalog fills, and how wide it
/// stands at its base, unturned, in units.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Variant {
    pub model: Slot,
    pub skin: Slot,
    pub footprint: [f64; 2],
}

/// A decor: its id, which is its place in `DECORS` over the decor kind, its row
/// (how the ground generates it and the boxes its variants claim, `Row`) and its
/// variants' models, in the row's order.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Decor {
    pub id: AssetId,
    pub row: &'static Row,
    pub variants: &'static [Variant],
}

/// What a decor thing carries beside where it stands.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct DecorMeta {
    pub variant: u32,
    pub turn: u32,
}

pub const DECORS: [Decor; 4] = [
    // Trees on green and bare land. Bare is the fallback type for untagged land;
    // sports fields are left out as maintained,
    // not natural, ground. Sparse: a hillside with some trees, not a forest wall
    // at 1u spacing.
    Decor {
        id: asset_id(Kind::Decor, 0),
        row: &ROWS[0],
        variants: &[
            Variant {
                model: 3,
                skin: 2,
                footprint: [0.26, 0.26],
            },
            Variant {
                model: 4,
                skin: 2,
                footprint: [0.26, 0.26],
            },
            Variant {
                model: 5,
                skin: 2,
                footprint: [0.26, 0.26],
            },
            Variant {
                model: 6,
                skin: 2,
                footprint: [0.26, 0.26],
            },
            Variant {
                model: 7,
                skin: 2,
                footprint: [0.26, 0.26],
            },
            Variant {
                model: 8,
                skin: 2,
                footprint: [0.26, 0.26],
            },
            Variant {
                model: 9,
                skin: 2,
                footprint: [0.26, 0.26],
            },
        ],
    },
    // Boats on open water: rivers, lakes and the sea near a coast; wetland is
    // too shallow. The sea is the same `water` ground, and boats stand on it
    // near a coast alone: a tile of open sea is left out of the bake and drawn
    // from a coarser one, at whose cells no boat shows (pxl-content
    // `scatter::shows_at`), so the clip levels a boat shows at hold sea only in
    // the tiles a coast crosses. Rivers are a few cells wide, so the same per-cell
    // rate reads far denser than on land.
    Decor {
        id: asset_id(Kind::Decor, 1),
        row: &ROWS[1],
        variants: &[
            Variant {
                model: 11,
                skin: 10,
                footprint: [2.75, 2.37],
            },
            Variant {
                model: 12,
                skin: 10,
                footprint: [1.78, 3.87],
            },
            Variant {
                model: 13,
                skin: 10,
                footprint: [1.78, 3.77],
            },
            Variant {
                model: 14,
                skin: 10,
                footprint: [1.78, 3.37],
            },
        ],
    },
    // Cars on major roads only: neighborhood streets and pedestrian ways are
    // where users build, and a car there reads as in the way. Aligned to the
    // road, since a random heading reads as a crash. Sparse: a car every couple
    // of cells reads as gridlock.
    Decor {
        id: asset_id(Kind::Decor, 2),
        row: &ROWS[2],
        variants: &[
            Variant {
                model: 16,
                skin: 2,
                footprint: [0.97, 2.5],
            },
            Variant {
                model: 17,
                skin: 2,
                footprint: [0.97, 2.5],
            },
            Variant {
                model: 18,
                skin: 2,
                footprint: [0.97, 2.5],
            },
            Variant {
                model: 19,
                skin: 2,
                footprint: [1.0, 2.45],
            },
            Variant {
                model: 20,
                skin: 2,
                footprint: [1.0, 2.45],
            },
            Variant {
                model: 21,
                skin: 2,
                footprint: [0.86, 2.0],
            },
        ],
    },
    // Trains on rail lines the ground shows (a tunnel's is not painted), aligned
    // to the rail, since one lying across it reads as derailed. Very sparse:
    // trains should read as occasional.
    Decor {
        id: asset_id(Kind::Decor, 3),
        row: &ROWS[3],
        variants: &[
            Variant {
                model: 23,
                skin: 22,
                footprint: [1.43, 2.6],
            },
            Variant {
                model: 24,
                skin: 22,
                footprint: [1.32, 2.6],
            },
            Variant {
                model: 25,
                skin: 22,
                footprint: [1.2, 2.4],
            },
            Variant {
                model: 26,
                skin: 22,
                footprint: [1.1, 2.4],
            },
        ],
    },
];
