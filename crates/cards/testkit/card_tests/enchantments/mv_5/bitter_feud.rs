//! Bitter Feud: what the two chosen players do to each other counts double,
//! and nothing else does.

use super::*;
use baylee_card_testkit::card_tests::legends_kit as kit;
use baylee_core::generated::index;
use kit::{P0, P1};

fn card() -> CardIndex {
    card_index("e4add901-3f2b-4f92-bb26-7f599e288802")
}

const P2: PlayerId = PlayerId::new(2);

/// Three players: P0 has the Feud and chooses P0 and P1; P1 and P2 each have
/// a Craw Wurm (6/4).
fn feud() -> Engine<RegistryLookup> {
    let shocks = [index::SHOCK; 3];
    let hand = [&[card()], &shocks[..]].concat();
    let mut e = Duel::table(SEED, forest(), 3)
        .hand(0, &hand)
        .hand(1, &shocks)
        .battlefield(1, &[index::CRAW_WURM])
        .battlefield(2, &[index::CRAW_WURM])
        .start();
    keep_mulligans(&mut e);
    reach_main_phase(&mut e, P0);
    kit::float(&mut e, P0, &[(ManaColor::Red, 5)]);
    cast_with_floating(&mut e, P0, card());
    for chosen in [P0, P1] {
        pass_until(&mut e, |e| {
            matches!(e.pending(), Pending::ChoosePlayer { .. })
        });
        kit::aim_player(&mut e, chosen);
    }
    kit::settle(&mut e);
    e
}

/// The life `at` loses to a Shock of `from`.
fn shocked(e: &mut Engine<RegistryLookup>, from: PlayerId, at: PlayerId) -> i32 {
    let before = kit::life(e, at);
    kit::float(e, from, &[(ManaColor::Red, 1)]);
    kit::cast_at(e, from, index::SHOCK, &[], &[at]);
    before - kit::life(e, at)
}

#[test]
fn only_what_the_two_do_to_each_other_is_doubled() {
    let mut e = feud();
    assert_eq!(shocked(&mut e, P0, P1), 4);
    assert_eq!(shocked(&mut e, P0, P2), 2, "not a chosen player");
    assert_eq!(shocked(&mut e, P0, P0), 2, "to the other one only");
    reach_their_main_phase(&mut e, P1);
    assert_eq!(shocked(&mut e, P1, P0), 4, "either way round");
    assert_eq!(shocked(&mut e, P1, P2), 2);
}

#[test]
fn a_permanent_of_the_other_player_takes_double_too() {
    let mut e = feud();
    for (seat, damage) in [(P1, 4), (P2, 2)] {
        let wurm = kit::obj(&e, seat, index::CRAW_WURM);
        kit::float(&mut e, P0, &[(ManaColor::Red, 1)]);
        kit::cast_at(&mut e, P0, index::SHOCK, &[wurm], &[]);
        let dead = kit::zone_of(&e, wurm) == Zone::Graveyard;
        assert_eq!(dead, damage == 4, "a 6/4");
        assert!(dead || kit::damage_on(&e, wurm) == damage);
    }
}
