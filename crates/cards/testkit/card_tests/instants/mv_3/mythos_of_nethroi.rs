//! Mythos of Nethroi, played: a creature always, anything else only for green and white.

use super::*;
use baylee_card_testkit::card_tests::legends_kit as kit;
use baylee_core::generated::index;
use kit::{P0, P1};

fn card() -> CardIndex {
    card_index("16da72a3-d980-4dd8-99f2-8191cce00978")
}

fn cast_on(mana: &[(ManaColor, u32)], victim: CardIndex) -> Zone {
    let mut e = kit::game_now(SEED, &[], &[victim], &[card()], &[]);
    let target = kit::obj(&e, P1, victim);
    kit::float(&mut e, P0, mana);
    kit::cast_at(&mut e, P0, card(), &[target], &[]);
    kit::zone_of(&e, target)
}

#[test]
fn black_mana_alone_kills_only_creatures() {
    assert_eq!(
        cast_on(&[(ManaColor::Black, 3)], gray_ogre()),
        Zone::Graveyard
    );
    assert_eq!(
        cast_on(&[(ManaColor::Black, 3)], index::SOL_RING),
        Zone::Battlefield
    );
}

#[test]
fn green_and_white_open_every_nonland_permanent() {
    let both = [
        (ManaColor::Black, 1),
        (ManaColor::Green, 1),
        (ManaColor::White, 1),
    ];
    assert_eq!(cast_on(&both, index::SOL_RING), Zone::Graveyard);
    let one = [(ManaColor::Black, 1), (ManaColor::Green, 2)];
    assert_eq!(
        cast_on(&one, index::SOL_RING),
        Zone::Battlefield,
        "green without white"
    );
}
