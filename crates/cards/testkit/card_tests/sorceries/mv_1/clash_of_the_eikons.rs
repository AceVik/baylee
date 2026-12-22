//! `cards/sorceries/mv_1/clash_of_the_eikons.rs`, played.

#[allow(clippy::wildcard_imports)] // the parent's vocabulary and helpers
use super::*;
use baylee_card_testkit::card_tests::legends_kit as kit;
use baylee_core::generated::index;
use kit::{P0, P1};

/// All three modes at once, the Saga named twice.
#[test]
fn all_three_modes_have_their_own_targets() {
    let card = index::CLASH_OF_THE_EIKONS;
    let saga = index::HISTORY_OF_BENALIA;
    let mut e = kit::game_now(
        SEED,
        &[index::HILL_GIANT, saga],
        &[index::GRIZZLY_BEARS],
        &[card],
        &[],
    );
    let giant = kit::obj(&e, P0, index::HILL_GIANT);
    let bears = kit::obj(&e, P1, index::GRIZZLY_BEARS);
    let saga = kit::obj(&e, P0, saga);
    kit::settle(&mut e);
    kit::set_counters(&mut e, saga, CounterKind::Lore, 1);
    kit::float(&mut e, P0, &[(ManaColor::Green, 1)]);
    cast_with_floating(&mut e, P0, card);
    let Pending::ChooseCastMode { options, .. } = e.pending().clone() else {
        panic!("{:?}", e.pending())
    };
    let all = options
        .iter()
        .find(|o| matches!(o.kind, CastModeKind::Modes(0b111)))
        .expect("all three modes");
    e.apply(
        P0,
        PlayerAction::ChooseMode(usize::try_from(all.index).unwrap()),
    )
    .unwrap();
    kit::resolve_with(&mut e, &[giant, bears, saga]);
    assert_eq!(kit::zone_of(&e, bears), Zone::Graveyard);
    assert_eq!(kit::damage_on(&e, giant), 2);
    assert_eq!(
        counters_on(&e, saga, CounterKind::Lore),
        1,
        "one off, one on"
    );
}
