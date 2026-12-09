//! `cards/sets/2008/src/ala/sprouting_thrinax.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;
use baylee_core::generated::subtypes;

fn sprouting_thrinax() -> CardIndex {
    card_index("ea74e89e-0724-4744-a6c9-e35c415624fb")
}

#[test]
fn sprouting_thrinax_creates_three_saprolings_when_it_dies() {
    let mut e = lk::game(SEED, &[sprouting_thrinax()], &[], &[vindicate()], &[]);
    let thrinax = lk::obj(&e, lk::P0, sprouting_thrinax());

    lk::float(
        &mut e,
        lk::P0,
        &[(ManaColor::White, 1), (ManaColor::Black, 2)],
    );
    lk::cast_at(&mut e, lk::P0, vindicate(), &[thrinax], &[]);
    assert!(in_graveyard(&e, lk::P0, sprouting_thrinax()).is_some());

    let tokens: Vec<ObjectId> = e
        .state()
        .battlefield_view()
        .iter()
        .copied()
        .filter(|id| {
            e.state().object(*id).is_some_and(|o| {
                o.controller == lk::P0
                    && o.token.is_some()
                    && o.characteristics()
                        .subtypes
                        .contains(subtypes::creature::SAPROLING)
            })
        })
        .collect();
    assert_eq!(tokens.len(), 3);
    assert_eq!(pt(&e, tokens[0]), (1, 1));
}
