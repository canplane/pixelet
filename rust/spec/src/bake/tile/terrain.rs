// pxl-spec/bake/tile/terrain.rs

//! A baked terrain tile and its wire: `[samples, ground, heights, occupancy,
//! separation]`.

use xpute_kit::status::error::XputeError;
use xpute_kit::wire::xtp::shape;

use std::borrow::Cow;
use std::collections::TryReserveError;

use super::{Occupancy, Tile, occupancy_of};
use crate::bake::malformed;
use crate::bake::publication::BaseKind;
use crate::bake::separation::{self, Separation};
use crate::procedural::Frame;
use crate::space::coord::zoom::Zoom;
use crate::space::layer::lattice::{GROUND, TILE_CELLS};
use crate::space::layer::quadrant::Quadrant;

/// A tile's lane lengths: one a cell, four asset ids a cell, and its padded samples.
/// A packet's lanes are these sizes and no other (`read_tile`).
pub const GROUND_LANE: usize = (TILE_CELLS * TILE_CELLS) as usize;
pub const FOLD_LANE: usize = 4 * GROUND_LANE;
pub const ELE_LANE: usize = (ELE_PADDED_SPAN * ELE_PADDED_SPAN) as usize;
use crate::asset::cube::Sentinel;
use crate::brick::{
    BRICK, Brick, LINES_BINS_AT, LINES_ENTRIES_AT, WAYS_ACROSS, WAYS_BIN_ACROSS, WAYS_BIN_CNT,
    lines_words, of_idx,
};
use crate::ground;
use crate::ground::{ELE_PADDED_SPAN, GroundId};
use crate::space::coord::world::wrap_idx;
use crate::space::layer::area::Shard;
use crate::value;
use crate::way;
use crate::way::{HDR_WORDS, SEGMENT_WORDS, hdr};

/// The most a packet takes: what a client holds one in and refuses one
/// past, and where a bake refuses a tile.
pub(crate) const PKT_CAP: u32 = 2 << 20;

/// The samples, the asset ids, the heights, the occupancy, the separation.
type Packet = (Vec<i16>, Vec<GroundId>, Vec<u16>, u8, separation::Packet);

/// A tile's ground. In the bake it holds the four asset ids each cell folds,
/// `dx + 2·dy`, as a GPU holds them, a leaf's cell holding its own four; on the wire, one a
/// cell where every cell's four are one; in a client, none but a void tile's
/// (`decode_into`).
pub type GroundCells = Cow<'static, [GroundId]>;

/// How high what is built stands over the ground's own elevation, in leaf cells, one a cell; none
/// at all in a tile nothing is built in, and in a client, whose clip levels' bricks take them from
/// the packet (`cells_and_heights_of`).
pub type Heights = Cow<'static, [u16]>;

/// A tile: one lane for each fact the client cannot make. What the client draws by rule,
/// such as a slab, a bore or a pier, is not here. The bake holds what goes on the wire; a
/// client holds what it reads of a tile as a whole, its lines, and they go when the tile does.
/// A client holds the tile's cells
/// in its clip levels, filled from the samples, and its ways there from the lines (pxl-engine
/// `clipmap`, `fill`), by the bricks those lay them in (`brick`).
#[derive(Clone, Debug, PartialEq)]
pub struct TerrainTile {
    pub cells: GroundCells, // One class a cell, rasterized from the source or folded; a client holds it only for a void tile.
    pub heights: Heights, // What is built, a building's footprint raised to its roof; its fold is the mean over what the cell shows.
    pub separation: Separation, // The ways off the ground: the source's lines, with heights solved offline.
    pub ele: Cow<'static, [i16]>, // The padded samples, a leaf's from the source or folded; a client holds its own in its room.
    pub occupancy: Occupancy, // Which children are tiles; a child that is not one is never asked for.
}

/// How many of a clip level's bricks a tile is cut into, a side and in all.
pub const BRICKS_ACROSS: u32 = TILE_CELLS / BRICK;
const BRICK_CNT: usize = (BRICKS_ACROSS * BRICKS_ACROSS) as usize;

