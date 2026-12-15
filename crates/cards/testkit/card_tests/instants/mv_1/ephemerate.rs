//! `cards/instants/mv_1/ephemerate.rs`, played.

#[allow(clippy::wildcard_imports)] // the parent's vocabulary and helpers
use super::*;

/// Ephemerate: "Exile target creature you control, then return it to the
/// battlefield under its owner's control."
///
/// The other half of what Restoration Angel's test holds. The same stolen
/// Elves, the same Song-Mad Treachery, and the sentence names the owner, so
/// the new object enters under seat 1's control (CR 400.7) and seat 0's
/// borrowed creature goes home at once rather than at end of turn.
#[test]
fn ephemerate_returns_a_stolen_creature_to_its_owner() {
    let (p0, p1) = (PlayerId::new(0), PlayerId::new(1));
    let mut engine = Duel::new(613, mountain())
        .battlefield(
            0,
            &[
                mountain(),
                mountain(),
                mountain(),
                mountain(),
                mountain(),
                plains(),
            ],
        )
        .battlefield(1, &[llanowar_elves()])
        .hand(0, &[song_mad_treachery(), ephemerate()])
        .start();
    keep_mulligans(&mut engine);
    assert!(walk_to_own_main(&mut engine, p0), "p0 reaches its own main");

    let elves = on_battlefield(&engine, p1, llanowar_elves()).expect("p1's Elves");
    steal_with_song_mad_treachery(&mut engine, p0, elves);

    cast_from_hand(&mut engine, p0, ephemerate());
    let Pending::ChooseTargets { options, .. } = engine.pending().clone() else {
        panic!("Ephemerate asks for a target: {:?}", engine.pending())
    };
    assert!(
        options.contains(&elves),
        "a stolen creature is a creature you control: {options:?}"
    );
    engine
        .apply(
            p0,
            PlayerAction::ChooseTargets {
                objects: vec![elves],
                players: vec![],
            },
        )
        .expect("the Elves are targeted");
    pass_until(&mut engine, stack_is_empty);

    let obj = engine.state().object(elves).expect("the Elves came back");
    assert_eq!(obj.zone, Zone::Battlefield, "exiled and returned");
    assert_eq!(
        (obj.owner, obj.controller, obj.base_controller),
        (p1, p1, p1),
        "returned under its owner's control"
    );
}

/// Rebound: "at the beginning of your next upkeep, you may cast this card
/// from exile without paying its mana cost" (CR 702.88a). The cast is a
/// "may": from rules revision 2 the owner is asked first, and a yes blinks
/// the creature again for nothing (report 01a27b0ee69b). Below it,
/// `COMPAT(rules_revision 2)`, the cast began at once and its target was the
/// first question.
#[test]
fn ephemerate_rebound_asks_its_owner_before_it_casts() {
    let p0 = PlayerId::new(0);
    for revision in [1, baylee_core::preset::RULES_REVISION] {
        let ephemerate = card_index("0fd57894-b917-41c8-a394-360d1d31b236");
        let mut engine = Duel::new(88, plains())
            .house_rules(baylee_core::preset::HouseRules {
                rules_revision: revision,
                ..baylee_core::preset::HouseRules::default()
            })
            .battlefield(0, &[plains(), llanowar_elves()])
            .hand(0, &[ephemerate])
            .start();
        keep_mulligans(&mut engine);
        assert!(walk_to_own_main(&mut engine, p0), "p0 reaches its own main");
        let elves = on_battlefield(&engine, p0, llanowar_elves()).expect("p0's Elves");
        cast_from_hand(&mut engine, p0, ephemerate);
        engine
            .apply(
                p0,
                PlayerAction::ChooseTargets {
                    objects: vec![elves],
                    players: vec![],
                },
            )
            .expect("the Elves are targeted");
        pass_until(&mut engine, stack_is_empty);
        let card = engine
            .state()
            .zones
            .list(ZoneLocation::Exile(p0))
            .iter()
            .copied()
            .find(|id| {
                engine
                    .state()
                    .object(*id)
                    .is_some_and(|o| o.card.is_some_and(|c| c.index == ephemerate))
            })
            .expect("cast from hand, Ephemerate is exiled as it resolves");
        let turn = engine.state().turn.number;
        pass_until(&mut engine, |e| {
            e.state().turn.number == turn + 2 && !matches!(e.pending(), Pending::Priority { .. })
        });
        assert_eq!(engine.state().turn.active, p0);
        assert!(matches!(
            engine.state().turn.step,
            baylee_engine::turn::Step::Upkeep
        ));
        if revision >= 2 {
            let Pending::YesNo {
                player,
                prompt: baylee_engine::choice::YesNoPrompt::CastWithoutPaying { card: offered },
                ..
            } = engine.pending().clone()
            else {
                panic!("the owner is asked first: {:?}", engine.pending())
            };
            assert_eq!((player, offered), (p0, card));
            engine.apply(p0, PlayerAction::YesNo(true)).unwrap();
        }
        let Pending::ChooseTargets {
            player, options, ..
        } = engine.pending().clone()
        else {
            panic!("the free cast asks its target: {:?}", engine.pending())
        };
        let elves = on_battlefield(&engine, p0, llanowar_elves()).expect("the Elves came back");
        assert_eq!(
            (player, options.clone()),
            (p0, vec![elves]),
            "revision {revision}"
        );
        engine
            .apply(
                p0,
                PlayerAction::ChooseTargets {
                    objects: vec![elves],
                    players: vec![],
                },
            )
            .unwrap();
        let land = on_battlefield(&engine, p0, plains()).expect("p0's Plains");
        assert!(
            engine
                .state()
                .object(land)
                .is_some_and(|o| !o.status.contains(Status::TAPPED)),
            "cast without paying its mana cost: the Plains stays untapped"
        );
        pass_until(&mut engine, stack_is_empty);
        assert_eq!(
            engine.state().object(card).map(|o| o.zone),
            Some(Zone::Graveyard),
            "cast from exile, it does not rebound again"
        );
        assert!(
            on_battlefield(&engine, p0, llanowar_elves()).is_some(),
            "the Elves were exiled and returned"
        );
    }
}
