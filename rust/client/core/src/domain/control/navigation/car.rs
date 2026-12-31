// pxl-core/domain/control/navigation/car.rs

//! The car while the user drives it: how fast it goes and where it heads.
//! It stands where the camera's pivot does, so its place is the pivot's and
//! is not held here. The two keys' axes are its pedals and its wheel, which
//! is turned toward where the key holds it. It turns only as it goes, along a circle no tighter than its wheels turn it
//! and no tighter than its tires hold at its speed.
//!
//! It goes through the world as a body does (`World::step_straight`), but
//! climbs no more than a cell at a step, so what is built stops it. Its
//! middle and its four corners must each get from where they are to where
//! they are to be. A corner that is in a wall already, as when the car is
//! got into beside one, is over it and holds the car from nothing, so a car
//! is never stuck; its middle is stopped by every wall. Nor may it come over
//! what a decor stands on (`Decor::footprint`), a tree's trunk or a car's body,
//! that it is not over already. A car that meets either is turned along it
//! where it was going more along the wall than into it, and stops where not.
//!
//! Its body lies along the ground under its corners. It comes to lie so over
//! its own half length, as its wheels roll onto it, and not over time, so a
//! car that stands is still.

use pxl_spec::space::coord::aabb::Aabb;
use pxl_spec::space::coord::adapter::epsg3857::u_per_m;
use pxl_spec::space::coord::v3::V3;
use pxl_spec::space::coord::world;
use xpute_kit::math::scalar::wrap;

use crate::domain::control::param::{
    CAR_ACCEL, CAR_BRAKE, CAR_CLIMB_U, CAR_COAST, CAR_GRIP, CAR_LEAN_CAP, CAR_REVERSE_SPEED,
    CAR_STRIDE_U, CAR_TOP_SPEED, CAR_TURN_RADIUS_M, CAR_WHEEL_RATE,
};
use crate::domain::layer::object::asset::{CAR_HALF_LENGTH_U, CAR_HALF_WIDTH_U};
use crate::domain::query::{Gait, SizeBy, World, floor_of};
use crate::domain::smooth::smoothing_factor;
use crate::domain::view::frame::coord::{to_world, world_to_canonical};

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub(crate) struct Car {
    /// Ground meters a second, below 0 as it backs.
    pub speed: f64,
    /// Radians from north toward east, as the camera's azimuth.
    pub heading: f64,
    /// Where its wheel is, from -1, all the way to the left, to 1.
    pub wheel: f64,
    /// How far its wheels have rolled, in units, less as it backs.
    pub rolled_u: f64,
    /// How its body lies: how steeply it rises to its nose, and to its right.
    pub lean: [f64; 2],
}

/// The direction `heading` points in across the ground, of unit length.
fn dir(heading: f64) -> [f64; 2] {
    let (s, c) = libm::sincos(heading);
    [s, c]
}

/// The speed after `delta` seconds from `speed`, with the pedals at
/// `throttle`, 1 ahead and -1 back. A pedal the car goes with takes it
/// toward the most it goes that way, ever slower; one against its way brakes
/// it to a stand, and none lets it roll to one.
fn speed_after(speed: f64, throttle: f64, delta: f64) -> f64 {
    let slowed = |rate: f64| speed.signum() * (speed.abs() - rate * delta).max(0.0);
    if throttle == 0.0 {
        slowed(CAR_COAST)
    } else if throttle * speed < 0.0 {
        slowed(CAR_BRAKE)
    } else {
        let most = match throttle > 0.0 {
            true => CAR_TOP_SPEED,
            false => CAR_REVERSE_SPEED,
        };
        let to = throttle * most;
        speed + (to - speed) * smoothing_factor(CAR_ACCEL / most, delta)
    }
}

/// How much the car turns a meter at `speed` with its wheel all the way
/// round, in radians.
fn curvature(speed: f64) -> f64 {
    (CAR_GRIP / (speed * speed)).min(1.0 / CAR_TURN_RADIUS_M)
}

/// The car's middle and its corners as it stands about `at` heading
/// `heading`, at the height of `at`.
fn points([x, y, z]: V3, heading: f64) -> [V3; 5] {
    let [s, c] = dir(heading);
    let at = |ahead: f64, right: f64| {
        let (l, w) = (ahead * CAR_HALF_LENGTH_U, right * CAR_HALF_WIDTH_U);
        [x + l * s + w * c, y + l * c - w * s, z]
    };
    [
        at(0.0, 0.0),
        at(1.0, -1.0),
        at(1.0, 1.0),
        at(-1.0, -1.0),
        at(-1.0, 1.0),
    ]
}

