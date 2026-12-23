//! `cards/creatures/mv_4/lowland_oaf.rs`, played.

#[allow(clippy::wildcard_imports)] // the parent's vocabulary and helpers
use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;
use baylee_core::generated::index;
use baylee_core::preset::RULES_REVISION;
use baylee_engine::turn::Step;

/// Lowland Oaf beside Mogg Fanatic and `others`, at the rules of `revision`.
fn board(revision: u16, others: &[CardIndex]) -> Engine<RegistryLookup> {
    lk::game_at(
        revision,
        SEED,
        &[&[index::LOWLAND_OAF, index::MOGG_FANATIC], others].concat(),
        &[],
        &[],
        &[index::RAY_OF_COMMAND],
    )
}

/// "Target Goblin **creature** you control": Boggart Shenanigans, a kindred
/// enchantment, has the type and is no creature (CR 308.2). It was a target below rules
/// revision 6.
#[test]
fn lowland_oaf_throws_goblin_creatures_only() {
    for (revision, enchantment) in [(RULES_REVISION, false), (5, true)] {
        let mut e = board(revision, &[index::BOGGART_SHENANIGANS]);
        let fanatic = lk::obj(&e, lk::P0, index::MOGG_FANATIC);
        let shenanigans = lk::obj(&e, lk::P0, index::BOGGART_SHENANIGANS);
        activate(&mut e, lk::P0, index::LOWLAND_OAF, 0);
        let Pending::ChooseTargets { options, .. } = e.pending().clone() else {
            panic!("a target is chosen, got {:?}", e.pending())
        };
        assert!(options.contains(&fanatic));
        assert_eq!(options.contains(&shenanigans), enchantment, "{revision}");
    }
}

/// "Gets +1/+0 and gains flying until end of turn. Sacrifice that creature at
/// the beginning of the next end step": you sacrifice it, so not one that
/// another player controls by then (CR 701.21a), which it was below rules
/// revision 6.
#[test]
fn lowland_oaf_sacrifices_the_goblin_while_you_control_it() {
    let mut e = board(RULES_REVISION, &[]);
    let fanatic = lk::obj(&e, lk::P0, index::MOGG_FANATIC);
    lk::use_ability(&mut e, lk::P0, index::LOWLAND_OAF, 0, &[fanatic], &[]);
    assert_eq!(pt(&e, fanatic), (2, 1));
    assert!(keywords(&e, fanatic).contains(KeywordSet::FLYING));
    lk::to_step(&mut e, lk::P1, Step::Upkeep);
    assert_eq!(lk::zone_of(&e, fanatic), Zone::Graveyard);

    for (revision, zone) in [(RULES_REVISION, Zone::Battlefield), (5, Zone::Graveyard)] {
        let mut e = board(revision, &[]);
        let fanatic = lk::obj(&e, lk::P0, index::MOGG_FANATIC);
        lk::use_ability(&mut e, lk::P0, index::LOWLAND_OAF, 0, &[fanatic], &[]);
        lk::pass_once(&mut e);
        lk::float(&mut e, lk::P1, &[(ManaColor::Blue, 4)]);
        cast_with_floating(&mut e, lk::P1, index::RAY_OF_COMMAND);
        lk::aim(&mut e, &[fanatic], &[]);
        lk::settle(&mut e);
        lk::to_step(&mut e, lk::P1, Step::Upkeep);
        assert_eq!(lk::zone_of(&e, fanatic), zone, "revision {revision}");
    }
}
