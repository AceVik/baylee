//! Behavioral test for `cards/enchantments/auras/mv_3/pentarch_ward.rs`.

#[allow(clippy::wildcard_imports)]
use super::*;

fn pentarch_ward() -> CardIndex {
    card_index("70d39ca3-1bbd-47ec-8723-2abe35b6dc51")
}

fn cast_ward_naming_color(
    engine: &mut Engine<RegistryLookup>,
    seat: PlayerId,
    host: ObjectId,
    color: ManaColor,
) {
    cast_with_floating(engine, seat, pentarch_ward());
    engine
        .apply(
            seat,
            PlayerAction::ChooseTargets {
                objects: vec![host],
                players: vec![],
            },
        )
        .unwrap();
    pass_until(engine, |e| {
        matches!(e.pending(), Pending::ChooseColor { .. })
    });
    engine
        .apply(seat, PlayerAction::ChooseColor(color))
        .unwrap();
    pass_until(engine, stack_is_empty);
}

#[test]
fn pentarch_ward_draws_and_grants_protection_without_detaching_itself() {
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
                plains(),
                grizzly_bears(),
                llanowar_elves(),
            ],
        )
        .hand(0, &[pentarch_ward(), pentarch_ward()])
        .battlefield(1, &[mountain(), gray_ogre(), serra_angel()])
        .hand(1, &[shock()])
        .start();
    keep_mulligans(&mut engine);
    reach_main_phase(&mut engine, p0);

    let bears = on_battlefield(&engine, p0, grizzly_bears()).unwrap();
    let elves = on_battlefield(&engine, p0, llanowar_elves()).unwrap();
    let lands = all_on_battlefield(&engine, p0, plains());
    for land in &lands[..3] {
        engine
            .apply(p0, PlayerAction::ActivateManaAbility { source: *land })
            .unwrap();
    }
    cast_ward_naming_color(&mut engine, p0, bears, ManaColor::White);
    assert_eq!(all_on_battlefield(&engine, p0, pentarch_ward()).len(), 1);
    assert_eq!(hand_count(&engine, p0), 2, "drew 1 card off ETB");

    for land in &lands[3..6] {
        engine
            .apply(p0, PlayerAction::ActivateManaAbility { source: *land })
            .unwrap();
    }
    cast_ward_naming_color(&mut engine, p0, elves, ManaColor::Red);
    assert_eq!(all_on_battlefield(&engine, p0, pentarch_ward()).len(), 2);

    let opp_angel = on_battlefield(&engine, p1, serra_angel()).unwrap();
    let opp_ogre = on_battlefield(&engine, p1, gray_ogre()).unwrap();
    pass_until(
        &mut engine,
        |e| matches!(e.pending(), Pending::ChooseAttackers { player, .. } if *player == p0),
    );
    engine
        .apply(
            p0,
            PlayerAction::DeclareAttackers {
                attackers: vec![(bears, Defender::Player(p1)), (elves, Defender::Player(p1))],
            },
        )
        .unwrap();
    pass_until(&mut engine, |e| {
        matches!(e.pending(), Pending::ChooseBlockers { .. })
    });
    assert!(
        engine
            .apply(
                p1,
                PlayerAction::DeclareBlockers {
                    blockers: vec![(opp_angel, bears)],
                },
            )
            .is_err()
    );
    assert!(
        engine
            .apply(
                p1,
                PlayerAction::DeclareBlockers {
                    blockers: vec![(opp_ogre, elves)],
                },
            )
            .is_err()
    );

    pass_until(
        &mut engine,
        |e| matches!(e.pending(), Pending::Priority { player, .. } if *player == p1),
    );
    cast_from_hand(&mut engine, p1, shock());
    let Pending::ChooseTargets { options, .. } = engine.pending().clone() else {
        panic!("expected Shock target prompt");
    };
    assert!(
        !options.contains(&elves),
        "protection from red prevents Shock targeting Elves"
    );
}
