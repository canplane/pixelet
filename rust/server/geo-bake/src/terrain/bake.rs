// pxl-geo-bake/terrain/bake.rs

//! One tile's source rows baked into its surface, which with its lines is the tile.

use pxl_spec::bake::separation::Separation;
use pxl_spec::bake::tile::terrain::{self, GroundCells, TerrainTile};
use pxl_spec::bake::way::lay;
use pxl_spec::ground::ele_at;
use pxl_spec::procedural::Frame;
use pxl_spec::space::coord::adapter::epsg3857::{self, G3857};
use pxl_spec::space::coord::zoom::LEAF_ZOOM;
use pxl_spec::space::layer::lattice::TILE_CELLS;
use pxl_spec::space::layer::quadrant::Quadrant;

use crate::separation::WayRange;
use crate::terrain::pipeline::feature::{Feature, local};
use crate::terrain::pipeline::ground::{Coast, bake_ground};
use crate::terrain::pipeline::overture::policy::{bases, buildings, ways};
use crate::terrain::repository::{CoastRow, TileSource};
use crate::wkb::wkb_to_geometries;

pub(crate) struct Surface {
    pub ele: Vec<i16>,
    pub cells: GroundCells,
    /// The elevation each cell is built up to, in leaf cells.
    pub ele_built: Vec<Option<i32>>,
}

/// The tile from its surface and lines. A building's height over each of its cells is what is left
/// up to the elevation it is built to, so a roof is flat over any slope, and a leaf cell at the least. Then the
/// approaches' asset ids are laid into the cells and what is built is kept clear of the ways
/// (pxl-spec `bake/way.rs` `lay`), and the lines are cut to those the tile draws (pxl-spec
/// `bake/tile/terrain.rs` `drawn`).
pub(crate) fn assemble(tile: [i32; 2], surface: Surface, separation: Separation) -> TerrainTile {
    let mut asset_ids = surface.cells.into_owned();
    let tile = Quadrant::new(LEAF_ZOOM, tile);
    let ele = |c: [i32; 2]| ele_at(|i| i32::from(surface.ele[i]), c);
    let mut heights: Vec<u16> = (0..TILE_CELLS as i32)
        .flat_map(|y| (0..TILE_CELLS as i32).map(move |x| [x, y]))
        .zip(&surface.ele_built)
        .map(|(c, ele_built)| {
            ele_built.map_or(0, |ele_built| {
                (ele_built - ele(c)).clamp(1, i32::from(i16::MAX) - ele(c).max(0)) as u16
            })
        })
        .collect();
    lay(
        &separation,
        Frame::of(tile),
        ele,
        &mut asset_ids,
        &mut heights,
    );
    terrain::drawn(
        tile,
        TerrainTile::leaf(surface.ele, asset_ids.into(), heights, separation),
    )
}

/// The tile's surface baked from its source; `way_ranges` is the ranges of the tile's ways that
/// its lines draw, which the ground leaves unpainted.
pub(crate) fn bake_surface(
    tile_idx: [i32; 2],
    src: TileSource,
    way_ranges: &[WayRange],
) -> Surface {
    let tile_min = epsg3857::get_tile_bbox(LEAF_ZOOM, tile_idx)[0];
    let mut feats: Vec<Feature> = Vec::new();
    feats.extend(
        src.building_rows
            .iter()
            .flat_map(|row| buildings(row, tile_min)),
    );
    feats.extend(
        src.parts
            .iter()
            .flat_map(|row| ways(row, way_ranges, tile_min)),
    );
    feats.extend(src.base_rows.iter().flat_map(|row| bases(row, tile_min)));

    let (cells, ele_built) = bake_ground(&feats, &coast_of(&src.coast_rows, tile_min));
    Surface {
        ele: src.ele,
        cells,
        ele_built,
    }
}

/// A tile's land against the sea: no coast row is open sea; one whose land
/// covers the tile is dropped, all land.
fn coast_of(rows: &[CoastRow], tile_min: G3857) -> Coast {
    let at = |p: G3857| local(p, tile_min);
    let shore: Vec<_> = rows
        .iter()
        .filter(|row| !row.covers_tile)
        .flat_map(|row| wkb_to_geometries(&row.geom_wkb))
        .filter(|g| !g.points.is_empty())
        .map(|g| {
            (
                g.points.iter().map(|&p| at(p)).collect(),
                g.holes
                    .iter()
                    .map(|ring| ring.iter().map(|&p| at(p)).collect())
                    .collect(),
            )
        })
        .collect();
    match (rows.is_empty(), shore.is_empty()) {
        (true, _) => Coast::Sea,
        (false, true) => Coast::Land,
        (false, false) => Coast::Shore(shore),
    }
}