/// How the car goes. It stands where the camera's pivot does, so its way is
/// asked at the leaves, as the pivot's place is, whatever the eye draws.
const GAIT: Gait = Gait {
    walled: true,
    climb_u: CAR_CLIMB_U,
    by: SizeBy::Leaf,
};

/// Whether the car about `at` heading `heading` is over any of the ground
/// `footprint` is of: no line along a side of either parts them.
fn is_over(at: V3, heading: f64, footprint: &Aabb) -> bool {
    let ahead = dir(heading);
    let right = [ahead[1], -ahead[0]];
    let half = [0, 1].map(|k| (footprint.max[k] - footprint.min[k]) / 2.0);
    let off = [0, 1].map(|k| (footprint.min[k] + footprint.max[k]) / 2.0 - at[k]);
    let dot = |a: [f64; 2], b: [f64; 2]| a[0] * b[0] + a[1] * b[1];
    [[1.0, 0.0], [0.0, 1.0], ahead, right].iter().all(|&axis| {
        let car =
            CAR_HALF_LENGTH_U * dot(ahead, axis).abs() + CAR_HALF_WIDTH_U * dot(right, axis).abs();
        dot(off, axis).abs() < car + dot(half, axis.map(f64::abs))
    })
}

/// Whether the car comes over a decor's footprint it was not over, going from
/// `at` heading `heading` to `to` heading `heading_to`. `floors` are what its
/// middle and its corners then stand on: a decor on any of that ground is in
/// its way.
fn meets_decor(at: V3, heading: f64, to: V3, heading_to: f64, floors: [f64; 5]) -> bool {
    let r = libm::hypot(CAR_HALF_LENGTH_U, CAR_HALF_WIDTH_U);
    let [low, high] = [f64::min, f64::max].map(|most| floors.into_iter().fold(floors[0], most));
    let space = Aabb {
        min: [to[0] - r, to[1] - r, low],
        max: [to[0] + r, to[1] + r, high + CAR_CLIMB_U],
    };
    World::now()
        .footprints_in(&space)
        .iter()
        .any(|f| is_over(to, heading_to, f) && !is_over(at, heading, f))
}

/// How the car lies with its middle and its corners (`points`) over `floors`:
/// how steeply it rises to its nose, and to its right.
fn lean_of([_, nose_l, nose_r, tail_l, tail_r]: [f64; 5]) -> [f64; 2] {
    let rise = |hi: f64, lo: f64, half_u: f64| {
        ((hi - lo) / (4.0 * half_u)).clamp(-CAR_LEAN_CAP, CAR_LEAN_CAP)
    };
    [
        rise(nose_l + nose_r, tail_l + tail_r, CAR_HALF_LENGTH_U),
        rise(nose_r + tail_r, nose_l + tail_l, CAR_HALF_WIDTH_U),
    ]
}

/// Where the car stands once it goes from `at` heading `heading` to over
/// `to` heading `heading_to`, at the height its middle comes to, and how the
/// ground there leans it. The inner None means a point of it is stopped on
/// the way, or a decor stops it; the outer None means the ground there is not
/// held.
fn step_end(at: V3, heading: f64, to: V3, heading_to: f64) -> Option<Option<(V3, [f64; 2])>> {
    let (mut height, mut floors) = (at[2], [0.0; 5]);
    for (k, (a, b)) in points(at, heading)
        .into_iter()
        .zip(points(to, heading_to))
        .enumerate()
    {
        let (a, b) = (world_to_canonical(&a), world_to_canonical(&b));
        let Some(end) = World::now().step_straight(&a, &b, GAIT)? else {
            return Some(None);
        };
        if k == 0 {
            height = to_world(&end)[2];
        }
        // A corner comes out of what fills where it goes, and what it hangs
        // over is under that. One more than a climb from the middle's floor
        // is over a wall or a drop, which the car does not stand on.
        let floor = World::now().floor_under(&end, GAIT.by).exact()?;
        let floor = floor.unwrap_or(floor_of(&end));
        let stood = k == 0 || (floor - floors[0]).abs() <= CAR_CLIMB_U;
        floors[k] = if stood { floor } else { floors[0] };
    }
    if meets_decor(at, heading, to, heading_to, floors) {
        return Some(None);
    }
    Some(Some(([to[0], to[1], height], lean_of(floors))))
}

