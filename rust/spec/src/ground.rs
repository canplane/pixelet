// pxl-spec/ground.rs

//! wgsl-port: the ground's cells as a tile holds them and the rules a cell's ground is read by,
//! which the bake and the client both run: a cell's elevation from the tile's samples
//! (`ele_at`), its four asset ids and its own (`own`), and its elevation in cells of a
//! zoom and as that zoom draws it (`ele_cells`, `ele_drawn`). The ground as a descent asks it is pxl-engine's
//! (`ground.rs` `node`).
//!
//! An asset id and an elevation are stored as a byte and an i16 and read into a word here,
//! since WGSL has no narrower integer.
//!
//! A cell's elevation from the samples (`ele_at`) is exact, in integers, so the CPU and a GPU
//! draw it alike whatever they fuse or reorder.

use crate::share::{FULL, eighths};
use crate::space::coord::zoom::{HEIGHT_BITS, LEAF_CELL_ZOOM, LEAF_ZOOM, UNIT_ZOOM, Zoom};
use crate::space::layer::lattice::TILE_CELLS;

/// The inner elevation samples across one leaf tile. A leaf tile is about twice as many
/// meters wide as it has units on a side, and the source's spacing is about 30 m, taken as
/// 32 m.
pub const TILE_ELE_SPAN: u32 = 1 << (UNIT_ZOOM - LEAF_ZOOM + 1 - 5);

/// Two samples of padding give the bicubic a 4×4 kernel at every edge texel,
/// and let the ground's elevation 32 cells past the tile be read without the
/// neighboring tile resident.
pub const ELE_PAD: u32 = 2;
pub const ELE_PADDED_SPAN: u32 = TILE_ELE_SPAN + 2 * ELE_PAD;

/// Sample (x, y) of a padded elevation grid, rows from the south.
pub const fn ele_idx(x: u32, y: u32) -> usize {
    (y * ELE_PADDED_SPAN + x) as usize
}

/// The elevation the surface draws at the center of a tile's cell `(x, y)`, in leaf cells, from
/// its padded elevation samples `ele` (`ele_idx`). It is the one producer of a cell's
/// elevation, which the core's fill and the bake both run (pxl-engine fill.rs `elevations`):
/// Catmull-Rom over the 4 × 4 samples around the center, rounded half to even and held to
/// their range, so a bound over the surface is the samples' own.
///
/// It is exact, its bits counted. A sample is an `i16`. A center lies an odd number of
/// `CELL_STEP_CNT`ths of a sample past one (`window`), where each weight is an integer over
/// `1 << WEIGHT_BITS` (`catmull_rom`), under 2^16 in size. A sample times a weight is under
/// 2^31. A row's sum, with its weights' sizes summing under 1.23 · 2^16, is under 2^31.3. A
/// row times a weight, the four summed, is under 2^47.6 and fits an `i64`, whose high word is
/// the elevation's floor and whose low word is the fraction to round. Filling a brick costs, for
/// each cell, 16 products of 32 bits and 4 of 64.
pub fn ele_at(ele: impl Fn(usize) -> i32, [x, y]: [i32; 2]) -> i32 {
    let (x0, mx) = window(x);
    let (y0, my) = window(y);
    let (wx, wy) = (catmull_rom(mx), catmull_rom(my));
    let (mut sum, mut lo, mut hi) = (0i64, i32::MAX, i32::MIN);
    let mut j = 0;
    while j < 4 {
        let py = clamp_idx(y0 + j);
        let mut row = 0i64;
        let mut i = 0;
        while i < 4 {
            let v = ele(ele_idx(clamp_idx(x0 + i), py));
            lo = lo.min(v);
            hi = hi.max(v);
            row += i64::from(v * wx[i as usize]);
            i += 1;
        }
        sum += row * i64::from(wy[j as usize]);
        j += 1;
    }
    let one = 1i64 << (2 * WEIGHT_BITS);
    let (floor, frac) = (sum >> (2 * WEIGHT_BITS), sum & (one - 1));
    let up = 2 * frac > one || 2 * frac == one && floor & 1 == 1;
    ((floor + i64::from(up)) as i32).clamp(lo, hi)
}