/// A tile's lines by the clip level's bricks they reach: each brick's entries, a bin of the
/// brick and the point its segment starts at, in their points' order and a point's in its
/// bins', as `brick_lines` takes them. They are the tile's, worked out from its ways once
/// (`of`) and read by each brick that lays its lines.
#[derive(Clone, Debug, PartialEq)]
pub struct BrickEntries {
    /// Brick `k`'s entries are `entries[firsts[k]..firsts[k + 1]]`, the bricks row by row.
    firsts: [u32; BRICK_CNT + 1],
    entries: Vec<(u32, u32)>,
}

impl Default for BrickEntries {
    /// A tile with no line's.
    fn default() -> BrickEntries {
        BrickEntries {
            firsts: [0; BRICK_CNT + 1],
            entries: Vec::new(),
        }
    }
}

impl BrickEntries {
    /// Divides `separation`'s segments among the bricks: one walk of the tile's ways
    /// (`Separation::reaches`) counts each brick's entries and a second lays them, in one
    /// vector taken whole, which a heap may refuse. The walk goes by points and, for a
    /// point, by bins row by row, so each brick's entries come in the order they are kept.
    pub fn of(separation: &Separation) -> Result<BrickEntries, TryReserveError> {
        // Each bin a segment's footprint reaches: its brick, then its bin of the brick and
        // the point the segment starts at.
        let walk = |each: &mut dyn FnMut(usize, (u32, u32))| {
            separation.reaches(f64::from(TILE_CELLS), WAYS_ACROSS, |k, d, _, s| {
                let [x, y] = [k as u32 % WAYS_ACROSS, k as u32 / WAYS_ACROSS];
                let brick = y / WAYS_BIN_ACROSS * BRICKS_ACROSS + x / WAYS_BIN_ACROSS;
                let bin = (y % WAYS_BIN_ACROSS) * WAYS_BIN_ACROSS + x % WAYS_BIN_ACROSS;
                each(brick as usize, (bin, separation.starts[d] + s as u32));
            });
        };
        let mut firsts = [0; BRICK_CNT + 1];
        walk(&mut |k, _| firsts[k + 1] += 1);
        for k in 0..BRICK_CNT {
            firsts[k + 1] += firsts[k];
        }
        let cnt = firsts[BRICK_CNT] as usize;
        let mut entries = Vec::new();
        entries.try_reserve_exact(cnt)?;
        entries.resize(cnt, (0, 0));
        let mut next = firsts;
        walk(&mut |k, entry| {
            entries[next[k] as usize] = entry;
            next[k] += 1;
        });
        Ok(BrickEntries { firsts, entries })
    }

    /// The entries of the brick at `place` (in bricks), none for a place outside the tile.
    pub fn at(&self, place: [u32; 2]) -> &[(u32, u32)] {
        if place.iter().any(|&p| p >= BRICKS_ACROSS) {
            return &[];
        }
        let k = (place[1] * BRICKS_ACROSS + place[0]) as usize;
        &self.entries[self.firsts[k] as usize..self.firsts[k + 1] as usize]
    }
}

/// How many segments a brick's entries reach (`BrickEntries::at`), as `brick_lines` lays them.
pub fn segment_cnt(entries: &[(u32, u32)]) -> u32 {
    entries.chunk_by(|a, b| a.1 == b.1).count() as u32
}

/// Lays the lines of a clip level's brick of `tile` into `out` from `entries`, a copy of the
/// brick's entries (`BrickEntries::at`), which it works in: exactly `brick::lines_words` of
/// `entries.len()` entries and the segments they reach long (`segment_cnt`), as its fill asks
/// them (brick.rs `LINES_*`): the tile's header,
/// each bin's first entry, the entries, and the segments the bins reach, each once, in their
/// lines' order.
pub fn brick_lines(
    tile: Quadrant,
    separation: &Separation,
    entries: &mut [(u32, u32)],
    out: &mut [u32],
) {
    let cnt = entries.len();
    let frame = Frame::of(tile);
    out[..HDR_WORDS as usize].copy_from_slice(&hdr(frame.per_m(), &frame.stations()));
    let (mut n, mut last) = (0, None);
    for e in entries.iter_mut() {
        let p = e.1;
        if last != Some(p) {
            let at = LINES_ENTRIES_AT as usize + cnt + n * SEGMENT_WORDS;
            out[at..at + SEGMENT_WORDS].copy_from_slice(
                &separation.segment_words(p as usize, last == Some(p.wrapping_sub(1))),
            );
            (n, last) = (n + 1, Some(p));
        }
        e.1 = (n - 1) as u32;
    }
    // Each bin's entries in its segments' order: its first, and after the last
    // bin's, how many there are.
    entries.sort_unstable();
    let mut first = 0;
    for b in 0..WAYS_BIN_CNT {
        out[(LINES_BINS_AT + b) as usize] = first as u32;
        first += entries[first..].iter().take_while(|e| e.0 == b).count();
    }
    out[(LINES_BINS_AT + WAYS_BIN_CNT) as usize] = first as u32;
    for (k, e) in entries.iter().enumerate() {
        out[LINES_ENTRIES_AT as usize + k] = e.1;
    }
}

