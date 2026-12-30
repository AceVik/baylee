//! `cards/creatures/mv_3/tireless_provisioner.rs`, played.

#[allow(clippy::wildcard_imports)] // the parent's vocabulary and helpers
use super::*;

/// `Tireless Provisioner` prints `Landfall — Whenever a land you control enters, create a Food token or a Treasure token. (Food is an artifact with "{{2}}, {{T}}, Sacrifice this token: You gain 3 life." Treasure is an artifact with "{{T}}, Sacrifice this token: Add one mana of any color.")`
///
/// Playing a land puts the ability on the stack. Its controller chooses a token when it resolves.
/// Choosing mode 1 creates an artifact Treasure token verified by `tokens_of`.
#[test]
fn tireless_provisioner_creates_treasure_token_on_landfall() {
    let p0 = PlayerId::new(0);
    let mut engine = Duel::new(SEED, forest())
        .battlefield(0, &[tireless_provisioner()])
        .hand(0, &[forest()])
        .start();
    keep_mulligans(&mut engine);
    reach_main_phase(&mut engine, p0);

    let prov = on_battlefield(&engine, p0, tireless_provisioner()).expect("provisioner deployed");
    assert_eq!(pt(&engine, prov), (3, 2));
    assert!(tokens_of(&engine, p0).is_empty());

    play_land(&mut engine, p0, forest());

    pass_until(&mut engine, |e| {
        matches!(e.pending(), Pending::ChooseCastMode { .. })
    });
    let Pending::ChooseCastMode { options, .. } = engine.pending().clone() else {
        panic!("expected ChooseCastMode prompt, got {:?}", engine.pending());
    };
    let modes: Vec<usize> = options
        .iter()
        .filter_map(|o| match o.kind {
            CastModeKind::Mode(m) => Some(m),
            _ => None,
        })
        .collect();
    assert_eq!(
        modes,
        vec![0, 1],
        "offers Food (mode 0) and Treasure (mode 1)"
    );

    let treasure_slot = options
        .iter()
        .position(|o| matches!(o.kind, CastModeKind::Mode(1)))
        .expect("treasure mode");
    engine
        .apply(p0, PlayerAction::ChooseMode(treasure_slot))
        .unwrap();

    pass_until(&mut engine, stack_is_empty);

    let tokens = tokens_of(&engine, p0);
    assert_eq!(tokens.len(), 1, "one token created");
    assert!(
        types(&engine, tokens[0]).contains(TypeSet::ARTIFACT),
        "token has artifact type"
    );
}

/// Report 01a162d1: a land played from the graveyard is still a land entering
/// under its controller, and mode 0 makes exactly one Food.
#[test]
fn tireless_provisioner_makes_food_for_a_land_played_from_the_graveyard() {
    let p0 = PlayerId::new(0);
    let mut engine = Duel::new(SEED, forest())
        .battlefield(0, &[tireless_provisioner(), ramunap_excavator()])
        .hand(0, &[forest()])
        .start();
    keep_mulligans(&mut engine);
    reach_main_phase(&mut engine, p0);
    let forest = hand_to_graveyard(&mut engine, p0, forest());

    engine
        .apply(p0, PlayerAction::PlayLand { card: forest })
        .unwrap();
    pass_until(&mut engine, |e| {
        matches!(e.pending(), Pending::ChooseCastMode { .. })
    });
    engine.apply(p0, PlayerAction::ChooseMode(0)).unwrap();
    pass_until(&mut engine, stack_is_empty);

    let tokens = tokens_of(&engine, p0);
    assert_eq!(tokens.len(), 1, "the graveyard landfall makes one token");
    let token = engine
        .state()
        .object(tokens[0])
        .and_then(|object| object.token)
        .expect("the created artifact token");
    assert_eq!(token.name, "Food");
    assert!(token.types.contains(TypeSet::ARTIFACT));
}

#[test]
fn tireless_provisioner_revision_nine_chooses_on_resolution() {
    use baylee_card_testkit::card_tests::legends_kit::{self as lk, P0};
    use baylee_core::preset::RULES_REVISION;
    for revision in [8, RULES_REVISION] {
        let mut e = lk::game_at(
            revision,
            SEED,
            &[tireless_provisioner()],
            &[],
            &[forest()],
            &[],
        );
        play_land(&mut e, P0, forest());
        assert_eq!(
            matches!(e.pending(), Pending::Priority { .. }),
            revision >= 9
        );
        if revision >= 9 {
            assert!(!stack_is_empty(&e));
            lk::go_on(&mut e);
        }
        assert!(matches!(e.pending(), Pending::ChooseCastMode { .. }));
        e.apply(P0, PlayerAction::ChooseMode(1)).unwrap();
        lk::settle(&mut e);
        assert_eq!(lk::token_names(&e, P0), ["Treasure"]);
    }
}
