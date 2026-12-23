//! Fractured Identity, played: everybody but the loser gets the permanent.

use super::*;
use baylee_card_testkit::card_tests::{legends_kit as kit, seats_kit as seats};
use baylee_core::generated::index;
use kit::{P0, P1};
use seats::P2;

fn card() -> CardIndex {
    card_index("1515b0c2-1b55-4cd4-ad81-fb6b1f3e8188")
}

const PRICE: [(ManaColor, u32); 2] = [(ManaColor::White, 4), (ManaColor::Blue, 1)];

#[test]
fn an_opponents_creature_goes_to_everybody_else() {
    let mut e = seats::table(
        SEED,
        &[
            (&[], &[card()]),
            (&[serra_angel(), forest()], &[]),
            (&[], &[]),
        ],
    );
    let angel = kit::obj(&e, P1, serra_angel());
    let land = kit::obj(&e, P1, forest());
    kit::float(&mut e, P0, &PRICE);
    cast_with_floating(&mut e, P0, card());
    let Pending::ChooseTargets { options, .. } = e.pending() else {
        panic!("a target: {:?}", e.pending());
    };
    assert!(options.contains(&angel) && !options.contains(&land));
    kit::aim(&mut e, &[angel], &[]);
    kit::settle(&mut e);
    assert_eq!(kit::zone_of(&e, angel), Zone::Exile);
    assert!(seats::tokens(&e, P1).is_empty());
    for seat in [P0, P2] {
        let copies = seats::tokens(&e, seat);
        assert_eq!(copies.len(), 1, "{seat:?}");
        assert_eq!(pt(&e, copies[0]), (4, 4));
        assert!(keywords(&e, copies[0]).contains(KeywordSet::FLYING));
    }
}

#[test]
fn your_own_permanent_goes_to_the_others() {
    let mut e = seats::table(SEED, &[(&[gray_ogre()], &[card()]), (&[], &[]), (&[], &[])]);
    let ogre = kit::obj(&e, P0, gray_ogre());
    kit::float(&mut e, P0, &PRICE);
    kit::cast_at(&mut e, P0, card(), &[ogre], &[]);
    assert!(seats::tokens(&e, P0).is_empty());
    assert_eq!(seats::tokens(&e, P1).len(), 1);
    assert_eq!(seats::tokens(&e, P2).len(), 1);
}