/// What a ground cell holds: the asset id of one of the ground's cubes,
/// which fits a byte (`asset/cube.json5`). A cell's word holds four.
pub type GroundId = u8;

/// A cell's word's four asset ids, `dx + 2·dy`.
pub fn asset_ids(word: u32) -> [u32; 4] {
    let m = u32::from(GroundId::MAX);
    [
        word & m,
        word >> GroundId::BITS & m,
        word >> (2 * GroundId::BITS) & m,
        word >> (3 * GroundId::BITS),
    ]
}

/// Four asset ids as a cell's word.
pub fn word([a, b, c, d]: [u32; 4]) -> u32 {
    a | b << GroundId::BITS | c << (2 * GroundId::BITS) | d << (3 * GroundId::BITS)
}

/// The steps of half a cell that an elevation sample spans, since a cell's center lies on a
/// half cell.
pub const CELL_STEP_CNT: i32 = 2 * (TILE_CELLS / TILE_ELE_SPAN) as i32;

/// The bits of a weight's fraction (`catmull_rom`): its denominator is
/// `2 · CELL_STEP_CNT³`.
pub const WEIGHT_BITS: u32 = 1 + 3 * CELL_STEP_CNT.trailing_zeros();

/// The first of the four samples the surface reads along an axis about
/// cell `g`'s center, and how far past the second the center falls, in
/// `CELL_STEP_CNT`ths of a sample, odd: the center `g + ½` lies at
/// `(g + ½) / (CELL_STEP_CNT / 2) + ELE_PAD − ½` samples.
pub fn window(g: i32) -> (i32, i32) {
    let s = 2 * g + 1 + CELL_STEP_CNT * ELE_PAD as i32 - CELL_STEP_CNT / 2;
    (
        (s >> CELL_STEP_CNT.trailing_zeros()) - 1,
        s & (CELL_STEP_CNT - 1),
    )
}

/// A sample index on the padded grid: past its edge, the edge sample stands.
pub fn clamp_idx(i: i32) -> u32 {
    i.clamp(0, ELE_PADDED_SPAN as i32 - 1) as u32
}

/// Catmull-Rom's four weights at `m / CELL_STEP_CNT` past the second sample,
/// each times `1 << WEIGHT_BITS`, an integer: `−½t³ + t² − ½t`,
/// `1½t³ − 2½t² + 1`, `−1½t³ + 2t² + ½t` and `½t³ − ½t²` over the
/// denominator.
pub fn catmull_rom(m: i32) -> [i32; 4] {
    let n = CELL_STEP_CNT;
    [
        -m * (n - m) * (n - m),
        3 * m * m * m - 5 * n * m * m + 2 * n * n * n,
        -3 * m * m * m + 4 * n * m * m + n * n * m,
        m * m * (m - n),
    ]
}

const _: () = assert!(
    (CELL_STEP_CNT as u32).is_power_of_two()
        && 2 * CELL_STEP_CNT * CELL_STEP_CNT * CELL_STEP_CNT == 1 << WEIGHT_BITS,
    "a weight's denominator is a power of two"
);
const _: () = assert!(
    2 * WEIGHT_BITS == u32::BITS,
    "an elevation's sum's high word is its floor"
);

/// The value filling more than half of a 2×2 (or 2×2×2) group, `v[dx + 2·dy +
/// 4·dz]`; otherwise the tie child's. The tie corner alternates with the
/// parent cell's zoom, since a fixed corner drifts the map half a coarse cell a step.
pub fn majority<T: Copy + Eq, const N: usize>(v: [T; N], parent: Zoom) -> T {
    let tie = v[if parent & 1 == 1 { 0 } else { N - 1 }];
    let cnt = |x: T| {
        let (mut n, mut k) = (0, 0);
        while k < N {
            n += usize::from(v[k] == x);
            k += 1;
        }
        n
    };
    let mut half: Option<T> = None;
    let mut k = 0;
    while k < N {
        let x = v[k];
        let n = cnt(x);
        if 2 * n > N {
            return x;
        }
        if 2 * n == N {
            match half {
                Some(h) if h != x => return tie,
                _ => half = Some(x),
            }
        }
        k += 1;
    }
    match half {
        Some(h) => h,
        None => tie,
    }
}

