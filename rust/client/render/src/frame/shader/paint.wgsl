// pxl-render/frame/shader/paint.wgsl

// How a cell's face is painted, wherever it is drawn from. The ghost's boxes
// (box.wgsl) and the screen's rays (screen_ray.wgsl) both fill a `Surface` and
// call `paint`, so the two cannot paint one face differently. A face has its
// cube's color, varied by its material as its material's tile says, and is lit
// by `shade_metal`. A cell is painted from its own words alone.

// The materials' tiles, a layer each: how the color varies, and the normal and the
// roughness (spec/spec/asset/material.json5).
@group(0) @binding(4) var material_color: texture_2d_array<f32>;
@group(0) @binding(7) var material_surface: texture_2d_array<f32>;
// Two rows a material: its tile, or -1 for none, the units the tile spans, its roughness and its
// metalness; then its windows (gpu/material.rs `table`).
@group(0) @binding(5) var<storage, read> materials: array<vec4f>;
@group(0) @binding(6) var material_sampler: sampler;

// A face's outward normal by its number, which is 2·axis plus one where the
// normal points down the axis, as a ray numbers faces (pxl-engine ray.rs).
fn face_normal(face: u32) -> vec3f {
  let on = vec3f(vec3u(face / 2u) == vec3u(0u, 1u, 2u));
  return select(on, -on, (face & 1u) != 0u);
}

fn srgb_to_linear(c: vec3f) -> vec3f {
  let low = c / 12.92;
  let high = pow((c + 0.055) / 1.055, vec3f(2.4));
  return select(high, low, c <= vec3f(0.04045));
}

// A face as it is painted: its cube's color and its material, its normal, where it is in the
// world from the eye, where it is in its material (`MATERIAL_PERIOD_U`) and how far that moves a
// pixel across and down, and how open it is to the sky there. The openness is the screen's
// ambient occlusion, and its corners' where the caller knows them. The air between the face and
// the eye, and the lights there, are `paint`'s own arguments.
struct Surface {
  rgb: vec3f,
  material: u32,
  normal: vec3f,
  world_pos: vec3f,
  material_pos: vec3f,
  ddx: vec3f,
  ddy: vec3f,
  ao: f32,
};

// A point `p` of a face laid on the face's own plane: a top by X and Y, and a side by its run
// and down its height, as an image runs.
fn face_uv(p: vec3f, normal: vec3f) -> vec2f {
  if (abs(normal.z) > 0.5) {
    return vec2f(p.x, -p.y);
  }
  return select(vec2f(p.x, -p.z), vec2f(p.y, -p.z), abs(normal.x) > 0.5);
}

// The normal a tile's texel gives a face: `t` is how far it leans along the image and up it,
// which are the ways `face_uv` lays the image.
fn leaned(t: vec2f, normal: vec3f) -> vec3f {
  let along = select(vec3f(1.0, 0.0, 0.0), vec3f(0.0, 1.0, 0.0), abs(normal.x) > 0.5);
  let up = select(vec3f(0.0, 0.0, 1.0), vec3f(0.0, 1.0, 0.0), abs(normal.z) > 0.5);
  return normalize(along * t.x + up * t.y + normal * sqrt(max(1.0 - dot(t, t), 0.04)));
}

// A material's tile at a point of a face: how the color varies there, the lean of the normal
// and the roughness.
struct Tap {
  color: vec3f,
  lean: vec2f,
  roughness: f32,
};

// A patch's side in units, a power of two within the period.
const PATCH_U: f32 = 4.0;

// The tile is laid twice, each shifted by its patch of the face, and one runs
// into the next across a patch's edge, so the eye finds no grid in how a tile repeats.
fn tap_of(tile: i32, uv: vec2f, ddx: vec2f, ddy: vec2f, span_u: f32) -> Tap {
  let k = lattice_noise(vec2u(0u), uv * span_u / PATCH_U, MATERIAL_PERIOD_U / u32(PATCH_U) - 1u, 0u) * 8.0;
  let i = floor(k);
  let a = uv + sin(vec2f(3.0, 7.0) * i);
  let b = uv + sin(vec2f(3.0, 7.0) * (i + 1.0));
  let t = smoothstep(0.2, 0.8, fract(k));
  let color = mix(textureSampleGrad(material_color, material_sampler, a, tile, ddx, ddy), textureSampleGrad(material_color, material_sampler, b, tile, ddx, ddy), t);
  let surface = mix(textureSampleGrad(material_surface, material_sampler, a, tile, ddx, ddy), textureSampleGrad(material_surface, material_sampler, b, tile, ddx, ddy), t);
  return Tap(color.rgb * COLOR_RANGE, surface.xy * 2.0 - 1.0, surface.z);
}

fn paint(s: Surface, seen: Air, l: Light) -> vec3f {
  let n = s.normal;
  if (s.material == NO_MATERIAL) {
    return shade(s.rgb, n, s.world_pos, shadow_visibility(s.world_pos, n), s.ao, seen, l);
  }
  let m = materials[2u * s.material];
  let windows = materials[2u * s.material + 1u];
  var rgb = s.rgb;
  var normal = n;
  var roughness = m.z;
  var glow = vec3f(0.0);
  // On a low spec a face takes its material's row and no tile, and a building no windows.
  if (frame_low_spec() < 0.5) {
    let uv = face_uv(s.material_pos, n);
    let ddx = face_uv(s.ddx, n);
    let ddy = face_uv(s.ddy, n);
    if (m.x >= 0.0) {
      let t = tap_of(i32(m.x), uv / m.y, ddx / m.y, ddy / m.y, m.y);
      rgb *= t.color;
      normal = leaned(t.lean, n);
      roughness *= t.roughness;
    }
    if (windows.x > 0.0 && abs(n.z) < 0.5) {
      let px = max(abs(ddx) + abs(ddy), vec2f(1e-4));
      let f = facade(rgb, windows, roughness, uv.x, s.material_pos.z, px, u32(dot(n, vec3f(1.0, 2.0, 0.0)) + 2.0));
      rgb = f.rgb;
      roughness = f.roughness;
      normal = normalize(mix(normal, n, f.glass));
      glow = f.glow * city_shown(1.0, up_at(s.world_pos));
    }
  }
  let lit = shadow_visibility(s.world_pos, n);
  return shade_metal(rgb, m.w, max(roughness, 0.05), normal, s.world_pos, lit, s.ao, seen, l) + glow * seen.transmittance;
}
