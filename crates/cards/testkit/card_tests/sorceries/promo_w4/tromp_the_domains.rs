//! `cards/sorceries/promo_w4/tromp_the_domains.rs`, played.

#[allow(clippy::wildcard_imports)] // the parent's vocabulary and helpers
use super::*;
use baylee_core::generated::index;

// oracle_id = "5b5dece6-b1e0-4844-bbf9-3b44008ffa70"
fn tromp_the_domains() -> CardIndex {
    card_index("5b5dece6-b1e0-4844-bbf9-3b44008ffa70")
}

/// `Tromp the Domains` (`{5}{G}`, Domain): gives creatures you control trample
/// and `+1/+1` for each distinct basic land type among lands you control until
/// end of turn, ignoring duplicate basic types and opponent's lands.
#[test]
fn tromp_the_domains_scales_with_distinct_controlled_basic_land_types() {
    let p0 = PlayerId::new(0);
    let p1 = PlayerId::new(1);
    let mut engine = Duel::new(SEED, forest())
        .battlefield(
            0,
            &[
                forest(),
                forest(),
                forest(),
                plains(),
                island(),
                mountain(),
                index::GRIZZLY_BEARS,
            ],
        )
        .battlefield(1, &[swamp(), index::GRIZZLY_BEARS])
        .hand(0, &[tromp_the_domains()])
        .start();
    keep_mulligans(&mut engine);
    reach_main_phase(&mut engine, p0);

    let my_bears = on_battlefield(&engine, p0, index::GRIZZLY_BEARS).unwrap();
    let their_bears = on_battlefield(&engine, p1, index::GRIZZLY_BEARS).unwrap();

    cast_from_hand(&mut engine, p0, tromp_the_domains());
    pass_until(&mut engine, stack_is_empty);

    // 4 distinct basic land types controlled by P0 (Forest, Plains, Island, Mountain).
    assert_eq!(
        pt(&engine, my_bears),
        (6, 6),
        "2/2 + 4/4 for 4 distinct controlled basic land types (ignoring P1's Swamp)"
    );
    assert!(keywords(&engine, my_bears).contains(KeywordSet::TRAMPLE));
    assert_eq!(pt(&engine, their_bears), (2, 2));
    assert!(!keywords(&engine, their_bears).contains(KeywordSet::TRAMPLE));

    reach_their_main_phase(&mut engine, p1);
    assert_eq!(pt(&engine, my_bears), (2, 2));
    assert!(!keywords(&engine, my_bears).contains(KeywordSet::TRAMPLE));
}
