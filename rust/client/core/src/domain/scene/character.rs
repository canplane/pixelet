// pxl-core/domain/scene/character.rs

//! The characters a player can be, a person or a pet, as the character
//! catalog lists them (`spec/spec/asset/character.json5`). The two the player
//! chose make up the scene's companion (`companion.rs`).
//!
//! A character plays the clips of a model registered once at the character's
//! height. What belongs to one character alone is its catalog row, its clips'
//! times, its joint palette in a heap block of its own, and the place the
//! companion's walk gives it (`companion.rs`).
//!
//! The world and a character surface each draw a character. The world draws it where it
//! shows, as a decor is drawn where it does (`query::body_shown`),
//! and there chooses as it does for decor's lods (`view::lens`), by how many
//! camera grid cells the character spans. Above the model's edge it is posed as it plays. Between
//! the model's edge and the impostor's its pose is held. Below the impostor's
//! edge it is not drawn, as decor that small is not, and it is not drawn in
//! first person, where the person is the one looking. A character surface draws it whole, from
//! the surface's own viewpoint (`surface.rs`).

pub(crate) mod car;
pub(crate) mod companion;
pub(crate) mod param;
pub(crate) mod surface;

use pxl_render::frame::shader::record::PIPELINE_SKINNED;
use pxl_render::gpu::api::Image;
use pxl_render::gpu::draw::{Draw, DrawId, DrawList, Position, ReceiverBox, scaled_draw};
use pxl_spec::asset::catalog::Slot;
pub(crate) use pxl_spec::asset::character::Group;
use pxl_spec::asset::character::group::{person, pet};
use pxl_spec::space::coord::v3::{self, V3};
use xpute_guest::clock::now;
use xpute_kit::status::bug::OrBug;
use xpute_kit::status::errno::Errno;
use xpute_link::abi::types::Lent;
use xpute_link::mem;

use crate::domain::query::body_shown;
use crate::domain::scene::animation;
use crate::domain::scene::frame::Frame;
use crate::domain::scene::model::asset::model_of;
use crate::domain::scene::model::registry::{ModelTable, blend};
use crate::domain::scene::model::{draw_list, models};
use crate::domain::scene::transform::Transform;
use crate::domain::view::lens::{StepClock, cell_there, decor_impostor_angle, decor_model_angle};
use crate::sys::heap;
use crate::sys::io::loader::{load_image, load_of};

pub(crate) const CHARACTER_CNT: usize = person::MODELS.len() + pet::MODELS.len();

/// One model a character, registered once at the character's own height. A
/// character surface's draw scales the model to one unit tall.
pub(crate) const MODEL_CAP: usize = CHARACTER_CNT;

/// The catalog row `number` of `group`: its model, its skin, its height in
/// units and its walk clip. None past the group's last row.
fn row(group: Group, number: u8) -> Option<(Slot, Slot, f64, u32)> {
    let n = usize::from(number);
    Some(match group {
        Group::Person => (
            *person::MODELS.get(n)?,
            person::SKIN,
            person::SIZE,
            person::MOVE_CLIP,
        ),
        Group::Pet => (*pet::MODELS.get(n)?, pet::SKIN, pet::SIZE, pet::MOVE_CLIP),
    })
}

#[derive(Clone, Copy)]
struct ClipTime {
    clip: u32,
    time: f32,
}

