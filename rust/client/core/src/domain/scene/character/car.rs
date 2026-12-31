// pxl-core/domain/scene/character/car.rs

//! The car the user drives, one of the cars the ground generates, drawn as a
//! character is: a skinned draw, whose palette is the one joint a still model
//! rides. Who drives it, and where it stands, is control's
//! (domain/control/navigation.rs `car`).

use pxl_global::Global;
use pxl_render::frame::shader::record::PIPELINE_SKINNED;
use pxl_render::gpu::api::Image;
use pxl_render::gpu::draw::{DrawId, DrawList, Position, ReceiverBox};
use pxl_spec::asset::decor::{DECORS, Decor, Orientation};
use pxl_spec::space::coord::v3::V3;
use xpute_link::abi::types::Lent;
use xpute_link::mem;

use crate::domain::query::over;
use crate::domain::scene::decor::asset::{decor_model, decor_skin};
use crate::domain::scene::model::asset::IDENTITY;
use crate::domain::scene::model::registry::ModelTable;
use crate::domain::scene::transform::{Transform, rot_facing};

/// The cars among the decors, and the hatchback among them.
const CARS: &Decor = &DECORS[2];
const VARIANT: usize = 5;
const _: () = assert!(
    matches!(CARS.row.orient, Orientation::AlongTransport) && CARS.row.sizes[VARIANT][2] == 1,
    "the decor driven is a car: it goes along a road, and is a cell high"
);

/// The one joint, at the model's own origin.
static PALETTE: [f32; 16] = IDENTITY;

#[derive(Default)]
struct CarDraw {
    /// The upload of `PALETTE`, made as the first car is drawn.
    palette: Option<u32>,
    id: DrawId,
    /// Where the car is drawn, None while there is none to see.
    at: Option<Transform>,
}

static CAR: Global<CarDraw> = Global::new();

fn car() -> &'static mut CarDraw {
    CAR.get(CarDraw::default)
}

/// Sets the car to stand where a body whose center is given does, headed as
/// given, in radians from north toward east, or takes it away.
pub(crate) fn car_set(at: Option<(V3, f64)>) {
    car().at = at.map(|([x, y, z], heading)| Transform {
        at: [x, y, z - over(0.0)],
        rot: rot_facing(heading) as f32,
        scale: 1.0,
    });
}

pub(crate) fn car_draw(draw: &mut DrawList, models: &ModelTable) {
    let shown = car();
    let Some((t, model)) = shown.at.zip(decor_model(CARS, VARIANT)) else {
        return;
    };
    let Some(m) = models.get(model).filter(|m| m.handle() != 0) else {
        return;
    };
    let palette = *shown.palette.get_or_insert_with(|| {
        let Lent { buf, nbyte } = mem::lent(&PALETTE[..]);
        draw.upload(buf, nbyte, 0, 0)
    });
    draw.draw_scaled(
        &shown.id,
        PIPELINE_SKINNED,
        m.handle(),
        palette,
        model,
        Position::of(t.at),
        t.rot,
        t.scale * m.scale(),
        Some(ReceiverBox::ball(t.at)),
    );
}

/// The car's model and its skin for the world's skinned pass, None while no
/// car is drawn or its skin loads.
pub(crate) fn car_skin() -> Option<(u32, Image)> {
    car().at?;
    Some((decor_model(CARS, VARIANT)?, decor_skin(CARS, VARIANT)?))
}