impl Car {
    /// A car that stands about `at` heading `heading`, level where the ground
    /// there is not held.
    pub(super) fn standing(at: V3, heading: f64) -> Car {
        let lean = step_end(at, heading, at, heading).flatten();
        Car {
            heading,
            lean: lean.map_or([0.0; 2], |(_, lean)| lean),
            ..Car::default()
        }
    }

    /// The car once it has gone `dist_u` further, to stand heading `heading`
    /// on ground that leans it `lean`.
    fn moved(self, dist_u: f64, heading: f64, lean: [f64; 2]) -> Car {
        let pi = core::f64::consts::PI;
        let share = smoothing_factor(1.0 / CAR_HALF_LENGTH_U, dist_u.abs());
        Car {
            heading: wrap(heading, -pi, pi),
            rolled_u: self.rolled_u + dist_u,
            lean: core::array::from_fn(|k| self.lean[k] + (lean[k] - self.lean[k]) * share),
            ..self
        }
    }

    /// How much the way its front wheels point turns it a unit about `at`, in
    /// radians to the right.
    pub(crate) fn curvature_u(&self, at: V3) -> f64 {
        self.wheel / (CAR_TURN_RADIUS_M * u_per_m(at[1]))
    }

    /// Drives the car over `delta` seconds from `at`, with its wheel held
    /// toward `wheel`, 1 to the right, and its pedals at `throttle`. Returns where
    /// it then stands. It goes by strides no longer than `CAR_STRIDE_U`, so
    /// what it meets does not hang on how long a frame is, and waits, as it
    /// is, at ground not held yet.
    pub(super) fn step(&mut self, mut at: V3, pedals: [f64; 2], delta: f64) -> V3 {
        let farthest_u = CAR_TOP_SPEED.max(self.speed.abs()) * delta * u_per_m(at[1]);
        let stride_cnt = libm::ceil(farthest_u / CAR_STRIDE_U).max(1.0);
        for _ in 0..stride_cnt as u32 {
            let Some(to) = self.stride(at, pedals, delta / stride_cnt) else {
                break;
            };
            at = to;
        }
        at
    }

    /// One stride of `step`. None, and the car as it was, where the ground it
    /// goes over is not held.
    fn stride(&mut self, at: V3, [wheel, throttle]: [f64; 2], delta: f64) -> Option<V3> {
        let turned = CAR_WHEEL_RATE * delta;
        let car = Car {
            speed: speed_after(self.speed, throttle, delta),
            wheel: self.wheel + (wheel - self.wheel).clamp(-turned, turned),
            ..*self
        };
        let speed = car.speed;
        if speed == 0.0 {
            *self = car;
            return Some(at);
        }
        let dist_m = speed * delta;
        // The end it trails follows the way it points, as wheels that do not
        // turn do, so a car turned from a wall swings nothing into it.
        let trailed = speed.signum() * CAR_HALF_LENGTH_U;
        let heading = self.heading + car.wheel * curvature(speed) * dist_m;
        let (was, is) = (dir(self.heading), dir(heading));
        let dist_u = dist_m * u_per_m(at[1]);
        let ahead_u = trailed + dist_u;
        let off = [0, 1].map(|k| is[k] * ahead_u - was[k] * trailed);
        // Held inside the world, which ends in Y.
        let over = |[x, y]: [f64; 2]| world::within([at[0] + x, at[1] + y, at[2]]);
        if let Some((end, lean)) = step_end(at, self.heading, over(off), heading)? {
            *self = car.moved(dist_u, heading, lean);
            return Some(end);
        }
        // Along the wall: the axis it was going more along, headed that way,
        // or backing from it.
        let k = usize::from(off[1].abs() > off[0].abs());
        let mut along = [0.0; 2];
        along[k] = off[k];
        let ahead = along.map(|v| v * speed.signum());
        let heading = libm::atan2(ahead[0], ahead[1]);
        if let Some((end, lean)) = step_end(at, self.heading, over(along), heading)? {
            let share = along[k].abs() / libm::hypot(off[0], off[1]);
            *self = Car {
                speed: speed * share,
                ..car.moved(dist_u * share, heading, lean)
            };
            return Some(end);
        }
        *self = Car { speed: 0.0, ..car };
        Some(at)
    }
}

#[cfg(test)]
#[path = "car.test.rs"]
mod test;
