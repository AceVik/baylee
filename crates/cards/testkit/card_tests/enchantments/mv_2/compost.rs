//! Compost, played.

use super::*;
use baylee_core::generated::index;

const ME: PlayerId = PlayerId::new(0);
const THEM: PlayerId = PlayerId::new(1);

fn compost() -> CardIndex {
    card_index("4681bcc2-8a46-44cd-8b04-6ab140904dea")
}

fn answer_compost(engine: &mut Engine<RegistryLookup>, draw: bool) {
    pass_until(engine, |engine| {
        stack_is_empty(engine)
            || matches!(
                engine.pending(),
                Pending::YesNo {
                    prompt: YesNoPrompt::MayDo,
                    ..
                }
            )
    });
    assert!(matches!(
        engine.pending(),
        Pending::YesNo {
            player: ME,
            prompt: YesNoPrompt::MayDo,
            ..
        }
    ));
    let before = engine.state().zones.list(ZoneLocation::Hand(ME)).len();
    engine.apply(ME, PlayerAction::YesNo(draw)).unwrap();
    pass_until(engine, stack_is_empty);
    assert_eq!(
        engine.state().zones.list(ZoneLocation::Hand(ME)).len(),
        before + usize::from(draw)
    );
}

#[test]
fn compost_offers_its_controller_a_draw_for_an_opponents_borrowed_black_card() {
    let mut engine = Duel::new(235, forest())
        .battlefield(
            0,
            &[
                compost(),
                index::GOBLIN_BOMBARDMENT,
                mountain(),
                mountain(),
                mountain(),
            ],
        )
        .battlefield(1, &[index::DOOMED_DISSENTER])
        .hand(0, &[index::ACT_OF_TREASON])
        .start();
    keep_mulligans(&mut engine);
    reach_main_phase(&mut engine, ME);
    let dissenter = on_battlefield(&engine, THEM, index::DOOMED_DISSENTER).unwrap();

    cast_from_hand(&mut engine, ME, index::ACT_OF_TREASON);
    aim_at(&mut engine, ME, dissenter);
    pass_until(&mut engine, stack_is_empty);
    assert_eq!(
        on_battlefield(&engine, ME, index::DOOMED_DISSENTER),
        Some(dissenter)
    );

    activate(&mut engine, ME, index::GOBLIN_BOMBARDMENT, 0);
    engine
        .apply(
            ME,
            PlayerAction::ChooseTargets {
                objects: vec![],
                players: vec![THEM],
            },
        )
        .unwrap();
    assert!(matches!(
        engine.pending(),
        Pending::ChooseCards {
            player: ME,
            prompt: ChoicePrompt::CostSacrifice,
            ..
        }
    ));
    engine
        .apply(
            ME,
            PlayerAction::ChooseObjects {
                objects: vec![dissenter],
            },
        )
        .unwrap();
    assert!(
        engine
            .state()
            .zones
            .contains(dissenter, ZoneLocation::Graveyard(THEM))
    );
    answer_compost(&mut engine, true);
}

#[test]
fn compost_draw_is_optional_and_excludes_tokens_and_your_graveyard() {
    let mut engine = Duel::new(236, forest())
        .battlefield(
            0,
            &[
                compost(),
                index::DOOMED_DISSENTER,
                mountain(),
                mountain(),
                mountain(),
            ],
        )
        .battlefield(1, &[index::DOOMED_DISSENTER])
        .hand(0, &[index::SHOCK, index::SHOCK, index::SHOCK])
        .start();
    keep_mulligans(&mut engine);
    reach_main_phase(&mut engine, ME);
    let dissenter = on_battlefield(&engine, THEM, index::DOOMED_DISSENTER).unwrap();

    cast_from_hand(&mut engine, ME, index::SHOCK);
    aim_at(&mut engine, ME, dissenter);
    answer_compost(&mut engine, false);

    let token = engine
        .state()
        .battlefield_seen()
        .find(|&id| {
            let object = engine.state().object(id).unwrap();
            object.owner == THEM
                && !object.is_card()
                && object.characteristics().colors.contains(Color::Black)
        })
        .expect("the opponent made a black Zombie token");
    cast_with_floating(&mut engine, ME, index::SHOCK);
    aim_at(&mut engine, ME, token);
    pass_until(&mut engine, |engine| {
        stack_is_empty(engine) || matches!(engine.pending(), Pending::YesNo { .. })
    });
    assert!(
        stack_is_empty(&engine),
        "the token's death produced no Compost choice"
    );
    assert!(engine.state().object(token).is_none());

    let owned = on_battlefield(&engine, ME, index::DOOMED_DISSENTER).unwrap();
    cast_with_floating(&mut engine, ME, index::SHOCK);
    aim_at(&mut engine, ME, owned);
    pass_until(&mut engine, |engine| {
        stack_is_empty(engine) || matches!(engine.pending(), Pending::YesNo { .. })
    });
    assert!(
        stack_is_empty(&engine),
        "your graveyard produced no Compost choice"
    );
    assert!(
        engine
            .state()
            .zones
            .contains(owned, ZoneLocation::Graveyard(ME))
    );
}
