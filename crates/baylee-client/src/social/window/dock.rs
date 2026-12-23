//! The chat at the foot of the table: small, folded until the player takes
//! it out, on the table's own tab. It stands in the free right end of the
//! hand's band, under its own button, where nothing of the game is drawn: the
//! hand moves aside for it, and where both do not fit it does not stand.
//!
//! It never takes the keys by itself. A press into its field or one of the
//! chat's keys does, and `Esc` gives them back.

#[allow(clippy::wildcard_imports)] // the window's own vocabulary
use super::*;
use crate::hud::{HAND_BAR_PAD, HAND_ZONE_H, LEDGE_H, hand_available, hand_leaves_room};
use crate::settings::TableChat;

/// Its width.
const WIDTH: f32 = 320.0;
/// Between it and the hand's last card.
const GAP: f32 = 12.0;
/// Under it, and over it to the ledge.
const FOOT: f32 = 8.0;
const TOP: f32 = 6.0;
/// Its head: the tab and its buttons.
pub(super) const HEAD_H: f32 = 28.0;

/// What of the hand's band it takes, from the band's right end.
const TAKEN: f32 = WIDTH + GAP;

/// Its size.
pub(super) const fn size() -> Vec2 {
    Vec2::new(WIDTH, HAND_ZONE_H - LEDGE_H - FOOT - TOP)
}

/// Its distance from the window's right edge and foot.
pub(super) const fn corner() -> (f32, f32) {
    (HAND_BAR_PAD, FOOT)
}

/// The tabs it carries: the table's, and the team's where there is one.
pub(super) fn carries(tab: ChatTab) -> bool {
    matches!(tab, ChatTab::Table | ChatTab::Team)
}

/// Whether the chat may stand at the foot of this table at all: the player
/// sits at one with a chat of its own, and the hand leaves the room.
fn may_stand(machine: &Social, duel: &Duel, window_w: f32) -> bool {
    !duel.watching
        && duel.ending().is_none()
        && machine.table().is_some_and(|t| t.table_conv().is_some())
        && hand_leaves_room(
            duel.board.as_ref().map_or(0, |b| b.hand.len()),
            hand_available(window_w),
            &duel.hand_groups,
            TAKEN,
        )
}

/// Puts the chat at the foot of the table or takes it away, and tells the
/// hand how much of its band is taken. Only the player's own press folds it,
/// and that is kept on this device.
pub(super) fn stand(
    mut host: ResMut<SocialHost>,
    mut ui: ResMut<ChatUi>,
    mut settings: Option<ResMut<crate::settings::ClientSettings>>,
    duel: Option<ResMut<Duel>>,
    phase: Option<Res<State<DuelPhase>>>,
    windows: Query<&Window>,
    scale: Option<Res<UiScale>>,
) {
    let playing = phase.is_some_and(|p| *p.get() == DuelPhase::Playing);
    let Some(mut duel) = duel else {
        if ui.docked || ui.may_dock {
            ui.docked = false;
            ui.may_dock = false;
        }
        return;
    };
    // Asked before it is taken: `take` marks the chat changed every frame.
    if ui.fold.is_some()
        && let Some(folded) = ui.fold.take()
        && let Some(settings) = settings.as_deref_mut()
    {
        let left = if folded {
            TableChat::Folded
        } else {
            TableChat::Open
        };
        if settings.table_chat != left {
            settings.table_chat = left;
        }
    }
    let width = windows
        .iter()
        .next()
        .map_or(0.0, |w| crate::hud::scale::space(w, scale.as_deref()).x);
    let may = playing
        && host
            .machine()
            .is_some_and(|machine| may_stand(machine, &duel, width));
    if ui.may_dock != may {
        ui.may_dock = may;
    }
    let folded = settings.is_some_and(|s| !s.table_chat.is_open());
    let stands = may && !ui.open && !folded;
    if ui.docked != stands {
        ui.docked = stands;
        // The keys go with the field they were typed into.
        if !stands && !ui.open {
            ui.typing = false;
        }
    }
    if stands && !carries(ui.tab) {
        select_tab(&mut host, &mut ui, ChatTab::Table);
    }
    let taken = if stands { TAKEN } else { 0.0 };
    if duel.chat_dock.to_bits() != taken.to_bits() {
        duel.chat_dock = taken;
    }
}

/// The tab with something unread that the dock does not carry, the most
/// personal first: the chat's button leads there before it folds anything.
pub(super) fn waiting_elsewhere(machine: &Social, ui: &ChatUi) -> Option<ChatTab> {
    let drawn = drawn_tabs(machine, true);
    [ChatTab::Private, ChatTab::Group, ChatTab::Global]
        .into_iter()
        .filter(|tab| drawn.contains(tab))
        .find(|tab| machine.unread_where(&tab_filter(machine, ui, *tab)).0 > 0)
}
