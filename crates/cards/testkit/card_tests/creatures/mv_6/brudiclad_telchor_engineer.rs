//! `cards/creatures/mv_6/brudiclad_telchor_engineer.rs`, played.

#[allow(clippy::wildcard_imports)] // the parent's vocabulary and helpers
use super::*;
use baylee_card_testkit::card_tests::legends_kit as kit;
use baylee_core::generated::index;
use kit::{P0, P1};

/// "Each other token you control becomes a copy of that token": the new Myr
/// turns into a Soldier with the rest.
#[test]
fn every_other_token_becomes_the_chosen_one() {
    let brudiclad = index::BRUDICLAD_TELCHOR_ENGINEER;
    let mut e = kit::game_now(SEED, &[brudiclad], &[], &[index::RAISE_THE_ALARM], &[]);
    let source = kit::obj(&e, P0, brudiclad);
    kit::float(&mut e, P0, &[(ManaColor::White, 2)]);
    cast_with_floating(&mut e, P0, index::RAISE_THE_ALARM);
    kit::settle(&mut e);
    let tokens = |e: &Engine<RegistryLookup>| -> Vec<ObjectId> {
        e.state()
            .zones
            .list(ZoneLocation::Battlefield)
            .iter()
            .copied()
            .filter(|id| *id != source)
            .collect()
    };
    let soldiers = tokens(&e);
    assert_eq!(soldiers.len(), 2);
    pass_until(&mut e, |e| !stack_is_empty(e));
    kit::resolve_with(&mut e, &[soldiers[0]]);
    let after = tokens(&e);
    assert_eq!(after.len(), 3);
    for token in after {
        assert_eq!(pt(&e, token), (1, 1));
        assert!(!types(&e, token).contains(TypeSet::ARTIFACT), "a Soldier");
        assert!(keywords(&e, token).contains(KeywordSet::HASTE));
    }
}
