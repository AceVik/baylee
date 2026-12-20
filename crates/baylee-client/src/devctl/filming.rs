//! `/shell {"filming":"true"}`: the table without the controls that are only
//! tools, for a picture of the game. What goes is the arrangement's pill, the
//! report button, the hand's sorting chip, the slip over the hand, which lies
//! on the own lands where a picture ends above the hand, and the step panels,
//! which a nearer camera cuts at the edge of the frame and whose glass would
//! lie on an attacker's print. They stay in
//! the tree and keep their places; only their drawing stops, and `"false"`
//! brings it back. Cards, seats, lines, life and buttons of the game stay.

use crate::hud::seatbar::attached::Panel;
use bevy::prelude::*;

/// Whether the tools are out of the picture.
#[derive(Resource, Default)]
pub(super) struct Filming(bool);

impl Filming {
    /// Takes the request's word, and answers with it. Anything but `true` and
    /// `false` changes nothing and is not answered.
    pub(super) fn told(&mut self, wanted: Option<&str>) -> Option<String> {
        let on = wanted?.parse::<bool>().ok()?;
        self.0 = on;
        Some(format!("\"filming\":{on}"))
    }
}

pub(super) fn install(app: &mut App) {
    app.init_resource::<Filming>().add_systems(
        PostUpdate,
        clear_the_set.before(bevy::camera::visibility::VisibilitySystems::VisibilityPropagate),
    );
}

#[allow(clippy::type_complexity)] // One query names everything that goes.
fn clear_the_set(
    filming: Res<Filming>,
    mut tools: Query<
        (
            &mut Visibility,
            Option<&crate::hud::MenuButton>,
            Option<&Panel>,
        ),
        Or<(
            With<crate::arrangement::ArrangementPill>,
            With<crate::report::ReportCorner>,
            With<Panel>,
            With<crate::hud::DrawerRoot>,
            With<crate::hud::MenuButton>,
        )>,
    >,
) {
    if filming.is_changed() {
        crate::staged::film(filming.0);
    } else if !filming.0 {
        return;
    }
    for (mut shown, button, panel) in &mut tools {
        if panel.is_some_and(|p| !matches!(p, Panel::Phases)) {
            continue;
        }
        if button.is_some_and(|b| !matches!(b.action, crate::hud::MenuAction::SortHand(_))) {
            continue;
        }
        let wanted = if filming.0 {
            Visibility::Hidden
        } else {
            Visibility::Inherited
        };
        shown.set_if_neq(wanted);
    }
}
