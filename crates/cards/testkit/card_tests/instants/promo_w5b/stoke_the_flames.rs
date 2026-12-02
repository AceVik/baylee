//! `Stoke the Flames` — `{2}{R}{R}` instant with convoke.

#[allow(clippy::wildcard_imports)]
use super::*;

fn stoke_the_flames() -> CardIndex {
    card_index("2249001c-08d5-4c0a-86f8-d97519a39f37")
}

/// Oracle: "Convoke (Your creatures can help cast this spell. Each creature you tap while casting this spell pays for {1} or one mana of that creature's color.)
/// Stoke the Flames deals 4 damage to any target."
#[test]
fn stoke_the_flames_convokes_two_red_creatures_and_deals_four_damage() {
    let (p0, p1) = (PlayerId::new(0), PlayerId::new(1));
    let mut engine = Duel::new(SEED, mountain())
        .hand(0, &[stoke_the_flames()])
        .battlefield(
            0,
            &[
                mountain(),
                mountain(),
                index::MONS_S_GOBLIN_RAIDERS,
                index::MONS_S_GOBLIN_RAIDERS,
            ],
        )
        .start();
    keep_mulligans(&mut engine);
    reach_main_phase(&mut engine, p0);

    let goblins: Vec<ObjectId> = engine
        .state()
        .zones
        .list(ZoneLocation::Battlefield)
        .iter()
        .copied()
        .filter(|&id| {
            engine.state().object(id).is_some_and(|o| {
                o.controller == p0
                    && o.card
                        .is_some_and(|c| c.index == index::MONS_S_GOBLIN_RAIDERS)
            })
        })
        .collect();
    assert_eq!(goblins.len(), 2);

    tap_all_mana(&mut engine, p0);
    cast_with_floating(&mut engine, p0, stoke_the_flames());

    partials_w1b_kit::drive(&mut engine, stack_is_empty, |_, pending| match pending {
        Pending::ChooseTargets {
            player_options,
            options,
            ..
        } => {
            if !player_options.is_empty() {
                Some(PlayerAction::ChooseTargets {
                    objects: vec![],
                    players: vec![p1],
                })
            } else {
                assert_eq!(options.len(), 2);
                Some(PlayerAction::ChooseTargets {
                    objects: goblins.clone(),
                    players: vec![],
                })
            }
        }
        _ => None,
    });

    for g in goblins {
        assert!(is_tapped(&engine, g), "convoked creature was tapped");
    }
    assert_eq!(life_of(&engine, p1), 16);
}

#[test]
fn stoke_the_flames_kills_four_toughness_creature_with_lands_alone() {
    let (p0, p1) = (PlayerId::new(0), PlayerId::new(1));
    let mut engine = Duel::new(SEED, mountain())
        .hand(0, &[stoke_the_flames()])
        .battlefield(0, &[mountain(), mountain(), mountain(), mountain()])
        .battlefield(1, &[index::CRAW_WURM])
        .start();
    keep_mulligans(&mut engine);
    reach_main_phase(&mut engine, p0);

    let wurm = on_battlefield(&engine, p1, index::CRAW_WURM).unwrap();
    cast_from_hand(&mut engine, p0, stoke_the_flames());
    aim_at(&mut engine, p0, wurm);
    pass_until(&mut engine, stack_is_empty);

    assert!(in_graveyard(&engine, p1, index::CRAW_WURM).is_some());
}
