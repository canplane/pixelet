// pxl-geo-bake/terrain.test.rs

use super::*;
use crate::terrain::bake::{Surface, assemble};
use pxl_spec::asset::cube::Ground;
use pxl_spec::bake::separation::{self, Separation};
use pxl_spec::bake::tile::Occupancy;
use pxl_spec::bake::tile::terrain::{ELE_LANE, FOLD_LANE};
use pxl_spec::ground::{ELE_PADDED_SPAN, ele_at};
use pxl_spec::space::layer::lattice::TILE_CELLS;

/// A tile whose lines hold `points` points, as one line.
fn tile_of(points: usize) -> TerrainTile {
    let separation = Separation {
        starts: vec![0, points as u32],
        points: vec![[0; 2]; points],
        heights: vec![0; points],
        widths: vec![1],
        asset_ids: vec![0],
        forms: vec![0],
        clearances: vec![0],
        first_zooms: vec![0; points],
    };
    TerrainTile::of(
        vec![0; ELE_LANE],
        vec![0; FOLD_LANE].into(),
        Vec::new(),
        separation,
        Occupancy::LEAF,
    )
}

/// A packet past the cap a client holds one to is not baked, and the refusal
/// says its tile.
#[test]
fn pkt_past_cap_refused() {
    let at = Quadrant::of_key("010332102301230").unwrap();
    let inside = tile_of(1000);
    assert_eq!(
        inside.encode(at).unwrap(),
        terrain::encode(&inside).unwrap()
    );

    let past = tile_of(400_000);
    assert!(
        past.encode(at)
            .unwrap_err()
            .starts_with("010332102301230: ")
    );
}

/// A roof is flat over a slope, a leaf cell over its ground at the least; an approach's cells are
/// built on no more, and over one a deck crosses the building stops at the deck's underside.
#[test]
fn heights_over_slope_and_under_deck() {
    let n = TILE_CELLS as usize;
    let ele: Vec<i16> = (0..ELE_LANE)
        .map(|i| (i % ELE_PADDED_SPAN as usize) as i16)
        .collect();
    let line = |y: f64, form| {
        let mut lines = separation::Builder::default();
        lines.push(
            [([0.0, y], 60, 0), ([512.0, y], 60, 0)],
            24,
            Ground::Primary as u8,
            form,
            0,
        );
        lines
    };
    let bake = |lines: separation::Builder, ele_built| {
        let surface = Surface {
            ele: ele.clone(),
            cells: vec![Ground::Building as u8; n * n].into(),
            ele_built: vec![Some(ele_built); n * n],
        };
        assemble([10, 10], surface, lines.finish())
    };
    let ground = |t: &TerrainTile, x: i32, y: i32| ele_at(|i| i32::from(t.ele[i]), [x, y]);
    let height =
        |t: &TerrainTile, x: i32, y: i32| i32::from(t.heights[y as usize * n + x as usize]);

    let t = bake(line(100.0, separation::Form::Bridge), 90);
    for x in [0, 200, 511] {
        assert_eq!(ground(&t, x, 300) + height(&t, x, 300), 90, "a flat roof");
        let roof = ground(&t, x, 100) + height(&t, x, 100);
        assert!(roof < 60, "{roof} clears the deck at 60");
    }
    let low = bake(line(100.0, separation::Form::Bridge), -50);
    assert_eq!(height(&low, 200, 300), 1);

    let t = bake(line(100.0, separation::Form::Approach), 90);
    assert_eq!(height(&t, 200, 100), 0);
    assert_eq!(t.cells[4 * (100 * n + 200)], Ground::Primary as u8);
}
