// pxl-engine/ground.rs

//! wgsl-port: the ground at a cell, the one rule by which a node's ground is
//! answered (`node`) before what overwrites it. A cell's asset id and elevation come from
//! the clip level that draws it (`clipmap::ground`), by the ground's rules for a cell (pxl-spec
//! ground.rs). Its cells go by depth, with a cave's air where a cave may take them, by its
//! content's strata and caves (`Resident::Content`).

use crate::answer::{
    BOX_BITS, BOX_NONE, BOX_STEPS, BOX_WHOLE, In, Kind, PackedBox, bound_of, bound_word, box_word,
};
use crate::answer::{ele_corner_eighths, ele_corner_word};
use crate::content::Content;
use pxl_spec::asset::cube::Sentinel;
use pxl_spec::ground;
use pxl_spec::ground::{cells, ele_cell, ele_cells, ele_drawn, leaf_cells};
use pxl_spec::share::{EIGHTH_CNT, FULL};
use pxl_spec::space::coord::world::SEA_LEVEL;
use pxl_spec::space::coord::zoom::{
    HEIGHT_BITS, LEAF_CELL_ZOOM, MIN_ZOOM, SHARD_ZOOM, Zoom, z_start,
};
use pxl_spec::space::layer::area::{Area, Shard};
use pxl_spec::value;

/// What the clip levels bound under a node, each source on its own: the elevations drawn,
/// lowest and highest, and the leaf cells the ways fill, lowest and past the highest
/// (`clipmap::BOUND_WORDS`, `fill::mip`).
pub type Extent = [[i32; 2]; 2];

/// An extent as its two bound words.
pub(crate) fn extent_word(b: Extent) -> [i32; 2] {
    [bound_word(b[0]), bound_word(b[1])]
}

/// The bounds that `extent_word` packed.
pub fn extent_of(w: [i32; 2]) -> Extent {
    [bound_of(w[0]), bound_of(w[1])]
}

/// Two bounds joined, each source's on its own.
pub fn joined(a: Extent, b: Extent) -> Extent {
    [
        [a[0][0].min(b[0][0]), a[0][1].max(b[0][1])],
        [a[1][0].min(b[1][0]), a[1][1].max(b[1][1])],
    ]
}

/// The top of the bedrock under ground `ele` leaf cells high, in cells of `cell_zoom`, as
/// `C` lays it (`Content::bedrock`).
pub fn rock<C: Content>(cell_zoom: Zoom, ele: i32) -> i32 {
    cells(cell_zoom, C::bedrock(ele) as f32)
}

/// Where the ground may fill the node `(zoom, c)` along z, at the zooms from `far` to `near`
/// that a reader asks within it, where the elevations under it at those zooms lie between `lo` and
/// `hi` leaf cells (`node`'s relief, all those zooms joined), in leaf cells by the ground's
/// one rule (`cells`, `Cell::opens`). Coarser than a shard, the node may also hold the Earth
/// past the service area, whose elevation is sea level.
///
/// The slab's top lies a cell past the highest elevation any of those zooms draws `hi` at, a
/// leaf cell finer than the leaves, since a coarser zoom's cell may round past a finer zoom's
/// and a surface stands under three quarters of a cell over its columns (pxl-spec
/// `ground::ele_corner_sums`). Its bottom is the world's bottom: a node
/// a cave takes all of is split, and its cells say so (`node`). It is empty where no zoom is
/// asked within the node.
///
/// What fills the node is the part of it inside the slab (`meets`). The node's bottom and top
/// are whole cells of every zoom finer than it, an even number of each, and `cells` ends an
/// elevation at the cell it fills an eighth of or more (`ele_cells`). So a zoom's elevation is at
/// most the bottom exactly when the ground lies under an eighth of that zoom's cell over it, and the
/// finest zoom decides it for all of them. A top kept short of whole still lies in the slab
/// whole, which only splits more.
pub fn slab(zoom: Zoom, [_, hi]: [i32; 2], [far, near]: [Zoom; 2]) -> [i32; 2] {
    let hi = if zoom < SHARD_ZOOM && hi < SEA_LEVEL {
        SEA_LEVEL
    } else {
        hi
    };
    let mut over = EMPTY[1];
    let mut z = coarsest(zoom, far);
    while z <= near {
        let ele = ele_drawn(z, cells(z, hi as f32) + leaf_cells(z));
        over = if ele > over { ele } else { over };
        z += 1;
    }
    [UNBOUNDED[0], over]
}

