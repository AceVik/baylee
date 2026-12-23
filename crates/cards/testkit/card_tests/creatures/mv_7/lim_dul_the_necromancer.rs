//! Lim-Dûl the Necromancer: an opponent's dead creature serves you as a
//! Zombie, for {1}{B}.

use super::*;
use baylee_card_testkit::card_tests::legends_kit as kit;
use baylee_core::generated::index;
use kit::{P0, P1};

fn card() -> CardIndex {
    card_index("820052b3-d217-4b30-acc4-fa5af7465e9e")
}

/// Player 0's Lightning Bolt kills `creature`, and player 0 answers whether to
/// pay {1}{B} for it.
#[track_caller]
fn struck_down(e: &mut Engine<RegistryLookup>, creature: ObjectId, pay: bool) {
    kit::float(e, P0, &[(ManaColor::Red, 1), (ManaColor::Black, 2)]);
    kit::announce(e, P0, index::LIGHTNING_BOLT, 0, 0, &[creature], &[]);
    assert_eq!(kit::until_asked(e), P0);
    kit::yes_no(e, pay);
    kit::settle(e);
}

/// "Whenever a creature an opponent controls dies, you may pay {1}{B}. If you
/// do, return that card to the battlefield under your control. If it's a
/// creature, it's a Zombie in addition to its other creature types.
/// {1}{B}: Regenerate target Zombie."
#[test]
fn an_opponents_creature_comes_back_as_your_zombie() {
    let (giant, bears) = (index::HILL_GIANT, index::GRIZZLY_BEARS);
    let mut e = kit::game_now(
        SEED,
        &[card(), bears],
        &[giant],
        &[index::LIGHTNING_BOLT],
        &[],
    );
    let (dead, mine) = (kit::obj(&e, P1, giant), kit::obj(&e, P0, bears));
    struck_down(&mut e, dead, true);
    assert_eq!(
        on_battlefield(&e, P0, giant),
        Some(dead),
        "under your control"
    );
    let zombie = |e: &Engine<RegistryLookup>, id| {
        e.state()
            .object(id)
            .unwrap()
            .characteristics()
            .subtypes
            .contains(baylee_core::generated::subtypes::creature::ZOMBIE)
    };
    assert!(zombie(&e, dead) && !zombie(&e, mine));

    kit::float(&mut e, P0, &[(ManaColor::Black, 2)]);
    activate(&mut e, P0, card(), 1);
    let Pending::ChooseTargets { options, .. } = e.pending() else {
        panic!("target Zombie: {:?}", e.pending());
    };
    assert_eq!(options.as_slice(), &[dead]);
    kit::aim(&mut e, &[dead], &[]);
    kit::settle(&mut e);
    kill(&mut e, dead);
    assert_eq!(kit::zone_of(&e, dead), Zone::Battlefield, "it regenerated");

    kill(&mut e, mine);
    assert_eq!(
        kit::zone_of(&e, mine),
        Zone::Graveyard,
        "your own creature stays dead"
    );
}

#[test]
fn unpaid_the_creature_stays_dead() {
    let giant = index::HILL_GIANT;
    let mut e = kit::game_now(SEED, &[card()], &[giant], &[index::LIGHTNING_BOLT], &[]);
    let dead = kit::obj(&e, P1, giant);
    struck_down(&mut e, dead, false);
    assert_eq!(kit::zone_of(&e, dead), Zone::Graveyard);
}
