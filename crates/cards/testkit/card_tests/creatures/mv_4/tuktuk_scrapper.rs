//! `cards/creatures/mv_4/tuktuk_scrapper.rs`, played.

#[allow(clippy::wildcard_imports)] // the parent's vocabulary and helpers
use super::*;

/// Tuktuk Scrapper prints one rally trigger whose two halves are read on
/// opposite sides of the table: it destroys a target artifact and then burns
/// *that artifact's* controller for the number of Allies its own controller
/// has. The board here is the smallest one that can tell every word of the
/// sentence apart — the only artifact in play is the opponent's Sol Ring, so
/// "target artifact" has exactly one legal object, and the Llanowar Elves
/// standing beside the Scrapper is a creature but no Ally, so the count is one
/// (the Scrapper itself) and not two. The two life totals then say which seat
/// the damage went to, and the body of the Scrapper says the count was read as
/// Allies and not as creatures.
#[test]
#[allow(clippy::too_many_lines)] // One printed card, played end to end: the length is the card's.
fn tuktuk_scrapper_destroys_an_artifact_and_burns_its_controller_for_each_ally() {
    let p0 = PlayerId::new(0);
    let p1 = PlayerId::new(1);
    let mut engine = Duel::new(SEED, mountain())
        .battlefield(
            0,
            &[
                mountain(),
                mountain(),
                mountain(),
                mountain(),
                quiet_creature(),
            ],
        )
        .hand(0, &[tuktuk_scrapper()])
        .battlefield(1, &[quiet_artifact()])
        .life(0, 20)
        .life(1, 20)
        .start();
    keep_mulligans(&mut engine);
    assert!(walk_to_own_main(&mut engine, p0), "p0 reaches its own main");

    let elf = on_battlefield(&engine, p0, quiet_creature()).expect("the Elf is out");
    let ring = on_battlefield(&engine, p1, quiet_artifact()).expect("their Sol Ring is out");

    // Four Mountains and the Elf are the whole of this board's mana, and the
    // trigger that follows costs none of it: nothing below is a claim about
    // what could have been tapped.
    cast_from_hand(&mut engine, p0, tuktuk_scrapper());
    assert!(
        on_battlefield(&engine, p0, tuktuk_scrapper()).is_none(),
        "the Scrapper is a spell on the stack, not yet a permanent"
    );

    // The Scrapper enters, "this creature … is an Ally you control" makes its
    // own rally trigger fire, and the trigger asks for its target as it is put
    // on the stack.
    pass_until(&mut engine, |e| {
        matches!(e.pending(), Pending::ChooseTargets { .. })
    });

    let Pending::ChooseTargets {
        player,
        options,
        player_options,
        min,
        max,
        ..
    } = engine.pending().clone()
    else {
        unreachable!("the pass waited for exactly this")
    };
    assert_eq!(
        player, p0,
        "the Scrapper's controller is the one that aims the trigger"
    );
    assert_eq!(
        (min, max),
        (0, 1),
        "\"you may destroy target artifact\" is an up-to-one choice, and \
         naming nothing is how the may is declined"
    );
    assert_eq!(
        options,
        vec![ring],
        "the opponent's Sol Ring is the only artifact on the battlefield — the \
         Mountains are lands and the Elf is a creature, and neither is an \
         artifact: {options:?}"
    );
    assert!(
        player_options.is_empty(),
        "\"target artifact\" names objects and no seats: {player_options:?}"
    );
    assert!(
        on_battlefield(&engine, p1, quiet_artifact()).is_some(),
        "the target is named while the artifact is still on the battlefield"
    );

    engine
        .apply(
            p0,
            PlayerAction::ChooseObjects {
                objects: vec![ring],
            },
        )
        .expect("the artifact the question enumerated is a legal answer");
    pass_until(&mut engine, stack_is_empty);

    assert!(
        in_graveyard(&engine, p1, quiet_artifact()).is_some(),
        "\"destroy target artifact\": the artifact went to its owner's graveyard"
    );
    assert!(
        on_battlefield(&engine, p1, quiet_artifact()).is_none(),
        "and it left the battlefield, which is what \"put into a graveyard \
         this way\" turns on"
    );
    assert_eq!(
        engine.state().players[1].life,
        19,
        "\"deals damage to that artifact's controller\" — one, for the single \
         Ally the Scrapper has: itself. The Elf beside it is a creature and no \
         Ally, so a count over creatures would have said two, and a count that \
         skipped the source would have said nothing at all"
    );
    assert_eq!(
        engine.state().players[0].life,
        20,
        "the seat that cast the Scrapper takes nothing: the damage belongs to \
         the artifact's controller and not to the trigger's"
    );
    assert!(
        engine.state().object(elf).is_some(),
        "the creature that is no Ally never moved"
    );
    assert!(
        on_battlefield(&engine, p0, tuktuk_scrapper()).is_some(),
        "the Scrapper outlives its own trigger"
    );
}