/// The coarsest zoom asked under a node at `zoom` that is coarser than asked, where `far` is
/// the coarsest any ray asks within it. It is never the node's own zoom, since the node is
/// coarser than asked, so it is no coarser than its children's. Every source's bound over a
/// node is read from this zoom to the finest asked.
pub fn coarsest(zoom: Zoom, far: Zoom) -> Zoom {
    if far > zoom + 1 { far } else { zoom + 1 }
}

/// A leaf cell's index at the world's floor, under sea level.
pub const SEA_CELL: i32 = 1 << (HEIGHT_BITS - 1);

/// Whether the leaf cells `[lo, hi)` along z meet the node `(zoom, z)`, read down to `near`.
/// Finer than the leaves, a leaf cell is cut 2^e a side, so every height is a whole count of
/// cells.
pub fn meets([lo, hi]: [i32; 2], (zoom, z): (Zoom, i32), near: Zoom) -> bool {
    let e = near.max(LEAF_CELL_ZOOM) - LEAF_CELL_ZOOM;
    let s = LEAF_CELL_ZOOM + e - zoom;
    let first = ((z + z_start(zoom)) << s) - (SEA_CELL << e);
    first < hi << e && first + (1 << s) > lo << e
}

/// A bound over every elevation a cell holds, the whole range of an i16. It is a relief: the
/// lowest and highest elevations, both included. It is not a span of what may fill along z,
/// which is half-open (`slab`) and is another fact in another unit.
pub const UNBOUNDED: [i32; 2] = [i16::MIN as i32, i16::MAX as i32];

/// The bound of no ground, lowest over highest: what joins as nothing.
pub const EMPTY: [i32; 2] = [i16::MAX as i32, i16::MIN as i32];

/// The ground resident where a node reads it: the clip levels, as the CPU
/// read them back or a GPU filled them, read the one way (`clipmap::ground`,
/// `clipmap::bound_over`).
pub trait Resident: Area {
    /// The content whose rules its ground follows: its caves and its strata.
    type Content: Content;
    /// Where it holds a node's cells (pxl-engine `clipmap::Lookup`). The ground carries a
    /// place from a node to the nodes under it and hands it back, and reads nothing of it.
    type Place: Copy;
    /// The place of no cells: past the area, where nothing is read.
    const NOWHERE: Self::Place;
    /// The lowest and highest that the ground's cells reach over the node `node`, and the ways'
    /// over them, kept apart (`Extent`), read from the finest held tile over every zoom from
    /// `cell_range`'s coarsest to its finest (`clipmap::bound_over`). Where no brick it reads is
    /// held, the bounds are no tighter than the elevations' whole range (`UNBOUNDED`), which only
    /// splits more, and a reader that says what its answer is read from returns that too for a
    /// node bounded through a stand-in (`clipmap::stood_in`); where no tile over the node is held, it returns false. `place` is where the
    /// cells at `cell_range`'s finest zoom of a node over it were found, or `NOWHERE`, and becomes
    /// where the node's own are found (`clipmap::step`).
    fn relief(
        &mut self,
        place: &mut Self::Place,
        cell_range: [Zoom; 2],
        node: (Zoom, [i32; 3]),
    ) -> (Extent, bool);
    /// The ground of the cell `c` at `zoom` from the clip levels (`clipmap::ground`), or the
    /// wall where it is the wall (`area::is_wall`, read from `shard`, what is known of the area
    /// there). Its cell is taken where `place` found the zoom's cells (`relief`), or found anew
    /// where `place` is `NOWHERE`. None where a cell beside it that its surface reads is held
    /// by no clip level (`clipmap::Beside`): the cell is the lack.
    fn cell(&mut self, shard: Shard, place: Self::Place, zoom: Zoom, c: [i32; 3]) -> Option<Cell>;
}

/// What the ground answers of a node (`node`): its kind, and a cell's
/// asset and the share of it the caves take.
pub type Answer = In<[u32; 2]>;

