//! `cards/creatures/mv_5/forked_branch_garami.rs`, played.

#[allow(clippy::wildcard_imports)] // the parent's vocabulary and helpers
use super::*;
use baylee_card_testkit::card_tests::legends_kit as kit;
use baylee_core::generated::index;
use kit::{P0, P1};

#[test]
fn both_soulshifts_return_a_spirit_each() {
    let card = index::FORKED_BRANCH_GARAMI;
    let spirits = [index::KAMI_OF_OLD_STONE, index::HANA_KAMI];
    let mut e = kit::game_now(
        SEED,
        &[card],
        &[],
        &[index::TERROR, spirits[0], spirits[1], index::GRIZZLY_BEARS],
        &[],
    );
    let source = kit::obj(&e, P0, card);
    let dead = spirits.map(|c| kit::into_graveyard(&mut e, P0, c));
    let bears = kit::into_graveyard(&mut e, P0, index::GRIZZLY_BEARS);
    kit::float(&mut e, P0, &[(ManaColor::Black, 2)]);
    cast_with_floating(&mut e, P0, index::TERROR);
    kit::aim(&mut e, &[source], &[]);
    let mut left = dead.to_vec();
    pass_until(&mut e, |e| {
        matches!(e.pending(), Pending::ChooseTargets { .. })
    });
    while let Pending::ChooseTargets { options, .. } = e.pending().clone() {
        assert!(!options.contains(&bears));
        kit::aim(&mut e, &[left.pop().unwrap()], &[]);
    }
    kit::resolve_with(&mut e, &[]);
    for id in dead {
        assert_eq!(kit::zone_of(&e, id), Zone::Hand);
    }
}
