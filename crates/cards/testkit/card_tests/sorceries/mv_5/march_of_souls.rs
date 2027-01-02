//! `cards/sorceries/mv_5/march_of_souls.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_core::generated::index;

fn march_of_souls() -> CardIndex {
    card_index("bca7101b-e74b-42af-ac63-1b3defb4137d")
}

/// March of Souls destroys all creatures without allowing regeneration and gives
/// each creature's controller a 1/1 white Spirit token with flying per destroyed creature.
#[test]
fn march_of_souls_destroys_without_regeneration_and_creates_spirits() {
    let (p0, p1) = (PlayerId::new(0), PlayerId::new(1));
    let mut engine = Duel::new(SEED, plains())
        .battlefield(
            0,
            &[
                plains(),
                plains(),
                plains(),
                plains(),
                plains(),
                index::GRIZZLY_BEARS,
            ],
        )
        .battlefield(
            1,
            &[index::DRUDGE_SKELETONS, swamp(), index::LLANOWAR_ELVES],
        )
        .hand(0, &[march_of_souls()])
        .start();
    keep_mulligans(&mut engine);
    reach_main_phase(&mut engine, p0);

    cast_from_hand(&mut engine, p0, march_of_souls());
    pass_until(
        &mut engine,
        |e| matches!(e.pending(), Pending::Priority { player, .. } if *player == p1),
    );
    tap_all_mana(&mut engine, p1);
    activate(&mut engine, p1, index::DRUDGE_SKELETONS, 0);
    pass_until(&mut engine, |e| at_rest(e, p0));

    assert!(in_graveyard(&engine, p0, index::GRIZZLY_BEARS).is_some());
    assert!(in_graveyard(&engine, p1, index::DRUDGE_SKELETONS).is_some());
    assert!(in_graveyard(&engine, p1, index::LLANOWAR_ELVES).is_some());

    let p0_creatures: Vec<_> = engine
        .state()
        .zones
        .list(ZoneLocation::Battlefield)
        .iter()
        .copied()
        .filter(|&id| {
            let o = engine.state().object(id).unwrap();
            o.controller == p0 && o.characteristics().types.contains(TypeSet::CREATURE)
        })
        .collect();
    let p1_creatures: Vec<_> = engine
        .state()
        .zones
        .list(ZoneLocation::Battlefield)
        .iter()
        .copied()
        .filter(|&id| {
            let o = engine.state().object(id).unwrap();
            o.controller == p1 && o.characteristics().types.contains(TypeSet::CREATURE)
        })
        .collect();
    assert_eq!(p0_creatures.len(), 1);
    assert_eq!(p1_creatures.len(), 2);
    assert_eq!(pt(&engine, p0_creatures[0]), (1, 1));
    assert!(
        engine
            .state()
            .object(p0_creatures[0])
            .unwrap()
            .characteristics()
            .keywords
            .contains(KeywordSet::FLYING)
    );
}

/// One player's Spirits are made together (CR 608.2f), so Peregrin Took adds
/// one Food to them and not one for each creature that was destroyed.
#[test]
fn march_of_souls_makes_a_players_spirits_at_the_same_time() {
    use baylee_card_testkit::card_tests::legends_kit as kit;
    use baylee_core::mana::ManaColor;
    use kit::{P0, P1};
    // COMPAT(rules_revision 10): an older game made them one after another.
    for (revision, foods) in [(9, 2), (baylee_core::preset::RULES_REVISION, 1)] {
        let mut e = Duel::new(SEED, plains())
            .battlefield(
                0,
                &[
                    index::PEREGRIN_TOOK,
                    index::GRIZZLY_BEARS,
                    index::GRIZZLY_BEARS,
                ],
            )
            .battlefield(1, &[index::GRIZZLY_BEARS])
            .hand(0, &[index::TAMIYO_S_SAFEKEEPING, march_of_souls()])
            .at_revision(revision)
            .start();
        keep_mulligans(&mut e);
        reach_main_phase(&mut e, P0);
        let took = kit::obj(&e, P0, index::PEREGRIN_TOOK);
        kit::float(&mut e, P0, &[(ManaColor::Green, 1), (ManaColor::White, 5)]);
        // Indestructible, he is there to see the tokens.
        kit::cast_at(&mut e, P0, index::TAMIYO_S_SAFEKEEPING, &[took], &[]);
        kit::cast_at(&mut e, P0, march_of_souls(), &[], &[]);
        let count = |seat, name: &str| {
            kit::token_names(&e, seat)
                .iter()
                .filter(|token| *token == name)
                .count()
        };
        assert_eq!(count(P0, "Spirit"), 2, "revision {revision}");
        assert_eq!(count(P1, "Spirit"), 1, "revision {revision}");
        assert_eq!(count(P0, "Food"), foods, "revision {revision}");
        assert_eq!(count(P1, "Food"), 0);
    }
}