/// The trigger object whose source is the Scrapper, and the proof it was
/// removed rather than resolved with an empty effect list.
fn assert_removed_without_resolving(engine: &Engine<RegistryLookup>, source: ObjectId) {
    let object = engine
        .journal()
        .entries()
        .iter()
        .find_map(|entry| match entry.event {
            GameEvent::AbilityTriggered {
                object,
                source: from,
                ..
            } if from == source => Some(object),
            _ => None,
        })
        .expect("the Scrapper's rally trigger");
    assert!(
        engine.journal().entries().iter().any(|entry| matches!(
            entry.event,
            GameEvent::StackObjectDidNotResolve { object: gone } if gone == object
        )),
        "an empty optional target removes the trigger without resolving it"
    );
    assert!(
        !engine.journal().entries().iter().any(|entry| matches!(
            entry.event,
            GameEvent::StackObjectResolved { object: done } if done == object
        )),
        "and it never resolves as an empty ability"
    );
}

/// Declining the up-to-one target is not a request to put an empty trigger
/// on the stack. The artifact is present so the target question is real.
#[test]
fn tuktuk_scrapper_declining_its_target_removes_the_trigger() {
    let p0 = PlayerId::new(0);
    let mut engine = Duel::new(SEED, mountain())
        .battlefield(0, &[mountain(), mountain(), mountain(), mountain()])
        .hand(0, &[tuktuk_scrapper()])
        .battlefield(1, &[quiet_artifact()])
        .start();
    keep_mulligans(&mut engine);
    assert!(walk_to_own_main(&mut engine, p0), "p0 reaches its own main");
    cast_from_hand(&mut engine, p0, tuktuk_scrapper());
    pass_until(&mut engine, |e| {
        matches!(e.pending(), Pending::ChooseTargets { .. })
    });
    engine
        .apply(
            p0,
            PlayerAction::ChooseTargets {
                objects: Vec::new(),
                players: Vec::new(),
            },
        )
        .expect("up to one permits the empty answer");
    pass_until(&mut engine, stack_is_empty);
    let source = on_battlefield(&engine, p0, tuktuk_scrapper()).expect("the Scrapper entered");
    assert_removed_without_resolving(&engine, source);
}

/// With no legal object at all, the same removal happens without a question.
#[test]
fn tuktuk_scrapper_with_no_artifact_never_stacks_an_empty_trigger() {
    let p0 = PlayerId::new(0);
    let mut engine = Duel::new(SEED, mountain())
        .battlefield(0, &[mountain(), mountain(), mountain(), mountain()])
        .hand(0, &[tuktuk_scrapper()])
        .start();
    keep_mulligans(&mut engine);
    assert!(walk_to_own_main(&mut engine, p0), "p0 reaches its own main");
    cast_from_hand(&mut engine, p0, tuktuk_scrapper());
    pass_until(&mut engine, stack_is_empty);
    let source = on_battlefield(&engine, p0, tuktuk_scrapper()).expect("the Scrapper entered");
    assert_removed_without_resolving(&engine, source);
}

