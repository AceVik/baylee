//! Planechase at the table. The plane belongs to the public view and the
//! button belongs to the current actor's private offer.
use crate::{
    Duel,
    feltmat::FeltMaterial,
    vista::{Loops, VistaClock, loops::plane},
};
use baylee_client_core::{Lang, Phrase, planeworld};
use baylee_core::ids::{GrantedActionId, ObjectId};
use baylee_engine::choice::PlayerAction;
use bevy::prelude::*;
use std::sync::{Mutex, PoisonError, mpsc};

mod palette;
pub(crate) mod pictures;
#[cfg(test)]
mod tests;

pub(crate) fn offer(duel: &Duel) -> Option<(ObjectId, u32)> {
    if duel.watching
        || duel.replay.is_some()
        || !duel.is_my_turn_to_act()
        || duel.paying()
        || duel.link_note.is_some()
        || !duel.outbox().is_empty()
    {
        return None;
    }
    let id = planeworld::plane(duel.view.as_ref()?)?.id;
    let legal = duel.interaction.as_ref()?.legal_actions()?;
    let offer = legal
        .granted_actions
        .iter()
        .find(|o| o.id == GrantedActionId::PLANAR_ROLL && o.source.object == id)?;
    Some((id, planeworld::price(offer)?))
}

pub(crate) fn roll(duel: &mut Duel, id: ObjectId, cost: u32) {
    if offer(duel) == Some((id, cost)) {
        duel.planes.open = false;
        duel.submit(PlayerAction::TakeGrantedAction {
            id: GrantedActionId::PLANAR_ROLL,
        });
    }
}

pub(crate) fn roll_key(duel: &mut Duel) {
    if let Some((id, cost)) = offer(duel) {
        roll(duel, id, cost);
    }
}

pub(crate) fn roll_label(lang: Lang, cost: u32) -> String {
    let price = if cost == 0 {
        Phrase::PlaneRollFree.text(lang).to_owned()
    } else {
        format!("{{{cost}}}")
    };
    format!("{} · {price}", Phrase::PlaneRoll.text(lang))
}

#[derive(Clone, Copy, PartialEq, Eq)]
struct World {
    number: usize,
    oracle: &'static str,
    small: bool,
}

impl World {
    fn current(duel: &Duel, low: bool) -> Option<Self> {
        let card = planeworld::plane(duel.view.as_ref()?)?.card?;
        let def = baylee_cards::by_index(card.index)?;
        let number = palette::WORLDS
            .iter()
            .position(|w| w.0 == def.faces[0].name)?
            + 1;
        #[cfg(feature = "dev-control")]
        let number = duel.glass.trial.unwrap_or(number);
        Some(Self {
            number,
            oracle: def.oracle_id,
            small: low || plane::small(),
        })
    }
}

/// The newest still, the one receding under it, and one delivery worker.
/// No deck order or private cards ever enter the loader.
#[derive(Default)]
pub struct Glass {
    world: Option<World>,
    painting: Option<&'static baylee_media::Plane>,
    still: Option<Handle<Image>>,
    old: Option<Handle<Image>>,
    delivery: Option<Mutex<mpsc::Receiver<pictures::Arrival>>>,
    requested_movie: bool,
    opacity: f32,
    #[cfg(feature = "dev-control")]
    trial: Option<usize>,
    #[cfg(feature = "dev-control")]
    step: Option<u16>,
    #[cfg(feature = "dev-control")]
    dice_step: Option<u16>,
    #[cfg(feature = "dev-control")]
    pub(crate) mats: bool,
}

impl Glass {
    /// One interval on the paused offline scene clock.
    #[cfg(feature = "dev-control")]
    pub fn step(&mut self, millis: u16) {
        self.step = Some(millis.min(2000));
        self.dice_step = self.step;
    }

    #[cfg(feature = "dev-control")]
    pub(crate) fn dice_delta(&self, dt: f32) -> f32 {
        self.dice_step.map_or(dt, |ms| f32::from(ms) / 1000.)
    }

    #[cfg(feature = "dev-control")]
    pub(crate) fn finish_step(mut duel: ResMut<Duel>) {
        duel.bypass_change_detection().glass.dice_step = None;
    }

    /// How much of the decoded frame is currently showing.
    #[cfg(feature = "dev-control")]
    #[must_use]
    pub fn film_opacity(&self) -> f32 {
        self.opacity
    }

    pub(crate) fn poster(&self, duel: &Duel) -> Option<Handle<Image>> {
        (self.world == World::current(duel, self.world?.small))
            .then(|| self.still.clone())
            .flatten()
    }

    /// A passive offline harness may inspect any composition on this table.
    /// No seed supplies a file name or changes the engine's offer.
    #[cfg(feature = "dev-control")]
    pub fn preview(&mut self, world: Option<usize>, mats: Option<bool>) -> bool {
        if !crate::harness::offline_pictures()
            || world.is_some_and(|n| {
                n > palette::WORLDS.len() || crate::harness::plane_port().is_some()
            })
        {
            return false;
        }
        if let Some(n) = world {
            self.trial = (n != 0).then_some(n);
        }
        if let Some(with) = mats {
            self.mats = with;
        }
        true
    }

    /// The table has finished loading the requested still.
    #[cfg(feature = "dev-control")]
    #[must_use]
    pub fn picture(&self) -> Option<usize> {
        self.still.as_ref()?;
        Some(self.world?.number)
    }