pub(crate) struct Character {
    group: Group,
    /// The character's row in its group, as the settings store holds it.
    pub number: u8,
    /// The model's index in `ModelTable`.
    model: u32,
    cur: Option<ClipTime>,
    prev: Option<ClipTime>,
    fade: f32,
    fade_len: f32,
    /// The joints' palette, one mat4 a joint, which the renderer uploads.
    palette: Box<[f32]>,
    palette_handle: u32,
    local: Vec<[f32; 10]>,
    global: Vec<[f32; 16]>,
    /// The pose the fade starts from. Its allocation is kept between fades.
    from: Vec<[f32; 10]>,
    /// Whether the palette shows the clips at their current times. The
    /// character is posed again only when it moves where it is seen, or when
    /// the palette does not show its clips.
    posed: bool,
    /// Whether the character showed and spanned the impostor's edge at the
    /// last tick, which decides whether it is drawn at all.
    visible: bool,
    /// How long, in seconds, the clip has run while it moves the character
    /// where it is seen. It advances by the wall clock between ticks, read at
    /// `last`, and a stall counts as one step.
    run: f64,
    last: f64,
    /// The clip's clock as drawn: `run` stepped one pixel's motion at a time
    /// (`lens::StepClock`). `clip_time` is the reading the clip last took.
    clock: StepClock,
    clip_time: f64,
    /// The character's draw in the world's list.
    id: DrawId,
    /// Where the body stands, the one point it is tested shown at
    /// (`body_shown`), by its walk's floors and by its drawing alike
    /// (companion.rs `drawn_at`). It is set with `transform`.
    pub(super) stands: V3,
    /// Where the character's walk last placed it in the world. None in first
    /// person.
    transform: Option<Transform>,
}

impl Character {
    /// The character of row `number` of `group`, once its model, registered
    /// at its height, and its skin have loaded. Each call asks for both again.
    /// None while they load, past the group's last row, or when the heap
    /// refuses.
    pub(crate) fn of(group: Group, number: u8) -> Option<Character> {
        let (slot, skin, height_u, _) = row(group, number)?;
        let (model, skin) = (
            model_of(slot, Some(height_u)),
            load_of(skin).and_then(load_image),
        );
        let (model, _) = (model?, skin?);
        Character::new(draw_list(), models(), model, group, number)
    }

    /// The character of row `number` of `group`, drawn as `model`, with its
    /// palette taken from the heap. None when the model is not
    /// registered or the heap refuses.
    fn new(
        draw: &mut DrawList,
        models: &ModelTable,
        model: u32,
        group: Group,
        number: u8,
    ) -> Option<Character> {
        let joint_cnt = models.get(model)?.joint_cnt();
        // Identity joints until the first tick.
        let mut palette = heap::zeroed::<f32>(joint_cnt.max(1) * 16)?;
        for j in 0..joint_cnt.max(1) {
            for d in 0..4 {
                palette[j * 16 + d * 5] = 1.0;
            }
        }
        let Lent {
            buf: palette_at,
            nbyte: palette_sz,
        } = mem::lent(&palette[..]);
        let palette_handle = draw.upload(palette_at, palette_sz, 0, 0);
        Some(Character {
            group,
            number,
            model,
            cur: None,
            prev: None,
            fade: 0.0,
            fade_len: 0.0,
            palette,
            palette_handle,
            local: vec![[0.0; 10]; joint_cnt],
            global: vec![[0.0; 16]; joint_cnt],
            from: Vec::new(),
            posed: false,
            visible: false,
            run: 0.0,
            last: 0.0,
            clock: StepClock::default(),
            clip_time: 0.0,
            id: DrawId::default(),
            stands: [0.0; 3],
            transform: None,
        })
    }

    /// The character's skin as the renderer takes it. None while it loads.
    pub(crate) fn skin(&self) -> Option<Image> {
        load_of(self.row().1).and_then(load_image)
    }

    /// The character's height in units: a cell for the person, a quarter of
    /// one for the pet.
    pub(crate) fn height_u(&self) -> f64 {
        self.row().2
    }

    /// Where the world draws the character, None where it does not (`tick`).
    fn drawn(&self) -> Option<Transform> {
        self.transform.filter(|_| self.visible)
    }

    /// The point over the character's head that a line hangs from, None
    /// while the world does not draw the character.
    pub(crate) fn over_head(&self) -> Option<V3> {
        let [x, y, z] = self.drawn()?.at;
        Some([x, y, z + self.height_u() + param::HEAD_CLEARANCE_U])
    }

    /// The index of the character's walk clip among its model's animations.
    pub(crate) fn move_clip(&self) -> u32 {
        self.row().3
    }

    fn row(&self) -> (Slot, Slot, f64, u32) {
        row(self.group, self.number).or_bug(Errno::ENOTRECOVERABLE)
    }

