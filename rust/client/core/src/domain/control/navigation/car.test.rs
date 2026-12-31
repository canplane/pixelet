use super::*;
use crate::domain::layer::object::store::Store;
use crate::domain::query::over;
use crate::domain::query::test::{flat_at_five, placed, set_eye, withhold_at, write};
use pxl_spec::asset::cube;
use pxl_spec::asset::id::AssetId;
use pxl_spec::bake::constant::OBJECT_COARSEST;

const FRAME_S: f64 = 1.0 / 60.0;
const EAST: f64 = core::f64::consts::FRAC_PI_2;
const AHEAD: [f64; 2] = [0.0, 1.0];

/// Flat ground at 5, with a cube on each cell of `cubes`, off the corner
/// returned.
fn world_with(cubes: &[[f64; 3]]) -> [f64; 2] {
    let [x, y] = flat_at_five();
    let mut store = Store::default();
    for c in cubes {
        let at = [x + c[0], y + c[1], 5.0 + c[2]];
        write(
            &mut store,
            at,
            OBJECT_COARSEST,
            cube::Object::Red as AssetId,
        );
    }
    placed(store);
    [x, y]
}

/// Drives `car` from `at` for `frame_cnt` frames with `pedals`, the eye over
/// it.
fn driven(car: &mut Car, mut at: V3, pedals: [f64; 2], frame_cnt: usize) -> V3 {
    for _ in 0..frame_cnt {
        set_eye([at[0], at[1], at[2] + 8.0]);
        at = car.step(at, pedals, FRAME_S);
    }
    at
}

fn stopped(heading: f64) -> Car {
    Car {
        heading,
        ..Car::default()
    }
}

/// The pedals: ahead nears the top speed and never passes it, whatever the
/// frame; against the way brakes to a stand before it backs; none rolls to
/// a stand and stays.
#[test]
fn the_pedals_pace_it() {
    let after = |mut speed: f64, throttle: f64, s: f64, delta: f64| {
        for _ in 0..(s / delta).round_ties_even() as usize {
            speed = speed_after(speed, throttle, delta);
        }
        speed
    };
    let (fine, coarse) = (after(0.0, 1.0, 4.0, 0.01), after(0.0, 1.0, 4.0, 0.1));
    assert!((fine - coarse).abs() < 1e-9, "the same at any frame rate");
    let long = after(0.0, 1.0, 120.0, 0.1);
    assert!(long <= CAR_TOP_SPEED && long > 0.99 * CAR_TOP_SPEED);
    assert_eq!(speed_after(0.01, -1.0, 0.1), 0.0, "to a stand first");
    assert!(speed_after(0.0, -1.0, 0.1) < 0.0, "then back");
    assert!(after(0.0, -1.0, 120.0, 0.1) >= -CAR_REVERSE_SPEED);
    assert_eq!(after(5.0, 0.0, 10.0, 0.1), 0.0, "rolls to a stand");
}

/// Standing, the wheel turns nothing. Going, it turns the car right to the
/// right and, backing, the other way, less the faster it goes.
#[test]
fn it_turns_only_as_it_goes() {
    let [x, y] = world_with(&[]);
    let at = [x + 0.5, y + 0.5, over(5.0)];
    let mut car = stopped(0.0);
    assert_eq!(driven(&mut car, at, [1.0, 0.0], 60), at);
    assert_eq!((car.speed, car.heading, car.wheel), (0.0, 0.0, 1.0));
    for (speed, turns_right) in [(3.0, true), (-3.0, false)] {
        let mut car = Car {
            speed,
            heading: 0.0,
            ..Car::default()
        };
        driven(&mut car, at, [1.0, 0.0], 1);
        assert_eq!(car.heading > 0.0, turns_right, "at {speed}");
    }
    assert!(curvature(CAR_TOP_SPEED) < curvature(10.0));
    assert_eq!(curvature(1.0), 1.0 / CAR_TURN_RADIUS_M);
}

/// It drives over a step a cell high, and a wall two cells high stops it
/// with its nose short of the wall, whatever its speed; and it backs away.
#[test]
fn a_step_is_climbed_and_a_wall_stops_it() {
    let step: Vec<[f64; 3]> = (-3..4).map(|k| [4.0, f64::from(k), 0.0]).collect();
    let wall: Vec<[f64; 3]> = step
        .iter()
        .flat_map(|&[a, b, _]| [[a, b, 0.0], [a, b, 1.0]])
        .collect();

    let [x, y] = world_with(&step);
    let at = [x + 0.5, y + 0.5, over(5.0)];
    let mut car = stopped(EAST);
    let mut highest = at[2];
    let mut to = at;
    while to[0] < x + 7.0 {
        to = driven(&mut car, to, AHEAD, 1);
        assert!(car.speed > 0.0, "goes on at {to:?}");
        highest = highest.max(to[2]);
    }
    assert_eq!((highest, to[2]), (over(6.0), over(5.0)), "over it and down");

    for speed in [0.0, CAR_TOP_SPEED] {
        let [x, y] = world_with(&wall);
        let at = [x + 0.5, y + 0.5, over(5.0)];
        let mut car = Car {
            speed,
            heading: EAST,
            ..Car::default()
        };
        let to = driven(&mut car, at, AHEAD, 240);
        assert!(to[0] + CAR_HALF_LENGTH_U <= x + 4.0, "short of it: {to:?}");
        assert_eq!(to[2], over(5.0), "on the ground");
        let back = driven(&mut car, to, [0.0, -1.0], 60);
        assert!(back[0] < to[0] - 0.5, "backs away: {back:?}");
    }
}

