//! Zenith Chronicler, played: the first multicolored spell of each player in a turn.

use super::*;
use baylee_card_testkit::card_tests::{legends_kit as kit, seats_kit as seats};
use baylee_core::generated::index;
use kit::{P0, P1};
use seats::P2;

fn card() -> CardIndex {
    card_index("9fed6494-3bdd-4bc6-901f-da5fb623b152")
}

fn helix(e: &mut Engine<RegistryLookup>, seat: PlayerId) {
    kit::float(e, seat, &[(ManaColor::Red, 1), (ManaColor::White, 1)]);
    kit::cast_at(e, seat, index::LIGHTNING_HELIX, &[], &[seat]);
}

#[test]
fn everybody_but_the_caster_draws_for_the_first_one() {
    let helixes = [index::LIGHTNING_HELIX, index::LIGHTNING_HELIX];
    let mut e = seats::table(
        SEED,
        &[
            (&[card()], &[index::LIGHTNING_HELIX]),
            (&[], &[helixes[0], helixes[1], index::LIGHTNING_BOLT]),
            (&[], &[index::LIGHTNING_HELIX]),
        ],
    );
    seats::main_of(&mut e, P1);
    kit::float(&mut e, P1, &[(ManaColor::Red, 1)]);
    let before = seats::hands(&e);
    kit::cast_at(&mut e, P1, index::LIGHTNING_BOLT, &[], &[P1]);
    assert_eq!(
        seats::hands(&e),
        [before[0], before[1] - 1, before[2]],
        "one color"
    );
    helix(&mut e, P1);
    assert_eq!(
        seats::hands(&e),
        [before[0] + 1, before[1] - 2, before[2] + 1]
    );
    helix(&mut e, P1);
    assert_eq!(
        seats::hands(&e),
        [before[0] + 1, before[1] - 3, before[2] + 1],
        "the second one of that player"
    );
    seats::priority_of(&mut e, P2);
    helix(&mut e, P2);
    assert_eq!(
        seats::hands(&e),
        [before[0] + 2, before[1] - 2, before[2]],
        "the first one of another player, in the same turn"
    );
}

#[test]
fn a_cast_of_your_own_leaves_you_out() {
    let mut e = seats::table(
        SEED,
        &[
            (&[card()], &[index::LIGHTNING_HELIX]),
            (&[], &[]),
            (&[], &[]),
        ],
    );
    let before = seats::hands(&e);
    helix(&mut e, P0);
    assert_eq!(
        seats::hands(&e),
        [before[0] - 1, before[1] + 1, before[2] + 1]
    );
}