/// CR 111.7 / 704.5d: An artifact token destroyed by Tuktuk Scrapper is put
/// into its owner's graveyard before state-based actions cease it to exist, so
/// "If that artifact is put into a graveyard this way" is true and its
/// controller takes damage equal to the number of Allies controlled.
#[test]
fn tuktuk_scrapper_destroying_an_artifact_token_deals_ally_damage() {
    let p0 = PlayerId::new(0);
    let p1 = PlayerId::new(1);
    let thraben_inspector = card_index("caa02547-66e3-4e27-a2d3-5e94f3e7a069");
    let mut engine = Duel::new(SEED, mountain())
        .battlefield(
            0,
            &[
                mountain(),
                mountain(),
                mountain(),
                mountain(),
                ondu_cleric(),
            ],
        )
        .hand(0, &[tuktuk_scrapper()])
        .battlefield(1, &[plains()])
        .hand(1, &[thraben_inspector])
        .life(0, 20)
        .life(1, 20)
        .start();
    keep_mulligans(&mut engine);

    assert!(walk_to_own_main(&mut engine, p1), "p1 reaches its own main");
    cast_from_hand(&mut engine, p1, thraben_inspector);
    pass_until(&mut engine, stack_is_empty);
    let clue = engine
        .state()
        .zones
        .list(ZoneLocation::Battlefield)
        .iter()
        .copied()
        .find(|&id| {
            engine.state().object(id).is_some_and(|o| {
                o.controller == p1
                    && o.token.is_some()
                    && o.characteristics().types.contains(TypeSet::ARTIFACT)
            })
        })
        .expect("Thraben Inspector created a Clue artifact token for p1");

    assert!(walk_to_own_main(&mut engine, p0), "p0 reaches its own main");
    cast_from_hand(&mut engine, p0, tuktuk_scrapper());
    pass_until(&mut engine, |e| {
        matches!(e.pending(), Pending::ChooseTargets { .. })
    });
    engine
        .apply(
            p0,
            PlayerAction::ChooseObjects {
                objects: vec![clue],
            },
        )
        .expect("the Clue artifact token is a legal target");
    pass_until(&mut engine, stack_is_empty);

    assert!(
        engine.state().object(clue).is_none(),
        "the destroyed Clue token entered the graveyard and ceased to exist on SBA"
    );
    assert_eq!(
        engine.state().players[1].life,
        18,
        "p1 takes 2 damage for Tuktuk Scrapper + Ondu Cleric"
    );
    assert_eq!(
        engine.state().players[0].life,
        22,
        "Ondu Cleric gained 2 life on Scrapper entering; p0 took no Scrapper damage"
    );
}

/// "If that artifact is put into a graveyard this way": targeting an
/// indestructible artifact does not put it into a graveyard, so no damage is dealt.
#[test]
fn tuktuk_scrapper_targeting_an_indestructible_artifact_deals_no_damage() {
    let p0 = PlayerId::new(0);
    let p1 = PlayerId::new(1);
    let mut engine = Duel::new(SEED, mountain())
        .battlefield(0, &[mountain(), mountain(), mountain(), mountain()])
        .hand(0, &[tuktuk_scrapper()])
        .battlefield(1, &[darksteel_pendant()])
        .life(0, 20)
        .life(1, 20)
        .start();
    keep_mulligans(&mut engine);
    assert!(walk_to_own_main(&mut engine, p0), "p0 reaches its own main");

    let pendant = on_battlefield(&engine, p1, darksteel_pendant()).expect("Darksteel Pendant");
    cast_from_hand(&mut engine, p0, tuktuk_scrapper());
    pass_until(&mut engine, |e| {
        matches!(e.pending(), Pending::ChooseTargets { .. })
    });
    engine
        .apply(
            p0,
            PlayerAction::ChooseObjects {
                objects: vec![pendant],
            },
        )
        .expect("indestructible artifact is still a legal target");
    pass_until(&mut engine, stack_is_empty);

    assert!(
        on_battlefield(&engine, p1, darksteel_pendant()).is_some(),
        "indestructible artifact stays on the battlefield"
    );
    assert_eq!(
        engine.state().players[1].life,
        20,
        "not put into a graveyard -> 0 damage"
    );
}

