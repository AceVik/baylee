//! A loss is an edge in the public seat view. Freeze its on-screen source
//! before the HUD rebuilds. The wave, cards and result use one clock.
use crate::{Duel, DuelPhase, DuelSet, hud, table};
use baylee_core::ids::{PlayerId, SeatSet};
use bevy::{asset::embedded_asset, prelude::*, ui::UiGlobalTransform};
use hud::seatbar::attached::Panel;

mod light;

pub(crate) const DURATION: f32 = 1.25;
/// The fracture in mana-burst.wav occurs at 780 ms. Age zero is impact.
pub(crate) const CHARGE: f32 = 0.78;
const SPEED: f32 = 1.5;

/// A single wave in logical UI pixels, independent of monitor scale.
#[derive(Clone, Copy, Debug)]
pub struct Burst {
    /// Centre of the last plate that the player actually saw.
    pub origin: Vec2,
    /// Time relative to impact, in seconds. Negative during the charge.
    pub age: f32,
    /// Window at launch.
    pub size: Vec2,
}

impl Burst {
    /// Time of flight from the nameplate to a projected object.
    pub fn arrival(self, at: Vec2) -> f32 {
        at.distance(self.origin) / (self.size.length().max(1.) * SPEED)
    }
}

/// Completed hits stay recorded until teardown, so the final snapshot
/// cannot draw the same card again.
#[derive(Resource, Default)]
pub struct Bursts {
    playing: SeatSet,
    settled: SeatSet,
    hits: Vec<(PlayerId, Burst)>,
    ending: Option<f32>,
    /// Dropped with the visuals on a replay seek or a new table.
    pub(crate) sound: crate::sound::Finale,
}

impl Bursts {
    #[cfg(test)]
    pub(crate) fn for_test(owner: PlayerId, age: f32) -> Self {
        let size = Vec2::new(1280., 720.);
        Self {
            hits: vec![(
                owner,
                Burst {
                    origin: size * 0.5,
                    size,
                    age,
                },
            )],
            ..default()
        }
    }

    /// One wave per eliminated owner, including simultaneous eliminations.
    pub fn hit(&self, owner: PlayerId) -> Option<Burst> {
        self.hits
            .iter()
            .find(|(id, _)| *id == owner)
            .map(|(_, hit)| *hit)
    }

    fn observe(&mut self, player: PlayerId, lost: bool, at: impl FnOnce() -> Option<Burst>) {
        if player.get() > SeatSet::MAX_SEAT {
            return;
        }
        if self.settled.contains(player) {
            return;
        }
        if lost {
            // A join with an already lost seat or a plate off screen has
            // no visible edge, even if the player moves the camera later.
            self.settled.insert(player);
            if self.playing.contains(player)
                && let Some(hit) = at()
            {
                self.sound.strike(hit.origin.x, hit.size.x);
                self.hits.push((player, hit));
            }
        } else {
            self.playing.insert(player);
        }
    }

    fn advance(&mut self, dt: f32, still: bool, game_over: bool) {
        for (_, burst) in &mut self.hits {
            if burst.age < DURATION {
                burst.age = if still {
                    DURATION
                } else {
                    (burst.age + dt).min(DURATION)
                };
            }
        }
        if game_over {
            // A draw or effect win needn't involve a loss at all. Give the
            // wave room only when there is a wave still crossing the board.
            let delay = self
                .hits
                .iter()
                .map(|(_, hit)| 0.53 - hit.age)
                .fold(0., f32::max);
            let age = self.ending.map_or(-delay, |age| age + dt);
            self.ending = Some(if still { 1. } else { age.min(1.) });
        }
    }

    pub(crate) fn reveal(&self) -> Option<f32> {
        self.ending.map(|age| {
            let t = (age / 0.43).clamp(0., 1.);
            t * t * (3. - 2. * t)
        })
    }

    /// The input shield is already up. Do not follow an invisible exit.
    pub fn waiting(&self) -> bool {
        self.reveal().is_some_and(|lit| lit < 0.15)
    }
}

