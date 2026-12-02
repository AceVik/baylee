//! `cards/creatures/promo_w3/noble_templar.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;

fn noble_templar() -> CardIndex {
    card_index("e7079969-8d88-4f18-a872-2661bed6ff74")
}

/// Noble Templar ({5}{W} 3/6 Vigilance Human Cleric Soldier):
/// "Plainscycling {2}"
#[test]
fn noble_templar_attacks_with_vigilance_untapped() {
    let mut e = lk::game(SEED, &[noble_templar()], &[], &[], &[]);
    let templar = lk::obj(&e, lk::P0, noble_templar());
    assert_eq!(pt(&e, templar), (3, 6));
    assert!(keywords(&e, templar).contains(KeywordSet::VIGILANCE));

    let _offer = lk::attack(&mut e, &[templar]);
    assert!(!lk::tapped(&e, templar), "vigilance keeps it untapped");
    lk::block(&mut e, &[]);
    lk::through_combat(&mut e);
    assert_eq!(lk::life(&e, lk::P1), 17);
}

#[test]
fn noble_templar_plainscycles_for_a_plains_from_library() {
    let mut e = Duel::new(SEED, plains())
        .hand(0, &[noble_templar()])
        .start();
    keep_mulligans(&mut e);
    reach_main_phase(&mut e, lk::P0);

    let lib_before = library_size(&e, lk::P0);
    lk::float(&mut e, lk::P0, &[(ManaColor::Colorless, 2)]);
    activate(&mut e, lk::P0, noble_templar(), 0);
    pass_until(&mut e, |e| {
        matches!(e.pending(), Pending::ChooseCards { .. })
    });
    let Pending::ChooseCards {
        player,
        options,
        prompt,
        ..
    } = e.pending().clone()
    else {
        unreachable!();
    };
    assert_eq!(prompt, ChoicePrompt::SearchLibrary);
    let found = options[0];
    e.apply(
        player,
        PlayerAction::ChooseObjects {
            objects: vec![found],
        },
    )
    .unwrap();
    lk::settle(&mut e);

    assert_eq!(lk::pool_total(&e, lk::P0), 0);
    assert!(in_graveyard(&e, lk::P0, noble_templar()).is_some());
    assert_eq!(lk::zone_of(&e, found), Zone::Hand);
    assert_eq!(library_size(&e, lk::P0), lib_before - 1);
}