/// "If that artifact is put into a graveyard this way": when Rest in Peace
/// replaces going to the graveyard with exile, no damage is dealt.
#[test]
fn tuktuk_scrapper_targeting_an_artifact_exiled_by_rest_in_peace_deals_no_damage() {
    let p0 = PlayerId::new(0);
    let p1 = PlayerId::new(1);
    let rest_in_peace = card_index("087f9ad7-e74f-40e2-8102-1ed2925d0418");
    let mut engine = Duel::new(SEED, mountain())
        .battlefield(0, &[mountain(), mountain(), mountain(), mountain()])
        .hand(0, &[tuktuk_scrapper()])
        .battlefield(1, &[rest_in_peace, quiet_artifact()])
        .life(0, 20)
        .life(1, 20)
        .start();
    keep_mulligans(&mut engine);
    assert!(walk_to_own_main(&mut engine, p0), "p0 reaches its own main");

    let ring = on_battlefield(&engine, p1, quiet_artifact()).expect("Sol Ring");
    cast_from_hand(&mut engine, p0, tuktuk_scrapper());
    pass_until(&mut engine, |e| {
        matches!(e.pending(), Pending::ChooseTargets { .. })
    });
    engine
        .apply(
            p0,
            PlayerAction::ChooseObjects {
                objects: vec![ring],
            },
        )
        .expect("Sol Ring is a legal target");
    pass_until(&mut engine, stack_is_empty);

    assert!(
        in_graveyard(&engine, p1, quiet_artifact()).is_none(),
        "Rest in Peace exiled the artifact instead of putting it into a graveyard"
    );
    assert!(
        on_battlefield(&engine, p1, quiet_artifact()).is_none(),
        "the artifact left the battlefield"
    );
    assert_eq!(
        engine.state().players[1].life,
        20,
        "exiled instead of put into a graveyard -> 0 damage"
    );
}

/// CR 608.2b (report 01a230f6): if the opponent sacrifices the targeted
/// artifact in response (e.g. to Sage of Lat-Nam), Tuktuk Scrapper's trigger
/// has no legal targets and fails to resolve, dealing 0 damage.
#[test]
fn tuktuk_scrapper_sacrificed_target_fizzles_and_deals_no_damage() {
    let p0 = PlayerId::new(0);
    let p1 = PlayerId::new(1);
    let sage_of_lat_nam = card_index("f34be3cc-ff47-4415-a6a8-ed142891dc0c");
    let mut engine = Duel::new(SEED, mountain())
        .battlefield(0, &[mountain(), mountain(), mountain(), mountain()])
        .hand(0, &[tuktuk_scrapper()])
        .battlefield(1, &[sage_of_lat_nam, quiet_artifact()])
        .life(0, 20)
        .life(1, 20)
        .start();
    keep_mulligans(&mut engine);
    // Walk past p1's turn so Sage of Lat-Nam loses summoning sickness.
    assert!(walk_to_own_main(&mut engine, p1), "p1's first main");
    assert!(walk_to_own_main(&mut engine, p0), "p0's main");

    let ring = on_battlefield(&engine, p1, quiet_artifact()).expect("Sol Ring");
    let sage = on_battlefield(&engine, p1, sage_of_lat_nam).expect("Sage of Lat-Nam");
    cast_from_hand(&mut engine, p0, tuktuk_scrapper());
    pass_until(&mut engine, |e| {
        matches!(e.pending(), Pending::ChooseTargets { .. })
    });
    engine
        .apply(
            p0,
            PlayerAction::ChooseObjects {
                objects: vec![ring],
            },
        )
        .expect("Sol Ring is a legal target");

    // Pass priority from p0 so p1 can sacrifice Sol Ring to Sage of Lat-Nam in response.
    engine.apply(p0, PlayerAction::PassPriority).unwrap();
    let Pending::Priority { player, legal } = engine.pending().clone() else {
        panic!("expected p1 priority, got {:?}", engine.pending());
    };
    assert_eq!(player, p1);
    let (source, ability_index) = legal
        .abilities
        .iter()
        .copied()
        .find(|(src, _)| *src == sage)
        .expect("Sage of Lat-Nam ability is offered to p1");
    engine
        .apply(
            p1,
            PlayerAction::ActivateAbility {
                source,
                ability_index,
            },
        )
        .unwrap();
    if matches!(
        engine.pending(),
        Pending::ChooseTargets { .. } | Pending::ChooseCards { .. }
    ) {
        engine
            .apply(
                p1,
                PlayerAction::ChooseObjects {
                    objects: vec![ring],
                },
            )
            .unwrap();
    }
    pass_until(&mut engine, stack_is_empty);

    assert!(
        in_graveyard(&engine, p1, quiet_artifact()).is_some(),
        "Sol Ring was sacrificed to Sage of Lat-Nam"
    );
    assert_eq!(
        engine.state().players[1].life,
        20,
        "trigger fizzled under CR 608.2b -> 0 damage"
    );
}

