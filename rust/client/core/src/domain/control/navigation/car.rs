// pxl-core/domain/control/navigation/car.rs

//! The car while the user drives it: how fast it goes and where it heads.
//! It stands where the camera's pivot does, so its place is the pivot's and
//! is not held here. The two keys' axes are its pedals and its wheel. It
//! turns only as it goes, along a circle no tighter than its wheels turn it
//! and no tighter than its tires hold at its speed.
//!
//! It goes through the world as a body does (`World::step_straight`), but
//! climbs no more than a cell at a step, so what is built stops it. Its
//! middle and its four corners must each get from where they are to where
//! they are to be. A corner that is in a wall already, as when the car is
//! got into beside one, is over it and holds the car from nothing, so a car
//! is never stuck; its middle is stopped by every wall. A car that meets a wall is turned along it where it was going more
//! along the wall than into it, and stops where not.

use pxl_spec::space::coord::adapter::epsg3857::u_per_m;
use pxl_spec::space::coord::v3::V3;
use pxl_spec::space::coord::world;
use xpute_kit::math::scalar::wrap;

use crate::domain::control::param::{
    CAR_ACCEL, CAR_BRAKE, CAR_CLIMB_U, CAR_COAST, CAR_GRIP, CAR_HALF_LENGTH_U, CAR_HALF_WIDTH_U,
    CAR_REVERSE_SPEED, CAR_STRIDE_U, CAR_TOP_SPEED, CAR_TURN_RADIUS_M,
};
use crate::domain::query::{Gait, SizeBy, World};
use crate::domain::smooth::smoothing_factor;
use crate::domain::view::frame::coord::{to_world, world_to_canonical};

#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct Car {
    /// Ground meters a second, below 0 as it backs.
    pub speed: f64,
    /// Radians from north toward east, as the camera's azimuth.
    pub heading: f64,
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

/// Where the car stands once it goes from `at` heading `heading` to over
/// `to` heading `heading_to`, at the height its middle comes to. The inner
/// None means a point of it is stopped on the way; the outer None means the
/// ground there is not held.
fn step_end(at: V3, heading: f64, to: V3, heading_to: f64) -> Option<Option<V3>> {
    let mut height = at[2];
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
    }
    Some(Some([to[0], to[1], height]))
}

impl Car {
    /// Drives the car over `delta` seconds from `at`, with its wheel at
    /// `wheel`, 1 to the right, and its pedals at `throttle`. Returns where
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
        let speed = speed_after(self.speed, throttle, delta);
        if speed == 0.0 {
            self.speed = 0.0;
            return Some(at);
        }
        let dist_m = speed * delta;
        // The end it trails follows the way it points, as wheels that do not
        // turn do, so a car turned from a wall swings nothing into it.
        let trailed = speed.signum() * CAR_HALF_LENGTH_U;
        let heading = self.heading + wheel * curvature(speed) * dist_m;
        let (was, is) = (dir(self.heading), dir(heading));
        let ahead_u = trailed + dist_m * u_per_m(at[1]);
        let off = [0, 1].map(|k| is[k] * ahead_u - was[k] * trailed);
        // Held inside the world, which ends in Y.
        let over = |[x, y]: [f64; 2]| world::within([at[0] + x, at[1] + y, at[2]]);
        if let Some(end) = step_end(at, self.heading, over(off), heading)? {
            let pi = core::f64::consts::PI;
            *self = Car {
                speed,
                heading: wrap(heading, -pi, pi),
            };
            return Some(end);
        }
        // Along the wall: the axis it was going more along, headed that way,
        // or backing from it.
        let k = usize::from(off[1].abs() > off[0].abs());
        let mut along = [0.0; 2];
        along[k] = off[k];
        let ahead = along.map(|v| v * speed.signum());
        let heading = libm::atan2(ahead[0], ahead[1]);
        if let Some(end) = step_end(at, self.heading, over(along), heading)? {
            let share = along[k].abs() / libm::hypot(off[0], off[1]);
            *self = Car {
                speed: speed * share,
                heading,
            };
            return Some(end);
        }
        self.speed = 0.0;
        Some(at)
    }
}

#[cfg(test)]
#[path = "car.test.rs"]
mod test;
