//! `cards/creatures/scg/ageless_sentinels.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;
use baylee_core::generated::subtypes;

fn ageless_sentinels() -> CardIndex {
    card_index("9023c530-f329-4301-8b24-4cf676194265")
}

/// Ageless Sentinels ({3}{W} 4/4 Wall):
/// "Defender, flying"
/// "When this creature blocks, it becomes a Bird Giant, and it loses defender."
#[test]
fn ageless_sentinels_becomes_bird_giant_and_loses_defender_forever_on_block() {
    let mut e = lk::game(
        SEED,
        &[ageless_sentinels()],
        &[grizzly_bears()],
        &[],
        &[],
    );
    let sentinels = lk::obj(&e, lk::P0, ageless_sentinels());
    let bears = lk::obj(&e, lk::P1, grizzly_bears());

    assert_eq!(pt(&e, sentinels), (4, 4));
    assert!(keywords(&e, sentinels).contains(KeywordSet::DEFENDER));
    assert!(keywords(&e, sentinels).contains(KeywordSet::FLYING));
    assert!(
        e.state()
            .object(sentinels)
            .unwrap()
            .characteristics()
            .subtypes
            .contains(subtypes::creature::WALL)
    );
    assert!(!lk::attackers_offered(&mut e).contains(&sentinels));
    e.apply(lk::P0, PlayerAction::DeclareAttackers { attackers: vec![] })
        .unwrap();
    lk::through_combat(&mut e);

    reach_their_main_phase(&mut e, lk::P1);
    let _ = lk::attack(&mut e, &[bears]);
    lk::block(&mut e, &[(sentinels, bears)]);
    lk::through_combat(&mut e);

    assert!(in_graveyard(&e, lk::P1, grizzly_bears()).is_some());
    assert!(!keywords(&e, sentinels).contains(KeywordSet::DEFENDER));
    assert!(keywords(&e, sentinels).contains(KeywordSet::FLYING));
    let subs = &e.state().object(sentinels).unwrap().characteristics().subtypes;
    assert!(!subs.contains(subtypes::creature::WALL));
    assert!(subs.contains(subtypes::creature::BIRD));
    assert!(subs.contains(subtypes::creature::GIANT));

    reach_their_main_phase(&mut e, lk::P0);
    let _ = lk::attack(&mut e, &[sentinels]);
    lk::block(&mut e, &[]);
    lk::through_combat(&mut e);
    assert_eq!(lk::life(&e, lk::P1), 16);
}
