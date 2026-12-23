//! `cards/creatures/mv_4/jirina_kudro.rs`, played.

#[allow(clippy::wildcard_imports)] // the parent's vocabulary and helpers
use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;
use baylee_core::generated::{index, subtypes};
use baylee_core::preset::{HouseRules, RULES_REVISION};

/// Jirina Kudro cast from the command zone at the rules of `revision`, after
/// `before` earlier casts of a commander, with her trigger resolved.
fn entered(revision: u16, before: u32) -> Engine<RegistryLookup> {
    let mut e = Duel::new(SEED, forest())
        .commander(0, &[index::JIRINA_KUDRO])
        .house_rules(HouseRules {
            rules_revision: revision,
            ..HouseRules::default()
        })
        .start();
    keep_mulligans(&mut e);
    reach_main_phase(&mut e, lk::P0);
    e.dev_state_mut(lk::P0).unwrap().commanders[0][0].casts = before;
    e.dev_state_mut(lk::P0).unwrap().commander_casts[0] = before;
    lk::float(
        &mut e,
        lk::P0,
        &[
            (ManaColor::White, 1),
            (ManaColor::Black, 1),
            (ManaColor::Red, 1 + 1 + 2 * before),
        ],
    );
    let jirina = e.state().zones.list(ZoneLocation::Command(lk::P0))[0];
    cast_object_and_resolve(&mut e, lk::P0, jirina);
    lk::settle(&mut e);
    e
}

/// Whether the token is a Human, and whether it is a Soldier.
fn human_soldier(e: &Engine<RegistryLookup>, id: ObjectId) -> (bool, bool) {
    let types = e.state().object(id).unwrap().characteristics().subtypes;
    (
        types.contains(subtypes::creature::HUMAN),
        types.contains(subtypes::creature::SOLDIER),
    )
}

/// "When Jirina Kudro enters, create a 1/1 white Human Soldier creature token
/// for each time you've cast a commander from the command zone this game.
/// Other Humans you control get +2/+0."
#[test]
fn jirina_brings_human_soldiers_and_gives_other_humans_two_power() {
    for (before, tokens) in [(0, 1), (2, 3)] {
        let e = entered(RULES_REVISION, before);
        let made = tokens_of(&e, lk::P0);
        assert_eq!(made.len(), tokens);
        for id in made {
            assert_eq!(human_soldier(&e, id), (true, true));
            assert_eq!(power_of(&e, id), Some(3));
        }
        let jirina = lk::obj(&e, lk::P0, index::JIRINA_KUDRO);
        assert_eq!(power_of(&e, jirina), Some(3), "not herself");
    }
}

/// Below rules revision 6 the tokens were Humans and no Soldiers.
#[test]
fn jirinas_tokens_were_no_soldiers_below_revision_6() {
    let e = entered(5, 0);
    let made = tokens_of(&e, lk::P0);
    assert_eq!(made.len(), 1);
    assert_eq!(human_soldier(&e, made[0]), (true, false));
}
