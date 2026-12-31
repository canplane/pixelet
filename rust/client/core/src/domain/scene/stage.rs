// pxl-core/domain/scene/stage.rs

//! The core's side of a drawn frame. The renderer reads nothing of the core
//! on its own, so everything it needs, the view and the settings among it, is
//! handed to it here.

use crate::domain::scene::frame::Frame;
use crate::spec::step::{InvalidationReason, StagePartName};
use crate::sys::sched::tick::TickContext;
use core::cell::Cell;
use pxl_global::Global;
use pxl_render::frame::shader::word::{DECOR_GROUP_CNT, DRAW_FLOATS};
use pxl_render::gpu::draw::DRAW_WORDS;
use pxl_render::gpu::surface::SURFACE_CAP;
use pxl_render::pass::atmosphere::IMAGERY_LAYER_CNT;
use pxl_render::ray::{Cast, GroundInput, TerrainWrite};
use pxl_render::renderer::{FrameInput, FrameStat, ImageryLayer, render_frame};
use pxl_render::spec::span::FrameKind;
use pxl_spec::space::coord::{q3, v3, world};
use xpute_guest::clock::now;

use crate::domain::layer::imagery::{self, IMAGERY_SLOT_CNT, ImageryTile};
use crate::domain::layer::object::asset::CAR_HALF_LENGTH_U;
use crate::domain::scene::character::car::{car_at, car_skin};
use crate::domain::scene::character::companion::companion_skins;
use crate::domain::scene::character::surface::character_surface_rows;
use crate::domain::scene::decor::asset::{decor_model, decor_skin};
use crate::domain::scene::environment::cloud::cloud_groups;
use crate::domain::scene::environment::{environment_drift, environment_words};
use crate::domain::scene::gizmo::coverage::coverage_gizmo_step;
use crate::domain::scene::gizmo::frame::frame_gizmo_step;
use crate::domain::scene::marker::atlas;
use crate::domain::scene::model::draw_list;
use crate::domain::setting::{AoMode, settings};
use crate::domain::view::demand::DemandedBase as _;
use crate::sys::io::loader::{catalog, load_image, load_of};
use crate::sys::load::Load;
use crate::sys::sched::invalidate;

/// The device generation under which the last frame reached the screen
/// (`api::device_generation`, the count of devices lost so far).
static SCREEN_DEVICE: Global<Option<u32>> = Global::new();

/// Whether the screen holds a frame of the world. It does only when the last
/// frame was drawn on the current device, because a lost device takes what
/// it drew with it.
pub(crate) fn screen_shows_world() -> bool {
    *SCREEN_DEVICE.get(|| None) == Some(api::device_generation())
}

/// NASA's Blue Marble for July 2004, one image of the Earth that serves
/// every hour and season. It is opened after IMAGERY, so it is under that
/// bake's version.
const GLOBAL: Load = Load::Global;

use crate::domain::layer::object::store;
use crate::domain::layer::terrain::clipmap;
use crate::domain::preview::{Draft, RenderEdit};
use crate::domain::scene;
use crate::domain::scene::animation;
use crate::domain::scene::cast;
use crate::domain::scene::decor::gpu;
use crate::domain::scene::environment::cloud;
use crate::domain::scene::marker;
use crate::domain::scene::model;
use crate::domain::scene::param;
use crate::domain::scene::rate::Pace;
use crate::domain::scene::resolution;
use crate::domain::view::frame::pose::{sea_under_eye, view};
use crate::domain::view::frame::screen;
use crate::domain::view::observation;
use crate::sys::io::loader;
use pxl_render::gpu::api;
use pxl_spec::asset::catalog::model_extent;
use pxl_spec::asset::decor;
use pxl_spec::asset::material;
use pxl_spec::asset::sky::moon;

const _: () = assert!(
    IMAGERY_SLOT_CNT == IMAGERY_LAYER_CNT,
    "a GPU layer for each frame the imagery layer holds"
);

