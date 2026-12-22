//! `cards/creatures/mv_4/mind_maggots.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;
use baylee_core::generated::index;
use baylee_core::preset::RULES_REVISION;

fn mind_maggots() -> CardIndex {
    card_index("fcaa5a54-eb73-4d78-96a3-826d1902f642")
}

/// Mind Maggots cast with a Gray Ogre, a Hill Giant, a Grizzly Bears and a
/// Forest in hand, at its discard question.
fn enter(revision: u16) -> (Engine<RegistryLookup>, Vec<ObjectId>) {
    let creatures = [gray_ogre(), index::HILL_GIANT, index::GRIZZLY_BEARS];
    let mut hand = vec![mind_maggots(), forest()];
    hand.extend(creatures);
    let mut e = lk::game_at(revision, SEED, &[], &[], &hand, &[]);
    let held = creatures
        .iter()
        .map(|c| in_hand(&e, lk::P0, *c).unwrap())
        .collect();
    lk::float(&mut e, lk::P0, &[(ManaColor::Black, 4)]);
    cast_with_floating(&mut e, lk::P0, mind_maggots());
    pass_until(&mut e, |e| {
        matches!(
            e.pending(),
            Pending::ChooseCards { .. } | Pending::YesNo { .. }
        )
    });
    (e, held)
}

/// "When this creature enters, discard any number of creature cards. For each
/// card discarded this way, put two +1/+1 counters on this creature." None,
/// two or all three creature cards may go, never the land. Below revision 6
/// it was all of them or none.
#[test]
fn mind_maggots_grows_by_two_for_each_creature_card_discarded() {
    for n in [0_usize, 2, 3] {
        let (mut e, held) = enter(RULES_REVISION);
        let Pending::ChooseCards {
            player,
            options,
            min,
            max,
            ..
        } = e.pending().clone()
        else {
            unreachable!()
        };
        assert_eq!((player, min, max), (lk::P0, 0, 3), "any number");
        assert!(options.len() == 3 && held.iter().all(|c| options.contains(c)));
        e.apply(
            lk::P0,
            PlayerAction::ChooseObjects {
                objects: held[..n].to_vec(),
            },
        )
        .unwrap();
        lk::settle(&mut e);
        assert!(
            held[..n]
                .iter()
                .all(|c| lk::zone_of(&e, *c) == Zone::Graveyard)
        );
        assert!(held[n..].iter().all(|c| lk::zone_of(&e, *c) == Zone::Hand));
        let size = 2 + 2 * i16::try_from(n).unwrap();
        let maggots = lk::obj(&e, lk::P0, mind_maggots());
        assert_eq!(pt(&e, maggots), (size, size));
    }

    let (mut e, held) = enter(5);
    lk::yes_no(&mut e, true);
    lk::drive(&mut e, &held[..1], true, 0);
    lk::settle(&mut e);
    let gone = |c: &&ObjectId| lk::zone_of(&e, **c) == Zone::Graveyard;
    assert_eq!(held.iter().filter(gone).count(), 3, "all of them or none");
    assert_eq!(pt(&e, lk::obj(&e, lk::P0, mind_maggots())), (8, 8));
}
