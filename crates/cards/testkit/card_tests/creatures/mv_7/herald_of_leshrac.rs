//! Herald of Leshrac: it takes one land more each upkeep and gives them all
//! back when it leaves.

use super::*;
use baylee_card_testkit::card_tests::legends_kit as kit;
use baylee_cards_dsl::counters::AGE;
use baylee_core::generated::index;
use kit::{P0, P1};

fn card() -> CardIndex {
    card_index("ed9e39ad-996c-4a68-8d11-e1c7d35f556c")
}

/// Walks to the question of player 0's next upkeep and pays, or does not.
#[track_caller]
fn pay_or_not(e: &mut Engine<RegistryLookup>, pay: bool) {
    pass_until(e, |e| matches!(e.pending(), Pending::ChooseCastMode { .. }));
    let Pending::ChooseCastMode {
        player, options, ..
    } = e.pending().clone()
    else {
        unreachable!()
    };
    assert_eq!((player, e.state().turn.active), (P0, P0));
    assert_eq!(options.len(), 2, "{options:?}");
    e.apply(P0, PlayerAction::ChooseMode(usize::from(!pay)))
        .unwrap();
}

/// "Cumulative upkeep—Gain control of a land you don't control. This creature
/// gets +1/+1 for each land you control but don't own. When this creature
/// leaves the battlefield, each player gains control of each land they own
/// that you control."
#[test]
fn it_borrows_lands_until_there_are_too_few() {
    let forest = index::FOREST;
    let mut e = kit::game_now(SEED, &[card(), forest], &[forest, forest, forest], &[], &[]);
    let herald = kit::obj(&e, P0, card());
    let own = all_on_battlefield(&e, P0, forest);
    let theirs = all_on_battlefield(&e, P1, forest);
    assert_eq!(pt(&e, herald), (2, 4));

    for taken in [&theirs[..1], &theirs[1..]] {
        pay_or_not(&mut e, true);
        for &land in taken {
            let (asked, options) = kit::card_choice(&mut e);
            assert_eq!(asked, P0);
            assert!(
                options.contains(&land) && !options.contains(&own[0]),
                "{options:?}"
            );
            kit::choose(&mut e, &[land]);
        }
        kit::settle(&mut e);
    }
    assert_eq!(all_on_battlefield(&e, P0, forest).len(), 4);
    assert_eq!(pt(&e, herald), (5, 7));

    // Three lands are owed and nobody else has one.
    pass_until(&mut e, |e| kit::zone_of(e, herald) == Zone::Graveyard);
    kit::settle(&mut e);
    assert_eq!(all_on_battlefield(&e, P0, forest), own);
    assert_eq!(all_on_battlefield(&e, P1, forest).len(), 3);
}
