//! `crates/cards/sets/2006/src/gpt/gruul_guildmage.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;
use baylee_core::generated::index;

fn gruul_guildmage() -> CardIndex {
    card_index("75645b1f-0e12-4a05-b47f-0d2e2616c3ca")
}

/// Gruul Guildmage ({R/G}{R/G} 2/2 Human Shaman):
/// "{3}{R}, Sacrifice a land: This creature deals 2 damage to target player or
/// planeswalker."
/// "{3}{G}: Target creature gets +2/+2 until end of turn."
#[test]
fn gruul_guildmage_casts_with_hybrid_pumps_creature_and_sacs_land_to_burn() {
    let mut e = lk::game(
        SEED,
        &[index::GRIZZLY_BEARS, mountain()],
        &[index::OKO_THIEF_OF_CROWNS],
        &[gruul_guildmage()],
        &[],
    );
    let bears = lk::obj(&e, lk::P0, index::GRIZZLY_BEARS);
    let land = lk::obj(&e, lk::P0, mountain());
    let oko = lk::obj(&e, lk::P1, index::OKO_THIEF_OF_CROWNS);

    // Hybrid {R/G}{R/G} paid with {R}{R}.
    lk::float(&mut e, lk::P0, &[(ManaColor::Red, 2)]);
    lk::cast_at(&mut e, lk::P0, gruul_guildmage(), &[], &[]);

    // Ability 0: {3}{G} pumps target Grizzly Bears +2/+2 until EOT (4/4).
    lk::float(
        &mut e,
        lk::P0,
        &[(ManaColor::Green, 1), (ManaColor::Colorless, 3)],
    );
    lk::use_ability(&mut e, lk::P0, gruul_guildmage(), 0, &[bears], &[]);
    assert_eq!(pt(&e, bears), (4, 4));

    // Ability 1: {3}{R}, Sacrifice a land -> deals 2 damage to target player or planeswalker.
    lk::float(
        &mut e,
        lk::P0,
        &[(ManaColor::Red, 1), (ManaColor::Colorless, 3)],
    );
    activate(&mut e, lk::P0, gruul_guildmage(), 1);
    let Pending::ChooseTargets {
        options,
        player_options,
        ..
    } = e.pending().clone()
    else {
        unreachable!()
    };
    assert!(options.contains(&oko));
    assert!(player_options.contains(&lk::P1));
    lk::aim(&mut e, &[], &[lk::P1]);

    let Pending::ChooseCards { options, .. } = e.pending().clone() else {
        unreachable!()
    };
    assert_eq!(options, vec![land]);
    e.apply(
        lk::P0,
        PlayerAction::ChooseObjects {
            objects: vec![land],
        },
    )
    .unwrap();
    lk::settle(&mut e);

    assert_eq!(lk::zone_of(&e, land), Zone::Graveyard);
    assert_eq!(lk::life(&e, lk::P1), 18);

    reach_their_main_phase(&mut e, lk::P1);
    assert_eq!(pt(&e, bears), (2, 2));
}
