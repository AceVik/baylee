#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_core::{generated::index, preset::RULES_REVISION};
use legends_kit::{self as lk, P0, P1};

#[test]
fn the_saproling_waits_for_a_separate_trigger_after_exile() {
    let source = index::NEMATA_PRIMEVAL_WARDEN;
    for revision in [8, RULES_REVISION] {
        let mut e = lk::game_at(
            revision,
            SEED,
            &[source],
            &[index::HILL_GIANT],
            &[index::DOOM_BLADE],
            &[],
        );
        let giant = lk::obj(&e, P1, index::HILL_GIANT);
        lk::float(&mut e, P0, &[(ManaColor::Black, 2)]);
        cast_with_floating(&mut e, P0, index::DOOM_BLADE);
        lk::aim(&mut e, &[giant], &[]);
        pass_until(&mut e, |e| {
            lk::zone_of(e, giant) == Zone::Exile && matches!(e.pending(), Pending::Priority { .. })
        });
        assert_eq!(tokens_of(&e, P0).len(), usize::from(revision < 9));
        assert_eq!(stack_is_empty(&e), revision < 9);
        lk::settle(&mut e);
        let tokens = tokens_of(&e, P0);
        assert_eq!(tokens.len(), 1);
        assert_eq!(power_of(&e, tokens[0]), Some(1));
    }
}
