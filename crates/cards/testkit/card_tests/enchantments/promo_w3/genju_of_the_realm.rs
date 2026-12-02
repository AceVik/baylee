//! `cards/2005/src/bok/genju_of_the_realm.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;

fn genju_of_the_realm() -> CardIndex {
    card_index("1da3a0c0-43f0-4feb-b20a-414b023e710c")
}

fn attach_genju_on_plains(engine: &mut Engine<RegistryLookup>, p0: PlayerId) -> ObjectId {
    let p_id = on_battlefield(engine, p0, plains()).unwrap();
    let i_id = on_battlefield(engine, p0, island()).unwrap();
    let s_id = on_battlefield(engine, p0, swamp()).unwrap();
    let m_id = on_battlefield(engine, p0, mountain()).unwrap();
    let forests = all_on_battlefield(engine, p0, forest());
    tap_mana_where(engine, p0, |id| {
        id == p_id || id == i_id || id == s_id || id == m_id || id == forests[0]
    });
    cast_with_floating(engine, p0, genju_of_the_realm());
    engine
        .apply(
            p0,
            PlayerAction::ChooseObjects {
                objects: vec![p_id],
            },
        )
        .unwrap();
    pass_until(engine, stack_is_empty);
    p_id
}

/// `Genju of the Realm` ({W}{U}{B}{R}{G}, Legendary Enchantment — Aura):
/// Animates enchanted land into a legendary 8/12 Spirit creature with trample
/// while remaining a land.
#[test]
fn genju_of_the_realm_animates_land_into_eight_twelve_trample() {
    let (p0, p1) = (PlayerId::new(0), PlayerId::new(1));
    let mut engine = Duel::new(SEED, forest())
        .battlefield(
            0,
            &[
                plains(),
                island(),
                swamp(),
                mountain(),
                forest(),
                forest(),
                forest(),
            ],
        )
        .battlefield(1, &[grizzly_bears()])
        .hand(0, &[genju_of_the_realm()])
        .start();
    keep_mulligans(&mut engine);
    reach_main_phase(&mut engine, p0);

    let target_land = attach_genju_on_plains(&mut engine, p0);
    reach_their_main_phase(&mut engine, p1);
    reach_their_main_phase(&mut engine, p0);

    let forests = all_on_battlefield(&engine, p0, forest());
    tap_mana_where(&mut engine, p0, |id| id == forests[1] || id == forests[2]);
    activate(&mut engine, p0, genju_of_the_realm(), 1);
    pass_until(&mut engine, stack_is_empty);

    assert!(types(&engine, target_land).contains(TypeSet::LAND));
    assert!(types(&engine, target_land).contains(TypeSet::CREATURE));
    assert!(keywords(&engine, target_land).contains(KeywordSet::TRAMPLE));
    assert_eq!(pt(&engine, target_land), (8, 12));

    let bears = on_battlefield(&engine, p1, grizzly_bears()).unwrap();
    pass_until(
        &mut engine,
        |e| matches!(e.pending(), Pending::ChooseAttackers { player, .. } if *player == p0),
    );
    engine
        .apply(
            p0,
            PlayerAction::DeclareAttackers {
                attackers: vec![(target_land, Defender::Player(p1))],
            },
        )
        .unwrap();
    pass_until(
        &mut engine,
        |e| matches!(e.pending(), Pending::ChooseBlockers { player, .. } if *player == p1),
    );
    engine
        .apply(
            p1,
            PlayerAction::DeclareBlockers {
                blockers: vec![(bears, target_land)],
            },
        )
        .unwrap();
    pass_until(&mut engine, |e| {
        e.state().turn.phase == Phase::SecondMain && stack_is_empty(e)
    });
    assert_eq!(life_of(&engine, p1), 14);
}

/// When the enchanted land is put into a graveyard, `Genju of the Realm` may
/// return from your graveyard to your hand.
#[test]
fn genju_of_the_realm_returns_to_hand_when_enchanted_land_dies() {
    let (p0, p1) = (PlayerId::new(0), PlayerId::new(1));
    let mut engine = Duel::new(SEED, forest())
        .battlefield(
            0,
            &[
                plains(),
                island(),
                swamp(),
                mountain(),
                forest(),
                forest(),
                forest(),
            ],
        )
        .battlefield(1, &[swamp(), swamp(), swamp()])
        .hand(0, &[genju_of_the_realm()])
        .hand(1, &[hero_s_downfall()])
        .start();
    keep_mulligans(&mut engine);
    reach_main_phase(&mut engine, p0);

    let target_land = attach_genju_on_plains(&mut engine, p0);
    let forests = all_on_battlefield(&engine, p0, forest());
    tap_mana_where(&mut engine, p0, |id| id == forests[1] || id == forests[2]);
    activate(&mut engine, p0, genju_of_the_realm(), 1);
    pass_until(&mut engine, stack_is_empty);

    pass_until(
        &mut engine,
        |e| matches!(e.pending(), Pending::Priority { player, .. } if *player == p1),
    );
    cast_from_hand(&mut engine, p1, hero_s_downfall());
    engine
        .apply(
            p1,
            PlayerAction::ChooseTargets {
                objects: vec![target_land],
                players: vec![],
            },
        )
        .unwrap();
    pass_until(&mut engine, |e| {
        matches!(
            e.pending(),
            Pending::YesNo {
                player,
                prompt: YesNoPrompt::MayDo,
                ..
            } if *player == p0
        )
    });
    engine.apply(p0, PlayerAction::YesNo(true)).unwrap();
    pass_until(&mut engine, |e| {
        matches!(
            e.pending(),
            Pending::ChooseCards {
                player,
                prompt: ChoicePrompt::FromGraveyard,
                ..
            } if *player == p0
        )
    });
    let Pending::ChooseCards { options, .. } = engine.pending().clone() else {
        unreachable!()
    };
    engine
        .apply(p0, PlayerAction::ChooseObjects { objects: options })
        .unwrap();
    pass_until(&mut engine, stack_is_empty);

    assert!(in_graveyard(&engine, p0, plains()).is_some());
    assert!(in_hand(&engine, p0, genju_of_the_realm()).is_some());
}
