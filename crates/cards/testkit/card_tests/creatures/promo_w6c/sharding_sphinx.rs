//! `cards/sets/2008/src/ala/sharding_sphinx.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;
use baylee_core::color::Color;
use baylee_core::generated::subtypes;

fn sharding_sphinx() -> CardIndex {
    card_index("9ebc0144-fc45-4de7-b3d8-ef8cf2e211ae")
}

#[test]
fn sharding_sphinx_creates_flying_thopter_only_for_artifact_creature_damage() {
    let mut e = lk::game(
        SEED,
        &[sharding_sphinx(), grizzly_bears()],
        &[],
        &[],
        &[],
    );
    let sphinx = lk::obj(&e, lk::P0, sharding_sphinx());
    let bear = lk::obj(&e, lk::P0, grizzly_bears());

    let _ = lk::attack(&mut e, &[sphinx, bear]);
    lk::block(&mut e, &[]);
    lk::through_combat(&mut e);

    assert_eq!(lk::life(&e, lk::P1), 14);
    let tokens: Vec<ObjectId> = e
        .state()
        .battlefield_view()
        .iter()
        .copied()
        .filter(|id| e.state().object(*id).is_some_and(|o| o.token.is_some()))
        .collect();
    assert_eq!(tokens.len(), 1, "only artifact creature Sphinx created a Thopter");
    let tok = tokens[0];
    assert_eq!(pt(&e, tok), (1, 1));
    assert!(keywords(&e, tok).contains(KeywordSet::FLYING));
    let obj = e.state().object(tok).unwrap();
    assert!(obj.characteristics().types.contains(TypeSet::ARTIFACT));
    assert!(obj.characteristics().colors.contains(Color::Blue));
    assert!(
        obj.characteristics()
            .subtypes
            .contains(subtypes::creature::THOPTER)
    );
}
