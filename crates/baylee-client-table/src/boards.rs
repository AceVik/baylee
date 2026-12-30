//! One board at a time (`client-core::tableview::boards`): a phone's table of
//! three or more shows one board with cards a finger can hit, and this shows
//! the others when they matter. A fight between two seats is laid as their
//! duel, a question leads to the board its cards lie on and back, and a
//! finger drawn across the board goes to the next player's.

use crate::Duel;
use baylee_client_core::layout::TableLayout;
use baylee_client_core::rowscroll::row_of;
use baylee_client_core::tableview::boards::{board_to_show, opponent_in_combat};
use baylee_client_core::tableview::{Arrangement, TableFrame};
use baylee_core::ids::{ObjectId, PlayerId};
use bevy::input::touch::Touches;
use bevy::picking::hover::HoverMap;
use bevy::picking::pointer::PointerId;
use bevy::prelude::*;

/// How long a fight must last before the table is laid for it, and how long
/// it stays so afterwards: one the house settles in a blink moves nothing.
const FIGHT_DWELL: f32 = 0.35;
const FIGHT_LINGERS: f32 = 0.8;

/// How far a finger is drawn across the board to turn to the next one, in
/// the canvas's units.
const ACROSS: f32 = 60.0;

/// What a phone's table shows by itself.
#[derive(Clone, Debug, Default)]
pub struct Boards {
    /// Whose board stands across from mine while we fight.
    fight: Option<PlayerId>,
    /// Since when the fight on the table is another one than that.
    since: Option<f32>,
    /// Whom the table is laid with.
    laid: Option<PlayerId>,
    /// The cards the question open now was last looked at for.
    asked: Vec<ObjectId>,
    /// Where the table comes back to, and whither a question led it.
    back: Option<(Option<PlayerId>, Option<PlayerId>)>,
}

impl Boards {
    /// Whether something keeps the table where it is.
    pub(crate) fn hold(&self) -> bool {
        self.fight.is_some() || self.back.is_some()
    }

    pub(crate) fn note_laid(&mut self, across: Option<PlayerId>) {
        self.laid = across;
    }
}

/// Whether `duel` is shown one board at a time.
#[must_use]
pub fn one_at_a_time(duel: &Duel) -> bool {
    duel.canvas_frame == Some(TableFrame::Phone)
        && duel.emperor().is_none()
        && matches!(duel.arrangement, Arrangement::Ring | Arrangement::Free)
        && duel.settled_layout().is_some_and(|l| l.slots.len() > 2)
}

/// Whose board the fight brings across from mine. One the player looks at
/// themselves comes first.
#[must_use]
pub fn across(duel: &Duel) -> Option<PlayerId> {
    duel.boards.fight.filter(|_| duel.visiting.is_none())
}

/// Whose board is shown other than my own.
#[must_use]
pub fn shown(duel: &Duel) -> Option<PlayerId> {
    if !one_at_a_time(duel) {
        return None;
    }
    duel.camera_visit().or_else(|| across(duel))
}

/// The seats on whose boards cards lie that the open question can take.
fn holders(duel: &Duel, asked: &[ObjectId]) -> Vec<PlayerId> {
    let Some(board) = duel.board.as_ref() else {
        return Vec::new();
    };
    asked
        .iter()
        .filter_map(|&card| row_of(board, card))
        .map(|((seat, _), _)| seat)
        .collect()
}

/// Whether the open question can take `player`, or a card on a board of
/// theirs that is not shown.
#[must_use]
pub fn answers(duel: &Duel, player: PlayerId) -> bool {
    use baylee_engine::choice::Pending;
    if duel.canvas_frame != Some(TableFrame::Phone) {
        return false;
    }
    let Some(question) = duel.interaction.as_ref().filter(|i| i.is_mine()) else {
        return false;
    };
    let named = match question.pending() {
        Pending::ChooseTargets { player_options, .. } => player_options.contains(&player),
        Pending::ChooseAttackers { defenders, .. } => {
            defenders.contains(&baylee_core::ids::Defender::Player(player))
        }
        _ => false,
    };
    named || shows_first(duel, player)
}

/// Whether a tap on `player`'s plate shows their board before it chooses
/// them: the question's cards lie there, unseen. A player already chosen is
/// let go again by a tap, wherever the table is.
#[must_use]
pub fn shows_first(duel: &Duel, player: PlayerId) -> bool {
    if !one_at_a_time(duel) {
        return false;
    }
    let Some(question) = duel.interaction.as_ref().filter(|i| i.is_mine()) else {
        return false;
    };
    let in_sight = shown(duel) == Some(player)
        || (duel.seat() == Some(player) && duel.camera_visit().is_none());
    !in_sight
        && !question.is_seat_selected(player)
        && holders(duel, question.selectable()).contains(&player)
}

/// Whether the open question is answered on a phone's table alone: a fight's
/// declarations, and targets that all lie there or have a plate.
#[must_use]
pub fn answered_on_the_table(duel: &Duel) -> bool {
    use baylee_engine::choice::Pending;
    if duel.canvas_frame != Some(TableFrame::Phone) {
        return false;
    }
    let (Some(question), Some(view)) = (duel.interaction.as_ref(), duel.view.as_ref()) else {
        return false;
    };
    question.is_mine()
        && match question.pending() {
            Pending::ChooseAttackers { .. } | Pending::ChooseBlockers { .. } => true,
            Pending::ChooseTargets { options, .. } => options
                .iter()
                .all(|card| view.battlefield.iter().any(|object| object.id == *card)),
            _ => false,
        }
}