/// The ground's answer for a node: the one way a descent asks the ground. `is_cell` says
/// whether the node is asked at its own zoom. The caves are asked of the node itself only
/// where they may take it (`Content::hollow`, a share), and the strata are the content `H`'s
/// (`Cell::asset`). Past the service area the answer is the Earth's. Otherwise the node's own
/// bound comes first, from each zoom's tile its cells are read from (`Resident::relief`). At
/// its own zoom, the node is air above the ground, and otherwise its ground's asset
/// (`Cell::asset`) with the share the caves take. A coarser node no part of which lies where the
/// ground may fill at the zooms asked (`slab`, `meets`) is a cube of air its size, and
/// otherwise it is split. Where no tile over it is held, a node at its own zoom is the lack,
/// and a coarser node is split, since it is not known to be empty.
///
/// `shard` is what is known of the area at the node, known at a shard or finer; it is the
/// asker's, which asks it once at its entry (`Shard::at`). `place` is where the cells of a
/// node over it were held (`Resident::relief`), or `NOWHERE` where none were, and becomes the
/// node's: where a cell's ground was read, at which the ways written over it are read
/// (pxl-engine `world::node`), and `NOWHERE` past the area, where nothing is read. With the
/// answer it returns the ground the cell was read from, `Cell::NONE` for a coarser node, and
/// the ways' bound read with the ground's own (`Resident::relief`), `EMPTY` where none was.
pub fn node<H: Resident>(
    resident: &mut H,
    shard: Shard,
    place: &mut H::Place,
    (zoom, c): (Zoom, [i32; 3]),
    [far, near]: [Zoom; 2],
    is_cell: bool,
) -> (Answer, Cell, [i32; 2]) {
    let void = In {
        kind: Kind::Cell,
        asset: [Sentinel::Void as u32, 0],
    };
    // A split whose span no bound tells may hold anything anywhere in it.
    let split = In {
        kind: Kind::Split,
        asset: BOX_WHOLE,
    };
    let lacks = In {
        kind: Kind::Lack,
        asset: [Sentinel::Void as u32, 0],
    };
    // Past the area: a cell's own Earth, or a node's where it lies all above sea level, which
    // no shard does, since a shard spans the world's height around sea level. No node of a
    // shard's size or finer straddles the area's edge.
    if shard.past() {
        let earth = H::Content::earth(c[2]);
        let answer = if is_cell {
            In {
                kind: Kind::Cell,
                asset: [earth, 0],
            }
        } else if earth == Sentinel::Void as u32 && zoom > SHARD_ZOOM {
            void
        } else {
            split
        };
        *place = H::NOWHERE;
        return (answer, Cell::NONE, EMPTY);
    }
    // A node coarser than any tile lies in no one tile's index, so it is split.
    if zoom < MIN_ZOOM {
        return (split, Cell::NONE, EMPTY);
    }
    // A cell's ground is its zoom's. A coarser node's is that of every zoom asked within it,
    // from the coarsest to `near`. Each zoom's cells come from its own tile, whose elevation,
    // its own samples' bicubic, no other zoom's bounds bound from above or below, so the bound
    // is all of them joined, read once a clip level (`Resident::relief`).
    let first = coarsest(zoom, far);
    let cells = if is_cell {
        [zoom, zoom]
    } else {
        [if first > near { near } else { first }, near]
    };
    let ([relief, ways], ok) = resident.relief(place, cells, (zoom, c));
    // Not held at a zoom asked: a cell is the lack. A coarser node is not known to be empty, so
    // it is split, and a ray stops only at a cell it meets that is not held.
    if !ok {
        return (if is_cell { lacks } else { split }, Cell::NONE, EMPTY);
    }
    if is_cell {
        let Some(cell) = resident.cell(shard, *place, zoom, c) else {
            return (lacks, Cell::NONE, EMPTY);
        };
        // The caves' share where they may take the cell, beside its asset:
        // the cell is void where they take it all.
        let ground = cell.asset::<H::Content>(zoom, c);
        let cave = if ground != Sentinel::Void as u32 && cell.opens::<H::Content>(zoom, c[2]) {
            H::Content::hollow((zoom, c))
        } else {
            0
        };
        let asset = if cave >= FULL {
            Sentinel::Void as u32
        } else {
            ground
        };
        return (
            In {
                kind: Kind::Cell,
                asset: [asset, cave],
            },
            cell,
            ways,
        );
    }
    // Void where none of the node lies where the ground may fill, or else a split with its box,
    // the span along z the ground may fill, in the node's steps. A node a cave takes all of
    // still splits, and its cells say so.
    let s = slab(zoom, relief, [far, near]);
    let answer = if meets(s, (zoom, c[2]), near) {
        In {
            kind: Kind::Split,
            asset: box_along_z(s, (zoom, c[2])),
        }
    } else {
        void
    };
    (answer, Cell::NONE, ways)
}

