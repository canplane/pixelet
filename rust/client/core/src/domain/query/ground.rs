// pxl-core/domain/query/ground.rs

//! The ground alone: the elevation a cell is drawn at and the asset of its face, read off
//! the clip levels by the same reading of a cell the GPU uses (pxl-engine
//! `clipmap::ground`). Where the cell is the wall at the service area's
//! edge (pxl-spec `area::is_wall`), the face is the wall's.
//!
//! The support (`support.rs`) uses it as the place a body starts looking for
//! what it stands on, and nothing outside the query reads it. What a cell
//! holds, including a cave, a way, a bridge or what is placed, is the world's
//! answer (`World::asset_of`), never the ground's, and the top of all of it
//! is the surface (pxl-engine `support::surface`).

use crate::domain::layer::Base as _;
use crate::domain::layer::terrain::tile::IndexedTerrainTile;
use pxl_engine::clipmap::Lookup;
use pxl_spec::ground::GroundId;
use pxl_spec::space::coord::world::SEA_LEVEL;
use pxl_spec::space::coord::zoom::{Zoom, units};
use pxl_spec::space::layer::area::Shard;

use super::change;
use super::world::World;
use crate::domain::layer::Answer;
use crate::domain::layer::terrain::clipmap::clip_read;
use pxl_spec::asset::cube::Sentinel;

/// The ground in a cell: the elevation it is drawn at, in units, and the asset of its face.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) struct Ground {
    pub ele_u: f64,
    pub asset_id: GroundId,
}

impl World {
    /// The ground of the cell `c` at `cell_zoom`. Past the service area it
    /// is the Earth's, at sea level. None where the cell has no ground.
    pub(super) fn ground_of(&self, cell_zoom: Zoom, c: [i32; 2]) -> Answer<Option<Ground>> {
        let shard = Shard::UNKNOWN.at(&clip_read(), (cell_zoom, c));
        if shard.past() {
            return Answer::Exact(Some(Ground {
                ele_u: f64::from(SEA_LEVEL),
                asset_id: Sentinel::Unknown as u8,
            }));
        }
        let side = units(cell_zoom);
        let middle = c.map(|v| (f64::from(v) + 0.5) * side);
        let line = IndexedTerrainTile::tile_cache().cursor((cell_zoom, c), cell_zoom);
        let ground = IndexedTerrainTile::tile_cache().ground(&line, Lookup::NONE, (cell_zoom, c));
        change::report_read(
            middle,
            middle,
            [cell_zoom; 2],
            matches!(ground, Answer::Exact(_)),
        );
        ground.map(|cell| {
            cell.is_grounded().then(|| Ground {
                ele_u: f64::from(cell.ele_built_cells) * units(cell_zoom),
                asset_id: cell.asset_id as GroundId,
            })
        })
    }
}