/// Shows what matters now. Reads first and writes only what changes: a
/// write is a duel to draw anew.
pub fn follow_what_matters(time: Res<Time>, mut duel: ResMut<Duel>) {
    if !one_at_a_time(&duel) {
        if duel.boards.fight.is_some() || duel.boards.back.is_some() {
            duel.boards = Boards::default();
        }
        return;
    }
    let now = time.elapsed_secs();
    weigh_the_fight(&mut duel, now);
    weigh_the_question(&mut duel);
    if across(&duel) != duel.boards.laid {
        crate::rebuild_board(&mut duel);
    }
}

fn weigh_the_fight(duel: &mut ResMut<Duel>, now: f32) {
    let fight = duel.view.as_ref().and_then(opponent_in_combat);
    if fight == duel.boards.fight {
        if duel.boards.since.is_some() {
            duel.bypass_change_detection().boards.since = None;
        }
        return;
    }
    // Blocking is answered on the two boards, so they are laid at once.
    let blocks = duel.interaction.as_ref().is_some_and(|i| {
        let pending = i.pending();
        i.is_mine()
            && matches!(
                pending,
                baylee_engine::choice::Pending::ChooseBlockers { .. }
            )
    });
    let since = duel.boards.since.unwrap_or(now);
    let dwell = if fight.is_some() {
        FIGHT_DWELL
    } else {
        FIGHT_LINGERS
    };
    if !blocks && now - since < dwell {
        duel.bypass_change_detection().boards.since = Some(since);
        return;
    }
    duel.boards.since = None;
    duel.boards.fight = fight;
    if fight.is_some() {
        // Whatever was looked at before, the fight is looked at now.
        duel.inspection.reset();
        duel.visiting = None;
        duel.boards.back = None;
    }
}

fn weigh_the_question(duel: &mut ResMut<Duel>) {
    let asked = duel
        .interaction
        .as_ref()
        .filter(|i| i.is_mine())
        .map_or(&[][..], baylee_client_core::Interaction::selectable);
    if asked == duel.boards.asked.as_slice() {
        return;
    }
    let asked = asked.to_vec();
    let lead = lead(duel, &asked);
    duel.boards.asked = asked;
    let before = duel.visiting;
    if let Some(to) = lead {
        let home = duel.seat() == Some(to);
        let to = (!home).then_some(to);
        let from = duel.boards.back.map_or(before, |(from, _)| from);
        duel.inspection.reset();
        duel.boards.back = Some((from, to));
        duel.visiting = to;
    } else if !duel
        .boards
        .asked
        .iter()
        .any(|&card| lies_on_a_board(duel, card))
        && let Some((from, to)) = duel.boards.back.take()
        && before == to
    {
        // Answered, and the player went nowhere else meanwhile.
        duel.inspection.reset();
        duel.visiting = from;
    }
}

fn lies_on_a_board(duel: &Duel, card: ObjectId) -> bool {
    let board = duel.board.as_ref();
    board.is_some_and(|board| row_of(board, card).is_some())
}

/// The board a question about `asked` leads to.
fn lead(duel: &Duel, asked: &[ObjectId]) -> Option<PlayerId> {
    let holders = holders(duel, asked);
    let holds = |seat| holders.contains(&seat);
    // Both boards of a fight are in sight.
    if across(duel).is_some_and(holds) {
        return None;
    }
    let ring: Vec<PlayerId> = seats(duel.settled_layout()?);
    board_to_show(&ring, duel.visiting.or_else(|| duel.seat())?, holds)
}

fn seats(layout: &TableLayout) -> Vec<PlayerId> {
    layout.slots.iter().map(|slot| slot.player).collect()
}

/// Whether a finger drawn `way` far turns to another board, and which way
/// round: drawn to the left it brings the next one.
fn turns(way: Vec2) -> Option<bool> {
    (way.x.abs() >= ACROSS && way.x.abs() > way.y.abs() * 1.5).then_some(way.x < 0.0)
}

/// A finger drawn across the board goes to the next player's, and past the
/// last of them home. One that starts on a panel, reads a card or is one of
/// two turns nothing.
#[allow(clippy::needless_pass_by_value)] // a Bevy system
pub fn swipe_the_board(
    touches: Option<Res<Touches>>,
    hovers: Option<Res<HoverMap>>,
    touched: Option<Res<crate::touch::Touched>>,
    ui: Option<Res<UiScale>>,
    nodes: Query<(), With<Node>>,
    mut finger: Local<Option<u64>>,
    mut duel: ResMut<Duel>,
) {
    let Some(touches) = touches else {
        return;
    };
    for touch in touches.iter_just_pressed() {
        let id = PointerId::Touch(touch.id());
        let on_a_panel = hovers
            .as_ref()
            .and_then(|hovers| hovers.get(&id))
            .is_some_and(|hits| hits.keys().any(|hit| nodes.contains(*hit)));
        let alone = touches.iter().count() == 1;
        *finger = (alone && !on_a_panel && one_at_a_time(&duel)).then_some(touch.id());
    }
    for touch in touches.iter_just_released() {
        if *finger != Some(touch.id()) {
            continue;
        }
        *finger = None;
        let reads = touched
            .as_ref()
            .is_some_and(|touched| touched.reading.read_by(touch.id()));
        let scale = ui.as_ref().map_or(1.0, |ui| ui.0.max(f32::EPSILON));
        if reads || duel.inspection.adjusted() {
            continue;
        }
        if let Some(forward) = turns(touch.distance() / scale) {
            crate::input::visit_next_seat(&mut duel, forward);
        }
    }
}

#[cfg(test)]
mod tests;
