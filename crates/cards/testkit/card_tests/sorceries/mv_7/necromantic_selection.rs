//! Necromantic Selection — {4}{B}{B}{B} — Sorcery
//! Everything dies, and one of the dead gets up again for you.

use super::*;
use baylee_card_testkit::card_tests::legends_kit as kit;
use baylee_core::generated::index;
use kit::{P0, P1};

fn card() -> CardIndex {
    card_index("b48a149c-aead-43b2-a99e-c964d6d28aa0")
}

/// "Destroy all creatures, then return a creature card put into a graveyard this
/// way to the battlefield under your control. It's a black Zombie in addition to
/// its other colors and types. Exile Necromantic Selection." The tokens are no
/// cards, and a creature card that was dead before was not put there this way.
#[test]
fn one_of_the_fallen_rises_as_your_zombie() {
    let (bears, giant, elf, alarm) = (
        index::GRIZZLY_BEARS,
        index::HILL_GIANT,
        index::LLANOWAR_ELVES,
        index::RAISE_THE_ALARM,
    );
    let mut e = kit::game_now(SEED, &[bears], &[giant], &[card(), alarm, elf], &[]);
    let (bears, giant) = (kit::obj(&e, P0, bears), kit::obj(&e, P1, giant));
    kit::into_graveyard(&mut e, P0, elf);
    kit::float(
        &mut e,
        P0,
        &[(ManaColor::White, 1), (ManaColor::Colorless, 1)],
    );
    kit::cast_at(&mut e, P0, alarm, &[], &[]);
    assert_eq!(tokens_of(&e, P0).len(), 2);
    let spell = in_hand(&e, P0, card()).unwrap();
    kit::float(
        &mut e,
        P0,
        &[(ManaColor::Black, 3), (ManaColor::Colorless, 4)],
    );
    cast_with_floating(&mut e, P0, card());
    let (player, options) = kit::card_choice(&mut e);
    assert_eq!((player, options.len()), (P0, 2));
    assert!(options.contains(&bears) && options.contains(&giant));
    kit::choose(&mut e, &[giant]);
    kit::settle(&mut e);
    assert_eq!(kit::zone_of(&e, bears), Zone::Graveyard);
    assert_eq!(kit::zone_of(&e, giant), Zone::Battlefield);
    assert_eq!(kit::zone_of(&e, spell), Zone::Exile);
    let risen = e.state().object(giant).unwrap();
    assert_eq!(risen.controller, P0);
    let now = risen.characteristics();
    assert!(now.colors.contains(baylee_core::color::Color::Black));
    assert!(now.colors.contains(baylee_core::color::Color::Red));
    assert!(
        now.subtypes
            .contains(baylee_core::generated::subtypes::creature::ZOMBIE)
    );
    assert!(
        now.subtypes
            .contains(baylee_core::generated::subtypes::creature::GIANT)
    );
}
