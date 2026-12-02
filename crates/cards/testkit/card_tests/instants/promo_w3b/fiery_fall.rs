//! `Fiery Fall` — `{5}{R}` instant.

#[allow(clippy::wildcard_imports)]
use super::*;

fn fiery_fall() -> CardIndex {
    card_index("f014b1a1-20ef-475c-bf83-f1a82e68ab97")
}

/// Oracle: "Fiery Fall deals 5 damage to target creature.
/// Basic landcycling {1}{R} ({1}{R}, Discard this card: Search your library for
/// a basic land card, reveal it, put it into your hand, then shuffle.)"
#[test]
fn fiery_fall_deals_five_damage_to_target_creature() {
    let (p0, p1) = (PlayerId::new(0), PlayerId::new(1));
    let mut engine = Duel::new(SEED, mountain())
        .hand(0, &[fiery_fall()])
        .battlefield(
            0,
            &[
                mountain(),
                mountain(),
                mountain(),
                mountain(),
                mountain(),
                mountain(),
            ],
        )
        .battlefield(1, &[index::CRAW_WURM])
        .start();
    keep_mulligans(&mut engine);
    reach_main_phase(&mut engine, p0);

    let wurm = on_battlefield(&engine, p1, index::CRAW_WURM).unwrap();
    cast_from_hand(&mut engine, p0, fiery_fall());
    aim_at(&mut engine, p0, wurm);
    pass_until(&mut engine, stack_is_empty);

    assert_eq!(
        partials_w1b_kit::zone_of(&engine, wurm),
        Zone::Graveyard,
        "5 damage kills 6/4 Craw Wurm"
    );
}

#[test]
fn fiery_fall_basic_landcycling_finds_only_basic_lands_from_hand() {
    let p0 = PlayerId::new(0);
    let mut engine = Duel::new(SEED, mountain())
        .hand(0, &[fiery_fall(), badlands(), forest(), mountain()])
        .battlefield(0, &[mountain(), mountain()])
        .start();
    keep_mulligans(&mut engine);
    reach_main_phase(&mut engine, p0);

    let lib =
        partials_w1b_kit::replace_library(&mut engine, p0, &[badlands(), forest(), mountain()]);
    let bad = lib[0];
    let basic_f = lib[1];

    tap_all_mana(&mut engine, p0);
    let card_in_hand = in_hand(&engine, p0, fiery_fall()).unwrap();
    let ab = partials_w1b_kit::offered(&engine, card_in_hand)[0];
    partials_w1b_kit::activate_object(&mut engine, p0, card_in_hand, ab);
    assert_eq!(
        partials_w1b_kit::zone_of(&engine, card_in_hand),
        Zone::Graveyard
    );

    pass_until(&mut engine, |e| {
        matches!(
            e.pending(),
            Pending::ChooseCards {
                prompt: ChoicePrompt::SearchLibrary,
                ..
            }
        )
    });
    let Pending::ChooseCards { options, .. } = engine.pending().clone() else {
        panic!("expected library search prompt");
    };
    assert!(
        !options.contains(&bad),
        "nonbasic Badlands must be excluded"
    );
    assert!(options.contains(&basic_f), "basic Forest must be offered");
    engine
        .apply(
            p0,
            PlayerAction::ChooseObjects {
                objects: vec![basic_f],
            },
        )
        .unwrap();
    pass_until(&mut engine, stack_is_empty);

    assert_eq!(partials_w1b_kit::zone_of(&engine, basic_f), Zone::Hand);
}