/// A clip level's brick as its fill reads it (`brick::Brick`): its cells' zoom,
/// its place in its tile and its first cell (`first_cell`), inside the area; its lines as
/// `brick_lines` lays them; cell `i`'s own asset id from its four (`fold_at`);
/// and cell `c`'s elevation, counted from its first cell, its ring included (`ele_at`).
pub struct TileBrick<'a, L, H> {
    pub cell_zoom: Zoom,
    pub place: [u32; 2],
    pub first: [i32; 2],
    pub lines: &'a [u32],
    pub fold_at: L,
    pub ele_at: H,
}

impl<L: Fn(u32) -> u32, H: Fn([i32; 2]) -> i32> Brick for TileBrick<'_, L, H> {
    fn cell_zoom(&self) -> Zoom {
        self.cell_zoom
    }
    fn place(&self) -> [u32; 2] {
        self.place
    }
    fn first(&self) -> [i32; 2] {
        self.first
    }
    /// Inside the area, with nothing around it past the area: a bake asks which of a tile's
    /// lines any span fills, and no wall cuts its ways.
    fn shard(&self) -> Shard {
        Shard::INSIDE
    }
    fn line(&self, k: u32) -> u32 {
        self.lines.get(k as usize).copied().unwrap_or(0)
    }
    fn own(&self, i: u32) -> u32 {
        value::own((self.fold_at)(i), self.cell_zoom)
    }
    fn ele_at(&self, c: [i32; 2]) -> i32 {
        (self.ele_at)(c)
    }
}

/// Cell `i` of the brick at `place` (in bricks), in its tile's cells.
fn brick_cell(place: [u32; 2], i: u32) -> [u32; 2] {
    let [x, y] = of_idx(i);
    [place[0] * BRICK + x, place[1] * BRICK + y]
}

/// The clip level's brick at `place` (in bricks) of `tile` as its fill reads it, with its
/// lines `lines` (`brick_lines`): its asset ids, four a cell, as a client cuts them
/// (`cells_and_heights_of`), and its elevations from the tile's samples `ele` (`ground::ele_at`), ring
/// included.
fn laid<'a>(
    tile: Quadrant,
    cells: &'a GroundCells,
    ele: &'a [i16],
    place: [u32; 2],
    lines: &'a [u32],
) -> TileBrick<'a, impl Fn(u32) -> u32 + 'a, impl Fn([i32; 2]) -> i32 + 'a> {
    let fold_at = move |i: u32| {
        let at = brick_cell(place, i);
        let c = (at[1] * TILE_CELLS + at[0]) as usize;
        ground::word(four_asset_ids(cells, c).map(u32::from))
    };
    let ele_at = move |c: [i32; 2]| {
        let at = [0, 1].map(|a| (place[a] * BRICK) as i32 + c[a]);
        ground::ele_at(|j| i32::from(ele[j]), at)
    };
    let cell_zoom = GROUND.cell_zoom(tile.zoom);
    TileBrick {
        cell_zoom,
        place,
        first: first_cell(tile, cell_zoom, place),
        lines,
        fold_at,
        ele_at,
    }
}

/// The first cell at `cell_zoom`, its cells' zoom, of the clip level's brick at
/// `place` (in bricks) of `tile`, as the world names it.
pub fn first_cell(tile: Quadrant, cell_zoom: Zoom, place: [u32; 2]) -> [i32; 2] {
    let first = [0, 1].map(|k| tile.at[k] * TILE_CELLS as i32 + (place[k] * BRICK) as i32);
    [wrap_idx(cell_zoom, first[0]), first[1]]
}