/// An elevation in leaf cells as cells of `cell_zoom` (`ele_cells`).
pub fn cells(cell_zoom: Zoom, ele: f32) -> i32 {
    ele_cells(cell_zoom, ele).0
}

/// An elevation in leaf cells as cells of `cell_zoom`, and the share of the top cell it fills,
/// in `share::FULL`'s units. Finer than the leaves, the elevation is shifted and every cell is
/// whole. Coarser, the elevation is the mean in cells: its top is the cell it ends in where it
/// fills an eighth of that cell or more (`share::eighths`), keeping the share filled there,
/// and otherwise the cell under it, whole. So a coarse cell's ground is the volume its mean
/// elevation fills, as a cell of it is drawn where the ground has no ele corners
/// (`ele_corners`): whole under its top, with its top a box of its share's volume.
pub fn ele_cells(cell_zoom: Zoom, ele: f32) -> (i32, u32) {
    let d = cell_zoom as i32 - LEAF_CELL_ZOOM as i32;
    if d >= 0 {
        return ((ele as i32) << d, FULL);
    }
    let q = ele / (1 << -d) as f32;
    let under = libm::floorf(q);
    let part = ((q - under) * FULL as f32) as u32;
    if eighths(part) == 0 {
        (under as i32, FULL)
    } else {
        (under as i32 + 1, part)
    }
}

/// How many cells of `cell_zoom` tall a leaf cell is: one where a cell folds the leaves.
pub fn leaf_cells(cell_zoom: Zoom) -> i32 {
    1 << (cell_zoom as i32 - LEAF_CELL_ZOOM as i32).max(0)
}

/// The elevation, in leaf cells, that the grid draws for one of `ele_cells` cells of
/// `cell_zoom`. Finer than the leaves, it is the leaf cell the top cell lies in, rounded down under sea
/// level as over it, as a cell's index is. Coarser, it is the mean as its cells round it
/// (pxl-render world_rule.wgsl `ele_drawn`).
pub fn ele_drawn(cell_zoom: Zoom, ele_cells: i32) -> i32 {
    let d = cell_zoom as i32 - LEAF_CELL_ZOOM as i32;
    if d >= 0 {
        ele_cells >> d
    } else {
        ele_cells << -d
    }
}

/// The ground's top cell where its elevation is `ele` leaf cells, in cells of `cell_zoom`:
/// the first cell of the ground under the elevation, which a cave may take (`Cell::opens`) and in
/// which a way's bore is lined (pxl-engine `way::way_cell`).
pub fn ele_cell(cell_zoom: Zoom, ele: i32) -> i32 {
    cells(cell_zoom, ele as f32) - leaf_cells(cell_zoom)
}

/// The ground's elevation at the four corners of a column at `cell_zoom`, `dx + 2·dy`, from the
/// ground's own elevations of the column and the eight around it, `ele[dx + 1 + 3·(dy + 1)]` in
/// leaf cells: at each corner, the sum of the four columns that meet there, in quarters of a
/// leaf cell. A column more than a cell of `cell_zoom` above or below the column's own counts as
/// the column's own, so a cliff stays a wall. Finer than the leaves, the columns are the leaves'.
pub fn ele_corner_sums(cell_zoom: Zoom, ele: [i32; 9]) -> [i32; 4] {
    let s = 1 << (LEAF_CELL_ZOOM - cell_zoom.min(LEAF_CELL_ZOOM));
    let own = ele[4];
    let at = |dx: usize, dy: usize| {
        let e = ele[dx + 3 * dy];
        if (e - own).abs() > s { own } else { e }
    };
    let mut sum = [0; 4];
    let mut k = 0;
    while k < 4 {
        let (dx, dy) = (k & 1, k >> 1);
        sum[k] = at(dx, dy) + at(dx + 1, dy) + at(dx, dy + 1) + at(dx + 1, dy + 1);
        k += 1;
    }
    sum
}

