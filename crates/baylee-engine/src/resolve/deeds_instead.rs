//! An instruction carried out more than once because something else happens
//! instead ([`Modifier::DoesInstead`](baylee_cards_dsl::Modifier); CR 614.1a).

use super::{GameState, Resolution};
use baylee_cards_dsl::{DeedInstead, PlayerRel};
use baylee_core::ids::PlayerId;

/// Whether the instruction at hand is one a replacement has already left: no
/// effect replaces the same event twice (CR 614.5).
pub(super) fn settled(res: &mut Resolution) -> bool {
    let settled = res.subject.settled_deeds > 0;
    res.subject.settled_deeds = res.subject.settled_deeds.saturating_sub(1);
    settled
}

/// Has the instruction at hand carried out `more` times after this one.
pub(super) fn again(res: &mut Resolution, more: u32) {
    let op = res.effects[res.pc];
    let next = res.pc + 1;
    res.effects
        .splice(next..next, std::iter::repeat_n(op, more as usize));
    res.subject.settled_deeds = more;
}

/// "Twice instead" by each of `effects`: every one doubles what the others
/// leave.
pub(super) fn twice(res: &mut Resolution, effects: u32) {
    if effects > 0 {
        again(res, (1 << effects.min(10)) - 1);
    }
}

/// How many more times `player` copies a spell they would copy.
pub(super) fn more_copies(state: &GameState, player: PlayerId) -> u32 {
    state.deeds_instead(player, |deed| {
        (deed == DeedInstead::CopySpellOnceMore).then_some(PlayerRel::You)
    })
}

/// [`more_copies`] for an instruction that copies a spell once and has new
/// targets chosen for the copy: it is carried out that many times more.
pub(super) fn copies_again(state: &GameState, res: &mut Resolution, player: PlayerId) {
    if !settled(res) {
        let more = more_copies(state, player);
        if more > 0 {
            again(res, more);
        }
    }
}
