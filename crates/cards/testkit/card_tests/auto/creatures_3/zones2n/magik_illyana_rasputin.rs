//! Magik, Illyana Rasputin // Darkchild, Demon Uncaged (MDD), played.

use super::*;
use baylee_card_testkit::card_tests::{legends_kit as lk, zones2_kit as kit};
use baylee_core::generated::index;
use baylee_engine::choice::CastModeKind;

const MAGIK: CardIndex = index::MAGIK_ILLYANA_RASPUTIN;

/// Sacrifices `count` creatures to the altar, then goes to the end step.
fn to_the_end_step(e: &mut Engine<RegistryLookup>, count: usize) {
    for bears in all_on_battlefield(e, lk::P0, index::GRIZZLY_BEARS)
        .into_iter()
        .take(count)
    {
        activate(e, lk::P0, index::ASHNOD_S_ALTAR, 0);
        lk::choose(e, &[bears]);
    }
    pass_until(e, |e| {
        e.state().turn.step == Step::End || matches!(e.pending(), Pending::YesNo { .. })
    });
}

/// "At the beginning of your upkeep, exile the top card of your library. You may
/// play that card this turn."
#[test]
fn magik_exiles_a_card_to_play_this_turn() {
    let mut e = kit::table_now(SEED, &[(&[MAGIK], &[index::SHOCK]), (&[], &[])]);
    let shock = lk::put_on_top(&mut e, lk::P0, index::SHOCK);
    lk::next_main(&mut e, lk::P0);
    assert_eq!(lk::zone_of(&e, shock), Zone::Exile);
    kit::only_mana(&mut e, lk::P0, &[(ManaColor::Red, 1)]);
    assert!(kit::playable(&e, lk::P0, shock));
    lk::next_main(&mut e, lk::P0);
    kit::only_mana(&mut e, lk::P0, &[(ManaColor::Red, 1)]);
    assert!(!kit::playable(&e, lk::P0, shock), "that turn");
}

/// "At the beginning of your end step, if you've sacrificed two or more
/// permanents this turn, you may transform Magik."
#[test]
fn magik_transforms_after_two_sacrifices() {
    let bears = index::GRIZZLY_BEARS;
    for (count, yes) in [(1, true), (2, false), (2, true)] {
        let board = [MAGIK, index::ASHNOD_S_ALTAR, bears, bears];
        let mut e = kit::table_now(SEED, &[(&board, &[]), (&[], &[])]);
        let magik = lk::obj(&e, lk::P0, MAGIK);
        to_the_end_step(&mut e, count);
        if count == 2 {
            assert_eq!(kit::answer_offer(&mut e, yes), (lk::P0, vec![]));
        }
        pass_until(&mut e, |e| e.state().turn.active == lk::P1);
        let turned = count == 2 && yes;
        let object = e.state().object(magik).expect("object exists");
        assert_eq!(object.face_index, u8::from(turned), "{count} {yes}");
        assert_eq!(pt(&e, magik), if turned { (4, 4) } else { (3, 3) });
    }
}

/// "At the beginning of your upkeep, exile cards from the top of your library
/// until you exile a nonland card. You may play those cards this turn. Pay 4
/// life: Darkchild gains indestructible until end of turn. Tap her." Her face
/// has a mana cost of its own and is cast for it.
#[test]
fn darkchild_plays_every_card_she_exiles_and_buys_her_life() {
    let hand = [MAGIK, index::SHOCK, plains()];
    let mut e = kit::table_now(SEED, &[(&[], &hand), (&[], &[])]);
    let shock = lk::put_on_top(&mut e, lk::P0, index::SHOCK);
    let land = lk::put_on_top(&mut e, lk::P0, plains());
    let below = lk::top_of(&e, lk::P0, 3)[2];
    let mana = [
        (ManaColor::Black, 1),
        (ManaColor::Red, 1),
        (ManaColor::Colorless, 3),
    ];
    kit::only_mana(&mut e, lk::P0, &mana);
    cast_with_floating(&mut e, lk::P0, MAGIK);
    let Pending::ChooseCastMode { options, .. } = e.pending().clone() else {
        panic!("two faces to cast, got {:?}", e.pending())
    };
    let back = options
        .iter()
        .position(|option| matches!(option.kind, CastModeKind::Face(1)))
        .expect("the back face");
    e.apply(lk::P0, PlayerAction::ChooseMode(back))
        .expect("five mana");
    lk::settle(&mut e);
    let darkchild = lk::obj(&e, lk::P0, MAGIK);
    assert_eq!(pt(&e, darkchild), (4, 4));

    lk::next_main(&mut e, lk::P0);
    kit::only_mana(&mut e, lk::P0, &[(ManaColor::Red, 1)]);
    for card in [shock, land] {
        assert_eq!(lk::zone_of(&e, card), Zone::Exile);
        assert!(kit::playable(&e, lk::P0, card));
    }
    assert_ne!(lk::zone_of(&e, below), Zone::Exile);

    let life = lk::life(&e, lk::P0);
    let safe =
        |e: &Engine<RegistryLookup>| keywords(e, darkchild).contains(KeywordSet::INDESTRUCTIBLE);
    assert!(!safe(&e) && !lk::tapped(&e, darkchild));
    lk::use_ability(&mut e, lk::P0, MAGIK, 1, &[], &[]);
    assert!(safe(&e) && lk::tapped(&e, darkchild));
    assert_eq!(lk::life(&e, lk::P0), life - 4);
    pass_until(&mut e, |e| e.state().turn.active == lk::P1);
    assert!(!safe(&e));
}
