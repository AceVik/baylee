//! `cards/creatures/lgn/swooping_talon.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;

fn swooping_talon() -> CardIndex {
    card_index("c292d5cc-b6f4-4bb5-bc74-ff67e0643293")
}

/// Swooping Talon ({4}{W}{W} 2/6 Bird Soldier):
/// "Flying"
/// "{1}: This creature loses flying until end of turn."
/// "Provoke"
#[test]
fn swooping_talon_loses_flying_and_provokes_tapped_ground_blocker() {
    let mut e = lk::game(
        SEED,
        &[swooping_talon()],
        &[grizzly_bears()],
        &[],
        &[],
    );
    let talon = lk::obj(&e, lk::P0, swooping_talon());
    let bears = lk::obj(&e, lk::P1, grizzly_bears());

    assert_eq!(pt(&e, talon), (2, 6));
    assert!(keywords(&e, talon).contains(KeywordSet::FLYING));

    reach_their_main_phase(&mut e, lk::P1);
    let _ = lk::attack(&mut e, &[bears]);
    lk::block(&mut e, &[]);
    lk::through_combat(&mut e);
    assert!(lk::tapped(&e, bears));

    reach_their_main_phase(&mut e, lk::P0);
    lk::float(&mut e, lk::P0, &[(ManaColor::Colorless, 1)]);
    activate(&mut e, lk::P0, swooping_talon(), 0);
    lk::settle(&mut e);
    assert!(!keywords(&e, talon).contains(KeywordSet::FLYING));

    let offered = lk::attackers_offered(&mut e);
    assert!(offered.contains(&talon));
    e.apply(
        lk::P0,
        PlayerAction::DeclareAttackers {
            attackers: vec![(talon, Defender::Player(lk::P1))],
        },
    )
    .unwrap();

    lk::aim(&mut e, &[bears], &[]);
    pass_until(&mut e, |e| matches!(e.pending(), Pending::YesNo { .. }));
    lk::yes_no(&mut e, true);
    pass_until(&mut e, |e| {
        matches!(e.pending(), Pending::ChooseBlockers { .. })
    });

    assert!(!lk::tapped(&e, bears));
    assert!(
        e.apply(lk::P1, PlayerAction::DeclareBlockers { blockers: vec![] })
            .is_err(),
        "provoked Bear must block once Talon loses flying"
    );
    lk::block(&mut e, &[(bears, talon)]);
    lk::through_combat(&mut e);

    assert!(in_graveyard(&e, lk::P1, grizzly_bears()).is_some());
    assert_eq!(lk::zone_of(&e, talon), Zone::Battlefield);
}
