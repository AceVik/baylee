//! The control a finger skips by on a phone's bar: a tap goes to the next
//! phase, holding it to the next turn. A ring fills while it is held, so a
//! finger that only rests is seen before anything happens, and lifting it
//! early is the tap.

#[allow(clippy::wildcard_imports)] // the ledge's shared vocabulary
use super::*;
use crate::ui_button::{Clicks, OwnTouch, UiButton};
use baylee_client_core::automation::{AutoPilot, RailRow};
use bevy::ui::{BorderGradient, ConicGradient, Pressed};

/// How long it is held for the next turn, seconds.
pub(crate) const SKIP_HOLD: f32 = 0.6;

/// Font Awesome Free's `forward-step`, in the shipped cmap.
const FORWARD_STEP: char = '\u{f051}';

/// The control.
#[derive(Component, Clone, Copy, Debug, PartialEq, Eq)]
pub struct SkipControl;

/// The ring round its mark.
#[derive(Component)]
pub struct SkipRing;

/// How long the control has been held, and whether that hold has skipped the
/// turn already: its release is no tap.
#[derive(Resource, Default, Debug, PartialEq)]
pub struct SkipHold {
    held: f32,
    fired: bool,
}

/// What a frame of holding the control comes to.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Skips {
    Nothing,
    Phase,
    Turn,
}

impl SkipHold {
    /// One frame of `dt` seconds with the finger `down` or not, and `tapped`
    /// where it was let go on the control.
    fn frame(&mut self, down: bool, tapped: bool, dt: f32) -> Skips {
        if tapped {
            let phase = !self.fired;
            *self = Self::default();
            return if phase { Skips::Phase } else { Skips::Nothing };
        }
        if !down {
            *self = Self::default();
            return Skips::Nothing;
        }
        self.held += dt;
        if self.held >= SKIP_HOLD && !self.fired {
            self.fired = true;
            return Skips::Turn;
        }
        Skips::Nothing
    }

    fn share(&self) -> f32 {
        (self.held / SKIP_HOLD).clamp(0.0, 1.0)
    }
}

/// The ring filled this far, from the top and with the clock.
fn ring(share: f32) -> BorderGradient {
    let turn = std::f32::consts::TAU * share;
    let full = palette::CANDLE;
    let rest = palette::CANDLE.with_alpha(0.0);
    BorderGradient(vec![
        ConicGradient::new(
            UiPosition::CENTER,
            vec![
                AngularColorStop::new(full, 0.0),
                AngularColorStop::new(full, turn),
                AngularColorStop::new(rest, turn),
                AngularColorStop::new(rest, std::f32::consts::TAU),
            ],
        )
        .into(),
    ])
}

pub(super) fn spawn(
    commands: &mut Commands,
    fonts: &UiFonts,
    lang: Lang,
    controls: Controls,
) -> Entity {
    let button = icons::icon_button(commands, fonts, controls, FORWARD_STEP, Look::Quiet);
    let side = controls.hit - 10.;
    let mark = commands
        .spawn((
            SkipRing,
            Node {
                position_type: PositionType::Absolute,
                left: px(4),
                top: px(4),
                width: px(side),
                height: px(side),
                border: UiRect::all(px(4)),
                border_radius: BorderRadius::MAX,
                ..default()
            },
            ring(0.0),
            Pickable::IGNORE,
        ))
        .id();
    commands.entity(button).add_child(mark).insert((
        SkipControl,
        OwnTouch,
        icons::tip(
            lang,
            Phrase::ActNextPhase.text(lang),
            None,
            Phrase::SkipHoldHint.text(lang),
        ),
    ));
    button
}

/// Skips by the control's taps and holds, and fills its ring.
#[allow(clippy::type_complexity)] // a Bevy query
pub fn hold_to_skip(
    time: Res<Time<Real>>,
    mut hold: ResMut<SkipHold>,
    mut taps: Clicks<SkipControl>,
    pressed: Query<(), (With<SkipControl>, With<Pressed>, With<UiButton>)>,
    mut rings: Query<&mut BorderGradient, With<SkipRing>>,
    mut duel: ResMut<Duel>,
) {
    let tapped = !taps.read().is_empty();
    let down = !pressed.is_empty();
    if !tapped && !down && *hold == SkipHold::default() {
        return;
    }
    match hold.frame(down, tapped, time.delta_secs()) {
        Skips::Nothing => {}
        Skips::Phase => next_phase(&mut duel),
        Skips::Turn => duel.skip_turn(),
    }
    for mut drawn in &mut rings {
        drawn.set_if_neq(ring(hold.share()));
    }
}

/// Passes on to the next phase, as its key does.
pub fn next_phase(duel: &mut Duel) {
    if duel.rests_from_skipping() {
        return;
    }
    if let Some((from, step)) = duel.view.as_ref().map(|v| (v.phase, v.step)) {
        duel.autopilot = Some(AutoPilot::ToNextPhase {
            from,
            row: RailRow::current(from, step),
        });
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_tap_skips_the_phase_and_a_hold_the_turn_and_never_both() {
        let mut hold = SkipHold::default();
        assert_eq!(hold.frame(true, false, 0.1), Skips::Nothing);
        assert_eq!(hold.frame(false, true, 0.1), Skips::Phase);
        assert_eq!(hold, SkipHold::default());

        for _ in 0..5 {
            assert_eq!(hold.frame(true, false, 0.1), Skips::Nothing);
        }
        assert!(hold.share() < 1.0, "the ring is not full before it fires");
        assert_eq!(hold.frame(true, false, 0.11), Skips::Turn);
        assert_eq!(hold.frame(true, false, 0.5), Skips::Nothing, "once a hold");
        assert_eq!(hold.frame(false, true, 0.1), Skips::Nothing, "no tap after");
    }

    #[test]
    fn a_finger_that_leaves_the_control_skips_nothing() {
        let mut hold = SkipHold::default();
        assert_eq!(hold.frame(true, false, 0.5), Skips::Nothing);
        assert_eq!(hold.frame(false, false, 0.1), Skips::Nothing);
        assert_eq!(
            hold.frame(true, false, 0.5),
            Skips::Nothing,
            "from the start"
        );
    }
}
