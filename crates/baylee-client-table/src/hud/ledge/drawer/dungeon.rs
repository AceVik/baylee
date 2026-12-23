//! A resolving venture's question on the map (CR 701.49b, 701.49c): which
//! dungeon to enter, or which of the rooms ahead. The map is the answer's
//! list, so the drawer draws no rows beside it.
#[allow(clippy::wildcard_imports)] // the drawer's vocabulary
use super::*;
use crate::hud::dungeonmap::{Page, SHEET_W};
use baylee_client_core::dungeonmap::{Question, Shown, travellers};

/// The page for the question now asked of this seat, laid out before its
/// width is known ([`DrawerRevision::fit_the_map`]).
pub(super) fn page(duel: &Duel) -> Option<Page> {
    let interaction = duel.interaction.as_ref()?;
    let (player, question) = Question::asked(interaction.pending())?;
    let chosen = interaction.chosen_index();
    let here = duel
        .view
        .as_ref()
        .and_then(|view| travellers(view).into_iter().find(|at| at.player == player));
    Some(Page {
        shown: Shown::asked(&question, chosen, here),
        player,
        question: Some((question, chosen)),
        decision: interaction.decision_id(),
        inner: 0.0,
        finger: None,
        text: 1.0,
    })
}

/// Lays a solid ground behind the map. Its sheet is wide enough to reach over
/// an open stack, whose words would read through the drawer's cloth.
pub(super) fn back(commands: &mut Commands, panel: Entity) {
    commands.entity(panel).with_child((
        Node {
            position_type: PositionType::Absolute,
            left: px(0),
            right: px(0),
            top: px(0),
            bottom: px(0),
            border_radius: BorderRadius::top(px(BTN_R)),
            ..default()
        },
        BackgroundColor(palette::DOCK_GROUND),
        Pickable::IGNORE,
    ));
}

impl DrawerRevision {
    /// Gives the map the width its sheet has in a room `room` wide.
    pub(super) fn fit_the_map(&mut self, room: f32) {
        let wide = SHEET_W.min(room - if self.phone { 0.0 } else { 4.0 * EDGE });
        let finger = self.phone.then(|| self.controls.finger());
        let text = self.controls.size(1.0);
        if let Some(page) = &mut self.map {
            page.inner = wide - 2.0 * PAD_X - 2.0;
            page.finger = finger;
            page.text = text;
        }
    }

    /// The open panel's width: a map's, or every other question's.
    pub(super) fn width(&self) -> f32 {
        self.map.as_ref().map_or_else(
            || self.controls.panel_width(),
            |page| page.inner + 2.0 * PAD_X + 2.0,
        )
    }
}