pub(super) fn install(app: &mut App) {
    app.init_resource::<Bursts>()
        .add_systems(OnEnter(DuelPhase::Closed), |mut bursts: ResMut<Bursts>| {
            *bursts = Bursts::default();
        })
        .add_systems(
            Update,
            (
                watch
                    .before(crate::sound::play_the_cues)
                    .before(table::sync_scene)
                    .before(hud::sync_seat_bars)
                    .before(hud::dim_the_table),
                collapse.after(hud::place_seat_bars).after(watch),
                reveal.after(hud::dim_the_table),
            )
                .in_set(DuelSet::Present)
                .run_if(not(in_state(DuelPhase::Closed))),
        );
    if app.world().contains_resource::<AssetServer>() {
        embedded_asset!(app, "shaders/elimination.wesl");
        light::install(app);
    }
}

fn identity(panel: Option<&Panel>) -> bool {
    matches!(panel, None | Some(Panel::Identity))
}

fn watch(
    duel: Res<Duel>,
    mut bursts: ResMut<Bursts>,
    windows: Query<&Window>,
    ui: Option<Res<UiScale>>,
    bars: Query<(
        &hud::SeatBar,
        Option<&Panel>,
        &ComputedNode,
        &UiGlobalTransform,
    )>,
    time: Res<Time>,
    prefs: Option<Res<crate::prefs::Prefs>>,
) {
    let Some(view) = &duel.view else { return };
    let still = prefs.as_ref().is_some_and(|p| p.all().reduce_motion);
    // Keep a real clock for the sound, even at a custom card motion speed.
    let dt = time.delta_secs().clamp(0., 0.25);
    let over = duel.ending().is_some();
    let bursts = bursts.bypass_change_detection();
    for seat in &view.seats {
        bursts.observe(seat.player, seat.has_lost(), || {
            if duel.closed.is_some() {
                return None;
            }
            let size = hud::scale::space(windows.single().ok()?, ui.as_deref());
            let (_, _, measured, at) = bars.iter().find(|(bar, panel, measured, _)| {
                bar.player == seat.player && identity(*panel) && measured.size().min_element() > 0.
            })?;
            let origin = at.translation * measured.inverse_scale_factor;
            (size.min_element() > 0. && origin.is_finite()).then(|| Burst {
                origin: origin.clamp(Vec2::ZERO, size),
                size,
                age: -CHARGE,
            })
        });
    }
    bursts.advance(dt, still, over);
}

// The regular placement system recomputes the identity plate's scale from
// its mat each frame. Crumple it only at impact, then restore the public
// status so a spectator can still inspect an eliminated seat.
fn collapse(bursts: Res<Bursts>, mut bars: Query<(&hud::SeatBar, &Panel, &mut UiTransform)>) {
    if !bursts.hits.iter().any(|(_, hit)| hit.age < 1.) {
        return;
    }
    for (bar, panel, mut transform) in &mut bars {
        if let Panel::Identity = panel
            && let Some(hit) = bursts.hit(bar.player)
            && hit.age < 1.
        {
            if hit.age < 0. {
                let charge = (1. + hit.age / CHARGE).clamp(0., 1.);
                transform.scale *= 1. - 0.16 * charge.powi(3);
                continue;
            }
            let fold = (hit.age / 0.13).min(1.);
            let return_t = ((hit.age - 0.73) / 0.27).clamp(0., 1.);
            let scale = (1. - fold * fold + 1. - (1. - return_t).powi(3)).max(0.001);
            transform.scale *= Vec2::new(scale.sqrt(), scale) * (0.84 + 0.16 * return_t);
        }
    }
}

type ExitRow = (With<hud::FinishExits>, Without<hud::FinishSheet>);

fn reveal(
    bursts: Res<Bursts>,
    mut sheets: Query<&mut Visibility, With<hud::FinishSheet>>,
    mut exits: Query<(&mut UiTransform, &mut Visibility), ExitRow>,
) {
    let light = bursts.reveal().unwrap_or(1.);
    for mut visibility in &mut sheets {
        visibility.set_if_neq(if light <= 0. {
            Visibility::Hidden
        } else {
            Visibility::Inherited
        });
    }
    for (mut transform, mut visibility) in &mut exits {
        visibility.set_if_neq(if bursts.waiting() {
            Visibility::Hidden
        } else {
            Visibility::Inherited
        });
        let ease = (1. - light).powi(3);
        transform.set_if_neq(UiTransform {
            translation: Val2::px(0., 18. * ease),
            scale: Vec2::splat(1. - 0.075 * ease),
            ..default()
        });
    }
}

#[cfg(test)]
mod tests;