/// The quarters of a cell's height over its floor that each of its ele corners is held to
/// (`ele_corners`), so that each fits three bits.
pub const ELE_CORNER_LO: i32 = -2;
pub const ELE_CORNER_HI: i32 = 5;

/// The ground's ele corners in cell `c` at `cell_zoom`, from its column's `sums`
/// (`ele_corner_sums`): at each corner of the cell, `dx + 2·dy`, how many quarters of the cell's
/// height over its floor the surface stands. The surface is bilinear across a column, and finer than the leaves
/// a cell's corners lie on its leaf column's surface. A cell is the ground's whole where every
/// corner is 4 or more, air where none is over 0, and otherwise the part of it under its surface.
/// It is exact, in integers: finer than the leaves, a corner is a leaf column's four weighed in
/// steps of `2^-d`, past which a leaf column whole over or under the cell gives `[4; 4]` or
/// `[0; 4]`, so each sum is under 10 · 4^8.
pub fn ele_corners(cell_zoom: Zoom, c: [i32; 3], sums: [i32; 4]) -> [i32; 4] {
    if cell_zoom <= LEAF_CELL_ZOOM {
        let n = LEAF_CELL_ZOOM - cell_zoom;
        let floor = c[2] << (n + 2);
        return [
            (sums[0] - floor) >> n,
            (sums[1] - floor) >> n,
            (sums[2] - floor) >> n,
            (sums[3] - floor) >> n,
        ];
    }
    let d = cell_zoom - LEAF_CELL_ZOOM;
    let floor = (c[2] >> d) << 2;
    let r = [
        sums[0] - floor,
        sums[1] - floor,
        sums[2] - floor,
        sums[3] - floor,
    ];
    if r[0] >= 4 && r[1] >= 4 && r[2] >= 4 && r[3] >= 4 {
        return [4; 4];
    }
    if r[0] <= 0 && r[1] <= 0 && r[2] <= 0 && r[3] <= 0 {
        return [0; 4];
    }
    let (one, m) = (1 << d, (1 << d) - 1);
    let (x, y, z) = (c[0] & m, c[1] & m, c[2] & m);
    let at = |u: i32, v: i32| {
        let h = (one - u) * (one - v) * r[0]
            + u * (one - v) * r[1]
            + (one - u) * v * r[2]
            + u * v * r[3];
        (h - (z << (d + 2))) >> d
    };
    [at(x, y), at(x + 1, y), at(x, y + 1), at(x + 1, y + 1)]
}

