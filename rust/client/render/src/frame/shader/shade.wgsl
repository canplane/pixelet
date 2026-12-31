// The shading every lit pass shares, so the screen's cells, decor and a character cannot be lit
// differently.

// The shadow and the occlusion are both visibility, each applied to its own light
// (atmos_light.wgsl `surface_light_in`). The color is opaque up to the drawn edge: where
// ground is drawn, the imagery never shows through it. `lit` is the shadow map's
// visibility, which applies only to the light the map is cast from (shadow.wgsl
// `shadow_light`).
fn shade(albedo: vec3f, n: vec3f, world_pos: vec3f, lit: f32, ao: f32, seen: Air, l: Light) -> vec3f {
  let color = albedo * surface_light_in(n, up_at(world_pos), lit_each(lit), ao, l, lights_now());
  return color * seen.transmittance + seen.scattered;
}

// `lit` split into the sun's visibility and the moon's: the light the shadow map is cast from
// takes `lit`, and the other takes 1.
fn lit_each(lit: f32) -> vec2f {
  return select(vec2f(lit, 1.0), vec2f(1.0, lit), frame_shadow_moon() > 0.0);
}

// A face of three.js's standard material. The share `metalness` of its light is mirrored,
// tinted by its color, at `roughness`, and the rest scatters as `shade` scatters it. It mirrors
// the sun and the moon, and the sky or the ground that stands where its mirror looks; what it
// mirrors of that light it does not scatter (atmos_light.wgsl `surface_mirror_share`).
fn shade_metal(albedo: vec3f, metalness: f32, roughness: f32, n: vec3f, world_pos: vec3f, lit: f32, ao: f32, seen: Air, l: Light) -> vec3f {
  let v = normalize(frame_camera_pos() - world_pos);
  let f0 = mix(vec3f(0.04), albedo, metalness);
  let share = surface_mirror_share(n, v, f0, roughness);
  let mirrored = surface_specular_in(n, v, f0, roughness, lit_each(lit), l, lights_now()) + share * surface_ambient_specular_in(n, v, up_at(world_pos), roughness, ao, l, lights_now());
  return shade(albedo * (1.0 - metalness) * (1.0 - share), n, world_pos, lit, ao, seen, l) + mirrored * seen.transmittance;
}
