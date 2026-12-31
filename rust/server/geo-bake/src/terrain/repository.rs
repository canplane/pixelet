// pxl-geo-bake/terrain/repository.rs

use std::collections::hash_map::Entry;
use std::sync::Arc;

use fnv::FnvHashMap;
use postgres::types::ToSql;
use postgres::{Client, Statement};
use pxl_spec::procedural::Frame;
use pxl_spec::space::coord::adapter::epsg3857::{BBox3857, get_tile_bbox, merc_from_u};
use pxl_spec::space::coord::zoom::LEAF_ZOOM;
use pxl_spec::space::layer::quadrant::Quadrant;

use crate::elevation::Raster;
use crate::segment::Part;
use crate::separation::elevation::{sample_cells, tile_of};
use crate::terrain::pipeline::overture::width::{WIDEST_LINE, carto_u};

// Buildings and roads are not clipped: a bbox clip breaks ring closure.
// Water and coast are clipped.
const OVERTURE_BUILDINGS_SQL: &str = "WITH env AS (
  SELECT ST_MakeEnvelope($1, $2, $3, $4, 3857) AS e
)
SELECT gers_id, class, subtype, ST_Area(geom) AS way_area, ST_AsBinary(geom) AS geom_wkb,
  height, num_floors,
  ST_X(ST_Centroid(geom)) AS x, ST_Y(ST_Centroid(geom)) AS y
FROM overture_buildings, env
WHERE geom && env.e";

const OVERTURE_TRANSPORTATION_SQL: &str = concat!(
    "WITH env AS (
  SELECT ST_MakeEnvelope($1, $2, $3, $4, 3857) AS e
)
SELECT ",
    crate::segment_columns!(),
    "
FROM overture_transportation t, env
WHERE t.geom && env.e"
);

/// How far past a tile what is drawn on it can come from: half the widest line.
pub(crate) const HALF_WIDEST_U: f64 = carto_u(WIDEST_LINE) / 2.0;
const _: () = assert!(
    HALF_WIDEST_U <= pxl_geo_spec::BAKE_READ_DIST,
    "a tile's rows come from past the bakes' read distance"
);

/// A tile's bbox grown by `HALF_WIDEST_U`, the area its rows are read from; what
/// is baked is still the tile's own cells.
pub(crate) fn source_bbox([min, max]: BBox3857) -> BBox3857 {
    let r = merc_from_u(HALF_WIDEST_U);
    [
        [min[0] - r, min[1] - r, min[2]],
        [max[0] + r, max[1] + r, max[2]],
    ]
}

/// Four tables, one row shape; `source` says whose vocabulary a row uses.
/// Land and infrastructure are read only in the classes the policy paints.
const OVERTURE_BASE_SQL: &str = "WITH env AS (
  SELECT ST_MakeEnvelope($1, $2, $3, $4, 3857) AS e
)
SELECT 'land_use' AS source, gers_id, subtype, class, ST_Area(geom) AS way_area, ST_AsBinary(geom) AS geom_wkb FROM overture_base_land_use, env WHERE geom && env.e
UNION ALL
-- Some water rows are country-scale; clip to the tile envelope first. ST_IsEmpty guards && 's bbox-only false positives.
SELECT 'water' AS source, gers_id, subtype, class, way_area, ST_AsBinary(clipped) AS geom_wkb FROM (
  SELECT gers_id, subtype, class, ST_Area(geom) AS way_area, ST_Intersection(geom, env.e) AS clipped FROM overture_base_water, env WHERE geom && env.e
) w WHERE NOT ST_IsEmpty(clipped)
UNION ALL
SELECT 'land' AS source, gers_id, subtype, class, ST_Area(geom) AS way_area, ST_AsBinary(geom) AS geom_wkb FROM overture_base_land, env WHERE geom && env.e AND class = ANY($6)
UNION ALL
SELECT 'infrastructure' AS source, gers_id, subtype, class, ST_Area(geom) AS way_area, ST_AsBinary(geom) AS geom_wkb FROM overture_base_infrastructure, env WHERE geom && env.e AND class = ANY($5)";

/// The tile's land from OSM's land polygons (`infra/geo/coastline`), taken
/// whole: empty means pure ocean, the whole envelope means all land, both dropped.
const COAST_SQL: &str = "WITH env AS (
  SELECT ST_MakeEnvelope($1, $2, $3, $4, 3857) AS e
),
land_union AS (
  SELECT ST_Union(ST_Intersection(geom, env.e)) AS g FROM osm_land_polygons, env
  WHERE geom && env.e
),
land AS (
  SELECT COALESCE(land_union.g, ST_SetSRID('POLYGON EMPTY'::geometry, 3857)) AS g, env.e AS e
  FROM env LEFT JOIN land_union ON true
)
SELECT
  ST_AsBinary(g) AS geom_wkb,
  ST_Covers(g, e) AS covers_tile
FROM land
WHERE NOT ST_IsEmpty(g)";

/// Every statement a tile's bake runs, in the order `prepare` takes them, so
/// the catalog check (`coverage.rs` `Overture`) sees each table they read.
pub const READS: [&str; 4] = [
    OVERTURE_BUILDINGS_SQL,
    OVERTURE_TRANSPORTATION_SQL,
    OVERTURE_BASE_SQL,
    COAST_SQL,
];

