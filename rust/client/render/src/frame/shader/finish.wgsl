// A color reaches the screen through the tone curve, the vignette, the sRGB
// encoding and the dither, in that order. Nothing grades the picture past the
// tone curve, which carries its own look. Each world pass
// tones what it lights (`tone`) and blends it into the world's color, which is
// not yet encoded. The screen's finish encodes that color once (`finish`).

// AgX, Troy Sobotka's curve, as Benjamin Wrensch fits it in linear sRGB: a color goes into the
// curve's own primaries, each of which runs from `AGX_MIN_STOPS` to `AGX_MAX_STOPS` about one,
// and a light past its color goes to white. The look over the curve is Sobotka's Punchy, a power
// and a saturation. Every pass tones by this one curve, so the sky and the ground reach the
// screen alike.
const AGX_IN: mat3x3f = mat3x3f(
  vec3f(0.842479062253094, 0.0423282422610123, 0.0423756549057051),
  vec3f(0.0784335999999992, 0.878468636469772, 0.0784336),
  vec3f(0.0792237451477643, 0.0791661274605434, 0.879142973793104),
);
const AGX_OUT: mat3x3f = mat3x3f(
  vec3f(1.19687900512017, -0.0528968517574562, -0.0529716355144438),
  vec3f(-0.0980208811401368, 1.15190312990417, -0.0980434501171241),
  vec3f(-0.0990297440797205, -0.0989611768448433, 1.15107367264116),
);
const AGX_MIN_STOPS: f32 = -12.47393;
const AGX_MAX_STOPS: f32 = 4.026069;
const PUNCHY_POWER: f32 = 1.35;
const PUNCHY_SATURATION: f32 = 1.4;

fn tone(input: vec3f) -> vec3f {
  let stops = log2(max(AGX_IN * input, vec3f(1e-10)));
  let x = clamp((stops - AGX_MIN_STOPS) / (AGX_MAX_STOPS - AGX_MIN_STOPS), vec3f(0.0), vec3f(1.0));
  let x2 = x * x;
  let x4 = x2 * x2;
  let y = 15.5 * x4 * x2 - 40.14 * x4 * x + 31.96 * x4 - 6.868 * x2 * x + 0.4298 * x2 + 0.1191 * x - 0.00232;
  let punched = pow(max(y, vec3f(0.0)), vec3f(PUNCHY_POWER));
  let look = mix(vec3f(dot(punched, LUMA)), punched, PUNCHY_SATURATION);
  return pow(clamp(AGX_OUT * look, vec3f(0.0), vec3f(1.0)), vec3f(2.2));
}

fn vignette(frag: vec2f) -> f32 {
  return vignette_of(frag, frame_screen(), frame_vignette());
}

fn dither(q: vec2f) -> f32 {
  var p = fract(q * vec2f(123.34, 456.21));
  p += dot(p, p + 45.32);
  return fract(p.x * p.y);
}

// A toned color in the sRGB the canvas takes, darkened by `by`, the vignette
// where the color is drawn. The dither is added after.
fn displayed(toned: vec3f, by: f32) -> vec3f {
  return to_srgb(toned * by);
}

fn encoded(color: vec3f, by: f32) -> vec3f {
  return displayed(tone(color), by);
}

// The levels, 0 to 255, that the canvas writes for a linear color where the
// vignette leaves it whole.
fn levels(c: vec3f) -> vec3f {
  return encoded(c, 1.0) * 255.0;
}

fn most(c: vec3f) -> f32 {
  return max(max(c.r, c.g), c.b);
}

// The toned color the world's passes left at `frag`, encoded for the screen
// (screen_finish.wgsl). The screen keeps 8 bits a channel, so up to half a
// level of noise is added to break up the bands.
fn finish(toned: vec3f, frag: vec2f) -> vec3f {
  return displayed(toned, vignette(frag)) + (dither(frag) - 0.5) / 255.0;
}
