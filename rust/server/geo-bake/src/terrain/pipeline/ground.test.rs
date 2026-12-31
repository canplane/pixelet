// pxl-geo-bake/terrain/pipeline/ground.test.rs

use super::*;
use crate::terrain::pipeline::feature::Rank;

/// Column 10 of a way 3 cells wide ending on a cell edge at y 20.
fn painted(cut: [bool; 2]) -> Vec<i64> {
    let mut cells = vec![0 as GroundId; TILE_AREA];
    render_linear_feat(&[[10.5, 10.0], [10.5, 20.0]], 1, &mut cells, 3.0, cut, None);
    (0..SPAN).filter(|&y| cells[cell_idx(10, y)] == 1).collect()
}

#[test]
fn flag_cut_way_ends() {
    assert_eq!(painted([false, true]).last(), Some(&19));
    assert!(*painted([false, false]).last().unwrap() > 19);
}

/// An area of the source whose whole is `way_area`, clipped to `at`.
fn area(at: [f64; 4], way_area: f64, asset_id: GroundId, layer: Layer, id: &str) -> Feature {
    let [x0, y0, x1, y1] = at;
    Feature {
        points: vec![[x0, y0], [x1, y0], [x1, y1], [x0, y1]],
        holes: Vec::new(),
        closed: true,
        width: 0.0,
        cut: [false; 2],
        cell: asset_id,
        ele_built: None,
        rank: Rank::by_area(layer, way_area, "", id),
    }
}

fn way(y: f64, width: f64, asset_id: GroundId, id: &str) -> Feature {
    Feature {
        points: vec![[10.0, y], [90.0, y]],
        holes: Vec::new(),
        closed: false,
        width,
        cut: [false; 2],
        cell: asset_id,
        ele_built: None,
        rank: Rank::new(Layer::Road, 100, "", id),
    }
}

fn at(g: &GroundCells, x: i64, y: i64) -> GroundId {
    g[cell_idx(x, y)]
}

#[test]
fn sea_from_coast() {
    let feats = [
        area(
            [0.0, 0.0, 100.0, 100.0],
            10_000.0,
            Ground::Water as GroundId,
            Layer::Landcover,
            "pond",
        ),
        area(
            [40.0, 40.0, 60.0, 60.0],
            400.0,
            Ground::Grass as GroundId,
            Layer::Landcover,
            "grass",
        ),
    ];
    let shore = Coast::Shore(vec![(
        vec![[0.0, 0.0], [200.0, 0.0], [200.0, 200.0], [0.0, 200.0]],
        Vec::new(),
    )]);
    for coast in [Coast::Land, shore] {
        let (g, _) = bake_ground(&feats, &coast);
        assert_eq!(at(&g, 50, 50), Ground::Grass as GroundId);
        assert_eq!(at(&g, 10, 10), Ground::Water as GroundId);
    }
}

#[test]
fn src_rank_per_tile() {
    // A pond's sliver on this tile is smaller than the grass over it; the pond's whole is not.
    let feats = [
        area(
            [0.0, 0.0, 10.0, 100.0],
            10_000.0,
            Ground::Water as GroundId,
            Layer::Landcover,
            "pond",
        ),
        area(
            [0.0, 40.0, 30.0, 60.0],
            1_200.0,
            Ground::Grass as GroundId,
            Layer::Landcover,
            "grass",
        ),
    ];
    assert_eq!(
        at(&bake_ground(&feats, &Coast::Land).0, 5, 50),
        Ground::Grass as GroundId
    );
}

#[test]
fn ground_row_order_free() {
    let mut feats = vec![
        area(
            [10.0, 10.0, 30.0, 30.0],
            400.0,
            Ground::Park as GroundId,
            Layer::Landcover,
            "a",
        ),
        area(
            [10.0, 10.0, 30.0, 30.0],
            400.0,
            Ground::Grass as GroundId,
            Layer::Landcover,
            "b",
        ),
        area(
            [20.0, 20.0, 40.0, 40.0],
            400.0,
            Ground::Building as GroundId,
            Layer::Building,
            "c",
        ),
        area(
            [20.0, 20.0, 40.0, 40.0],
            400.0,
            Ground::BuildingMajor as GroundId,
            Layer::Building,
            "d",
        ),
        // Two ways of one rank over one cell: which shows is no row's choice.
        way(70.0, 4.0, Ground::ResidentialRoad as GroundId, "south"),
        way(71.0, 4.0, Ground::Secondary as GroundId, "north"),
    ];
    let bake = |fs: &[Feature]| bake_ground(fs, &Coast::Land);
    let forward = bake(&feats);
    feats.reverse();
    assert_eq!(bake(&feats), forward);
}

/// A cell is built up as what shows there is: a building's where it does, and none where
/// what lies on the ground covers it.
#[test]
fn ele_built_is_what_shows() {
    let mut building = area(
        [20.0, 20.0, 40.0, 40.0],
        400.0,
        Ground::Building as GroundId,
        Layer::Building,
        "a",
    );
    building.ele_built = Some(30);
    let runway = area(
        [30.0, 20.0, 40.0, 40.0],
        200.0,
        Ground::Aeroway as GroundId,
        Layer::Aeroway,
        "b",
    );
    let (_, ele_built) = bake_ground(&[runway, building], &Coast::Land);
    let at = |x| ele_built[cell_idx(x, 30)];
    assert_eq!([at(10), at(25), at(35)], [None, Some(30), None]);
}
