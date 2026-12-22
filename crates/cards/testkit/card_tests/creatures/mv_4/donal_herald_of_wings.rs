//! `cards/creatures/mv_4/donal_herald_of_wings.rs`, played.

#[allow(clippy::wildcard_imports)] // the parent's vocabulary and helpers
use super::*;
use baylee_card_testkit::card_tests::legends_kit as kit;
use baylee_core::generated::index;
use baylee_core::generated::subtypes::creature::{ANGEL, SPIRIT};
use kit::P0;

fn donal() -> CardIndex {
    card_index("1c9f2b6e-a0eb-493e-8c43-3a14f6d95a53")
}

/// Casts `card` and lets it resolve. Returns whether the copy was offered,
/// and answers `yes`.
fn cast(e: &mut Engine<RegistryLookup>, card: CardIndex, yes: bool) -> bool {
    let colors = [ManaColor::White, ManaColor::Blue, ManaColor::Green];
    kit::float(e, P0, &colors.map(|color| (color, 6)));
    cast_with_floating(e, P0, card);
    pass_until(e, |e| {
        matches!(e.pending(), Pending::YesNo { .. }) || stack_is_empty(e)
    });
    let asked = matches!(e.pending(), Pending::YesNo { player: P0, .. });
    if asked {
        kit::yes_no(e, yes);
        kit::settle(e);
    }
    asked
}

#[test]
fn a_flying_creature_spell_may_leave_a_one_one_spirit_beside_it_once_each_turn() {
    let angel = index::SERRA_ANGEL;
    let hand = [
        index::GRIZZLY_BEARS,
        index::MAHAMOTI_DJINN,
        angel,
        index::WIND_DRAKE,
        index::WIND_DRAKE,
    ];
    let mut e = kit::game_now(SEED, &[donal()], &[], &hand, &[]);
    assert!(!cast(&mut e, index::GRIZZLY_BEARS, true), "no flying");
    assert!(cast(&mut e, index::MAHAMOTI_DJINN, false));
    assert!(tokens_of(&e, P0).is_empty(), "declined");
    assert!(cast(&mut e, angel, true), "declining spent nothing");
    let tokens = tokens_of(&e, P0);
    assert_eq!(tokens.len(), 1, "the copy became a token");
    let copy = e.state().object(tokens[0]).unwrap().characteristics();
    assert_eq!((copy.power, copy.toughness), (Some(1), Some(1)));
    for subtype in [ANGEL, SPIRIT] {
        assert!(copy.subtypes.contains(subtype), "in addition");
    }
    for printed in [KeywordSet::FLYING, KeywordSet::VIGILANCE] {
        assert!(copy.keywords.contains(printed));
    }
    assert_eq!(pt(&e, kit::obj(&e, P0, angel)), (4, 4), "the original");

    assert!(!cast(&mut e, index::WIND_DRAKE, true), "done this turn");
    pass_until(&mut e, |e| e.state().turn.active != P0);
    pass_until(&mut e, |e| {
        e.state().turn.active == P0
            && e.state().turn.phase == Phase::FirstMain
            && matches!(e.pending(), Pending::Priority { .. })
    });
    assert!(cast(&mut e, index::WIND_DRAKE, true), "a new turn");
    assert_eq!(tokens_of(&e, P0).len(), 2);
}

#[test]
fn a_legendary_flyer_is_not_copied() {
    let hand = [index::AKROMA_ANGEL_OF_WRATH];
    let mut e = kit::game_now(SEED, &[donal()], &[], &hand, &[]);
    assert!(!cast(&mut e, index::AKROMA_ANGEL_OF_WRATH, true));
    assert!(tokens_of(&e, P0).is_empty());
}
