//! Cards of the fourth bundle whose effect is about the object the event was
//! about, in a place no card before them used.

use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;
use baylee_core::generated::index;
use lk::{P0, P1};

/// Monk Gyatso (TLE): "Whenever another creature you control becomes the target
/// of a spell or ability, you may airbend that creature. (Exile it. While it's
/// exiled, its owner may cast it for {2} rather than its mana cost.)"
#[test]
fn monk_gyatso_airbends_the_creature_that_is_aimed_at() {
    for airbends in [true, false] {
        let bears = index::GRIZZLY_BEARS;
        let board = [index::MONK_GYATSO, bears];
        let mut e = lk::game_now(SEED, &board, &[], &[], &[index::SHOCK]);
        let aimed = lk::obj(&e, P0, bears);
        lk::pass_once(&mut e);
        lk::float(&mut e, P1, &[(ManaColor::Red, 1)]);
        cast_with_floating(&mut e, P1, index::SHOCK);
        lk::aim(&mut e, &[aimed], &[]);
        assert_eq!(lk::until_asked(&mut e), P0);
        lk::yes_no(&mut e, airbends);
        lk::settle(&mut e);
        let gone = if airbends {
            Zone::Exile
        } else {
            Zone::Graveyard
        };
        assert_eq!(lk::zone_of(&e, aimed), gone);
        lk::float(&mut e, P0, &[(ManaColor::Colorless, 2)]);
        let Pending::Priority { player, legal } = e.pending() else {
            panic!("priority expected, got {:?}", e.pending());
        };
        assert_eq!(*player, P0);
        assert_eq!(legal.castable.contains(&aimed), airbends, "for {{2}}");
    }
}

/// Loki, God of Lies (MSC): "Whenever you cast a spell that targets only a
/// single creature, gain control of that creature until end of turn. If it's
/// your turn, untap that creature and it gains haste until end of turn."
#[test]
fn loki_takes_the_creature_the_spell_is_aimed_at() {
    let giant = index::HILL_GIANT;
    let board = [index::LOKI_GOD_OF_LIES];
    let mut e = lk::game_now(SEED, &board, &[giant], &[index::SHOCK], &[]);
    let taken = lk::obj(&e, P1, giant);
    let state = e.dev_state_mut(P0).expect("the harness may set up");
    state
        .object_mut(taken)
        .unwrap()
        .status
        .insert(Status::TAPPED);
    lk::float(&mut e, P0, &[(ManaColor::Red, 1)]);
    lk::cast_at(&mut e, P0, index::SHOCK, &[taken], &[]);
    assert_eq!(lk::obj(&e, P0, giant), taken, "control changed");
    assert!(!lk::tapped(&e, taken));
    let now = e.state().object(taken).unwrap().characteristics();
    assert!(now.keywords.contains(KeywordSet::HASTE));
    pass_until(&mut e, |e| e.state().turn.active == P1);
    assert_eq!(lk::obj(&e, P1, giant), taken, "until end of turn");
}