    /// Fades from the clip playing into `clip` over `fade_s` seconds. With no
    /// clip playing, `clip` starts at once. A clip the model lacks, or the
    /// clip already playing, changes nothing.
    pub(crate) fn play(&mut self, models: &ModelTable, clip: u32, fade_s: f32) {
        let lacks = models.get(self.model).is_none_or(|m| clip >= m.clip_cnt());
        if lacks || self.cur.is_some_and(|c| c.clip == clip) {
            return;
        }
        self.prev = self.cur;
        self.cur = Some(ClipTime { clip, time: 0.0 });
        self.posed = false;
        self.fade = 0.0;
        self.fade_len = if self.prev.is_some() {
            fade_s.max(0.0)
        } else {
            0.0
        };
    }

    pub(crate) fn free(self, draw: &mut DrawList) {
        draw.free(self.palette_handle);
    }

    /// Advances the character's clips and returns whether a frame must be
    /// asked for. A frame is asked for only a change a view can see.
    ///
    /// The world sees the character move when it stands in view, spans the
    /// model's edge, and either fades from one clip into the next or plays a
    /// clip that carries some point of it a camera grid cell or more; the
    /// rays observe nothing smaller. A clip that moves it less than a cell
    /// holds its time and its pose until the eye comes close enough to see
    /// the motion. A clip that moves it a cell or more steps when any point
    /// of it may have gone a display pixel from where it was drawn, or at the
    /// next key where its motion turns back (`Model::next_step`). Such a step
    /// asks for no frame: the frame is woken at the next step and draws it, as
    /// it is for the location indicator's bob.
    ///
    /// A character surface that shows the character (`on_surface`) sees it
    /// whole, from the surface's own viewpoint (`surface_draw`). There its clips
    /// run a frame a step, and every frame asks for a frame.
    pub(crate) fn tick(
        &mut self,
        draw: &mut DrawList,
        models: &ModelTable,
        frame: &Frame,
        on_surface: bool,
    ) -> bool {
        let mut dt = frame.delta_s as f32;
        let Some(m) = models.get(self.model) else {
            return false;
        };
        let length = |p: &ClipTime| m.duration(p.clip).filter(|&d| d > 0.0);
        let playing = self.cur.filter(|p| length(p).is_some());
        let moving = playing.is_some() || self.prev.is_some();
        // In the world, the character is there where it shows, where a
        // decor of its cell is drawn (`body_shown`).
        // There it is observed where its height spans the model's edge at
        // its distance, as a decor's longest side does, and drawn, posed or
        // not, where it spans the impostor's edge, as a decor's impostor is.
        let (mut seen, mut world_moves, mut dist, mut scale) = (false, false, 0.0, 1.0);
        self.visible = false;
        if let Some(t) = self.transform {
            scale = t.scale * m.scale();
            let about = v3::sub(&t.at, &frame.anchor);
            let r = f64::from(m.pose_radius(self.cur.map(|p| p.clip)) * scale);
            let extent = self.height_u() * f64::from(t.scale);
            dist = v3::len(&v3::sub(&about, &frame.camera));
            let cell_there = cell_there(dist);
            let shows = body_shown(self.stands);
            seen = shows && frame.frustum.sees(about, r) && extent >= decor_model_angle() * dist;
            self.visible = shows && extent >= decor_impostor_angle() * dist;
            world_moves = seen
                && (self.prev.is_some()
                    || playing.is_some_and(|p| f64::from(m.motion(p.clip) * scale) >= cell_there));
        }
        let mut moves = world_moves || on_surface && moving;
        let mut asks = moves || on_surface;
        // A clip without a fade, seen to move, steps when its pose may have
        // gone a display pixel from the pose drawn, or when its motion turns
        // back. A fade runs one frame a step.
        if let Some((p, d)) = playing
            .filter(|_| world_moves && !on_surface && self.prev.is_none())
            .and_then(|p| Some((p, f64::from(length(&p)?))))
        {
            let far = (dist / frame.px_per_unit / f64::from(scale)) as f32;
            let (start, shown) = (f64::from(p.time), self.clip_time);
            // For a reading `at` of `run`, the reading at which the clip next
            // steps.
            let step = |at: f64| {
                let t = (start + at - shown).rem_euclid(d) as f32;
                at + f64::from(m.next_step(p.clip, t, far) - t)
            };
            let wall = now();
            let since = if self.last > 0.0 {
                (wall - self.last) / 1000.0
            } else {
                frame.delta_s
            };
            self.last = wall;
            self.run += since.clamp(0.0, (step(self.run) - self.run).max(frame.delta_s));
            let (time, stepped) = animation::read(&mut self.clock, wall, self.run, 1000.0, step);
            dt = (time - self.clip_time) as f32;
            self.clip_time = time;
            (moves, asks) = (stepped, false);
        } else {
            self.last = 0.0;
        }
        let wrap = |p: &mut ClipTime| {
            p.time += dt;
            if let Some(d) = length(p) {
                p.time %= d;
            }
        };
        // A seen character's clip holds while its motion is too small to see.
        // An unseen character's clip runs on.
        let seen = seen || on_surface;
        let runs = moves || !seen;
        if runs {
            if let Some(p) = self.cur.as_mut() {
                wrap(p);
            }
            if let Some(p) = self.prev.as_mut() {
                wrap(p);
            }
            if self.prev.is_some() {
                self.fade += dt;
                if self.fade >= self.fade_len {
                    self.prev = None;
                }
            }
        }
        let joint_cnt = m.joint_cnt();
        if joint_cnt == 0 {
            return asks;
        }
        // An unseen character's clocks run on while its palette waits until
        // it is seen. A held character keeps the pose it has.
        if !moves && (self.posed || !seen) {
            self.posed &= !(moving && runs);
            return asks;
        }
        self.posed = true;
        m.pose(self.cur.map(|p| (p.clip, p.time)), &mut self.local);
        if let Some(prev) = self.prev {
            self.from.resize(joint_cnt, [0.0; 10]);
            m.pose(Some((prev.clip, prev.time)), &mut self.from);
            let w = if self.fade_len > 0.0 {
                (self.fade / self.fade_len).clamp(0.0, 1.0)
            } else {
                1.0
            };
            for (to, from) in self.local.iter_mut().zip(self.from.iter()) {
                *to = blend(from, to, w);
            }
        }
        m.palette(
            &self.local,
            &mut self.global,
            &mut self.palette[..joint_cnt * 16],
        );
        let Lent {
            buf: palette_at,
            nbyte: palette_sz,
        } = mem::lent(&self.palette[..]);
        draw.rewrite(self.palette_handle, palette_at, palette_sz);
        asks
    }