/// CR 608.2h: when destroying a stolen artifact (owned by p0, controlled by p1
/// via Steal Artifact), the damage hits the artifact's last known controller on
/// the battlefield (p1), not the owner whose graveyard it entered (p0).
#[test]
fn tuktuk_scrapper_destroying_a_stolen_artifact_damages_controller_not_owner() {
    let p0 = PlayerId::new(0);
    let p1 = PlayerId::new(1);
    let steal_artifact = card_index("cd8ae9f2-edac-473a-8846-c08219e617c3");
    let mut engine = Duel::new(SEED, mountain())
        .battlefield(
            0,
            &[
                mountain(),
                mountain(),
                mountain(),
                mountain(),
                quiet_artifact(),
            ],
        )
        .hand(0, &[tuktuk_scrapper()])
        .battlefield(1, &[island(), island(), island(), island()])
        .hand(1, &[steal_artifact])
        .life(0, 20)
        .life(1, 20)
        .start();
    keep_mulligans(&mut engine);

    let ring = on_battlefield(&engine, p0, quiet_artifact()).expect("p0's Sol Ring");
    assert!(walk_to_own_main(&mut engine, p1), "p1 reaches its own main");
    cast_from_hand(&mut engine, p1, steal_artifact);
    engine
        .apply(
            p1,
            PlayerAction::ChooseTargets {
                objects: vec![ring],
                players: vec![],
            },
        )
        .expect("Steal Artifact targets p0's Sol Ring");
    pass_until(&mut engine, stack_is_empty);
    assert_eq!(
        engine.state().object(ring).map(|o| (o.owner, o.controller)),
        Some((p0, p1)),
        "Sol Ring is owned by p0 and controlled by p1"
    );

    assert!(walk_to_own_main(&mut engine, p0), "p0 reaches its own main");
    cast_from_hand(&mut engine, p0, tuktuk_scrapper());
    pass_until(&mut engine, |e| {
        matches!(e.pending(), Pending::ChooseTargets { .. })
    });
    engine
        .apply(
            p0,
            PlayerAction::ChooseObjects {
                objects: vec![ring],
            },
        )
        .expect("stolen Sol Ring is a legal target");
    pass_until(&mut engine, stack_is_empty);

    assert!(
        in_graveyard(&engine, p0, quiet_artifact()).is_some(),
        "destroyed artifact moved to its owner's (p0's) graveyard"
    );
    assert_eq!(
        engine.state().players[1].life,
        19,
        "damage goes to the artifact's last controller on the battlefield (p1)"
    );
    assert_eq!(
        engine.state().players[0].life,
        20,
        "owner (p0) takes no damage"
    );
}
