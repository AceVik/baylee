//! `cards/creatures/mv_5/hakim_loreweaver.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;
use baylee_core::generated::index::{GRIZZLY_BEARS, HOLY_STRENGTH};
use baylee_core::preset::HouseRules;
use baylee_engine::turn::Step;

const P0: PlayerId = PlayerId::new(0);
const P1: PlayerId = PlayerId::new(1);

fn hakim_loreweaver() -> CardIndex {
    card_index("43e99cba-a6e3-4abc-a92b-aaf5839c72d2")
}

/// Hakim, Loreweaver (43e99cba-a6e3-4abc-a92b-aaf5839c72d2) — {3}{U}{U} 2/4:
/// "Flying. {U}{U}: Return target Aura card from your graveyard to the
/// battlefield attached to Hakim. Activate only during your upkeep and only if
/// Hakim isn't enchanted. {U}{U}, {T}: Destroy all Auras attached to Hakim."
///
/// Below rules revision 6 the first ability is left off, so the destroy ability
/// is ability 0. "All Auras attached to Hakim" is Hakim's own: an Aura on
/// another creature stays.
#[test]
fn hakim_loreweaver_destroys_only_the_auras_attached_to_it() {
    let mut engine = Duel::new(SEED, island())
        .house_rules(HouseRules {
            rules_revision: 5,
            ..HouseRules::default()
        })
        .battlefield(
            0,
            &[hakim_loreweaver(), plains(), plains(), island(), island()],
        )
        .battlefield(1, &[GRIZZLY_BEARS])
        .hand(0, &[HOLY_STRENGTH, HOLY_STRENGTH])
        .start();
    keep_mulligans(&mut engine);
    reach_main_phase(&mut engine, P0);

    let hakim = on_battlefield(&engine, P0, hakim_loreweaver()).unwrap();
    let bears = on_battlefield(&engine, P1, GRIZZLY_BEARS).unwrap();

    tap_all_mana(&mut engine, P0);
    cast_with_floating(&mut engine, P0, HOLY_STRENGTH);
    aim_at(&mut engine, P0, hakim);
    pass_until(&mut engine, stack_is_empty);
    cast_with_floating(&mut engine, P0, HOLY_STRENGTH);
    aim_at(&mut engine, P0, bears);
    pass_until(&mut engine, stack_is_empty);

    assert_eq!(pt(&engine, hakim), (3, 6));
    assert_eq!(pt(&engine, bears), (3, 4));
    assert!(
        !ability_offered(&engine, hakim, 1),
        "the graveyard-return ability is left off, so there is no second ability"
    );

    activate(&mut engine, P0, hakim_loreweaver(), 0);
    pass_until(&mut engine, stack_is_empty);

    assert_eq!(pt(&engine, hakim), (2, 4), "Hakim's Aura is destroyed");
    assert_eq!(
        pt(&engine, bears),
        (3, 4),
        "an Aura attached to another creature stays"
    );
}

/// "{U}{U}: Return target Aura card from your graveyard to the battlefield
/// attached to Hakim. Activate only during your upkeep and only if Hakim isn't
/// enchanted." The Aura comes back on Hakim and not on the Bears; enchanted, he
/// cannot do it again, and in the main phase he cannot do it at all.
#[test]
fn hakim_loreweaver_takes_an_aura_from_the_graveyard_in_your_upkeep() {
    let mut e = lk::game_now(
        SEED,
        &[hakim_loreweaver(), GRIZZLY_BEARS],
        &[],
        &[HOLY_STRENGTH, HOLY_STRENGTH, GRIZZLY_BEARS],
        &[],
    );
    let auras = [HOLY_STRENGTH; 2].map(|card| lk::into_graveyard(&mut e, P0, card));
    let creature = lk::into_graveyard(&mut e, P0, GRIZZLY_BEARS);
    let hakim = lk::obj(&e, P0, hakim_loreweaver());
    let blue = [(ManaColor::Blue, 4)];
    lk::float(&mut e, P0, &blue);
    assert!(
        !lk::offered(&e, hakim_loreweaver(), P0, 0),
        "not in the main phase"
    );

    for (seat, may) in [(P1, false), (P0, true)] {
        pass_until(&mut e, |e| {
            e.state().turn.active == seat
                && e.state().turn.step == Step::Upkeep
                && matches!(e.pending(), Pending::Priority { player, .. } if *player == P0)
        });
        lk::float(&mut e, P0, &blue);
        assert_eq!(lk::offered(&e, hakim_loreweaver(), P0, 0), may, "{seat:?}");
    }
    activate(&mut e, P0, hakim_loreweaver(), 0);
    let Pending::ChooseTargets { options, .. } = e.pending().clone() else {
        panic!("an Aura card is asked for, got {:?}", e.pending());
    };
    assert!(auras.iter().all(|aura| options.contains(aura)));
    assert!(!options.contains(&creature), "an Aura card");
    lk::aim(&mut e, &[auras[0]], &[]);
    lk::settle(&mut e);
    assert_eq!(lk::zone_of(&e, auras[0]), Zone::Battlefield);
    assert_eq!(pt(&e, hakim), (3, 6), "attached to Hakim");
    assert!(
        !lk::offered(&e, hakim_loreweaver(), P0, 0),
        "he is enchanted"
    );
}

/// At the current revision the destruction is the second ability, as printed.
#[test]
fn hakim_loreweaver_sheds_his_auras_at_the_current_revision() {
    let mut e = lk::game_now(
        SEED,
        &[hakim_loreweaver(), GRIZZLY_BEARS],
        &[],
        &[HOLY_STRENGTH, HOLY_STRENGTH],
        &[],
    );
    let hakim = lk::obj(&e, P0, hakim_loreweaver());
    let bears = lk::obj(&e, P0, GRIZZLY_BEARS);
    for host in [hakim, bears] {
        lk::float(&mut e, P0, &[(ManaColor::White, 1)]);
        lk::cast_at(&mut e, P0, HOLY_STRENGTH, &[host], &[]);
    }
    lk::float(&mut e, P0, &[(ManaColor::Blue, 2)]);
    lk::use_ability(&mut e, P0, hakim_loreweaver(), 1, &[], &[]);
    assert_eq!(pt(&e, hakim), (2, 4));
    assert_eq!(pt(&e, bears), (3, 4), "another creature's Aura stays");
}
