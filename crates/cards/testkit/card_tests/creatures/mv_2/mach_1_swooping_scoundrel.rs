//! MACH-1, Swooping Scoundrel, played.

#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;
use baylee_core::generated::index;

/// Resolves what is on the stack, leaves every looked-at card where it is and
/// says how often a player looked.
fn resolve(e: &mut Engine<RegistryLookup>) -> usize {
    let mut surveils = 0;
    for _ in 0..40 {
        match e.pending().clone() {
            Pending::Priority { .. } if e.state().zones.stack_is_empty() => return surveils,
            Pending::Priority { player, .. } => {
                e.apply(player, PlayerAction::PassPriority).unwrap();
            }
            Pending::Arrange {
                player,
                cards,
                piles,
                ..
            } => {
                surveils += 1;
                let piles = baylee_engine::choice::default_arrangement(&cards, &piles).unwrap();
                e.apply(player, PlayerAction::Arrange { piles }).unwrap();
            }
            other => panic!("nothing else is asked: {other:?}"),
        }
    }
    panic!("the stack never emptied: {:?}", e.pending());
}

fn cast(e: &mut Engine<RegistryLookup>, card: CardIndex, mana: &[(ManaColor, u32)]) -> usize {
    lk::float(e, lk::P0, mana);
    cast_with_floating(e, lk::P0, card);
    resolve(e)
}

/// "When MACH-1 enters and whenever you gain life, surveil 1. This ability
/// triggers only once each turn": one ability for both events, so the turn it
/// enters is over with it, and the next turn hears life gained.
/// Below rules revision 6 each event had a limit of its own.
#[test]
fn entering_and_gaining_life_share_the_limit() {
    for (revision, after_the_gain) in [(5, 1), (baylee_core::preset::RULES_REVISION, 0)] {
        let mut e = lk::game_at(
            revision,
            SEED,
            &[],
            &[],
            &[
                index::MACH_1_SWOOPING_SCOUNDREL,
                index::ANGEL_S_MERCY,
                index::ANGEL_S_MERCY,
            ],
            &[],
        );
        let entering = cast(
            &mut e,
            index::MACH_1_SWOOPING_SCOUNDREL,
            &[(ManaColor::Black, 2)],
        );
        assert_eq!(entering, 1, "entering is heard");
        let gain = |e: &mut Engine<RegistryLookup>| {
            cast(e, index::ANGEL_S_MERCY, &[(ManaColor::White, 4)])
        };
        assert_eq!(gain(&mut e), after_the_gain, "revision {revision}");
        lk::to_step(&mut e, lk::P0, Step::Upkeep);
        assert_eq!(gain(&mut e), 1, "a new turn");
    }
}
