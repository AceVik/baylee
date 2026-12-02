//! `crates/cards/sets/2000/src/inv/assault.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_core::color::Color;
use baylee_core::generated::{index, subtypes};

fn assault() -> CardIndex {
    card_index("fcdeb83f-531c-4087-9254-7f19eb065f00")
}

/// Assault ({R}) deals 2 damage to any target (creature or player), and when
/// both halves are affordable both faces appear on `ChooseCastMode`.
#[test]
fn assault_face_deals_two_damage_to_creature_or_player() {
    let (p0, p1) = (PlayerId::new(0), PlayerId::new(1));
    let mut engine = Duel::new(4005, forest())
        .battlefield(0, &[mountain(), forest(), forest(), forest(), forest()])
        .battlefield(1, &[index::GRIZZLY_BEARS])
        .hand(0, &[assault()])
        .start();
    keep_mulligans(&mut engine);
    reach_main_phase(&mut engine, p0);

    let bears = on_battlefield(&engine, p1, index::GRIZZLY_BEARS).expect("P1 Bears");
    cast_from_hand(&mut engine, p0, assault());
    let Pending::ChooseCastMode { options, .. } = engine.pending().clone() else {
        panic!(
            "expected split-card mode choice, got {:?}",
            engine.pending()
        );
    };
    let assault_slot = options
        .iter()
        .position(|o| matches!(o.kind, CastModeKind::Normal | CastModeKind::Face(0)))
        .expect("Assault (face 0) offered");
    assert!(
        options
            .iter()
            .any(|o| matches!(o.kind, CastModeKind::Face(1))),
        "Battery (face 1) also offered when both halves are affordable"
    );
    engine
        .apply(p0, PlayerAction::ChooseMode(assault_slot))
        .unwrap();

    let Pending::ChooseTargets {
        options,
        player_options,
        ..
    } = engine.pending().clone()
    else {
        panic!("expected Assault target choice, got {:?}", engine.pending());
    };
    assert!(options.contains(&bears));
    assert!(player_options.contains(&p1));
    engine
        .apply(
            p0,
            PlayerAction::ChooseTargets {
                objects: vec![bears],
                players: vec![],
            },
        )
        .unwrap();
    pass_until(&mut engine, |e| at_rest(e, p0));

    assert!(in_graveyard(&engine, p1, index::GRIZZLY_BEARS).is_some());
    assert!(in_graveyard(&engine, p0, assault()).is_some());

    // Aimed at a player directly with only {R} available.
    let mut at_player = Duel::new(4006, forest())
        .battlefield(0, &[mountain()])
        .hand(0, &[assault()])
        .start();
    keep_mulligans(&mut at_player);
    reach_main_phase(&mut at_player, p0);

    cast_from_hand(&mut at_player, p0, assault());
    if let Pending::ChooseCastMode { options, .. } = at_player.pending().clone() {
        let slot = options
            .iter()
            .position(|o| matches!(o.kind, CastModeKind::Face(0)))
            .expect("Assault offered");
        at_player.apply(p0, PlayerAction::ChooseMode(slot)).unwrap();
    }
    at_player
        .apply(
            p0,
            PlayerAction::ChooseTargets {
                objects: vec![],
                players: vec![p1],
            },
        )
        .unwrap();
    pass_until(&mut at_player, |e| at_rest(e, p0));
    assert_eq!(life_of(&at_player, p1), 18);
}

/// Battery ({3}{G}) creates a 3/3 green Elephant creature token.
#[test]
fn battery_face_creates_a_3_3_green_elephant_token() {
    let p0 = PlayerId::new(0);
    let mut engine = Duel::new(4007, forest())
        .battlefield(0, &[forest(); 4])
        .hand(0, &[assault()])
        .start();
    keep_mulligans(&mut engine);
    reach_main_phase(&mut engine, p0);

    cast_from_hand(&mut engine, p0, assault());
    if let Pending::ChooseCastMode { options, .. } = engine.pending().clone() {
        let battery_slot = options
            .iter()
            .position(|o| matches!(o.kind, CastModeKind::Face(1)))
            .expect("Battery (face 1) offered");
        engine
            .apply(p0, PlayerAction::ChooseMode(battery_slot))
            .unwrap();
    }
    pass_until(&mut engine, |e| at_rest(e, p0));

    let tokens = tokens_of(&engine, p0);
    assert_eq!(tokens.len(), 1, "Battery creates one token");
    let elephant = tokens[0];
    assert_eq!(pt(&engine, elephant), (3, 3));
    let chars = engine
        .state()
        .object(elephant)
        .expect("token exists")
        .characteristics();
    assert!(chars.colors.contains(Color::Green));
    assert!(chars.types.contains(TypeSet::CREATURE));
    assert!(chars.subtypes.contains(subtypes::creature::ELEPHANT));
    assert!(in_graveyard(&engine, p0, assault()).is_some());
}
