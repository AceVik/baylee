//! `Violent Outburst` — `{1}{R}{G}` instant.

#[allow(clippy::wildcard_imports)]
use super::*;

fn violent_outburst() -> CardIndex {
    card_index("c0f69063-9079-4e7a-98dc-c29da8171d33")
}

/// Oracle: "Cascade (When you cast this spell, exile cards from the top of your library
/// until you exile a nonland card that costs less. You may cast it without paying its
/// mana cost. Put the exiled cards on the bottom in a random order.)
/// Creatures you control get +1/+0 until end of turn."
#[test]
fn violent_outburst_cascades_before_resolving_so_cascaded_creature_also_gets_pump() {
    let (p0, p1) = (PlayerId::new(0), PlayerId::new(1));
    let mut engine = Duel::new(SEED, forest())
        .hand(
            0,
            &[
                violent_outburst(),
                index::DIVINATION,
                forest(),
                index::GRIZZLY_BEARS,
                mountain(),
            ],
        )
        .battlefield(0, &[mountain(), forest(), forest(), index::ELITE_VANGUARD])
        .battlefield(1, &[index::HILL_GIANT])
        .start();
    keep_mulligans(&mut engine);
    reach_main_phase(&mut engine, p0);

    // Top of library: Divination (MV 3 == 3, skipped!), Forest (land, skipped!),
    // Grizzly Bears (MV 2 < 3, cascade hit!).
    partials_w1b_kit::replace_library(
        &mut engine,
        p0,
        &[
            index::DIVINATION,
            forest(),
            index::GRIZZLY_BEARS,
            mountain(),
        ],
    );
    let vanguard = on_battlefield(&engine, p0, index::ELITE_VANGUARD).unwrap();
    let giant = on_battlefield(&engine, p1, index::HILL_GIANT).unwrap();

    cast_from_hand(&mut engine, p0, violent_outburst());
    pass_until(&mut engine, |e| {
        matches!(
            e.pending(),
            Pending::YesNo {
                prompt: YesNoPrompt::CastWithoutPaying { .. },
                ..
            }
        )
    });
    let Pending::YesNo {
        prompt: YesNoPrompt::CastWithoutPaying { card: hit },
        ..
    } = engine.pending().clone()
    else {
        unreachable!();
    };
    assert_eq!(
        engine.state().object(hit).unwrap().card.unwrap().index,
        index::GRIZZLY_BEARS,
        "cascade bypassed equal-MV Divination (MV 3) and land to hit MV 2 Grizzly Bears"
    );
    engine.apply(p0, PlayerAction::YesNo(true)).unwrap();
    pass_until(&mut engine, stack_is_empty);

    let bears =
        on_battlefield(&engine, p0, index::GRIZZLY_BEARS).expect("cascaded onto battlefield");
    // Cascaded creature resolved before Violent Outburst resolved, so BOTH receive +1/+0!
    assert_eq!(pt(&engine, vanguard), (3, 1));
    assert_eq!(pt(&engine, bears), (3, 2));
    assert_eq!(pt(&engine, giant), (3, 3), "opponent's creature unaffected");
    assert_eq!(library_size(&engine, p0), 3);

    reach_their_main_phase(&mut engine, p1);
    assert_eq!(pt(&engine, vanguard), (2, 1));
    assert_eq!(pt(&engine, bears), (2, 2));
}
