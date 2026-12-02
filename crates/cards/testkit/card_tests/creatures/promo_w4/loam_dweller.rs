//! `cards/creatures/promo_w4/loam_dweller.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;
use baylee_core::generated::index;

fn loam_dweller() -> CardIndex {
    card_index("a61f7653-4c55-472f-b37c-617b94d0fecd")
}

/// Loam Dweller ({1}{G} 2/2 Spirit):
/// "Whenever you cast a Spirit or Arcane spell, you may put a land card from
/// your hand onto the battlefield tapped."
#[test]
fn loam_dweller_puts_land_from_hand_onto_battlefield_tapped_on_spirit_or_arcane() {
    let mut e = lk::game(
        SEED,
        &[loam_dweller()],
        &[],
        &[
            grizzly_bears(),
            index::MURMURING_PHANTASM,
            index::UNCHECKED_GROWTH,
            forest(),
            swamp(),
        ],
        &[],
    );
    let dweller = lk::obj(&e, lk::P0, loam_dweller());
    let my_forest = in_hand(&e, lk::P0, forest()).unwrap();
    let my_swamp = in_hand(&e, lk::P0, swamp()).unwrap();
    assert_eq!(pt(&e, dweller), (2, 2));

    // Non-Spirit, non-Arcane spell (Grizzly Bears) does not trigger.
    lk::float(
        &mut e,
        lk::P0,
        &[(ManaColor::Colorless, 1), (ManaColor::Green, 1)],
    );
    cast_with_floating(&mut e, lk::P0, grizzly_bears());
    lk::settle(&mut e);
    assert_eq!(lk::zone_of(&e, my_forest), Zone::Hand);

    // Spirit spell triggers Loam Dweller -> accept and put Forest onto battlefield tapped.
    lk::float(
        &mut e,
        lk::P0,
        &[(ManaColor::Colorless, 1), (ManaColor::Blue, 1)],
    );
    cast_with_floating(&mut e, lk::P0, index::MURMURING_PHANTASM);
    pass_until(&mut e, |e| matches!(e.pending(), Pending::YesNo { .. }));
    lk::yes_no(&mut e, true);
    let Pending::ChooseCards {
        player, options, ..
    } = e.pending().clone()
    else {
        panic!("expected land choice from hand, got {:?}", e.pending());
    };
    assert!(options.contains(&my_forest));
    e.apply(
        player,
        PlayerAction::ChooseObjects {
            objects: vec![my_forest],
        },
    )
    .unwrap();
    lk::settle(&mut e);

    assert_eq!(lk::zone_of(&e, my_forest), Zone::Battlefield);
    assert!(lk::tapped(&e, my_forest), "land enters tapped");

    // Arcane spell also triggers -> decline puts Swamp nowhere.
    lk::float(
        &mut e,
        lk::P0,
        &[(ManaColor::Colorless, 2), (ManaColor::Green, 1)],
    );
    cast_with_floating(&mut e, lk::P0, index::UNCHECKED_GROWTH);
    lk::aim(&mut e, &[dweller], &[]);
    pass_until(&mut e, |e| matches!(e.pending(), Pending::YesNo { .. }));
    lk::yes_no(&mut e, false);
    lk::settle(&mut e);
    assert_eq!(lk::zone_of(&e, my_swamp), Zone::Hand);
}