    fn change(&mut self, world: Option<World>, moving: bool, loops: Option<&Loops>) {
        if let Some(loops) = loops {
            loops.project(None);
        }
        if self.still.is_some() {
            self.old = self.still.take();
        }
        self.world = world;
        self.opacity = 0.0;
        self.requested_movie = moving;
        self.painting = None;
        self.delivery = world.map(|w| Mutex::new(pictures::ask(w, None, moving)));
    }

    fn receive(&mut self, images: &mut Assets<Image>, loops: Option<&Loops>) {
        let Some(rx) = &mut self.delivery else { return };
        let rx = rx.get_mut().unwrap_or_else(PoisonError::into_inner);
        loop {
            match rx.try_recv() {
                Ok(pictures::Arrival::Still(image, painting)) => {
                    self.still = Some(images.add(*image));
                    self.painting = Some(painting);
                }
                Ok(pictures::Arrival::Film(movie)) => {
                    if let Some(loops) = loops {
                        loops.project(Some(movie));
                    }
                }
                Err(mpsc::TryRecvError::Disconnected) => {
                    self.delivery = None;
                    break;
                }
                Err(mpsc::TryRecvError::Empty) => break,
            }
        }
    }
}

pub(crate) fn lights(duel: &Duel) -> Option<[Vec3; 2]> {
    let glass = &duel.glass;
    glass.still.as_ref()?;
    let (_, a, b) = palette::WORLDS[glass.world?.number - 1];
    Some([Vec3::from_array(a), Vec3::from_array(b)])
}

pub(crate) fn release(loops: Option<Res<Loops>>) {
    if let Some(loops) = loops {
        loops.project(None);
    }
}

/// The slab is still a single opaque draw. Only the dressing changes, and
/// only after the picture is ready. The ordinary felt is the last fallback.
#[allow(clippy::too_many_arguments)]
pub(crate) fn show(
    mut duel: ResMut<Duel>,
    time: Res<Time>,
    prefs: Res<crate::prefs::Prefs>,
    clock: Option<Res<VistaClock>>,
    loops: Option<Res<Loops>>,
    resting: Option<Res<crate::quality::Resting>>,
    quality: Option<Res<crate::quality::InUse>>,
    dice: Option<Res<crate::dice::Show>>,
    mut images: ResMut<Assets<Image>>,
    mut materials: ResMut<Assets<FeltMaterial>>,
    slabs: Query<&MeshMaterial3d<FeltMaterial>>,
) {
    let low = crate::quality::ambient_still(false, quality.as_deref());
    let world = World::current(&duel, low);
    if world.is_none() && duel.glass.world.is_none() {
        return;
    }
    let dt = time.delta_secs();
    let reduced = prefs.all().reduce_motion;
    let clock = clock.as_deref().copied().unwrap_or_default();
    let ended = duel.ending().is_some();
    let moving = !low && !ended && !reduced && clock.energy && !resting.is_some_and(|r| r.0);
    let reading = dice.is_some_and(|d| d.reading_plane(&duel)) && !ended;
    let loops = loops.as_deref();
    let duel = duel.bypass_change_detection();
    let glass = &mut duel.glass;
    #[cfg(feature = "dev-control")]
    let dt = glass.step.take().map_or(dt, |ms| f32::from(ms) / 1000.);
    if glass.world != world {
        glass.change(world, moving, loops);
    }
    glass.receive(&mut images, loops);
    if moving
        && !glass.requested_movie
        && glass.delivery.is_none()
        && glass.still.is_some()
        && let Some(w) = world
    {
        glass.requested_movie = true;
        glass.delivery = Some(Mutex::new(pictures::ask(w, glass.painting, true)));
    }
    let ready = glass.still.is_some();
    if !reading {
        duel.planes.tick(
            dt,
            ended || reduced || (!ready && glass.delivery.is_none()),
            ready,
        );
    }
    let (radius, _) = duel.planes.passage();
    if radius >= 1.0 {
        glass.old = None;
    }
    let still = glass.still.as_ref().or(glass.old.as_ref());
    let prior = glass.old.as_ref().filter(|_| ready);
    let frame =
        loops.and_then(|l| l.table_frame(&mut images, clock, moving && ready && radius >= 1.0));
    glass.opacity = if frame.is_some() {
        (glass.opacity + dt / 0.6).min(1.0)
    } else {
        0.0
    };
    let flags = Vec4::new(
        if prior.is_some() { radius } else { 1.0 },
        glass.opacity,
        f32::from(plane::WHOLE),
        f32::from(world.is_some_and(|w| w.number == 10)),
    );
    for handle in &slabs {
        let Some(material) = materials.get(handle) else {
            continue;
        };
        let film = |i: usize| frame.as_ref().map(|f| &f[i]);
        if material.still.as_ref() == still
            && material.prior.as_ref() == prior
            && material.film_y.as_ref() == film(0)
            && material.params.world == flags
        {
            continue;
        }
        if let Some(mut mat) = materials.get_mut(handle) {
            mat.still = still.cloned();
            mat.prior = prior.cloned();
            mat.film_y = film(0).cloned();
            mat.film_u = film(1).cloned();
            mat.film_v = film(2).cloned();
            mat.params.world = flags;
        }
    }
}
