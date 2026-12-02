//! `Empty the Pits` — `{X}{X}{B}{B}{B}{B}` instant with delve.

#[allow(clippy::wildcard_imports)]
use super::*;

fn empty_the_pits() -> CardIndex {
    card_index("089d91cf-ed7a-4859-8967-cad975a5127e")
}

/// Oracle: "Delve (Each card you exile from your graveyard while casting this spell pays for {1}.)
/// Create X tapped 2/2 black Zombie creature tokens."
#[test]
fn empty_the_pits_delves_for_x_and_creates_tapped_zombie_tokens() {
    let p0 = PlayerId::new(0);
    let mut engine = Duel::new(SEED, swamp())
        .hand(0, &[empty_the_pits()])
        .battlefield(0, &[swamp(), swamp(), swamp(), swamp()])
        .start();
    keep_mulligans(&mut engine);
    reach_main_phase(&mut engine, p0);

    seed_graveyard(&mut engine, p0, 4);
    let gy = partials_w1b_kit::graveyard_of(&engine, p0);
    assert_eq!(gy.len(), 4);

    tap_all_mana(&mut engine, p0);
    cast_with_floating(&mut engine, p0, empty_the_pits());
    partials_w1b_kit::drive(&mut engine, stack_is_empty, |_, pending| match pending {
        Pending::ChooseNumber { max, .. } => {
            assert_eq!(*max, 2);
            Some(PlayerAction::ChooseNumber(2))
        }
        Pending::ChooseCards {
            prompt: ChoicePrompt::Delve,
            options,
            max,
            ..
        } => {
            assert_eq!(options.len(), 4);
            assert_eq!(*max, 4);
            Some(PlayerAction::ChooseObjects {
                objects: gy.clone(),
            })
        }
        _ => None,
    });

    for id in gy {
        assert_eq!(partials_w1b_kit::zone_of(&engine, id), Zone::Exile);
    }

    let zombies: Vec<ObjectId> = engine
        .state()
        .zones
        .list(ZoneLocation::Battlefield)
        .iter()
        .copied()
        .filter(|&id| {
            engine.state().object(id).is_some_and(|o| {
                o.controller == p0
                    && partials_w1b_kit::has_subtype(
                        &engine,
                        id,
                        baylee_core::generated::subtypes::creature::ZOMBIE,
                    )
            })
        })
        .collect();
    assert_eq!(zombies.len(), 2);
    for z in zombies {
        assert!(is_tapped(&engine, z));
        assert_eq!(pt(&engine, z), (2, 2));
        assert_eq!(
            partials_w1b_kit::colors_of(&engine, z),
            ColorSet::from_slice(&[Color::Black])
        );
    }
}
