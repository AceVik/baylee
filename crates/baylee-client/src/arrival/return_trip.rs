//! Bring the same astrolabe back over the verdict. The opaque midpoint
//! straddles the real camera switch, including a late frame loading the lobby.
use super::{DuelCommand, DuelPhase, PassageMaterial, PassageParams};
use crate::{elimination::Bursts, hud::motion, prefs::Prefs};
use bevy::{ecs::system::SystemParam, prelude::*};

#[derive(Resource, Default)]
pub(crate) struct Trip {
    leg: Leg,
}

impl Trip {
    /// Whether it lies over the window, so that nobody sees the table go.
    pub(crate) fn covers(&self) -> bool {
        self.leg != Leg::Idle
    }

    #[cfg(test)]
    pub(crate) fn arriving() -> Self {
        Self { leg: Leg::Switch }
    }
}

#[derive(Default, Debug, PartialEq, Clone, Copy)]
enum Leg {
    #[default]
    Idle,
    Cover(f32),
    Switch,
    Uncover(f32),
}

impl Leg {
    // At 0.4 the aperture in loading.wesl has closed across the last pixel.
    fn flight(self) -> f32 {
        match self {
            Self::Cover(t) => 1. - 0.6 * t,
            Self::Switch => 0.4,
            Self::Uncover(t) => 0.4 + 0.6 * t,
            Self::Idle => 1.,
        }
    }

    fn step(self, phase: DuelPhase, dt: f32, still: bool) -> Self {
        match (self, phase) {
            (Self::Cover(t), DuelPhase::Finished) => {
                let t = motion::step(t, 0.34, dt, still);
                if t >= 1. {
                    Self::Switch
                } else {
                    Self::Cover(t)
                }
            }
            (Self::Switch, DuelPhase::Finished) => Self::Switch,
            (Self::Switch, DuelPhase::Closed) if !still => Self::Uncover(0.),
            (Self::Uncover(t), DuelPhase::Closed) => {
                let t = motion::step(t, 0.46, dt, still);
                if t >= 1. {
                    Self::Idle
                } else {
                    Self::Uncover(t)
                }
            }
            _ => Self::Idle,
        }
    }
}

/// Both keyboard and pointer follow the same route. A second press cannot
/// change replay consent or request a rematch while the screen is covered.
#[derive(SystemParam)]
pub(crate) struct Exit<'w> {
    commands: MessageWriter<'w, DuelCommand>,
    bursts: Option<Res<'w, Bursts>>,
    trip: Option<ResMut<'w, Trip>>,
    prefs: Option<Res<'w, Prefs>>,
}

impl Exit<'_> {
    pub(crate) fn blocked(&self) -> bool {
        self.trip.as_ref().is_some_and(|t| t.leg != Leg::Idle)
            || self.bursts.as_ref().is_some_and(|b| b.waiting())
    }

    pub(crate) fn close(&mut self, returning: bool) {
        if returning
            && let Some(trip) = self.trip.as_mut()
            && !self.prefs.as_ref().is_some_and(|p| p.all().reduce_motion)
        {
            trip.leg = Leg::Cover(0.);
        } else {
            // Headless embedders and reduced motion require no extra frame.
            self.commands.write(DuelCommand::Close);
        }
    }
}

#[derive(Component)]
struct Cover;

pub(super) fn install(app: &mut App) {
    app.init_resource::<Trip>().add_systems(
        PostUpdate,
        paint
            .before(bevy::ui::UiSystems::Prepare)
            .run_if(|trip: Res<Trip>| trip.leg != Leg::Idle),
    );
}

#[allow(clippy::too_many_arguments)]
fn paint(
    mut commands: Commands,
    mut trip: ResMut<Trip>,
    phase: Res<State<DuelPhase>>,
    time: Res<Time>,
    prefs: Option<Res<Prefs>>,
    mut closes: MessageWriter<DuelCommand>,
    windows: Query<&Window, With<bevy::window::PrimaryWindow>>,
    mut materials: ResMut<Assets<PassageMaterial>>,
    cover: Query<(Entity, &MaterialNode<PassageMaterial>), With<Cover>>,
    mut effects: crate::sound::Effects,
) {
    let still = prefs.as_ref().is_some_and(|p| p.all().reduce_motion);
    let speed = prefs.as_ref().map_or(1., |p| p.all().motion_speed.factor());
    let dt = motion::sanitize_dt(time.delta_secs()) * speed;
    let last = trip.leg;
    trip.leg = last.step(*phase.get(), dt, still);
    if last != Leg::Switch && trip.leg == Leg::Switch {
        closes.write(DuelCommand::Close);
    }
    if trip.leg == Leg::Idle || still {
        for (entity, _) in &cover {
            commands.entity(entity).despawn();
        }
        return;
    }
    let aspect = windows
        .single()
        .map_or(1., |w| w.width() / w.height().max(1.));
    let flight = trip.leg.flight();
    // Cancel the loading shader's long forward spin. This is a much
    // shorter return and should feel like a single smooth rotation.
    let clock = time.elapsed_secs_wrapped() - 12. * flight * flight;
    let params = PassageParams {
        scene: Vec4::new(aspect, clock, flight, 0.),
        state: Vec4::new(3., 1., 0., 0.),
        login: Vec4::ONE,
        ..default()
    }
    .with_motes();
    if let Ok((_, handle)) = cover.single() {
        if let Some(mut material) = materials.get_mut(&handle.0) {
            material.params = params;
        }
    } else {
        effects.homeward();
        commands.spawn((
            Cover,
            Node {
                position_type: PositionType::Absolute,
                width: percent(100),
                height: percent(100),
                ..default()
            },
            MaterialNode(materials.add(PassageMaterial { params })),
            // Over the report launcher, below an already open report.
            GlobalZIndex(950),
            Pickable {
                should_block_lower: true,
                is_hoverable: true,
            },
        ));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn keeps_the_camera_switch_covered_and_issues_close_once() {
        let mut leg = Leg::Cover(0.);
        let mut closes = 0;
        for _ in 0..24 {
            let next = leg.step(DuelPhase::Finished, 0.035, false);
            if leg != Leg::Switch && next == Leg::Switch {
                closes += 1;
            }
            assert!(next.flight() <= leg.flight() + f32::EPSILON);
            leg = next;
        }
        assert_eq!(closes, 1);
        assert_eq!(leg, Leg::Switch);
        leg = leg.step(DuelPhase::Closed, 1., false);
        assert_eq!(leg, Leg::Uncover(0.));
        for _ in 0..24 {
            let next = leg.step(DuelPhase::Closed, 0.035, false);
            assert!(next.flight() >= leg.flight());
            leg = next;
        }
        assert_eq!(leg, Leg::Idle);
    }

    #[test]
    fn reduced_motion_or_a_new_duel_never_strands_the_cover() {
        assert_eq!(
            Leg::Cover(0.1).step(DuelPhase::Finished, 0., true),
            Leg::Switch
        );
        assert_eq!(Leg::Switch.step(DuelPhase::Closed, 0., true), Leg::Idle);
        assert_eq!(
            Leg::Uncover(0.2).step(DuelPhase::Opening, 0., false),
            Leg::Idle
        );
    }
}
