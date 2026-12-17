//! `cards/artifacts/equipment/mv_5/genji_glove.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;

fn genji_glove() -> CardIndex {
    card_index("8242cd78-6675-43b5-8924-0a88c3aa6f76")
}

/// "Equipped creature has double strike." "Whenever equipped creature
/// attacks, if it's the first combat phase of the turn, untap it. After
/// this phase, there is an additional combat phase." "Equip {3}"
#[test]
fn genji_glove_strikes_twice_and_gives_one_more_combat_from_the_first() {
    let (p0, p1) = (PlayerId::new(0), PlayerId::new(1));
    let mut r = rig(genji_glove(), jasmine_boreal(), 3);
    r.equip(3);
    assert!(
        r.engine
            .state()
            .object(r.host)
            .unwrap()
            .characteristics()
            .keywords
            .contains(KeywordSet::DOUBLE_STRIKE),
        "equipped creature has double strike"
    );
    assert!(
        !r.engine
            .state()
            .object(r.bystander)
            .unwrap()
            .characteristics()
            .keywords
            .contains(KeywordSet::DOUBLE_STRIKE)
    );

    // The first combat: it attacks, untaps, and strikes twice for 4.
    let Pending::ChooseBlockers { .. } = r.attack_to_the_blocks() else {
        unreachable!("attack_to_the_blocks returns ChooseBlockers")
    };
    let tapped = |r: &Rig| {
        r.engine
            .state()
            .object(r.host)
            .unwrap()
            .status
            .contains(Status::TAPPED)
    };
    assert!(!tapped(&r), "the trigger untapped it");
    r.engine
        .apply(p1, PlayerAction::DeclareBlockers { blockers: vec![] })
        .unwrap();
    pass_until(&mut r.engine, |e| {
        matches!(e.pending(), Pending::ChooseAttackers { .. })
    });
    assert_eq!(life_of(&r.engine, p1), 20 - 8, "double strike");
    assert_eq!(
        r.engine.state().per_turn.combat_phases.begun,
        2,
        "a second combat"
    );

    // The second combat is not the first: no untap, no third combat.
    let host = r.host;
    r.engine
        .apply(
            p0,
            PlayerAction::DeclareAttackers {
                attackers: vec![(host, Defender::Player(p1))],
            },
        )
        .unwrap();
    pass_until(&mut r.engine, |e| e.state().turn.phase == Phase::SecondMain);
    assert!(tapped(&r), "not untapped in the second combat");
    assert_eq!(life_of(&r.engine, p1), 20 - 16);
    assert_eq!(
        r.engine.state().per_turn.combat_phases.begun,
        2,
        "no third combat"
    );
}
