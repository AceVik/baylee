//! `crates/cards/sets/2006/src/gpt/crystal_seer.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;

fn crystal_seer() -> CardIndex {
    card_index("58838588-13d5-4948-babf-d09cc59d76a1")
}

/// Crystal Seer ({4}{U} 2/2 Vedalken Wizard):
/// "When this creature enters, look at the top four cards of your library,
/// then put them back in any order."
/// "{4}{U}: Return this creature to its owner's hand."
#[test]
fn crystal_seer_reorders_top_four_cards_and_bounces_itself() {
    let mut e = lk::game(
        SEED,
        &[],
        &[],
        &[crystal_seer(), plains(), island(), swamp(), mountain()],
        &[],
    );
    let c1 = in_hand(&e, lk::P0, plains()).unwrap();
    let c2 = in_hand(&e, lk::P0, island()).unwrap();
    let c3 = in_hand(&e, lk::P0, swamp()).unwrap();
    let c4 = in_hand(&e, lk::P0, mountain()).unwrap();
    {
        let state = e.dev_state_mut(lk::P0).unwrap();
        // Put c1, c2, c3, c4 so c4 is on top of the library.
        for card in [c1, c2, c3, c4] {
            state
                .move_object(
                    card,
                    ZoneLocation::Library(lk::P0),
                    ZonePosition::Top,
                    Cause::Effect,
                )
                .unwrap();
        }
    }

    lk::float(
        &mut e,
        lk::P0,
        &[(ManaColor::Blue, 2), (ManaColor::Colorless, 8)],
    );
    cast_with_floating(&mut e, lk::P0, crystal_seer());
    pass_until(&mut e, |e| matches!(e.pending(), Pending::Arrange { .. }));
    let Pending::Arrange {
        player,
        cards,
        prompt,
        ..
    } = e.pending().clone()
    else {
        unreachable!()
    };
    assert_eq!(player, lk::P0);
    assert_eq!(prompt, ArrangePrompt::Order);
    assert_eq!(cards, vec![c4, c3, c2, c1]);

    // Put them back in reverse order: c1 on top, then c2, c3, c4.
    e.apply(
        lk::P0,
        PlayerAction::Arrange {
            piles: vec![vec![c1, c2, c3, c4]],
        },
    )
    .unwrap();
    lk::settle(&mut e);

    let lib = e.state().zones.list(ZoneLocation::Library(lk::P0));
    let top4: Vec<ObjectId> = lib.iter().rev().take(4).copied().collect();
    assert_eq!(top4, vec![c1, c2, c3, c4], "top four cards reordered");

    // Ability 0: {4}{U} returns Crystal Seer to its owner's hand.
    let seer = lk::obj(&e, lk::P0, crystal_seer());
    lk::use_ability(&mut e, lk::P0, crystal_seer(), 0, &[], &[]);
    assert_eq!(lk::zone_of(&e, seer), Zone::Hand);
}
