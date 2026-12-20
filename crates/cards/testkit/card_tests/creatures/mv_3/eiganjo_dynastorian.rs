//! `creatures/mv_3/eiganjo_dynastorian.rs`, played.

#[allow(clippy::wildcard_imports)] // the parent's vocabulary and helpers
use super::*;
use baylee_card_testkit::card_tests::aura_kit::{attached_to, choose_among, zone_now};
use baylee_card_testkit::card_tests::legends_kit as lk;
use baylee_core::generated::index;

const P0: PlayerId = PlayerId::new(0);

fn eiganjo_dynastorian() -> CardIndex {
    card_index("09b7ea91-2620-4c45-af3c-60bbeab89966")
}

fn prepared(e: &Engine<RegistryLookup>, id: ObjectId) -> bool {
    e.state()
        .object(id)
        .unwrap()
        .riders
        .contains(&baylee_engine::object::Rider::Prepared)
}

/// "Whenever you attack with two or more creatures, this creature becomes
/// prepared.": one attacker does nothing. The copy of Replenish it may then
/// cast for {3}{W} returns Courser of Kruphix, Glorious Anthem and Holy
/// Strength at once, so Holy Strength stays in the graveyard when the Courser
/// is the only creature it could enchant (CR 303.4f, 303.4g), and enchants the
/// Dynastorian when that still stands.
#[test]
fn eiganjo_dynastorian_casts_a_replenish_after_an_attack_with_two() {
    for (attackers, stands) in [(1, true), (2, true), (2, false)] {
        let graveyard = [
            index::COURSER_OF_KRUPHIX,
            index::HOLY_STRENGTH,
            index::GLORIOUS_ANTHEM,
        ];
        let mut e = lk::game_now(
            SEED,
            &[eiganjo_dynastorian(), index::GRIZZLY_BEARS],
            &[],
            &graveyard,
            &[],
        );
        for card in graveyard {
            hand_to_graveyard(&mut e, P0, card);
        }
        let fox = lk::obj(&e, P0, eiganjo_dynastorian());
        let bears = lk::obj(&e, P0, index::GRIZZLY_BEARS);
        lk::attack(&mut e, &[fox, bears][..attackers]);
        assert_eq!(prepared(&e, fox), attackers == 2);
        if attackers == 1 {
            continue;
        }
        assert!(!lk::tapped(&e, fox), "vigilance");
        lk::through_combat(&mut e);
        let copy = e.state().prepared_copy(fox).expect("a copy of Replenish");
        lk::float(
            &mut e,
            P0,
            &[(ManaColor::White, 1), (ManaColor::Colorless, 3)],
        );
        e.apply(P0, PlayerAction::CastSpell { card: copy }).unwrap();
        assert!(!prepared(&e, fox), "\"doing so unprepares it\"");
        let strength = in_graveyard(&e, P0, index::HOLY_STRENGTH).unwrap();
        if !stands {
            bury(&mut e, &[fox, bears]);
        }
        lk::pass_once(&mut e);
        lk::pass_once(&mut e);
        if stands {
            let mut menu = choose_among(&mut e, P0, fox);
            menu.sort_unstable();
            let mut able = vec![fox, bears];
            able.sort_unstable();
            assert_eq!(menu, able, "not the Courser returning with it");
        }
        lk::settle(&mut e);
        for card in [index::COURSER_OF_KRUPHIX, index::GLORIOUS_ANTHEM] {
            assert!(on_battlefield(&e, P0, card).is_some());
        }
        if stands {
            assert_eq!(attached_to(&e, strength), Some(fox));
            assert_eq!(pt(&e, fox), (4, 6), "Holy Strength and Glorious Anthem");
        } else {
            assert_eq!(zone_now(&e, strength), Zone::Graveyard);
        }
    }
}
