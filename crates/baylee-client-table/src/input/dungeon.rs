//! A dungeon's map under the player's hand: opened from its card, walked and
//! answered with the keys, and answered with a press.
use crate::Duel;
use crate::keys::Fired;
use baylee_client_core::dungeonmap::{Question, travellers, walk};
use baylee_client_core::prefs::Action;
use baylee_core::ids::ObjectId;

/// Opens the map of the dungeon that is `object`, or shuts it where it
/// stands open. Answers whether `object` is a dungeon at all.
///
/// Only once nothing else took the press: a question that is asking for a
/// card has it first.
pub(super) fn press_card(duel: &mut Duel, object: ObjectId) -> bool {
    let Some(at) = duel
        .view
        .as_ref()
        .and_then(|view| travellers(view).into_iter().find(|at| at.object == object))
    else {
        return false;
    };
    if question_has_it(duel) {
        return true;
    }
    let open = duel.dungeons.open != Some(at.player);
    show(duel, open.then_some(at.player));
    true
}

/// Whether a question stands where a map would. Its own is opened again where
/// it was folded away, and no other map shows: opened behind the question it
/// would come up once that is answered, unasked for.
fn question_has_it(duel: &mut Duel) -> bool {
    if !crate::hud::sheet_asked(duel) {
        return false;
    }
    if asked(duel).is_some() && duel.decision_fold.is_folded(duel.decision_seq()) {
        duel.fold_decision();
    }
    true
}

/// Shows `player`'s map, or puts the open one away.
pub(super) fn show(duel: &mut Duel, player: Option<baylee_core::ids::PlayerId>) {
    if player.is_some() && question_has_it(duel) {
        return;
    }
    duel.dungeons.open = player;
    duel.dungeons.read = None;
    duel.dungeons.asked = false;
    if player.is_some() {
        // The card's own preview would stand over the map it opened.
        duel.hovered = None;
        duel.hovered_at = None;
    }
}

fn asked(duel: &Duel) -> Option<(Question, Option<usize>)> {
    let interaction = duel.interaction.as_ref().filter(|i| i.is_mine())?;
    let (_, question) = Question::asked(interaction.pending())?;
    Some((question, interaction.chosen_index()))
}

fn choose(duel: &mut Duel, index: usize) {
    duel.dungeons.read = None;
    if let Some(interaction) = duel.interaction.as_mut() {
        interaction.choose_index(index);
    }
}

fn send(duel: &mut Duel) {
    let answer = duel
        .interaction
        .as_ref()
        .and_then(baylee_client_core::Interaction::confirm);
    if let Some(answer) = answer {
        duel.submit(answer);
    }
}

/// A press on answer `index` of the map. The first takes it and shows what
/// it leads to and gives up; the second on the same one sends it, as the
/// button does. There is no way back out of a room, so nothing is taken from
/// a map nobody sees: folded to its pill, the first digit opens it.
pub(super) fn press_answer(duel: &mut Duel, index: usize) -> bool {
    let Some((question, chosen)) = asked(duel) else {
        return false;
    };
    if duel.decision_fold.is_folded(duel.decision_seq()) {
        duel.fold_decision();
        return true;
    }
    if index < question.len() {
        if chosen == Some(index) {
            send(duel);
        } else {
            choose(duel, index);
        }
    }
    true
}

/// Whether the cursor keys belong to something that stands over the table
/// beside a map opened to look: a chooser of any kind.
fn held_elsewhere(duel: &Duel) -> bool {
    duel.ability_menu.is_some()
        || duel.cast_menu.is_some()
        || duel.granted_menu.open
        || crate::modesheet::standing(duel).is_some()
}

/// The keys on a map: the cursor keys walk the asked rooms or dungeons and
/// the confirm keys send the taken one, taking the first where none is
/// (`pile_keys` says why a confirm key does not send at once). On a map
/// opened to look, the cursor keys walk its rooms to read them. A letter
/// typed into the pile's filter is a letter whichever map stands: a question
/// that comes in the middle of a word must not be answered by its rest.
pub(super) fn keys(fired: Fired, duel: &mut Duel) -> bool {
    if duel.browser.is_typing() {
        return false;
    }
    // The arrows are the number keys' bindings, on and back.
    let forward = fired.has(Action::CursorDown)
        || fired.has(Action::CursorRight)
        || fired.has(Action::NumberUp);
    let back = fired.has(Action::CursorUp)
        || fired.has(Action::CursorLeft)
        || fired.has(Action::NumberDown);
    if let Some((question, chosen)) = asked(duel) {
        if duel.decision_fold.is_folded(duel.decision_seq()) {
            return false;
        }
        if forward != back {
            if let Some(next) = question.step(chosen, forward) {
                choose(duel, next);
            }
            return true;
        }
        if !(fired.has(Action::Confirm) || fired.has(Action::Primary)) {
            return false;
        }
        if chosen.is_some() {
            send(duel);
        } else {
            choose(duel, 0);
        }
        return true;
    }
    if forward == back || crate::hud::sheet_asked(duel) || held_elsewhere(duel) {
        return false;
    }
    let Some(at) = duel.dungeons.open.and_then(|player| {
        travellers(duel.view.as_ref()?)
            .into_iter()
            .find(|at| at.player == player)
    }) else {
        return false;
    };
    let from = duel.dungeons.read.unwrap_or(at.room);
    duel.dungeons.read = walk(Some(usize::from(from)), at.dungeon.rooms().len(), forward)
        .and_then(|room| u8::try_from(room).ok());
    true
}
