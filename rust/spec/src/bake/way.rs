// pxl-spec/bake/way.rs

//! A way covers the cells along its line by `way.rs`'s rule (`on_way`, `reach2`), on
//! the ground and on a deck alike. An approach's asset id is laid into a leaf's cells
//! (`lay`), so every zoom folds it as the ground's; its embankment or cutting stays a line. What is
//! built keeps clear of both: nothing stands on an approach, nor over the underside of a deck.

use fnv::FnvHashMap;

use super::separation::{Form, Separation};
use crate::asset::cube::{Ground, Sentinel};
use crate::ground::GroundId;
use crate::procedural::Frame;
use crate::space::layer::lattice::TILE_CELLS;
use crate::way::{BRIDGE, occupies};

/// Lays an approach's lines into the asset ids of a leaf at `frame`: each cell a line
/// crosses takes the way's asset id, the highest way's where two cross one. Bedrock and kinds that
/// do not ground are left as they are, as the ground's face takes no way there; an
/// embankment's or a cutting's height stays its line's. A cell so laid is built on no more, and one
/// a deck crosses is built no higher over its ground, `ele` leaf cells high, than the deck's
/// underside (`heights`).
pub fn lay(
    sep: &Separation,
    frame: Frame,
    ele: impl Fn([i32; 2]) -> i32,
    asset_ids: &mut [GroundId],
    heights: &mut [u16],
) {
    let n = i64::from(TILE_CELLS);
    // For each cell, the highest top over it and its `asset_id`.
    let mut laid: FnvHashMap<usize, (i32, u8)> = FnvHashMap::default();
    sep.crossing_grid(frame, [0, 0], [n, n], |x, y, _, o| {
        let col = (y * n + x) as usize;
        if o.form == BRIDGE && heights[col] > 0 {
            let ground = ele([x as i32, y as i32]);
            let room = occupies(&o, ground, frame.per_m()).span[0] - ground;
            heights[col] = heights[col].min(room.max(0) as u16);
        }
        if o.form != u32::from(Form::Approach.byte())
            || asset_ids[col] == Sentinel::Unknown as GroundId
            || u8::try_from(o.asset_id).ok().and_then(Ground::of).is_none()
        {
            return;
        }
        let e = laid.entry(col).or_insert((i32::MIN, o.asset_id as u8));
        if o.top > e.0 {
            *e = (o.top, o.asset_id as u8);
        }
    });
    for (col, (_, asset_id)) in laid {
        (asset_ids[col], heights[col]) = (asset_id, 0);
    }
}
