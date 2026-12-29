//! The send button in the shell: it presses the lead action of what is on
//! show, wherever the focus stands.
//!
//! A sheet or a screen leads where exactly one live primary button of the
//! table the keyboard walks is drawn. That button then wears the send button's
//! picture ([`crate::shellkit::prompt`]), so what it presses is always said.
//! With none or several, the screen's own shortcut answers instead
//! ([`baylee_client_core::padmap::lead`]).

use baylee_client_core::padmap::Ask;
use bevy::prelude::*;

use super::PadAsks;
use crate::shellkit::controls::Disabled;
use crate::shellkit::focus::{Activated, FocusReport, FocusSystems, FocusVisuals, Stop};
use crate::shellkit::prompt::{Lead, LeadStop};

pub(super) fn install(app: &mut App) {
    app.init_resource::<LeadStop>()
        .add_message::<Activated>()
        .add_systems(Update, press.after(FocusSystems))
        .add_systems(PostUpdate, find.after(FocusVisuals));
}

/// Which control leads, once the frame's tree and focus stand.
#[allow(clippy::type_complexity)]
fn find(
    focus: Option<Res<FocusReport>>,
    leads: Query<(Entity, &Stop, Option<&InheritedVisibility>), (With<Lead>, Without<Disabled>)>,
    mut lead: ResMut<LeadStop>,
) {
    let table = focus.and_then(|focus| focus.table);
    let mut drawn = leads
        .iter()
        .filter(|(_, stop, seen)| Some(stop.table) == table && seen.is_none_or(|seen| seen.get()))
        .map(|(control, ..)| control);
    let one = drawn.next().filter(|_| drawn.next().is_none());
    lead.set_if_neq(LeadStop(one));
}

/// Presses it, as `Enter` on it would.
fn press(
    asks: Res<PadAsks>,
    lead: Res<LeadStop>,
    stops: Query<&Stop>,
    mut out: MessageWriter<Activated>,
) {
    if !asks.shell.iter().any(|ask| matches!(ask, Ask::Lead(_))) {
        return;
    }
    if let Some((entity, stop)) = lead.0.and_then(|e| Some((e, *stops.get(e).ok()?))) {
        out.write(Activated {
            entity,
            stop,
            by_key: true,
        });
    }
}
