//! `Dramatic Entrance` — `{3}{G}{G}` instant.

#[allow(clippy::wildcard_imports)]
use super::*;

fn dramatic_entrance() -> CardIndex {
    card_index("dda8bf18-9396-45e6-829c-8691f49f7290")
}

/// Oracle: "You may put a green creature card from your hand onto the battlefield."
#[test]
fn dramatic_entrance_offers_only_green_creatures_and_is_optional() {
    let p0 = PlayerId::new(0);
    let mut engine = Duel::new(SEED, forest())
        .hand(
            0,
            &[
                dramatic_entrance(),
                index::CRAW_WURM,
                index::HILL_GIANT,
                dramatic_entrance(),
            ],
        )
        .battlefield(
            0,
            &[
                forest(),
                forest(),
                forest(),
                forest(),
                forest(),
                forest(),
                forest(),
                forest(),
                forest(),
                forest(),
            ],
        )
        .start();
    keep_mulligans(&mut engine);
    reach_main_phase(&mut engine, p0);

    let wurm = in_hand(&engine, p0, index::CRAW_WURM).unwrap();
    let giant = in_hand(&engine, p0, index::HILL_GIANT).unwrap();

    // First cast: decline putting Craw Wurm onto the battlefield (optional).
    cast_from_hand(&mut engine, p0, dramatic_entrance());
    pass_until(&mut engine, |e| {
        matches!(e.pending(), Pending::ChooseCards { .. })
    });
    let Pending::ChooseCards {
        min, max, options, ..
    } = engine.pending().clone()
    else {
        panic!("expected hand selection prompt");
    };
    assert_eq!((min, max), (0, 1));
    assert!(options.contains(&wurm));
    assert!(
        !options.contains(&giant),
        "non-green Hill Giant is excluded from green creature selection"
    );
    engine
        .apply(p0, PlayerAction::ChooseObjects { objects: vec![] })
        .unwrap();
    pass_until(&mut engine, stack_is_empty);
    assert_eq!(partials_w1b_kit::zone_of(&engine, wurm), Zone::Hand);

    // Second cast: choose Craw Wurm and verify it enters untapped without paying its mana cost.
    cast_from_hand(&mut engine, p0, dramatic_entrance());
    pass_until(&mut engine, |e| {
        matches!(e.pending(), Pending::ChooseCards { .. })
    });
    engine
        .apply(
            p0,
            PlayerAction::ChooseObjects {
                objects: vec![wurm],
            },
        )
        .unwrap();
    pass_until(&mut engine, stack_is_empty);

    assert_eq!(partials_w1b_kit::zone_of(&engine, wurm), Zone::Battlefield);
    assert!(!is_tapped(&engine, wurm));
    assert_eq!(pt(&engine, wurm), (6, 4));
    assert_eq!(partials_w1b_kit::zone_of(&engine, giant), Zone::Hand);
}
