//! `artifacts/mv_2/strionic_resonator.rs`, played.

#[allow(clippy::wildcard_imports)] // the parent's vocabulary and helpers
use super::*;
use baylee_card_testkit::card_tests::legends_kit as kit;
use baylee_core::generated::index;
use baylee_core::mana::ManaColor;
use baylee_engine::choice::YesNoPrompt;
use baylee_engine::turn::Step;
use kit::P0;

/// A copy of rebound's trigger offers the card as the original does
/// (CR 707.10). Cast for the copy, it is no longer in exile for the original;
/// declined, it still is.
#[test]
fn a_copied_rebound_casts_the_card_once() {
    for cast_for_the_copy in [true, false] {
        let mut e = kit::game_now(
            SEED,
            &[index::STRIONIC_RESONATOR],
            &[],
            &[index::SURVIVAL_CACHE],
            &[],
        );
        let cache = in_hand(&e, P0, index::SURVIVAL_CACHE).unwrap();
        kit::float(&mut e, P0, &[(ManaColor::White, 3)]);
        cast_with_floating(&mut e, P0, index::SURVIVAL_CACHE);
        pass_until(&mut e, stack_is_empty);
        assert_eq!(kit::zone_of(&e, cache), Zone::Exile);
        pass_until(&mut e, |e| {
            (e.state().turn.active, e.state().turn.step) == (P0, Step::Upkeep)
                && matches!(e.pending(), Pending::Priority { player: P0, .. })
        });
        let ability = e.state().zones.list(ZoneLocation::Stack)[0];
        kit::float(&mut e, P0, &[(ManaColor::Colorless, 2)]);
        activate(&mut e, P0, index::STRIONIC_RESONATOR, 0);
        kit::aim(&mut e, &[ability], &[]);
        let asked = |e: &Engine<RegistryLookup>| {
            matches!(
                e.pending(),
                Pending::YesNo { player: P0, prompt: YesNoPrompt::CastWithoutPaying { card }, .. }
                    if *card == cache
            )
        };
        pass_until(&mut e, asked);
        assert!(!stack_is_empty(&e), "the copy resolves first");
        e.apply(P0, PlayerAction::YesNo(cast_for_the_copy)).unwrap();
        if !cast_for_the_copy {
            pass_until(&mut e, asked);
            assert!(stack_is_empty(&e), "and now the original");
            e.apply(P0, PlayerAction::YesNo(true)).unwrap();
        }
        pass_until(&mut e, stack_is_empty);
        assert_eq!(kit::life(&e, P0), 24, "twice two");
        assert_eq!(kit::zone_of(&e, cache), Zone::Graveyard);
    }
}