/// `terrain` with only the lines it draws at `tile`'s zoom. Each line is read alone, its piers
/// standing as if nothing blocks them, by the rule its bricks' columns are read by, their
/// rings included (`way::column`), so a line no span of which fills a cell there
/// (`way::fills_any`) is none at that zoom and is not stored.
pub fn drawn(tile: Quadrant, terrain: TerrainTile) -> TerrainTile {
    let lines = &terrain.separation;
    let (mut entries, mut words) = (Vec::new(), Vec::new());
    let mut separation = separation::Builder::default();
    for line in lines.iter() {
        let mut one = separation::Builder::default();
        one.push(
            (0..line.points.len()).map(|i| (line.point(i), line.heights[i], line.first_zooms[i])),
            line.width,
            line.asset_id,
            line.form,
            line.clearance,
        );
        let one = one.finish();
        let [lo, hi] = line.bounds();
        let footprint = line.footprint();
        let span = |k: usize| {
            let first = ((lo[k] - footprint) / f64::from(BRICK)).floor().max(0.0) as u32;
            let last = ((hi[k] + footprint) / f64::from(BRICK))
                .floor()
                .min(f64::from(BRICKS_ACROSS - 1)) as u32;
            first..=last
        };
        let by_brick = BrickEntries::of(&one).expect("a bake's heap does not refuse");
        let seen = span(1).any(|qy| {
            span(0).any(|qx| {
                entries.clear();
                entries.extend_from_slice(by_brick.at([qx, qy]));
                let segments = segment_cnt(&entries);
                let cnt = entries.len();
                words.clear();
                words.resize(lines_words(cnt as u32, segments) as usize, 0);
                brick_lines(tile, &one, &mut entries, &mut words);
                let sq = laid(tile, &terrain.cells, &terrain.ele, [qx, qy], &words);
                let ring = -1..=BRICK as i32;
                ring.clone()
                    .any(|y| ring.clone().any(|x| way::column(&sq, [x, y]).n > 0))
            })
        });
        if seen {
            separation.push(
                (0..line.points.len())
                    .map(|i| (line.point(i), line.heights[i], line.first_zooms[i])),
                line.width,
                line.asset_id,
                line.form,
                line.clearance,
            );
        }
    }
    TerrainTile {
        separation: separation.finish(),
        ..terrain
    }
}

// Made on first use: a constant array of zeros would ship in the module's data.
static VOID_CELLS: std::sync::LazyLock<Vec<GroundId>> =
    std::sync::LazyLock::new(|| vec![Sentinel::Void as GroundId; GROUND_LANE]);

impl Tile for TerrainTile {
    const KIND: BaseKind = BaseKind::Terrain;

    fn occupancy(&self) -> Occupancy {
        self.occupancy
    }
}

/// Where the source has nothing at all, as a client holds it: void
/// cells at sea level, which give no surface, so nothing is drawn while
/// the ground is still known and stays asked for, and no child, so none
/// is asked for under it. Its clip levels' bricks are filled from it as a
/// packet's are (`cells`, and samples all zero).
impl Default for TerrainTile {
    fn default() -> TerrainTile {
        TerrainTile {
            cells: Cow::Borrowed(&VOID_CELLS[..]),
            heights: Cow::Borrowed(&[]),
            separation: Separation::default(),
            ele: Cow::Borrowed(&[]),
            occupancy: Occupancy::ZERO,
        }
    }
}

impl TerrainTile {
    /// A leaf as the bake makes it: its padded samples, an asset id a cell, each
    /// its own four, its heights and its separation.
    pub fn leaf(
        ele: Vec<i16>,
        cells: GroundCells,
        heights: Vec<u16>,
        separation: Separation,
    ) -> TerrainTile {
        TerrainTile::of(
            ele,
            expand(&cells).into(),
            heights,
            separation,
            Occupancy::LEAF,
        )
    }

    /// A tile as the bake holds it: these lanes, nothing a client looks up. Heights that are all
    /// zero are none.
    pub fn of(
        ele: Vec<i16>,
        cells: GroundCells,
        heights: Vec<u16>,
        separation: Separation,
        occupancy: Occupancy,
    ) -> TerrainTile {
        let is_built = heights.iter().any(|&h| h != 0);
        TerrainTile {
            cells,
            heights: if is_built { heights } else { Vec::new() }.into(),
            separation,
            ele: ele.into(),
            occupancy,
        }
    }
}

