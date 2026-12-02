//! `Into the Roil` — `{1}{U}` instant.

#[allow(clippy::wildcard_imports)]
use super::*;

fn into_the_roil() -> CardIndex {
    card_index("c2898bbd-82a4-4d26-b6ee-169b0ebe71b4")
}

fn answer_kicker(engine: &mut Engine<RegistryLookup>, seat: PlayerId, kick: bool) {
    match engine.pending().clone() {
        Pending::YesNo {
            prompt: YesNoPrompt::Kicker,
            ..
        } => {
            engine.apply(seat, PlayerAction::YesNo(kick)).unwrap();
        }
        Pending::ChooseCastMode { options, .. } => {
            let kind = if kick {
                CastModeKind::Kicked
            } else {
                CastModeKind::Normal
            };
            let idx = options.iter().position(|o| o.kind == kind).unwrap();
            engine.apply(seat, PlayerAction::ChooseMode(idx)).unwrap();
        }
        _ => assert!(!kick, "expected kicker prompt when kickable"),
    }
}

/// Oracle: "Kicker {1}{U}
/// Return target nonland permanent to its owner's hand. If this spell was kicked,
/// draw a card."
#[test]
fn into_the_roil_bounces_nonland_permanent_and_draws_only_when_kicked() {
    let (p0, p1) = (PlayerId::new(0), PlayerId::new(1));
    let mut engine = Duel::new(SEED, island())
        .hand(0, &[into_the_roil()])
        .battlefield(0, &[island(), island()])
        .battlefield(1, &[index::GRIZZLY_BEARS, plains()])
        .start();
    keep_mulligans(&mut engine);
    reach_main_phase(&mut engine, p0);

    let bears = on_battlefield(&engine, p1, index::GRIZZLY_BEARS).unwrap();
    let land = on_battlefield(&engine, p1, plains()).unwrap();
    let lib_before = library_size(&engine, p0);

    // Unkicked: bounces Grizzly Bears (excludes Plains), draws 0 cards.
    cast_from_hand(&mut engine, p0, into_the_roil());
    answer_kicker(&mut engine, p0, false);
    let options = aim_at(&mut engine, p0, bears);
    assert!(options.contains(&bears));
    assert!(!options.contains(&land), "lands cannot be targeted");
    pass_until(&mut engine, stack_is_empty);

    assert_eq!(partials_w1b_kit::zone_of(&engine, bears), Zone::Hand);
    assert_eq!(library_size(&engine, p0), lib_before);

    // Kicked ({1}{U} + {1}{U} = 4 mana): bounces Sol Ring AND draws 1 card.
    let mut engine2 = Duel::new(SEED, island())
        .hand(0, &[into_the_roil()])
        .battlefield(0, &[island(), island(), island(), island()])
        .battlefield(1, &[sol_ring()])
        .start();
    keep_mulligans(&mut engine2);
    reach_main_phase(&mut engine2, p0);

    let ring = on_battlefield(&engine2, p1, sol_ring()).unwrap();
    let lib2_before = library_size(&engine2, p0);
    let hand2_before = engine2.state().zones.list(ZoneLocation::Hand(p0)).len();

    cast_from_hand(&mut engine2, p0, into_the_roil());
    answer_kicker(&mut engine2, p0, true);
    aim_at(&mut engine2, p0, ring);
    pass_until(&mut engine2, stack_is_empty);

    assert_eq!(partials_w1b_kit::zone_of(&engine2, ring), Zone::Hand);
    assert_eq!(library_size(&engine2, p0), lib2_before - 1);
    assert_eq!(
        engine2.state().zones.list(ZoneLocation::Hand(p0)).len(),
        hand2_before
    );
}
