// pxl-render/frame/shader/facade.wgsl

// A building's wall, drawn from where a point is on it with no image: a window a cell across and
// a story up, its frame, its glass and the slab between two stories. Each line is averaged over
// the pixel (`coverage`), so far off the wall comes to its own mean and does not shimmer.

// Stories a period of a material's position (`MATERIAL_PERIOD_U`), a whole number so none is cut
// where one ends. A story is about 2.9 m at Seoul's latitude.
const STORY_CNT: f32 = 43.0;
// The width of an opening's frame in units, and the slab's share of a story.
const FRAME_U: f32 = 0.035;
const SLAB: f32 = 0.09;

const FRAME_RGB: vec3f = vec3f(0.05, 0.052, 0.055);
const GLASS_RGB: vec3f = vec3f(0.018, 0.024, 0.028);
const CURTAIN_RGB: vec3f = vec3f(0.32, 0.29, 0.24);
// How much of the glass a drawn curtain takes.
const CURTAIN: f32 = 0.8;
// How much the wall over an opening shades its top, and the height of that shade; and how much
// darker the slab is than the wall.
const SHADE: f32 = 0.45;
const SHADE_Z: f32 = 0.09;
const SLAB_SHADE: f32 = 0.18;
const GLASS_ROUGHNESS: f32 = 0.08;
// The light of a lit room through its window, against the city lights seen from afar, and the
// share of rooms lit.
const ROOM_LIGHT: vec3f = vec3f(1.0, 0.72, 0.42);
const ROOM_LIT: f32 = 0.35;

// The share of the span `w` about `t` that lies in the part [a, b] of a period of one.
fn coverage(t: f32, part: vec2f, w: f32) -> f32 {
  let h = 0.5 * max(w, 1e-4);
  let ends = vec2f(t - h, t + h);
  let sum = floor(ends) * (part.y - part.x) + clamp(fract(ends) - part.x, vec2f(0.0), vec2f(part.y - part.x));
  return clamp((sum.y - sum.x) / (2.0 * h), 0.0, 1.0);
}

struct Facade {
  rgb: vec3f,
  roughness: f32,
  // The share of the pixel that is glass, and the light its rooms give by night.
  glass: f32,
  glow: vec3f,
};

// The wall whose mean over a cell and a story, windows and all, is `mean`: what the glass and the
// frames take from the mean is given back to the wall between them. `windows` is the material's
// (gpu/material.rs `table`).
fn wall_of(mean: vec3f, windows: vec4f, frame_z: f32) -> vec3f {
  let height = windows.z - windows.y;
  let opening = windows.x * height;
  let glass = (windows.x - 3.0 * FRAME_U) * (height - 2.0 * frame_z);
  let panes = mix(GLASS_RGB, CURTAIN_RGB, windows.w * CURTAIN) * (1.0 - SHADE * SHADE_Z / height);
  let rest = mean - FRAME_RGB * (opening - glass) - panes * glass;
  return max(rest, vec3f(0.0)) / (1.0 - opening - SLAB_SHADE * SLAB);
}

// The wall of a building whose color is `mean`, with its windows, at `u` units along it and `z`
// up, where a pixel spans `px` units each way. `side` tells one side of a building from another.
fn facade(mean: vec3f, windows: vec4f, roughness: f32, u: f32, z: f32, px: vec2f, side: u32) -> Facade {
  let stories_per_unit = STORY_CNT / f32(MATERIAL_PERIOD_U);
  let s = z * stories_per_unit;
  let w = vec2f(px.x, px.y * stories_per_unit);
  let frame = vec2f(FRAME_U, FRAME_U * stories_per_unit);
  let opening_x = vec2f(0.5 - 0.5 * windows.x, 0.5 + 0.5 * windows.x);
  let opening_z = windows.yz;
  let opening = coverage(u, opening_x, w.x) * coverage(s, opening_z, w.y);
  // Two sashes side by side.
  let sash = vec2f(opening_x.x + frame.x, 0.5 - 0.5 * frame.x);
  let sashes = coverage(u, sash, w.x) + coverage(u, vec2f(1.0 - sash.y, 1.0 - sash.x), w.x);
  let glass = sashes * coverage(s, vec2f(opening_z.x + frame.y, opening_z.y - frame.y), w.y);
  let slab = coverage(s, vec2f(0.0, SLAB), w.y);
  // One room differs from the next where a pixel is finer than a window, and is the mean past it.
  // A room is its place within the period, the same from wherever the eye stands.
  let near = 1.0 - smoothstep(0.35, 1.1, max(w.x, w.y));
  let period = vec2i(i32(MATERIAL_PERIOD_U), i32(STORY_CNT));
  let room = vec2u((vec2i(floor(vec2f(u, s))) % period + period) % period);
  let curtain = CURTAIN * mix(windows.w, select(0.0, 1.0, lattice_hash(room, 2u * side) < windows.w), near);
  let lit = mix(ROOM_LIT, select(0.0, 1.0, lattice_hash(room, 2u * side + 1u) < ROOM_LIT), near);
  let shaded = 1.0 - SHADE * coverage(s, vec2f(opening_z.y - SHADE_Z, opening_z.y), w.y) / max(opening_z.y - opening_z.x, coverage(s, opening_z, w.y));
  let panes = mix(GLASS_RGB, CURTAIN_RGB, curtain) * shaded;
  let bare = wall_of(mean, windows, frame.y) * (1.0 - opening - SLAB_SHADE * slab);
  let rgb = bare + FRAME_RGB * (opening - glass) + panes * glass;
  return Facade(rgb, mix(roughness, GLASS_ROUGHNESS, glass), glass, ROOM_LIGHT * lit * glass);
}