pub(crate) struct BuildingRow {
    pub gers_id: String,
    /// The whole source's, before a tile clips it or its parts are split.
    pub way_area: f64,
    pub subtype: Option<String>,
    pub class: Option<String>,
    /// Its height, in meters, and its stories, where the source says them.
    pub height_m: Option<f64>,
    pub story_cnt: Option<i32>,
    /// The ground's elevation at its center, in leaf cells, and the leaf cells a meter there: the
    /// building's own, so every tile it reaches gives it one roof.
    pub ele: i32,
    pub per_m: f32,
    pub geom_wkb: Box<[u8]>,
}

pub(crate) struct BaseRow {
    /// Which table: "land_use", "water", "land" or "infrastructure".
    pub src: String,
    pub gers_id: String,
    /// The whole source's, before a tile clips it or its parts are split.
    pub way_area: f64,
    pub subtype: Option<String>,
    pub class: Option<String>,
    pub geom_wkb: Box<[u8]>,
}

pub(crate) struct CoastRow {
    pub geom_wkb: Box<[u8]>,
    pub covers_tile: bool,
}

pub struct TileSource {
    pub(crate) ele: Vec<i16>,
    pub(crate) building_rows: Vec<BuildingRow>,
    pub parts: Vec<Part>,
    pub(crate) base_rows: Vec<BaseRow>,
    pub(crate) coast_rows: Vec<CoastRow>,
}

/// Prepared once per connection.
pub struct TerrainRepository {
    raster: Arc<Raster>,
    buildings: Statement,
    segments: Statement,
    base: Statement,
    coast: Statement,
}

impl TerrainRepository {
    pub fn prepare(
        client: &mut Client,
        raster: Arc<Raster>,
    ) -> Result<TerrainRepository, postgres::Error> {
        let [buildings, segments, base, coast] = READS.map(|sql| client.prepare(sql));
        Ok(TerrainRepository {
            raster,
            buildings: buildings?,
            segments: segments?,
            base: base?,
            coast: coast?,
        })
    }

    /// A leaf tile's elevation grid.
    pub(crate) fn ele(
        &self,
        client: &mut Client,
        tile: [i32; 2],
    ) -> Result<Vec<i16>, postgres::Error> {
        self.raster.tile_grid(client, tile)
    }

    /// A leaf tile's rows, its infrastructure and land read only in the classes
    /// `infrastructure` and `land` name, the base query's `$5` and `$6`.
    pub(crate) fn fetch_tile_src(
        &self,
        client: &mut Client,
        tile: [i32; 2],
        [infrastructure, land]: [&[&str]; 2],
    ) -> Result<TileSource, String> {
        let refused = |e: postgres::Error| e.to_string();
        let [[minx, miny, _], [maxx, maxy, _]] = source_bbox(get_tile_bbox(LEAF_ZOOM, tile));
        let bbox: [&(dyn ToSql + Sync); 4] = [&minx, &miny, &maxx, &maxy];
        let wkb = |row: &postgres::Row| -> Box<[u8]> { row.get::<_, &[u8]>("geom_wkb").into() };
        // The tile's elevations, and those of the tiles its buildings' centers lie in.
        let mut eles = FnvHashMap::from_iter([(tile, self.ele(client, tile).map_err(refused)?)]);
        let mut building_rows = Vec::new();
        for row in client.query(&self.buildings, &bbox).map_err(refused)? {
            let center = [row.get("x"), row.get("y")];
            let at = tile_of(center);
            if let Entry::Vacant(e) = eles.entry(at) {
                e.insert(self.ele(client, at).map_err(refused)?);
            }
            building_rows.push(BuildingRow {
                gers_id: row.get("gers_id"),
                way_area: row.get("way_area"),
                subtype: row.get("subtype"),
                class: row.get("class"),
                height_m: row.get("height"),
                story_cnt: row.get("num_floors"),
                ele: sample_cells(&eles, &[center])?[0],
                per_m: Frame::of(Quadrant::new(LEAF_ZOOM, at)).per_m(),
                geom_wkb: wkb(&row),
            });
        }
        Ok(TileSource {
            ele: eles.remove(&tile).expect("the tile's own"),
            building_rows,
            parts: client
                .query(&self.segments, &bbox)
                .map_err(refused)?
                .iter()
                .flat_map(Part::of)
                .collect(),
            base_rows: client
                .query(
                    &self.base,
                    &[bbox[0], bbox[1], bbox[2], bbox[3], &infrastructure, &land],
                )
                .map_err(refused)?
                .iter()
                .map(|row| BaseRow {
                    src: row.get("source"),
                    gers_id: row.get("gers_id"),
                    way_area: row.get("way_area"),
                    subtype: row.get("subtype"),
                    class: row.get("class"),
                    geom_wkb: wkb(row),
                })
                .collect(),
            coast_rows: client
                .query(&self.coast, &bbox)
                .map_err(refused)?
                .iter()
                .map(|row| CoastRow {
                    geom_wkb: wkb(row),
                    covers_tile: row.get("covers_tile"),
                })
                .collect(),
        })
    }
}
