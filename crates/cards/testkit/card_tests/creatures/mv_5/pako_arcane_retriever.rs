//! Pako, Arcane Retriever — {3}{R}{G} — Legendary Creature — Elemental Dog (3/3)
//! It fetches from every library and grows on what is no creature.

use super::*;
use baylee_card_testkit::card_tests::legends_kit as kit;
use baylee_card_testkit::card_tests::partials_w1b_kit::drive;
use baylee_core::generated::index;
use kit::{P0, P1};

fn card() -> CardIndex {
    card_index("680a3e17-5144-4e97-bc59-9f5fc3ad6514")
}

/// "Partner with Haldan, Avid Arcanist": Haldan comes out of the library. "Haste":
/// it attacks at once. "Whenever Pako attacks, exile the top card of each
/// player's library and put a fetch counter on each of them. Put a +1/+1 counter
/// on Pako for each noncreature card exiled this way." A Bolt and a creature
/// card make one counter.
#[test]
fn it_finds_haldan_and_fetches_from_both_libraries() {
    let (haldan, bolt, bears) = (
        index::HALDAN_AVID_ARCANIST,
        index::LIGHTNING_BOLT,
        index::GRIZZLY_BEARS,
    );
    let mut e = kit::game_now(SEED, &[], &[], &[card(), haldan, bolt], &[bears]);
    let friend = kit::put_on_top(&mut e, P0, haldan);
    kit::float(
        &mut e,
        P0,
        &[
            (ManaColor::Red, 1),
            (ManaColor::Green, 1),
            (ManaColor::Colorless, 3),
        ],
    );
    cast_with_floating(&mut e, P0, card());
    let done = |e: &Engine<RegistryLookup>| {
        stack_is_empty(e) && matches!(e.pending(), Pending::Priority { .. })
    };
    drive(&mut e, done, |_, pending| match pending {
        Pending::ChooseTargets { .. } => Some(PlayerAction::ChooseTargets {
            objects: vec![],
            players: vec![P0],
        }),
        Pending::YesNo { .. } => Some(PlayerAction::YesNo(true)),
        Pending::ChooseCards { options, .. } => {
            assert_eq!(options.as_slice(), &[friend][..]);
            Some(PlayerAction::ChooseObjects {
                objects: vec![friend],
            })
        }
        _ => None,
    });
    assert_eq!(kit::zone_of(&e, friend), Zone::Hand);

    let pako = kit::obj(&e, P0, card());
    let mine = kit::put_on_top(&mut e, P0, bolt);
    let theirs = kit::put_on_top(&mut e, P1, bears);
    assert!(kit::attackers_offered(&mut e).contains(&pako), "haste");
    e.apply(
        P0,
        PlayerAction::DeclareAttackers {
            attackers: vec![(pako, Defender::Player(P1))],
        },
    )
    .unwrap();
    drive(&mut e, done, |_, _| None);
    for id in [mine, theirs] {
        assert_eq!(kit::zone_of(&e, id), Zone::Exile);
        assert_eq!(counters_on(&e, id, baylee_cards_dsl::counters::FETCH), 1);
    }
    assert_eq!(counters_on(&e, pako, CounterKind::P1P1), 1);
}
