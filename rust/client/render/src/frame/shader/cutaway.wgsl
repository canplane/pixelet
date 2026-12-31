// pxl-render/frame/shader/cutaway.wgsl

// The cutaway of decor, as a model (decor.wgsl) and as an impostor
// (impostor.wgsl) alike: what of it would hide the car the user drives from
// the eye is not drawn. Its shadow and its marks are of the whole decor.

// The share of decor at `p`, from the eye, that is left out: all of it within
// half the car's length of the line from the eye to the car's near end, and
// none from half as far again. With no car there is no line.
fn cutaway_share(p: vec3f) -> f32 {
  let car = frame_car();
  let radius = frame_car_half_length();
  let dist = length(car);
  if (dist <= radius) {
    return 0.0;
  }
  let dir = car / dist;
  let nearest = dir * clamp(dot(p, dir), 0.0, dist - radius);
  return 1.0 - smoothstep(radius, 1.5 * radius, distance(p, nearest));
}

// Whether the pixel of `i` leaves its decor out in this frame. Its threshold
// moves on by the frame's jitter across, so that the frames the picture is
// gathered from leave out the share between them.
fn is_cut_away(i: VertexOut) -> bool {
  let threshold = fract(dither(i.clip.xy) + 0.5 * frame_jitter().x * frame_viewport().x);
  return cutaway_share(i.world_pos) > threshold;
}
