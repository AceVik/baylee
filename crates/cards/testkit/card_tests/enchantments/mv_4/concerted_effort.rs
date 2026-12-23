//! Concerted Effort: at each upkeep the keywords, landwalk and protection of
//! one creature go to all of its controller's until end of turn, and stay
//! when it dies.

use super::*;
use baylee_card_testkit::card_tests::legends_kit as kit;
use baylee_core::generated::index;
use baylee_engine::turn::Step;
use kit::{P0, P1};

fn card() -> CardIndex {
    card_index("fd4236e5-6a2c-45ec-afb3-cd4fc516fbf1")
}

/// Whether it has each of these keywords.
fn has(e: &Engine<RegistryLookup>, id: ObjectId, keywords: KeywordSet) -> bool {
    let now = e.state().object(id).unwrap().characteristics().keywords;
    now.contains(keywords)
}

#[test]
fn everybody_has_what_one_of_them_has_until_end_of_turn() {
    let own = [
        card(),
        index::HILL_GIANT,
        index::SERRA_ANGEL,
        index::BLACK_KNIGHT,
    ];
    let mut e = kit::game_now(SEED, &own, &[index::GRIZZLY_BEARS], &[], &[]);
    let giant = kit::obj(&e, P0, index::HILL_GIANT);
    let bears = kit::obj(&e, P1, index::GRIZZLY_BEARS);
    assert!(
        !has(&e, giant, KeywordSet::FLYING),
        "no upkeep has begun yet"
    );
    kit::next_main(&mut e, P0);
    let all = KeywordSet::FLYING
        .union(KeywordSet::VIGILANCE)
        .union(KeywordSet::FIRST_STRIKE);
    assert!(has(&e, giant, all));
    assert!(
        !has(&e, bears, KeywordSet::FLYING),
        "only creatures you control"
    );
    kit::to_step(&mut e, P1, Step::Draw);
    assert!(has(&e, giant, all), "each upkeep, player 1's too");
}

/// Dryad Sophisticate gives the Giant its nonbasic landwalk.
#[test]
fn landwalk_goes_around_too() {
    let own = [card(), index::HILL_GIANT, index::DRYAD_SOPHISTICATE];
    let theirs = [index::GRIZZLY_BEARS, index::WASTELAND];
    let mut e = kit::game_now(SEED, &own, &theirs, &[], &[]);
    let giant = kit::obj(&e, P0, index::HILL_GIANT);
    let bears = kit::obj(&e, P1, index::GRIZZLY_BEARS);
    kit::next_main(&mut e, P0);
    let offer = kit::attack(&mut e, &[giant]);
    assert!(!kit::may_block(&offer, bears, giant));
}

/// The protection is worked out as the ability resolves: it stays when the
/// Knight it came from is gone, and a white spell still can't aim at the Giant.
#[test]
fn protection_stays_when_its_giver_dies() {
    let own = [card(), index::HILL_GIANT, index::BLACK_KNIGHT];
    let hand = [index::SHOCK, index::SWORDS_TO_PLOWSHARES];
    let mut e = kit::game_now(SEED, &own, &[], &hand, &[]);
    let knight = kit::obj(&e, P0, index::BLACK_KNIGHT);
    kit::next_main(&mut e, P0);
    kit::float(&mut e, P0, &[(ManaColor::Red, 1), (ManaColor::White, 1)]);
    assert!(!kit::castable(&e, P0, index::SWORDS_TO_PLOWSHARES));
    kit::cast_at(&mut e, P0, index::SHOCK, &[knight], &[]);
    assert_eq!(kit::zone_of(&e, knight), Zone::Graveyard);
    assert!(!kit::castable(&e, P0, index::SWORDS_TO_PLOWSHARES));
}
