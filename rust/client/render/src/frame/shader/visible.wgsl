// pxl-render/frame/shader/visible.wgsl

// What a ray takes from the visible voxel the raster kept at its place, for the eye's pixels
// (cast.wgsl) and the light's slots (light.wgsl), each from its own cast's record. The ray
// takes the voxel's cell where it enters the voxel's box through a side the box draws, one some
// ray entered it through (pxl-engine `raster::accepts`). That test is made again here, exactly,
// because a GPU's f32 may part the raster from pxl-engine's test (`cast::entry`,
// `fill_bound`). The ray takes the sky where the samples around it each went on to their
// reach. Any other ray is a hole, listed for the holes' queue (queue.wgsl). Each cast
// counts what its rays took.

/// The holes' count and the count lanes, laid out as pxl-engine `ray::MISS_ARGS_WORDS` lays
/// them: how many holes are listed (`MISS_ARGS_CNT`), then what the rays took
/// (`MISS_ARGS_CNTS`). build.rs checks this struct's size against pxl-engine's.
struct MissCount {
  cnt: atomic<u32>,
  cnts: array<atomic<u32>, CNT_RAY_CNT>,
}

/// Where a ray enters its visible voxel's cell, the axis it enters across, whether it enters
/// within its reach across a face the box draws, and whether it enters on the surface over the
/// cell's ele corners, past the box's planes (pxl-engine `cast::Entry`).
struct Entry {
  t: f32,
  axis: u32,
  enters: bool,
  on_ele: bool,
}

/// Where the ray `aim` enters the cell of the node at `zoom` and `corner`, in the root `roots`
/// counted from the origin's, whose asset word is `asset`. The cell is inset to the share it
/// keeps, and a cell with ele corners is entered where the ray passes under them in its box
/// (pxl-engine `cast::asset_box`, `fill_bound`, `entry`). The ray must enter the box through one
/// of the sides in `faces`, the sides the box draws (pxl-engine `raster::faces`, `ray::face`).
fn visible_cell(aim: Aim, zoom: u32, corner: vec3<u32>, roots: vec3<i32>, asset: u32, faces: u32) -> Entry {
  let dir = ray_dir(aim.dir);
  let og = vec3<u32>(aim.origin) + vec3<u32>(0u, Y_START, Z_START);
  let lo = units(corner, og, roots);
  let hi = far_of(corner, under(zoom), og, roots);
  var box_lo = lo;
  var box_hi = hi;
  if (has_ele_corners(asset)) {
    box_hi = ele_corners_box_hi(lo, hi, ele_corners_of(asset));
  } else {
    let inset = (hi - lo) * (0.5 * (1.0 - fill_side((asset >> FILL_SHIFT) & (EIGHTH_CNT - 1u))));
    box_lo += inset;
    box_hi -= inset;
  }
  let b = span_of(dir, aim.inv, box_lo, box_hi, 0.0, aim.t_max);
  let axis = crossing(dir, b.near, true);
  // The side the ray enters through, numbered as the bits of `faces` are (pxl-engine
  // `ray::face`).
  let face = 2u * axis + select(0u, 1u, dir[axis] > 0.0);
  let t0 = max(0.0, largest(b.near));
  let t1 = min(aim.t_max, smallest(b.far));
  var t = past_origin(b.near[axis]);
  var enters = t1 > t0 && ((faces >> face) & 1u) != 0u;
  var on_ele = false;
  if (has_ele_corners(asset) && enters) {
    let at = under_ele_corners(dir, lo, hi, ele_corners_of(asset), t0, t1);
    enters = at >= 0.0;
    t = select(t, at, at > t0);
    // Across the box's top under the cube's it enters on the surface, as nothing of the surface
    // lies over that top (pxl-engine `cast::Entry`).
    let q = ele_corners_of(asset);
    on_ele = at > t0 || (enters && axis == 2u && dir.z < 0.0 && max(max(q.x, q.y), max(q.z, q.w)) < 4.0);
  }
  return Entry(t, axis, enters, on_ele);
}

/// Whether the sample at word `k` went on to its reach, meeting nothing (pxl-engine
/// `beam::SAMPLE_NONE`).
fn went_on(k: u32) -> bool {
  return beams[k + SAMPLE_NODE + NODE_ZOOM] == SAMPLE_NONE;
}

/// Adds one to count lane `lane` where `on`. The lanes in `args` begin at pxl-engine
/// `count::VOXEL`.
fn add_cnt(on: bool, lane: u32) {
  if (on) {
    atomicAdd(&args.cnts[lane - CNT_VOXEL], 1u);
  }
}

/// Lists pixel or slot `p` as a hole, its column in the low 16 bits and its row in the high.
/// The holes' list lies at word `at` of `beams`, its count first and its entries after it
/// (pxl-engine `ray::holes_at`, `light::holes_at`), with room for `cap`. The entry's place is
/// taken from the count in `args`, and a place past the room is not written.
fn list_hole(at: u32, cap: u32, p: vec2<u32>) {
  let k = atomicAdd(&args.cnt, 1u);
  if (k < cap) {
    beams[at + 1u + k] = p.x | (p.y << 16u);
  }
}
