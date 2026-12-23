//! Rebellion of the Flamekin, played: a mana after a clash brings an Elemental, and it runs if you won.

use super::*;
use baylee_card_testkit::card_tests::legends_kit as kit;
use baylee_core::generated::index;
use kit::{P0, P1};

fn card() -> CardIndex {
    card_index("0e2a283b-c06a-4b54-a627-5b4959318b1a")
}

fn after_the_clash(won: bool) -> Engine<RegistryLookup> {
    let mut e = kit::game_now(
        SEED,
        &[card()],
        &[],
        &[index::RELEASE_THE_ANTS, index::CRAW_WURM],
        &[],
    );
    if won {
        kit::put_on_top(&mut e, P0, index::CRAW_WURM);
    }
    kit::float(&mut e, P0, &[(ManaColor::Red, 3)]);
    cast_with_floating(&mut e, P0, index::RELEASE_THE_ANTS);
    kit::aim(&mut e, &[], &[P1]);
    kit::resolve_with(&mut e, &[]);
    e
}

#[test]
fn a_clash_won_gives_it_haste_for_the_turn() {
    let haste = baylee_cards_dsl::KeywordSet::HASTE;
    let mut e = after_the_clash(true);
    let tokens = tokens_of(&e, P0);
    assert_eq!(tokens.len(), 1);
    assert_eq!(pt(&e, tokens[0]), (3, 1));
    assert!(keywords(&e, tokens[0]).contains(haste));
    pass_until(&mut e, |e| e.state().turn.active == P1);
    assert!(
        !keywords(&e, tokens[0]).contains(haste),
        "until end of turn"
    );
    let e = after_the_clash(false);
    let tokens = tokens_of(&e, P0);
    assert_eq!(tokens.len(), 1, "the mana was paid all the same");
    assert!(!keywords(&e, tokens[0]).contains(haste));
}