/// A cell's ground: its asset id (`Sentinel::Unknown` for the service
/// area's wall), the ground's own elevation in leaf cells, the elevation it is drawn at, with what
/// is built on it, in cells of its zoom and the share of its top cell that fills (`ele_cells`),
/// the four asset ids its fold took (`asset_ids`, `dx + 2·dy`), and its column's ele corner
/// sums (pxl-spec `ground::ele_corner_sums`) where nothing is built on it and it is no wall.
/// Under a surface, a cell is whole, air, or the part of its cube under it (`ele_corners`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Cell {
    pub asset_id: u32,
    pub ele: i32,
    pub ele_built_cells: i32,
    pub part: u32,
    pub fold: [u32; 4],
    /// Its column's `ground::ele_corner_sums`, where its ground has a surface: where nothing is
    /// built on it and it is no wall.
    pub ele_corner_sums: Option<[i32; 4]>,
}

impl Cell {
    /// No ground: void at sea level, as a cell no tile is read for.
    pub const NONE: Cell = Cell {
        asset_id: Sentinel::Void as u32,
        ele: 0,
        ele_built_cells: 0,
        part: FULL,
        fold: [Sentinel::Void as u32; 4],
        ele_corner_sums: None,
    };

    /// The ele corners of cell `c` at `cell_zoom` over it, where it has a surface (pxl-spec
    /// `ground::ele_corners`).
    pub fn ele_corners(&self, cell_zoom: Zoom, c: [i32; 3]) -> Option<[i32; 4]> {
        self.ele_corner_sums
            .map(|sums| ground::ele_corners(cell_zoom, c, sums))
    }

    /// The share of cell `c` at `cell_zoom` that its ground fills, in `share::FULL`'s units,
    /// where a cell of it fills there (`asset`). Under a surface it is the eighths of the part
    /// under it (`answer::ele_corner_eighths`). Otherwise it is whole under its top cell, and its
    /// part in the top cell (`ele_cells`).
    pub fn cover(&self, cell_zoom: Zoom, c: [i32; 3]) -> u32 {
        match self.ele_corners(cell_zoom, c) {
            Some(t) if ele_corner_word(t) != 0 => ele_corner_eighths(t) * (FULL / EIGHTH_CNT),
            Some(_) => FULL,
            None if c[2] == self.ele_built_cells - 1 => self.part,
            None => FULL,
        }
    }

    /// Whether it has ground at all: an asset id the catalog grounds, or the wall.
    pub fn is_grounded(&self) -> bool {
        self.asset_id == Sentinel::Unknown as u32 || value::is_ground(self.asset_id)
    }

    /// Whether a cave may take cell `z` over it at `cell_zoom`, by the ground's one rule: ground
    /// under the top cell of its lowest elevation, its own or that of the lowest of its ele
    /// corners, so what is built on it and what its surface cuts are left whole, above the bedrock
    /// and off the area's wall, with the elevations and the bedrock rounded to cells as the ground
    /// rounds them. What lies under a top cell kept short of whole is ground, as under a shrunk
    /// box, so a cave does not take the cell under it either.
    pub fn opens<C: Content>(&self, cell_zoom: Zoom, z: i32) -> bool {
        let low = self.ele_corner_sums.map_or(self.ele, |s| {
            self.ele.min(s[0].min(s[1]).min(s[2]).min(s[3]) >> 2)
        });
        let (cells, part) = ele_cells(cell_zoom, low as f32);
        let under = ele_cell(cell_zoom, ele_drawn(cell_zoom, cells)) - (part < FULL) as i32;
        let ele = ele_drawn(cell_zoom, ele_cells(cell_zoom, self.ele as f32).0);
        self.asset_id != Sentinel::Unknown as u32 && z < under && z >= rock::<C>(cell_zoom, ele)
    }

    /// The four asset ids that asset `g` of its ground at `cell_zoom` is drawn by. Where
    /// `g` is the cell's own look at a cell coarser than the leaves', they are the four its fold
    /// took, whose mean it is drawn as, as the cell reads from afar. Otherwise, for a stratum
    /// under it or a leaf's cell, they are `g` four times. A way written over the cell gives its
    /// own asset id four times (`world::node`).
    pub fn four(&self, cell_zoom: Zoom, g: u32) -> [u32; 4] {
        if cell_zoom >= LEAF_CELL_ZOOM || g != self.asset_id {
            [g; 4]
        } else {
            self.fold
        }
    }

