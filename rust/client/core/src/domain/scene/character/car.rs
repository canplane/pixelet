// pxl-core/domain/scene/character/car.rs

//! The car the user drives, one of the cars the ground generates, drawn as a
//! character is: a skinned draw, whose palette poses the model's joints. The
//! first is the car's own, which leans it, and each other is a wheel's, at its
//! middle (script/model.py). Who drives it, and where it stands, is control's
//! (domain/control/navigation.rs `car`).

use pxl_global::Global;
use pxl_render::frame::shader::record::PIPELINE_SKINNED;
use pxl_render::gpu::api::Image;
use pxl_render::gpu::draw::{DrawId, DrawList, Position, ReceiverBox};
use pxl_spec::space::coord::v3::V3;
use xpute_link::abi::types::Lent;
use xpute_link::mem;

use crate::domain::layer::object::asset::DRIVEN;
use crate::domain::query::over;
use crate::domain::scene::decor::asset::{decor_model, decor_skin};
use crate::domain::scene::model::registry::{Model, ModelTable};
use crate::domain::scene::transform::{Transform, rot_facing};

/// The car as it is to be drawn.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct CarPose {
    /// The center of a body that stands where it does.
    pub at: V3,
    /// Radians from north toward east.
    pub heading: f64,
    /// How steeply it rises to its nose, and to its right.
    pub lean: [f64; 2],
    /// How much the way its front wheels point turns it a unit, in radians to
    /// the right.
    pub curvature_u: f64,
    /// How far its wheels have rolled, in units.
    pub rolled_u: f64,
}

#[derive(Default)]
struct CarDraw {
    /// The joints' palette, one mat4 a joint, and its upload, made as the
    /// first car is drawn.
    palette: Box<[f32]>,
    palette_handle: u32,
    id: DrawId,
    /// None while there is no car to see.
    pose: Option<CarPose>,
    /// The pose `palette` holds.
    posed: Option<CarPose>,
}

static CAR: Global<CarDraw> = Global::new();

fn car() -> &'static mut CarDraw {
    CAR.get(CarDraw::default)
}

/// Sets the car to be drawn as `pose`, or takes it away.
pub(crate) fn car_set(pose: Option<CarPose>) {
    car().pose = pose;
}

/// The product of the rotations `a` and `b`, `b` first (xyzw).
fn rot_mul(a: [f64; 4], b: [f64; 4]) -> [f64; 4] {
    let ([ax, ay, az, aw], [bx, by, bz, bw]) = (a, b);
    [
        aw * bx + ax * bw + ay * bz - az * by,
        aw * by - ax * bz + ay * bw + az * bx,
        aw * bz + ax * by - ay * bx + az * bw,
        aw * bw - ax * bx - ay * by - az * bz,
    ]
}

/// The rotation by `angle` about the axis `k`.
fn rot_about(k: usize, angle: f64) -> [f64; 4] {
    let (s, c) = libm::sincos(angle / 2.0);
    let mut q = [0.0, 0.0, 0.0, c];
    q[k] = s;
    q
}

/// Writes into `palette` the joints of `m` as `pose` has them. The model is
/// Y-up with its nose to +Z, so its right is -X. A wheel's middle is as high
/// as the wheel's radius, and the front wheels are those before the middle.
fn write_palette(m: &Model, pose: &CarPose, palette: &mut [f32]) {
    let joint_cnt = m.joint_cnt();
    let (mut local, mut global) = (vec![[0.0; 10]; joint_cnt], vec![[0.0; 16]; joint_cnt]);
    m.pose(None, &mut local);
    let wheelbase_u = 2.0 * local.iter().map(|j| f64::from(j[2])).fold(0.0, f64::max);
    for (j, joint) in local.iter_mut().enumerate() {
        let rot = if j == 0 {
            let [ahead, right] = pose.lean.map(libm::atan);
            rot_mul(rot_about(0, -ahead), rot_about(2, -right))
        } else {
            let rolled = pose.rolled_u / f64::from(joint[1]) % core::f64::consts::TAU;
            let steered = match joint[2] > 0.0 {
                true => libm::atan(pose.curvature_u * wheelbase_u),
                false => 0.0,
            };
            rot_mul(rot_about(1, -steered), rot_about(0, rolled))
        };
        joint[3..7].copy_from_slice(&rot.map(|v| v as f32));
    }
    m.palette(&local, &mut global, palette);
}

pub(crate) fn car_draw(draw: &mut DrawList, models: &ModelTable) {
    let shown = car();
    let Some((pose, model)) = shown.pose.zip(decor_model(DRIVEN.0, DRIVEN.1)) else {
        return;
    };
    let Some(m) = models.get(model).filter(|m| m.handle() != 0) else {
        return;
    };
    if shown.posed != Some(pose) {
        shown.posed = Some(pose);
        let first = shown.palette.is_empty();
        if first {
            shown.palette = vec![0.0; m.joint_cnt() * 16].into();
        }
        write_palette(m, &pose, &mut shown.palette);
        let Lent { buf, nbyte } = mem::lent(&shown.palette[..]);
        match first {
            true => shown.palette_handle = draw.upload(buf, nbyte, 0, 0),
            false => draw.rewrite(shown.palette_handle, buf, nbyte),
        }
    }
    let [x, y, z] = pose.at;
    let t = Transform {
        at: [x, y, z - over(0.0)],
        rot: rot_facing(pose.heading) as f32,
        scale: 1.0,
    };
    draw.draw_scaled(
        &shown.id,
        PIPELINE_SKINNED,
        m.handle(),
        shown.palette_handle,
        model,
        Position::of(t.at),
        t.rot,
        t.scale * m.scale(),
        Some(ReceiverBox::ball(t.at)),
    );
}

/// Where the car is drawn, the center of a body that stands there; None
/// where `car_skin` is.
pub(crate) fn car_at() -> Option<V3> {
    car_skin()?;
    Some(car().pose?.at)
}

/// The car's model and its skin for the world's skinned pass, None while no
/// car is drawn or its skin loads.
pub(crate) fn car_skin() -> Option<(u32, Image)> {
    car().pose?;
    Some((
        decor_model(DRIVEN.0, DRIVEN.1)?,
        decor_skin(DRIVEN.0, DRIVEN.1)?,
    ))
}