/// A car that grazes a wall goes on along it, headed along it.
#[test]
fn a_wall_grazed_turns_it_along() {
    let wall: Vec<[f64; 3]> = (-2..12)
        .flat_map(|k| [[f64::from(k), 2.0, 0.0], [f64::from(k), 2.0, 1.0]])
        .collect();
    let [x, y] = world_with(&wall);
    let at = [x + 0.5, y + 0.5, over(5.0)];
    let mut car = Car {
        speed: 8.0,
        heading: EAST - 0.4,
        ..Car::default()
    };
    let to = driven(&mut car, at, AHEAD, 40);
    assert!((car.heading - EAST).abs() < 1e-9, "along it");
    assert!(car.speed > 6.0, "still going");
    assert!(
        to[0] > x + 2.0 && to[1] + CAR_HALF_WIDTH_U <= y + 2.0,
        "{to:?}"
    );
}

/// Where the car goes hangs neither on how long a frame is nor on how far
/// the eye is: driven into a wall, it ends where it does
/// at the finest frame, within a stride.
#[test]
fn neither_the_frame_nor_the_eye_changes_its_way() {
    let wall: Vec<[f64; 3]> = (-3..4)
        .flat_map(|k| [[9.0, f64::from(k), 0.0], [9.0, f64::from(k), 1.0]])
        .collect();
    let [x, y] = world_with(&wall);
    let from = [x + 0.5, y + 0.5, over(5.0)];
    for (delta, eye_over_u) in [(1.0 / 120.0, 8.0), (0.1, 8.0), (1.0 / 60.0, 5000.0)] {
        let mut car = Car {
            speed: CAR_TOP_SPEED,
            heading: EAST,
            ..Car::default()
        };
        let mut at = from;
        for _ in 0..(2.0_f64 / delta).round_ties_even() as usize {
            set_eye([at[0], at[1], at[2] + eye_over_u]);
            at = car.step(at, AHEAD, delta);
        }
        let gap = x + 9.0 - CAR_HALF_LENGTH_U - at[0];
        assert!(
            (0.0..=CAR_STRIDE_U).contains(&gap),
            "frames of {delta} s, the eye {eye_over_u} over it: {gap} short"
        );
    }
}

/// Ground not held yet is no wall: the car waits as it is, and goes on once
/// it is held.
#[test]
fn it_waits_for_ground_not_held() {
    let [x, y] = world_with(&[]);
    let at = [x + 0.5, y + 0.5, over(5.0)];
    withhold_at([at[0], at[1]]);
    let going = Car {
        speed: 10.0,
        heading: 0.5,
        ..Car::default()
    };
    let mut car = going;
    assert_eq!(driven(&mut car, at, AHEAD, 3), at);
    assert_eq!(car, going);
    world_with(&[]);
    assert_ne!(driven(&mut car, at, AHEAD, 3), at);
}

/// A car pressed along a wall leaves it as soon as it is turned from it, ahead
/// and backing alike.
#[test]
fn it_turns_from_a_wall_it_is_pressed_along() {
    let wall: Vec<[f64; 3]> = (-40..40)
        .flat_map(|k| [[f64::from(k), 2.0, 0.0], [f64::from(k), 2.0, 1.0]])
        .collect();
    let [x, y] = world_with(&wall);
    for throttle in [1.0, -1.0] {
        let mut car = Car {
            speed: throttle * 4.0,
            heading: EAST,
            ..Car::default()
        };
        let at = [x + 0.5, y + 1.4, over(5.0)];
        let along = driven(&mut car, at, [-1.0, throttle], 90);
        assert!(
            (car.heading - EAST).abs() < 0.05,
            "along it: {}",
            car.heading
        );
        // The wheel is brought round first.
        let mut at = along;
        while car.wheel < 0.0 {
            at = driven(&mut car, at, [1.0, throttle], 1);
        }
        for _ in 0..10 {
            let was = (at[1], (car.heading - EAST).abs());
            at = driven(&mut car, at, [1.0, throttle], 1);
            let now = (at[1], (car.heading - EAST).abs());
            assert!(now.0 < was.0 && now.1 > was.1, "{was:?} to {now:?}");
        }
    }
}

