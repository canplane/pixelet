// pxl-spec/bake/fold.rs

//! One zoom coarser: a parent tile from the tiles under it. A cell holds the four asset
//! ids under it, each child cell's own (`value::own`, the majority's, as
//! Earth Engine's `MODE` pyramiding takes it, so a feature narrower than half a cell rounds
//! away at the zoom that reads it). Elevation is the box average of the samples, which keeps the
//! ground's volume over a cell. What is built is the mean over the children the cell shows
//! (`fold_heights`). A parent's surface is its own bicubic of its own samples. The mean is the
//! surface drawn at the parent's zoom, not a bound on the surfaces under it.

use crate::space::layer::lattice::{GROUND, Grid, TILE_CELLS};
use crate::space::layer::quadrant::{CHILDREN, neighbor_idx};
use xpute_kit::math::scalar::round;

use super::separation::fold_separation;
use super::tile::Occupancy;
use super::tile::terrain::{ELE_LANE, GroundCells, TerrainTile};
use crate::ground::{ELE_PAD, ELE_PADDED_SPAN, TILE_ELE_SPAN, ele_idx};
use crate::space::coord::zoom::Zoom;
use crate::value::{own, section_of};

/// The four asset ids of each parent cell: the own asset id of each child cell
/// under it, `dx + 2·dy`, as the zoom under the parent's reads it.
pub(crate) fn fold_ground(children: [&GroundCells; 4], zoom: Zoom) -> GroundCells {
    let under = GROUND.cell_zoom(zoom) + 1;
    let out = (0..TILE_CELLS * TILE_CELLS)
        .flat_map(|idx| {
            let (q, block) = GROUND.child_cells(idx);
            let cells = children[q];
            block.map(|i| {
                own(
                    u32::from_le_bytes(core::array::from_fn(|k| cells[4 * i as usize + k])),
                    under,
                ) as u8
            })
        })
        .collect::<Vec<_>>();
    out.into()
}

/// The height built on each parent cell, whose four asset ids `cells` holds (`fold_ground`): the
/// mean, rounded half up, of its children of the section it shows (`own`, `value::section_of`), so
/// that a cell of open ground beside a building stands no higher than the ground, and buildings
/// fold to one height whatever their walls.
pub(crate) fn fold_heights(children: [&[u16]; 4], cells: &GroundCells, zoom: Zoom) -> Vec<u16> {
    if children.iter().all(|heights| heights.is_empty()) {
        return Vec::new();
    }
    (0..TILE_CELLS * TILE_CELLS)
        .map(|idx| {
            let (q, block) = GROUND.child_cells(idx);
            let height = |i: u32| children[q].get(i as usize).map_or(0, |&h| u32::from(h));
            let four: [u8; 4] = core::array::from_fn(|k| cells[4 * idx as usize + k]);
            let shown = section_of(own(u32::from_le_bytes(four), GROUND.cell_zoom(zoom)));
            let (sum, cnt) = (four.iter().zip(block))
                .filter(|&(&id, _)| section_of(u32::from(id)) == shown)
                .fold((0, 0), |(sum, cnt), (_, i)| (sum + height(i), cnt + 1));
            ((2 * sum + cnt) / (2 * cnt)) as u16
        })
        .collect()
}

/// The elevation folded: `around[neighbor_idx(qx, qy)]` is the padded grid of
/// the child at (qx, qy), qx, qy in −1..=2. A parent's padding reaches four
/// child samples past the block, so it is read from the neighbors' inner
/// samples. A ring tile not baked yet lends nothing: the block's own
/// children's padding stands in, its edge repeated past it, until the
/// neighbor is baked and this tile folded again.
pub(crate) fn fold_ele(around: [Option<&[i16]>; 16], out: &mut [i16]) {
    let inner = TILE_ELE_SPAN as i64;
    let (pad, padded) = (ELE_PAD as i64, ELE_PADDED_SPAN as usize);
    let read = |qx: i64, qy: i64, mx: i64, my: i64| -> Option<i64> {
        let grid = around[neighbor_idx(qx as i32, qy as i32)]?;
        Some(
            grid[ele_idx(
                (mx - qx * inner + pad) as u32,
                (my - qy * inner + pad) as u32,
            )] as i64,
        )
    };
    let of_block = |mx: i64, my: i64| -> Option<i64> {
        let near = |m: i64| m.clamp(-pad, 2 * inner - 1 + pad);
        let (mx, my) = (near(mx), near(my));
        let q = |m: i64| m.div_euclid(inner).clamp(0, 1);
        read(q(mx), q(my), mx, my)
    };
    // One child sample by its index across the block (−2·pad .. 2·inner + 2·pad).
    let sample = |mx: i64, my: i64| -> i64 {
        let (qx, qy) = (mx.div_euclid(inner), my.div_euclid(inner));
        read(qx, qy, mx, my)
            .or_else(|| of_block(mx, my))
            .unwrap_or(0)
    };
    for sy in 0..padded {
        let iy = sy as i64 - pad;
        for sx in 0..padded {
            let ix = sx as i64 - pad;
            let (mx, my) = (2 * ix, 2 * iy);
            let sum =
                sample(mx, my) + sample(mx + 1, my) + sample(mx, my + 1) + sample(mx + 1, my + 1);
            out[ele_idx(sx as u32, sy as u32)] = round(sum as f64 / 4.0) as i16;
        }
    }
}

/// A parent from the 4×4 tiles around its children; None if any of its own
/// four is missing. A missing ring tile only degrades the padding.
pub fn fold_terrain(around: [Option<&TerrainTile>; 16], zoom: Zoom) -> Option<TerrainTile> {
    let child = |q: usize| around[CHILDREN[q]];
    let children = [child(0)?, child(1)?, child(2)?, child(3)?];
    let mut ele = vec![0i16; ELE_LANE];
    fold_ele(around.map(|t| t.map(|t| &*t.ele)), &mut ele);
    let cells = fold_ground(children.map(|t| &t.cells), zoom);
    let heights = fold_heights(children.map(|t| &*t.heights), &cells, zoom);
    Some(TerrainTile::of(
        ele,
        cells,
        heights,
        fold_separation(around.map(|t| t.map(|t| &t.separation)), zoom),
        Occupancy::of_children(children.map(|t| t.occupancy)),
    ))
}

#[cfg(test)]
#[path = "fold.test.rs"]
mod test;
