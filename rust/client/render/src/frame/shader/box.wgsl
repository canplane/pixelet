// Draws the ghost's box, unfolded from its draw's uniform into a cube's six
// faces.

// The draws' uniforms by slot (word.rs `ghost_box`), read as whole vec4s. Two
// backends lay out a vec3f followed by scalars in a storage array differently,
// and every member after the first slides.
@group(0) @binding(3) var<storage, read> draws: array<vec4f>;

var<private> draw_slot: u32;

fn ghost_box_word(k: u32) -> vec4f { return draws[draw_slot * DRAW_VEC4S + k]; }

struct VertexOut {
  @builtin(position) clip: vec4f,
  @location(0) @interpolate(flat) rgb: vec3f,
  @location(1) @interpolate(flat) material: u32,
  @location(2) material_pos: vec3f,
  @location(3) @interpolate(flat) normal: vec3f,
  @location(4) world_pos: vec3f,
  @location(5) @interpolate(flat) opacity: f32,
  @location(6) transmittance: f32,
  @location(7) scattered: vec3f,
  @location(8) @interpolate(flat) fill: vec3f,
  @location(9) @interpolate(flat) sun: vec3f,
  @location(10) @interpolate(flat) other: vec3f,
};

struct Corner {
  face: u32,
  local: vec3f,
  size: vec3f,
  world: vec3f,
};

// Vertex `k` of the box's 36, two triangles a face wound counter-clockwise seen from outside,
// the faces numbered as paint.wgsl `face_normal` numbers them. The raster's corners
// (`raster_corner`) are the same cube's with the faces the low side first, so a face's number
// there is this one's with its last bit turned.
fn box_corner(k: u32, side: f32, place: vec3f) -> Corner {
  let face = k / 6u;
  let local = raster_corner((face ^ 1u) * 6u + k % 6u) - 0.5;
  let size = vec3f(side);
  return Corner(face, local, size, place + size * (local + 0.5));
}

// Where the box's corner is in its material (`MATERIAL_PERIOD_U`). A unit is `1 << FRAC_W` Q3 steps,
// so a word's low bits are that place whichever lap of the world the corner lies on.
fn box_material_pos() -> vec3f {
  return vec3f(vec3u(ghost_box_q()) & vec3u((MATERIAL_PERIOD_U << FRAC_W) - 1u)) * Q3_STEP + ghost_box_r();
}

// The draw's uniform slot rides on `vertex_index`: a draw's first vertex is
// its slot times the cube's vertices.
@vertex
fn vs(@builtin(vertex_index) v: u32) -> VertexOut {
  draw_slot = v / BOX_VERTEX_CNT;
  let c = box_corner(v % BOX_VERTEX_CNT, ghost_box_side(), from_eye(ghost_box_q(), ghost_box_r()));
  var o: VertexOut;
  o.clip = jittered(frame_view_proj() * vec4f(c.world, 1.0));
  let local = c.local;
  let size = c.size;
  let normal = face_normal(c.face);
  o.rgb = srgb_to_linear(unpack4x8unorm(ghost_box_rgb()).xyz);
  o.material = ghost_box_material();
  o.normal = normal;
  o.opacity = ghost_box_opacity();
  o.world_pos = c.world;
  let seen = seen_from_eye(c.world);
  o.transmittance = seen.transmittance;
  o.scattered = seen.scattered;
  let l = light_of(c.world);
  o.sun = l.sun;
  o.other = l.other;
  o.fill = l.fill;
  o.material_pos = box_material_pos() + size * (local + 0.5);
  return o;
}

@fragment
fn fs(i: VertexOut) -> @location(0) vec4f {
  let s = Surface(i.rgb, i.material, i.normal, i.world_pos, i.material_pos, dpdx(i.material_pos), dpdy(i.material_pos), 1.0);
  return vec4f(tone(paint(s, Air(i.transmittance, i.scattered), Light(i.sun, i.other, i.fill))), i.opacity);
}
