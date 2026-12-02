#[allow(clippy::wildcard_imports)]
use super::*;

fn darien_king_of_kjeldor() -> CardIndex {
    card_index("d05336cb-6157-47e7-942f-43becd67a5bf")
}

#[test]
fn darien_creates_white_soldier_tokens_equal_to_damage_dealt_to_you() {
    let (p0, p1) = (PlayerId::new(0), PlayerId::new(1));
    let mut engine = Duel::new(SEED, plains())
        .battlefield(0, &[darien_king_of_kjeldor()])
        .battlefield(1, &[mountain()])
        .hand(1, &[lightning_bolt()])
        .start();
    keep_mulligans(&mut engine);
    reach_their_main_phase(&mut engine, p1);

    cast_from_hand(&mut engine, p1, lightning_bolt());
    engine
        .apply(
            p1,
            PlayerAction::ChooseTargets {
                objects: vec![],
                players: vec![p0],
            },
        )
        .unwrap();
    pass_until(&mut engine, |e| {
        matches!(
            e.pending(),
            Pending::YesNo {
                prompt: YesNoPrompt::MayDo,
                ..
            }
        )
    });
    assert_eq!(engine.state().players[0].life, 17);
    engine.apply(p0, PlayerAction::YesNo(true)).unwrap();
    pass_until(&mut engine, stack_is_empty);

    let soldiers: Vec<_> = engine
        .state()
        .zones
        .list(ZoneLocation::Battlefield)
        .iter()
        .copied()
        .filter(|id| {
            let obj = engine.state().object(*id).unwrap();
            obj.controller == p0
                && obj.card.is_none()
                && obj
                    .characteristics()
                    .subtypes
                    .contains(baylee_core::generated::subtypes::creature::SOLDIER)
                && obj
                    .characteristics()
                    .colors
                    .contains(baylee_core::color::Color::White)
        })
        .collect();
    assert_eq!(soldiers.len(), 3);
    for token in soldiers {
        assert_eq!(pt(&engine, token), (1, 1));
    }
}