/// A decor's footprint stops the car as a wall does, and not the rest of the
/// decor's box; a car over one already drives out of it.
#[test]
fn a_trunk_stops_it_and_a_crown_does_not() {
    use pxl_spec::asset::decor::DECORS;
    let [x, y] = flat_at_five();
    let [cx, cy] = [x.floor(), y.floor()];
    let mut store = Store::default();
    // A tree on cells 4 and 5 east, 0 and 1 north, its trunk between them.
    write(
        &mut store,
        [cx + 4.0, cy, 5.0],
        OBJECT_COARSEST,
        DECORS[0].id,
    );
    placed(store);
    let trunk = [cx + 5.0, cy + 1.0];
    let from = |north: f64| [cx, trunk[1] + north, over(5.0)];
    let mut car = stopped(EAST);
    let to = driven(&mut car, from(0.0), AHEAD, 240);
    let gap = trunk[0] - 0.13 - CAR_HALF_LENGTH_U - to[0];
    assert!((0.0..=CAR_STRIDE_U).contains(&gap), "{gap} short");
    assert_eq!(car.speed, 0.0);
    let mut car = stopped(EAST);
    let to = driven(&mut car, from(-0.7), AHEAD, 240);
    assert!(to[0] > trunk[0] + 3.0, "beside the trunk: {to:?}");
    let mut car = stopped(EAST);
    let to = driven(&mut car, [trunk[0], trunk[1], over(5.0)], AHEAD, 240);
    assert!(to[0] > trunk[0] + 3.0, "out of it: {to:?}");
}

/// Its body lies along the ground under it once it has rolled onto it, no
/// steeper than its cap, and lies as it did while it stands.
#[test]
fn it_leans_as_the_ground_does() {
    assert_eq!(lean_of([5.0; 5]), [0.0; 2]);
    assert_eq!(lean_of([5.0, 5.25, 5.25, 4.75, 4.75]), [0.25, 0.0]);
    assert_eq!(lean_of([5.0, 5.0, 6.0, 5.0, 6.0]), [0.0, CAR_LEAN_CAP]);
    let floor: Vec<[f64; 3]> = (3..12)
        .flat_map(|a| (-3..4).map(move |b| [f64::from(a), f64::from(b), 0.0]))
        .collect();
    let [x, y] = world_with(&floor);
    let mut car = stopped(EAST);
    let mut at = [x + 0.5, y + 0.5, over(5.0)];
    let mut steepest = 0.0_f64;
    while at[0] < x + 8.0 {
        at = driven(&mut car, at, AHEAD, 1);
        steepest = steepest.max(car.lean[0]);
    }
    assert!(steepest > 0.1 && steepest <= CAR_LEAN_CAP, "{steepest}");
    assert!(car.lean[0].abs() < 0.05, "level again: {:?}", car.lean);
    // Its nose, then its right, over the drop at the floor's west and south.
    let (edge, inside) = (x + 3.0, y + 0.5);
    let nose_down = Car::standing([edge + 0.5, inside, over(6.0)], -EAST).lean;
    assert_eq!(nose_down, [-CAR_LEAN_CAP, 0.0]);
    let right_down = Car::standing([x + 6.5, y - 2.8, over(6.0)], EAST).lean;
    assert_eq!(right_down, [0.0, -CAR_LEAN_CAP]);
    assert!((car.rolled_u - (at[0] - x - 0.5)).abs() < 1e-6);
}

/// A trunk just past a step stops the car, whose middle is under the step yet.
#[test]
fn a_trunk_over_a_step_stops_it() {
    use pxl_spec::asset::decor::DECORS;
    let [x, y] = flat_at_five();
    let mut store = Store::default();
    for (a, b) in (4..10).flat_map(|a| (-3..5).map(move |b| (a, b))) {
        let at = [x + f64::from(a), y + f64::from(b), 5.0];
        write(
            &mut store,
            at,
            OBJECT_COARSEST,
            cube::Object::Red as AssetId,
        );
    }
    write(&mut store, [x + 4.0, y, 6.0], OBJECT_COARSEST, DECORS[0].id);
    placed(store);
    let mut car = stopped(EAST);
    let to = driven(&mut car, [x, y + 1.0, over(5.0)], AHEAD, 240);
    let gap = x + 5.0 - 0.13 - CAR_HALF_LENGTH_U - to[0];
    assert!((0.0..=CAR_STRIDE_U).contains(&gap), "{gap} short");
}

/// On a deck's edge, what stands on the ground far under it is not in its
/// way, and the drop leans it no more than a level floor does.
#[test]
fn what_is_far_under_a_deck_is_not_in_its_way() {
    use pxl_spec::asset::decor::DECORS;
    let [x, y] = flat_at_five();
    let mut store = Store::default();
    for (a, b) in (-3..12).flat_map(|a| (-3..1).map(move |b| (a, b))) {
        let at = [x + f64::from(a), y + f64::from(b), 14.0];
        write(
            &mut store,
            at,
            OBJECT_COARSEST,
            cube::Object::Red as AssetId,
        );
    }
    write(&mut store, [x + 4.0, y, 5.0], OBJECT_COARSEST, DECORS[0].id);
    placed(store);
    let mut car = stopped(EAST);
    // Its left side is past the edge, over the trunk.
    let mut to = [x, y + 0.9, over(15.0)];
    while to[0] < x + 7.0 {
        to = driven(&mut car, to, AHEAD, 1);
        assert!(car.speed > 0.0, "goes on at {to:?}");
    }
    assert_eq!((to[2], car.lean), (over(15.0), [0.0; 2]));
}