    /// Adds the character to the world's list where its walk placed it, when
    /// it spans the impostor's edge (`tick`). Neither its draw nor its
    /// receiver box (`ReceiverBox::ball`) depends on the eye. Every character
    /// the world draws receives the sun's shadow map, and the map covers the
    /// receivers the eye sees.
    pub(crate) fn draw(&self, draw: &mut DrawList, models: &ModelTable) {
        let Some(m) = models.get(self.model).filter(|m| m.handle() != 0) else {
            return;
        };
        let Some(t) = self.drawn() else {
            return;
        };
        draw.draw_scaled(
            &self.id,
            PIPELINE_SKINNED,
            m.handle(),
            self.palette_handle,
            self.model,
            Position::of(t.at),
            t.rot,
            t.scale * m.scale(),
            Some(ReceiverBox::ball(t.at)),
        );
    }

    /// The character's draw for a character surface, which no list holds.
    /// The character stands where its walk placed it, or at the origin while
    /// it has no place; the surface looks at that point either way.
    /// The model is scaled to one unit tall, as the surface frames it
    /// (pxl-render pass/character.rs), and turned by the clock so that
    /// every side shows. None while the model is not uploaded.
    pub(crate) fn surface_draw(&self, models: &ModelTable) -> Option<Draw> {
        let m = models.get(self.model).filter(|m| m.handle() != 0)?;
        let at = self.transform.map_or([0.0; 3], |t| t.at);
        let rot = (now() / 1000.0 * param::SURFACE_SPIN_RAD_S % core::f64::consts::TAU) as f32;
        Some(scaled_draw(
            PIPELINE_SKINNED,
            m.handle(),
            self.palette_handle,
            self.model,
            Position::of(at),
            rot,
            m.scale() / self.height_u() as f32,
        ))
    }
}

#[cfg(test)]
#[path = "character.test.rs"]
mod test;
