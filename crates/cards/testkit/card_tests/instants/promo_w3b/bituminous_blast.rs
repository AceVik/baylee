//! `Bituminous Blast` — `{3}{B}{R}` instant.

#[allow(clippy::wildcard_imports)]
use super::*;

fn bituminous_blast() -> CardIndex {
    card_index("d291d8f7-bb67-470c-8794-cd553c91e5cc")
}

/// Oracle: "Cascade (When you cast this spell, exile cards from the top of your library
/// until you exile a nonland card that costs less. You may cast it without paying its
/// mana cost. Put the exiled cards on the bottom in a random order.)
/// Bituminous Blast deals 4 damage to target creature."
#[test]
fn bituminous_blast_cascades_skips_costlier_nonland_and_deals_four_damage() {
    let (p0, p1) = (PlayerId::new(0), PlayerId::new(1));
    let mut engine = Duel::new(SEED, mountain())
        .hand(
            0,
            &[
                bituminous_blast(),
                index::CRAW_WURM,
                mountain(),
                index::GRIZZLY_BEARS,
                swamp(),
            ],
        )
        .battlefield(
            0,
            &[mountain(), mountain(), mountain(), swamp(), mountain()],
        )
        .battlefield(1, &[index::CRAW_WURM, index::HILL_GIANT])
        .start();
    keep_mulligans(&mut engine);
    reach_main_phase(&mut engine, p0);

    // Top of library: Craw Wurm (MV 6 >= 5, skipped), Mountain (land, skipped),
    // Grizzly Bears (MV 2 < 5, cascade hit).
    partials_w1b_kit::replace_library(
        &mut engine,
        p0,
        &[index::CRAW_WURM, mountain(), index::GRIZZLY_BEARS, swamp()],
    );
    let wurm = on_battlefield(&engine, p1, index::CRAW_WURM).unwrap();
    let giant = on_battlefield(&engine, p1, index::HILL_GIANT).unwrap();

    cast_from_hand(&mut engine, p0, bituminous_blast());
    aim_at(&mut engine, p0, giant);

    // Cascade trigger resolves before Bituminous Blast and offers Grizzly Bears.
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
        "cascade bypassed MV 6 Craw Wurm and Mountain to hit MV 2 Grizzly Bears"
    );
    engine.apply(p0, PlayerAction::YesNo(true)).unwrap();

    pass_until(&mut engine, stack_is_empty);

    assert!(
        on_battlefield(&engine, p0, index::GRIZZLY_BEARS).is_some(),
        "cascaded Grizzly Bears resolved onto the battlefield"
    );
    assert_eq!(
        partials_w1b_kit::zone_of(&engine, giant),
        Zone::Graveyard,
        "4 damage destroyed 3/3 Hill Giant"
    );
    assert_eq!(partials_w1b_kit::zone_of(&engine, wurm), Zone::Battlefield);
    // 4 cards initially minus 1 cast spell = 3 cards remaining (exiled skipped cards went to bottom).
    assert_eq!(library_size(&engine, p0), 3);
}
