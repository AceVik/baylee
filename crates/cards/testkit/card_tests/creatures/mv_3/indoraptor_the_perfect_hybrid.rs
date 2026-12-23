//! Indoraptor, the Perfect Hybrid: fed by damage, paid for in creatures.

use super::*;
use baylee_card_testkit::card_tests::legends_kit as kit;
use baylee_core::generated::index;
use kit::{P0, P1};

fn card() -> CardIndex {
    card_index("0dd4bc7b-2ddf-4ca4-912c-59685c41c3b5")
}

/// "Bloodthirst X (This creature enters with X +1/+1 counters on it, where X
/// is the damage dealt to your opponents this turn.)"
#[test]
fn it_enters_with_the_damage_of_the_turn() {
    let bolt = index::LIGHTNING_BOLT;
    let mut e = kit::game_now(SEED, &[], &[], &[card(), bolt], &[]);
    let raptor = in_hand(&e, P0, card()).unwrap();
    kit::float(
        &mut e,
        P0,
        &[
            (ManaColor::Red, 2),
            (ManaColor::Black, 1),
            (ManaColor::Colorless, 1),
        ],
    );
    kit::cast_at(&mut e, P0, bolt, &[], &[P1]);
    kit::cast_at(&mut e, P0, card(), &[], &[]);
    assert_eq!(counters_on(&e, raptor, CounterKind::P1P1), 3);
    assert_eq!(pt(&e, raptor), (6, 4));
}

/// "Whenever Indoraptor is dealt damage, choose an opponent at random.
/// Indoraptor deals damage equal to its power to that player unless they
/// sacrifice a nontoken creature of their choice."
#[test]
fn a_creature_or_six_damage() {
    for gives in [true, false] {
        let (bolt, bears) = (index::LIGHTNING_BOLT, index::GRIZZLY_BEARS);
        let mut e = kit::game_now(SEED, &[card()], &[bears], &[bolt], &[]);
        let (raptor, theirs) = (kit::obj(&e, P0, card()), kit::obj(&e, P1, bears));
        kit::set_counters(&mut e, raptor, CounterKind::P1P1, 3);
        kit::float(&mut e, P0, &[(ManaColor::Red, 1)]);
        cast_with_floating(&mut e, P0, bolt);
        kit::aim(&mut e, &[raptor], &[]);
        assert_eq!(kit::until_asked(&mut e), P1);
        kit::yes_no(&mut e, gives);
        kit::resolve_with(&mut e, &[theirs]);
        let (life, zone) = if gives {
            (20, Zone::Graveyard)
        } else {
            (14, Zone::Battlefield)
        };
        assert_eq!(kit::life(&e, P1), life);
        assert_eq!(kit::zone_of(&e, theirs), zone);
    }
}