    /// The asset in cell `c` over it at `cell_zoom`, before the caves take their share
    /// (`opens`, `Content::hollow`), by `C`'s strata (`Content::by_depth`): the ground's asset id,
    /// which at a coarser cell is its fold's own, as what is placed is its fold's, or
    /// `Sentinel::Void` for air. Under a surface, a cell over which none of its ele corners stands
    /// is air, and a cell short of whole under it is its top cell's.
    pub fn asset<C: Content>(&self, cell_zoom: Zoom, c: [i32; 3]) -> u32 {
        if !self.is_grounded() {
            return Sentinel::Void as u32;
        }
        let ele_cells = cells(cell_zoom, self.ele as f32);
        let z = match self.ele_corners(cell_zoom, c) {
            Some(t) if t.iter().all(|&q| q <= 0) => return Sentinel::Void as u32,
            Some(t) if ele_corner_word(t) != 0 => ele_cells - 1,
            _ => c[2],
        };
        C::by_depth(cell_zoom, self.asset_id, ele_cells, self.ele_built_cells, z)
    }
}

/// The leaf cells `[lo, hi)` along z of the node `(zoom, z)`, as its box: the node's steps
/// along z that they meet, rounded out, with the node whole across. A node finer than a leaf
/// cell is held whole; an empty span, or one the node does not meet, gives `BOX_NONE`.
pub(crate) fn box_along_z([lo, hi]: [i32; 2], (zoom, z): (Zoom, i32)) -> PackedBox {
    if lo >= hi {
        return BOX_NONE;
    }
    if zoom >= LEAF_CELL_ZOOM {
        return BOX_WHOLE;
    }
    // The step of the node a leaf cell `v` lies in, as the node's own
    // steps count it: `v` scaled by `BOX_STEPS` / side, less the node's first.
    let shift = LEAF_CELL_ZOOM - zoom;
    let step = |v: i32| -> i32 {
        let (v, z) = (v + SEA_CELL, z + z_start(zoom));
        if shift >= BOX_BITS {
            (v >> (shift - BOX_BITS)) - (z << BOX_BITS)
        } else {
            (v << (BOX_BITS - shift)) - (z << BOX_BITS)
        }
    };
    // The span's first step and the step past its last, as the node counts them. The end lies
    // past the step that the span's last leaf cell lies in, since a leaf cell a step wide or
    // wider ends on a step's edge of its own.
    let (first, past) = (
        step(lo),
        if shift >= BOX_BITS {
            step(hi - 1) + 1
        } else {
            step(hi)
        },
    );
    // A span the node does not meet is none of its box.
    if past <= 0 || first >= BOX_STEPS as i32 {
        return BOX_NONE;
    }
    let clamp = |e: i32, lo: i32, hi: i32| {
        if e < lo {
            lo
        } else if e > hi {
            hi
        } else {
            e
        }
    };
    let (first, past) = (
        clamp(first, 0, BOX_STEPS as i32 - 1) as u32,
        clamp(past, 1, BOX_STEPS as i32) as u32,
    );
    box_word([0, 0, first], [BOX_STEPS, BOX_STEPS, past])
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::answer::box_of;

    /// A z span becomes the steps of the node it meets, rounded out, the
    /// node whole across; none where the node does not meet it.
    #[test]
    fn z_span_rounded_out() {
        let zoom = LEAF_CELL_ZOOM - 6;
        // The node of side 64 leaf cells over [128, 192), 16 steps a leaf
        // cell: [138, 140) is its steps [160, 192).
        assert_eq!(
            box_of(box_along_z([138, 140], (zoom, 2))),
            ([0, 0, 160], [1024, 1024, 192])
        );
        assert_eq!(
            box_of(box_along_z([100, 300], (zoom, 2))),
            ([0, 0, 0], [1024, 1024, 1024])
        );
        assert_eq!(box_along_z([5, 5], (zoom, 0)), BOX_NONE);
        // A span wholly under or over the node is none of it.
        assert_eq!(box_along_z([0, 128], (zoom, 2)), BOX_NONE);
        assert_eq!(box_along_z([192, 300], (zoom, 2)), BOX_NONE);
        // Under sea level: the node over [-64, 0), the span [-10, -9) its
        // steps [864, 880).
        assert_eq!(
            box_of(box_along_z([-10, -9], (zoom, -1))),
            ([0, 0, 864], [1024, 1024, 880])
        );
        // A root node, with the world's floor at its own: its middle steps hold the span.
        assert_eq!(
            box_of(box_along_z([-5, 7], (0, 0))),
            ([0, 0, 1], [1024, 1024, 3])
        );
        // A node finer than a leaf cell: its steps scale up.
        assert_eq!(
            box_of(box_along_z([3, 4], (LEAF_CELL_ZOOM - 1, 1))),
            ([0, 0, 512], [1024, 1024, 1024])
        );
    }
}
