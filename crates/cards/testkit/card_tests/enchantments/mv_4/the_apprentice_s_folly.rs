//! The Apprentice's Folly: two different reflections, and then none.

use super::*;
use baylee_card_testkit::card_tests::legends_kit as kit;
use baylee_core::generated::index;
use kit::{P0, P1};

fn card() -> CardIndex {
    card_index("f45542a0-0d49-4b56-9c3e-663ff8d0529a")
}
use baylee_card_testkit::card_tests::partials_w1b_kit as wk;
use baylee_core::generated::subtypes;

/// Isamaru, Hound of Konda and Grizzly Bears are reflected in turn; the Bears
/// after them are the one creature left that no token of mine is named after.
/// Chapter III takes both Reflections and nothing else.
#[test]
fn two_reflections_come_and_go() {
    let (hound, bears) = (index::ISAMARU_HOUND_OF_KONDA, index::GRIZZLY_BEARS);
    let mut e = kit::game_now(SEED, &[hound, bears], &[bears], &[card()], &[]);
    let hound = kit::obj(&e, P0, hound);
    let bears = kit::obj(&e, P0, bears);
    kit::float(&mut e, P0, &[(ManaColor::Blue, 2), (ManaColor::Red, 2)]);
    cast_with_floating(&mut e, P0, card());
    let asked = |e: &Engine<RegistryLookup>| matches!(e.pending(), Pending::ChooseTargets { .. });
    pass_until(&mut e, asked);
    let mut offered = aim_at(&mut e, P0, hound);
    offered.sort();
    let mut both = vec![hound, bears];
    both.sort();
    assert_eq!(offered, both, "a nontoken creature of mine");
    kit::settle(&mut e);
    let [reflection] = tokens_of(&e, P0)[..] else {
        panic!("one Reflection")
    };
    assert_eq!(pt(&e, reflection), (2, 2));
    assert_eq!(
        kit::zone_of(&e, hound),
        Zone::Battlefield,
        "no second legend"
    );
    assert!(!wk::has_supertype(&e, reflection, SupertypeSet::LEGENDARY));
    for subtype in [subtypes::creature::DOG, subtypes::creature::REFLECTION] {
        assert!(wk::has_subtype(&e, reflection, subtype));
    }
    assert!(keywords_of(&e, reflection).contains(KeywordSet::HASTE));

    reach_their_main_phase(&mut e, P1);
    pass_until(&mut e, asked);
    assert_eq!(
        aim_at(&mut e, P0, bears),
        [bears],
        "Isamaru's name is taken"
    );
    kit::settle(&mut e);
    assert_eq!(tokens_of(&e, P0).len(), 2);

    kit::next_main(&mut e, P0);
    kit::settle(&mut e);
    assert!(tokens_of(&e, P0).is_empty());
    for original in [hound, bears] {
        assert_eq!(kit::zone_of(&e, original), Zone::Battlefield);
    }
    assert!(
        in_graveyard(&e, P0, card()).is_some(),
        "sacrificed after III"
    );
}