/// What the renderer made of the frame, for the profiler to record
/// (perf/report.rs `set_renderer_frame`). `scale` is the scale the world was
/// drawn at, read before the resolution's judge can change it for the next
/// frame. `parts` is the time of each part of the stage, by `StagePartName`,
/// in milliseconds, each 0 where the stage was not timed.
pub(crate) struct FrameReport {
    pub kind: FrameKind,
    pub stat: Option<FrameStat>,
    pub scale: f64,
    pub parts: [f64; StagePartName::ALL.len()],
}

/// `pace` is how this frame was paced, and the drawn resolution is
/// judged by it (domain/scene/resolution.rs `load`). `edit` is the pointer's
/// preview, by which the GPU's rays cut the world. The stage's parts are
/// timed while `timed`.
pub(crate) fn stage_render(pace: Pace, edit: &RenderEdit, timed: bool) -> FrameReport {
    let clock = || if timed { now() } else { 0.0 };
    let t0 = clock();
    let v = view();
    let settings = settings();
    // The matrices are relative to the eye, as the draws' positions are, so
    // no large eye position cancels in f32.
    let (view_proj, rot) = v.eye_frame();
    let update = draw_list().take();
    let receivers = update.receivers;
    let models = model::models();
    // Each decor variant takes the slot of its draw group (`Decor::first_group`).
    let mut decor = [(0u32, None, [0.0f32; 3]); DECOR_GROUP_CNT];
    for d in &decor::DECORS {
        for (v, variant) in d.variants.iter().enumerate() {
            let extent = model_extent(catalog(), variant.model).map(|e| e as f32);
            let mesh = decor_model(d, v)
                .and_then(|m| models.mesh(m))
                .map_or(0, |m| m.handle);
            decor[d.first_group() as usize + v] = (mesh, decor_skin(d, v), extent);
        }
    }
    for (group, mesh, image, extent) in cloud_groups() {
        decor[group] = (mesh, image, extent);
    }
    let none: (u32, &'static [u8]) = (0, &[]);
    // The person's, the pet's and the car's.
    let mut skins = [(0u32, none); 3];
    let mut skin_cnt = 0;
    for (slot, row) in skins.iter_mut().zip(companion_skins().chain(car_skin())) {
        *slot = row;
        skin_cnt += 1;
    }
    let mut character_surfaces =
        [(0u32, ([0; DRAW_WORDS], [0.0; DRAW_FLOATS]), none, 0u32); SURFACE_CAP];
    let mut surface_cnt = 0;
    for (slot, row) in character_surfaces.iter_mut().zip(character_surface_rows()) {
        *slot = row;
        surface_cnt += 1;
    }
    let on = api::device_generation();
    let (window, layers) = imagery::window(ImageryTile::demand().floor(), on);
    // The renderer asks for the uploads as it encodes, so their time is taken
    // out of its own.
    let upload_ms = Cell::new(0.0);
    let timed_upload = |upload: &mut dyn FnMut()| {
        let at = clock();
        upload();
        upload_ms.set(upload_ms.get() + clock() - at);
    };
    let mut imagery_upload = |write: &mut dyn FnMut(u32, &[u8]) -> bool| {
        timed_upload(&mut || imagery::upload(write, on));
    };
    let o = observation::observation();
    let eye = o
        .as_ref()
        .and_then(|o| cast::eye(o, edit, settings.ray_step));
    let mut terrain_upload =
        |write: &mut TerrainWrite<'_>| timed_upload(&mut || clipmap::upload(write));
    let animated = animation::take();
    let after_assemble = clock();
    let out = render_frame(FrameInput {
        view: rot,
        proj: v.proj,
        view_proj,
        eye: v.at().eye,
        car: car_at().map(|[x, y, z]| {
            let eye = v.at().eye;
            let from_eye = v3::sub(&[world::nearest(x, eye[0]), y, z], &eye);
            (from_eye, CAR_HALF_LENGTH_U)
        }),
        // The renderer sizes the markers with the pixels a unit the core lays
        // them out with.
        px_per_unit: screen::px_per_unit(),
        // Screen occlusion also takes the corners' occlusion, and reads it
        // softer.
        corner_ao: if matches!(settings.ao, AoMode::Corner | AoMode::Screen) {
            param::AO_STRENGTH
        } else {
            0.0
        },
        screen_ao: settings.ao == AoMode::Screen,
        low_spec: !settings.texture,
        shadow: settings.shadow,
        camera_gizmo: settings.camera_gizmo,
        clouds: cloud::clouds_shown(),
        drift: environment_drift(),
        update,
        environment: environment_words(),
        decor: &decor,
        skins: &skins[..skin_cnt],
        character_surfaces: &character_surfaces[..surface_cnt],
        materials: [material::COLOR, material::SURFACE]
            .map(|image| load_of(image).and_then(load_image)),
        moon: load_of(moon::IMAGE).and_then(load_image),
        imagery_global: load_image(GLOBAL),
        imagery_layer: ImageryLayer {
            window,
            layers: &layers,
            upload: &mut imagery_upload,
        },
        ground: GroundInput {
            upload: &mut terrain_upload,
            pool: clipmap::pool_top().max(param::WAYS_POOL_FIRST_WORDS),
        },
        cast: o.as_ref().and(eye).map(|eye| Cast {
            eye,
            clipmap: clipmap::table(),
            shards: cast::shards(),
            objects: store::objects(),
            decor: gpu::frame(),
            receivers,
            ray_cnt: settings.ray_cnt,
        }),
        text: marker::text_raster,
        atlas: atlas(),
        // Only the profiler reads the draw count, and it records only while
        // its setting is on.
        counted: settings.perf,
        animated,
    });
    let after_encode = clock();
    let upload_ms = upload_ms.get();
    if out.redraw {
        invalidate(InvalidationReason::Pending);
    }
    // An image the frame has taken into a texture needs its file no more.
    api::take_complete(loader::on_image_complete);
    // The scale is read before `resolution::load`, which may change it for
    // the next frame.
    let scale = resolution::drawn_scale();
    resolution::load(pace, out.stat.and_then(|stat| stat.gpu));
    if out.stat.is_some() {
        SCREEN_DEVICE.set(Some(api::device_generation()));
    }
    let mut parts = [0.0; StagePartName::ALL.len()];
    parts[StagePartName::Assemble as usize] = after_assemble - t0;
    parts[StagePartName::Upload as usize] = upload_ms;
    parts[StagePartName::Encode as usize] = after_encode - after_assemble - upload_ms;
    parts[StagePartName::Judge as usize] = clock() - after_encode;
    FrameReport {
        kind: out.kind,
        stat: out.stat,
        scale,
        parts,
    }
}

/// The scene's part of a frame (frame.rs `scene_tick`), handed what control
/// decided. `pivot` is the camera's and `heading` the view's, and they place
/// the world gizmo.
/// `edit` is the pointer's preview, and decor leaves out what it hides. `draft` is the
/// marker tool's draft, which the markers show.
pub(crate) fn scene_step(
    ctx: &mut TickContext,
    pivot: Option<q3::Q3>,
    heading: Option<f64>,
    edit: &RenderEdit,
    draft: Option<&Draft>,
) {
    let v = view();

    let anchor = sea_under_eye();
    let e = v.at().eye;
    let frame = Frame {
        anchor,
        eye: e,
        frustum: v.frustum.about(anchor),
        camera: v3::sub(&e, &anchor),
        px_per_unit: screen::px_per_unit() * resolution::dpr(),
        delta_s: ctx.delta,
    };

    // The world gizmo is laid before the scene adds its draws, so its lines
    // and the origin they are drawn about come from the same frame.
    let show = settings().world_gizmo;
    frame_gizmo_step(show, pivot, heading);
    coverage_gizmo_step(show);
    let (list, models) = (draw_list(), model::models());
    let animating = scene::animate(list, models, &frame);
    scene::draw(list, models);
    gpu::step(frame.eye, edit);
    cloud::step(draw_list(), &frame);
    marker::step(&frame, draft);
    marker::draw(draw_list());
    if animating {
        invalidate(InvalidationReason::Animation);
    }
}