/// Cell `c`'s four asset ids, however a tile holds them: four a cell
/// (`FOLD_LANE`), or one a cell, each its own four.
fn four_asset_ids(cells: &[GroundId], c: usize) -> [GroundId; 4] {
    match cells.len() {
        FOLD_LANE => [
            cells[4 * c],
            cells[4 * c + 1],
            cells[4 * c + 2],
            cells[4 * c + 3],
        ],
        _ => [cells[c]; 4],
    }
}

/// The tile's four asset ids a cell, however it holds them (`four_asset_ids`).
fn expand(cells: &[GroundId]) -> Vec<GroundId> {
    (0..GROUND_LANE)
        .flat_map(|c| four_asset_ids(cells, c))
        .collect()
}

// A tile whose every cell's four asset ids are one, as a leaf's are, goes out with one
// asset id a cell, expanded on decode.
pub fn encode(tile: &TerrainTile) -> Result<Vec<u8>, XputeError> {
    let four = &tile.cells;
    let one: Option<Vec<GroundId>> = four
        .chunks(4)
        .all(|q| q.iter().all(|&l| l == q[0]))
        .then(|| four.chunks(4).map(|q| q[0]).collect());
    let asset_ids: &[GroundId] = one.as_deref().unwrap_or(four);
    shape::encode::<Packet>(
        (
            &tile.ele,
            asset_ids,
            &tile.heights,
            tile.occupancy.bits(),
            tile.separation.pkt(),
        ),
        PKT_CAP,
    )
}

struct Table<'a> {
    ele: &'a [i16],
    cells: &'a [GroundId],
    heights: &'a [u16],
    occupancy: Occupancy,
    separation: separation::Table<'a>,
}

/// Refused unless every lane is a tile's length, or the heights none.
fn read_tile(pkt: &[u8]) -> Result<Table<'_>, XputeError> {
    let (ele, cells, heights, occupancy, separation) = shape::get_deep::<Packet>(pkt)?;
    let occupancy = occupancy_of(occupancy)?;
    let separation = separation::Table::of(separation)?;
    if ele.len() != ELE_LANE
        || (cells.len() != GROUND_LANE && cells.len() != FOLD_LANE)
        || (!heights.is_empty() && heights.len() != GROUND_LANE)
    {
        return Err(malformed());
    }
    Ok(Table {
        ele,
        cells,
        heights,
        occupancy,
        separation,
    })
}

/// A packet's asset ids as it holds them, four a cell (`FOLD_LANE`) or one a
/// cell, each its own four, and its heights, one a cell or none: which a client's clip levels
/// cut their bricks' from.
pub fn cells_and_heights_of(pkt: &[u8]) -> Result<(&[GroundId], &[u16]), XputeError> {
    let Table { cells, heights, .. } = read_tile(pkt)?;
    Ok((cells, heights))
}

/// Decodes a tile as a client holds it: its padded samples straight into `ele`, in
/// the terrain's fixed range, and its lines onto the heap, owned by the tile, as large as the bake's limit
/// on a tile's bytes lets them be (`PKT_CAP`); a heap that refuses them answers for
/// itself. Its cells and heights go to its clip levels (`cells_and_heights_of`).
pub fn decode_into<E: From<XputeError> + From<TryReserveError>>(
    pkt: &[u8],
    ele: &'static mut [i16],
) -> Result<TerrainTile, E> {
    let Table {
        ele: samples,
        occupancy,
        separation,
        ..
    } = read_tile(pkt)?;
    let separation = separation.to_client()?;
    ele.copy_from_slice(samples);
    Ok(TerrainTile {
        cells: Cow::Borrowed(&[]),
        heights: Cow::Borrowed(&[]),
        separation,
        ele: Cow::Borrowed(ele),
        occupancy,
    })
}

// Copied out as the bake holds it, for a tile that outlives its packet.
pub fn decode(pkt: &[u8]) -> Result<TerrainTile, XputeError> {
    let Table {
        ele,
        cells,
        heights,
        occupancy,
        separation,
    } = read_tile(pkt)?;
    let cells = expand(cells);
    Ok(TerrainTile::of(
        ele.to_vec(),
        cells.into(),
        heights.to_vec(),
        separation.to_separation(),
        occupancy,
    ))
}

#[cfg(test)]
#[path = "terrain.test.rs"]
mod test;