const _: () = assert!(
    LEAF_CELL_ZOOM == UNIT_ZOOM,
    "a span's leaf cell is the world's unit"
);
const _: () = assert!(
    -(1i32 << (HEIGHT_BITS - 1)) == i16::MIN as i32
        && (1i32 << (HEIGHT_BITS - 1)) - 1 == i16::MAX as i32,
    "the world's z, in leaf cells, is i16's range"
);

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn coarse_ele_cells_eighths() {
        // Cells of eight leaf cells.
        let cell_zoom = LEAF_CELL_ZOOM - 3;
        assert_eq!(ele_cells(cell_zoom, 16.0), (2, FULL));
        assert_eq!(ele_cells(cell_zoom, 17.0), (3, FULL / 8));
        assert_eq!(ele_cells(cell_zoom, 23.0), (3, 7 * FULL / 8));
        assert_eq!(ele_cells(cell_zoom, -1.0), (0, 7 * FULL / 8));
        // An eighth of a cell of 64 is 8 leaf cells: under it, nothing.
        assert_eq!(ele_cells(LEAF_CELL_ZOOM - 6, 7.0), (0, FULL));
        assert_eq!(ele_cells(LEAF_CELL_ZOOM - 6, 8.0), (1, FULL / 8));
        // At the leaves, every cell whole.
        assert_eq!(ele_cells(LEAF_CELL_ZOOM, 5.0), (5, FULL));
    }

    /// An elevation drawn past the leaves is the leaf cell its top cell lies in,
    /// rounded down under sea level as over it; under the leaves, the cells
    /// scaled.
    #[test]
    fn ele_drawn_floors() {
        let cell_zoom = LEAF_CELL_ZOOM + 2;
        assert_eq!(ele_drawn(cell_zoom, 8), 2);
        assert_eq!(ele_drawn(cell_zoom, 9), 2);
        assert_eq!(ele_drawn(cell_zoom, -8), -2);
        assert_eq!(ele_drawn(cell_zoom, -9), -3);
        assert_eq!(ele_drawn(cell_zoom, -1), -1);
        assert_eq!(ele_drawn(LEAF_CELL_ZOOM - 3, -5), -40);
    }

    /// A slope of a leaf cell a column rises to a corner a quarter of a cell for each column
    /// over it, and a cliff stays a wall: the column under it counts as the column's own.
    #[test]
    fn ele_corner_sums_follow_the_slope_and_leave_a_cliff() {
        // Rising one leaf cell a column along x.
        let slope = [4, 5, 6, 4, 5, 6, 4, 5, 6];
        assert_eq!(ele_corner_sums(LEAF_CELL_ZOOM, slope), [18, 22, 18, 22]);
        // Its top cell, z = 4, rises from half to whole and past it, and the cell over it
        // takes the rest.
        assert_eq!(
            ele_corners(LEAF_CELL_ZOOM, [0, 0, 4], [18, 22, 18, 22]),
            [2, 6, 2, 6]
        );
        assert_eq!(
            ele_corners(LEAF_CELL_ZOOM, [0, 0, 5], [18, 22, 18, 22]),
            [-2, 2, -2, 2]
        );
        // Ten cells down to the west: those columns count as the column's own.
        let cliff = [-5, 5, 5, -5, 5, 5, -5, 5, 5];
        assert_eq!(ele_corner_sums(LEAF_CELL_ZOOM, cliff), [20, 20, 20, 20]);
        assert_eq!(
            ele_corners(LEAF_CELL_ZOOM, [0, 0, 4], [20, 20, 20, 20]),
            [4; 4]
        );
        // A cell of eight leaf cells counts a cell of eight as near.
        let coarse = [0, 8, 16, 0, 8, 16, 0, 8, 16];
        assert_eq!(
            ele_corner_sums(LEAF_CELL_ZOOM - 3, coarse),
            [16, 48, 16, 48]
        );
        assert_eq!(
            ele_corners(LEAF_CELL_ZOOM - 3, [0, 0, 0], [16, 48, 16, 48]),
            [2, 6, 2, 6]
        );
    }

    /// Finer than the leaves, a cell's corners lie on its leaf column's surface, so two cells
    /// beside each other agree where they meet, and the cells up a column stack.
    #[test]
    fn finer_ele_corners_meet() {
        let zoom = LEAF_CELL_ZOOM + 2;
        let sums = [17, 22, 18, 23];
        for z in 16..20 {
            for x in 0..3 {
                for y in 0..4 {
                    let a = ele_corners(zoom, [x, y, z], sums);
                    let b = ele_corners(zoom, [x + 1, y, z], sums);
                    assert_eq!((a[1], a[3]), (b[0], b[2]), "x {x} y {y} z {z}");
                    let up = ele_corners(zoom, [x, y, z + 1], sums);
                    for k in 0..4 {
                        assert_eq!(a[k].clamp(0, 4) == 4, up[k] >= 0, "x {x} y {y} z {z}");
                    }
                }
            }
        }
        // Wholly over and under the leaf cell, the cells are whole and air.
        assert_eq!(ele_corners(zoom, [0, 0, 8], sums), [4; 4]);
        assert_eq!(ele_corners(zoom, [0, 0, 24], sums), [0; 4]);
    }
}
