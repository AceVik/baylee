//! `summons_of_saruman.rs`, played.

#[allow(clippy::wildcard_imports)] // the parent's vocabulary and helpers
use super::*;
use baylee_card_testkit::card_tests::legends_kit::{self as lk, P0, P1};
use baylee_core::generated::index;

/// "You may cast an instant or sorcery spell with mana value X or less from
/// among them": a milled creature card is cast as its Adventure, which is the
/// instant (CR 601.3e), and not as the creature.
#[test]
fn an_adventure_among_the_milled_cards_is_an_instant_spell() {
    let summons = card_index("aede5485-7b8c-4e29-a3a4-9a3513dc733f");
    let giant = index::BONECRUSHER_GIANT;
    let mut e = lk::game_now(SEED, &[], &[], &[summons, giant], &[]);
    let giant = lk::put_on_top(&mut e, P0, giant);
    let life = lk::life(&e, P1);
    lk::float(&mut e, P0, &[(ManaColor::Blue, 2), (ManaColor::Red, 2)]);
    lk::announce(&mut e, P0, summons, 0, 2, &[], &[]);
    lk::go_on(&mut e);
    assert_eq!(lk::zone_of(&e, giant), Zone::Graveyard, "milled");
    assert_eq!(pt(&e, tokens_of(&e, P0)[0]), (2, 2), "the Army grew by two");
    lk::choose(&mut e, &[giant]);
    lk::finish_announcing(&mut e, &[], &[], &[P1]);
    lk::settle(&mut e);
    assert_eq!(lk::life(&e, P1), life - 2, "Stomp was cast");
    assert!(on_battlefield(&e, P0, index::BONECRUSHER_GIANT).is_none());
}

/// A spell of a higher mana value is not offered, and the flashback cost
/// takes X cards out of the graveyard.
#[test]
fn flashback_exiles_x_cards_and_x_bounds_the_spell() {
    let summons = card_index("aede5485-7b8c-4e29-a3a4-9a3513dc733f");
    let mut e = lk::game_now(
        SEED,
        &[],
        &[],
        &[
            summons,
            index::LIGHTNING_BOLT,
            index::GRIZZLY_BEARS,
            index::DAY_OF_JUDGMENT,
        ],
        &[],
    );
    let spell = lk::into_graveyard(&mut e, P0, summons);
    let bears = lk::into_graveyard(&mut e, P0, index::GRIZZLY_BEARS);
    let wrath = lk::put_on_top(&mut e, P0, index::DAY_OF_JUDGMENT);
    lk::float(&mut e, P0, &[(ManaColor::Blue, 4), (ManaColor::Red, 1)]);
    lk::cast_card(&mut e, P0, spell, &[1], &[], &[]);
    assert_eq!(lk::zone_of(&e, bears), Zone::Exile, "the one card for X");
    lk::resolve_with(&mut e, &[wrath]);
    assert_eq!(lk::zone_of(&e, wrath), Zone::Graveyard);
    assert_eq!(
        tokens_of(&e, P0).len(),
        1,
        "no wrath of mana value 4 was cast"
    );
    assert_eq!(lk::zone_of(&e, spell), Zone::Exile);
}
