#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_core::{generated::index, preset::RULES_REVISION};
use legends_kit::{self as lk, P0, P1};

#[test]
fn no_matching_card_means_no_activation() {
    let card = index::KOZILEK_THE_GREAT_DISTORTION;
    let mut e = lk::game_at(
        RULES_REVISION,
        SEED,
        &[],
        &[card],
        &[index::GRIZZLY_BEARS],
        &[forest()],
    );
    lk::float(&mut e, P0, &[(ManaColor::Green, 2)]);
    cast_with_floating(&mut e, P0, index::GRIZZLY_BEARS);
    lk::pass_once(&mut e);
    assert!(!lk::offered(&e, card, P1, 1));
}

#[test]
fn the_target_leaving_during_payment_keeps_the_discard_in_hand() {
    let card = index::KOZILEK_THE_GREAT_DISTORTION;
    let mut e = Duel::table(SEED, forest(), 3)
        .at_revision(RULES_REVISION)
        .battlefield(1, &[card])
        .hand(0, &[index::GRIZZLY_BEARS])
        .hand(1, &[index::GRIZZLY_BEARS])
        .start();
    keep_mulligans(&mut e);
    reach_main_phase(&mut e, P0);
    let spell = in_hand(&e, P0, index::GRIZZLY_BEARS).unwrap();
    let discard = in_hand(&e, P1, index::GRIZZLY_BEARS).unwrap();
    lk::float(&mut e, P0, &[(ManaColor::Green, 2)]);
    cast_with_floating(&mut e, P0, index::GRIZZLY_BEARS);
    lk::pass_once(&mut e);
    activate(&mut e, P1, card, 1);
    lk::aim(&mut e, &[spell], &[]);
    assert!(matches!(e.pending(),Pending::ChooseCards{options,..} if options==&[discard]));
    e.apply(P0, PlayerAction::Concede).unwrap();
    assert!(
        matches!(e.pending(), Pending::Priority { .. }),
        "{:?}",
        e.pending()
    );
    assert_eq!(lk::zone_of(&e, discard), Zone::Hand);
}

#[test]
fn the_discard_must_match_the_spell() {
    let card = index::KOZILEK_THE_GREAT_DISTORTION;
    for revision in [8, RULES_REVISION] {
        let mut e = lk::game_at(
            revision,
            SEED,
            &[],
            &[card],
            &[index::GRIZZLY_BEARS],
            &[index::GRIZZLY_BEARS, forest()],
        );
        let spell = in_hand(&e, P0, index::GRIZZLY_BEARS).unwrap();
        let bears = in_hand(&e, P1, index::GRIZZLY_BEARS).unwrap();
        lk::float(&mut e, P0, &[(ManaColor::Green, 2)]);
        cast_with_floating(&mut e, P0, index::GRIZZLY_BEARS);
        lk::pass_once(&mut e);
        activate(&mut e, P1, card, 1);
        lk::aim(&mut e, &[spell], &[]);
        let Pending::ChooseCards { options, .. } = e.pending() else {
            panic!("{:?}", e.pending())
        };
        assert_eq!(options.contains(&bears), revision >= 9);
        let discard = if revision >= 9 {
            bears
        } else {
            in_hand(&e, P1, forest()).unwrap()
        };
        lk::choose(&mut e, &[discard]);
        lk::settle(&mut e);
        assert_eq!(lk::zone_of(&e, spell), Zone::Graveyard);
        assert_eq!(lk::zone_of(&e, discard), Zone::Graveyard);
    }
}
