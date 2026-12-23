//! Sower of Discord: what hurts one of two chosen players hurts the other.

use super::*;
use baylee_card_testkit::card_tests::legends_kit as kit;
use baylee_core::generated::index;
use kit::{P0, P1};

fn card() -> CardIndex {
    card_index("c6aadaf0-eb47-4228-95e2-48e3ff7b6e2f")
}

const P2: PlayerId = PlayerId::new(2);

/// Three players: P0 has the Sower and chooses P1 and P2.
fn table() -> Engine<RegistryLookup> {
    let shock = index::SHOCK;
    let mut e = Duel::table(SEED, forest(), 3)
        .hand(0, &[card(), shock, shock, shock])
        .start();
    keep_mulligans(&mut e);
    reach_main_phase(&mut e, P0);
    kit::float(&mut e, P0, &[(ManaColor::Black, 6)]);
    cast_with_floating(&mut e, P0, card());
    pass_until(&mut e, |e| {
        matches!(e.pending(), Pending::ChoosePlayer { .. })
    });
    kit::aim_player(&mut e, P1);
    let Pending::ChoosePlayer { options, .. } = e.pending().clone() else {
        panic!("the second player is chosen too: {:?}", e.pending());
    };
    assert_eq!(options, [P0, P2], "two different players, you among them");
    kit::aim_player(&mut e, P2);
    kit::settle(&mut e);
    e
}

/// "The other chosen player also loses that much life", both ways round, and
/// that loss of life is no damage: it does not come back.
#[test]
fn the_other_chosen_player_loses_as_much() {
    let mut e = table();
    let lives = |e: &Engine<RegistryLookup>| [P0, P1, P2].map(|p| kit::life(e, p));
    let start = lives(&e);
    let mut shock = |e: &mut Engine<RegistryLookup>, at: PlayerId| {
        kit::float(e, P0, &[(ManaColor::Red, 1)]);
        kit::cast_at(e, P0, index::SHOCK, &[], &[at]);
    };
    shock(&mut e, P1);
    assert_eq!(lives(&e), [start[0], start[1] - 2, start[2] - 2]);
    shock(&mut e, P2);
    assert_eq!(lives(&e), [start[0], start[1] - 4, start[2] - 4]);
    shock(&mut e, P0);
    assert_eq!(lives(&e), [start[0] - 2, start[1] - 4, start[2] - 4]);
}
