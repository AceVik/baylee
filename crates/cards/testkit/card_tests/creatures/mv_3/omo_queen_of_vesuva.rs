//! `creatures/mv_3/omo_queen_of_vesuva.rs`, played.

#[allow(clippy::wildcard_imports)] // the parent's vocabulary and helpers
use super::*;
use baylee_cards_dsl::counters::EVERYTHING;
use baylee_core::generated::subtypes::{creature, land};
use baylee_core::mana::ManaColor;
use baylee_core::types::SubtypeSet;

const P0: PlayerId = PlayerId::new(0);
const P1: PlayerId = PlayerId::new(1);

fn omo() -> CardIndex {
    card_index("021b91ea-18d8-4b50-97da-dd003380cd68")
}
fn bears() -> CardIndex {
    card_index("14c8f55d-d177-4c25-a931-ebeb9e6062a0")
}
fn dryad_arbor() -> CardIndex {
    card_index("e996cd67-739c-40f4-b276-0042acf26c71")
}

fn subtypes_of(e: &Engine<RegistryLookup>, id: ObjectId) -> SubtypeSet {
    e.state().object(id).unwrap().characteristics().subtypes
}

fn everything(e: &Engine<RegistryLookup>, id: ObjectId) -> u16 {
    e.state().object(id).unwrap().counters.get(EVERYTHING)
}

/// Goes to the next question for targets and answers it.
#[track_caller]
fn aim(e: &mut Engine<RegistryLookup>, offered: &[ObjectId], at: &[ObjectId]) {
    pass_until(e, |e| matches!(e.pending(), Pending::ChooseTargets { .. }));
    let Pending::ChooseTargets {
        player,
        mut options,
        min,
        max,
        ..
    } = e.pending().clone()
    else {
        unreachable!()
    };
    assert_eq!((player, min, max), (P0, 0, 1), "up to one");
    options.sort_unstable();
    let mut offered = offered.to_vec();
    offered.sort_unstable();
    assert_eq!(options, offered);
    e.apply(
        P0,
        PlayerAction::ChooseTargets {
            objects: at.to_vec(),
            players: vec![],
        },
    )
    .expect("an offered target");
}

#[track_caller]
fn attack_with(e: &mut Engine<RegistryLookup>, id: ObjectId) {
    pass_until(
        e,
        |e| matches!(e.pending(), Pending::ChooseAttackers { player, .. } if *player == P0),
    );
    e.apply(
        P0,
        PlayerAction::DeclareAttackers {
            attackers: vec![(id, Defender::Player(P1))],
        },
    )
    .expect("it attacks");
}

/// Entering, Omo marks a land and a creature of any player. The land is every
/// land type, basic ones and their mana included, and stays what it was; the
/// creature is every creature type. With Omo gone the counters say nothing.
#[test]
fn omo_entering_makes_a_land_and_a_creature_everything() {
    let mut e = Duel::new(SEED, steadfast_guard())
        .battlefield(0, &[forest(), forest(), forest(), plains()])
        .battlefield(1, &[island(), bears()])
        .hand(0, &[omo()])
        .start();
    keep_mulligans(&mut e);
    reach_main_phase(&mut e, P0);
    let forests = mine(&e, P0, forest(), Zone::Battlefield);
    let plains = on_battlefield(&e, P0, plains()).unwrap();
    let island = on_battlefield(&e, P1, island()).unwrap();
    let bears = on_battlefield(&e, P1, bears()).unwrap();
    for source in &forests {
        e.apply(P0, PlayerAction::ActivateManaAbility { source: *source })
            .unwrap();
    }
    cast_with_floating(&mut e, P0, omo());
    let mut lands = forests.clone();
    lands.extend([plains, island]);
    aim(&mut e, &lands, &[plains]);
    let omo_id = on_battlefield(&e, P0, omo()).unwrap();
    aim(&mut e, &[omo_id, bears], &[bears]);
    pass_until(&mut e, stack_is_empty);

    assert_eq!((everything(&e, plains), everything(&e, bears)), (1, 1));
    assert_eq!(subtypes_of(&e, plains), SubtypeSet::EVERY_LAND_TYPE);
    assert_eq!(
        subtypes_of(&e, island),
        SubtypeSet::from_slice(&[land::ISLAND])
    );
    let types_of_bears = subtypes_of(&e, bears);
    for kind in [creature::BEAR, creature::ELF, creature::SLIVER] {
        assert!(types_of_bears.contains(kind), "{kind:?}");
    }
    assert!(!types_of_bears.contains(land::FOREST), "no land type");
    assert!(
        !subtypes_of(&e, omo_id).contains(creature::ELF),
        "no counter"
    );

    // The Plains taps for black, which a Swamp does.
    activate(&mut e, P0, super::plains(), 0);
    let Pending::ChooseColor { options, .. } = e.pending().clone() else {
        panic!("a color is asked for: {:?}", e.pending())
    };
    assert_eq!(options.len(), 5);
    e.apply(P0, PlayerAction::ChooseColor(ManaColor::Black))
        .unwrap();
    assert_eq!(
        e.state().players[0].mana_pool.available(ManaColor::Black),
        1
    );

    bury(&mut e, &[omo_id]);
    e.dev_state_mut(P0).unwrap().refresh_characteristics();
    assert_eq!((everything(&e, plains), everything(&e, bears)), (1, 1));
    assert_eq!(
        subtypes_of(&e, plains),
        SubtypeSet::from_slice(&[land::PLAINS])
    );
    assert_eq!(
        subtypes_of(&e, bears),
        SubtypeSet::from_slice(&[creature::BEAR])
    );
}

/// The same when Omo attacks. Both targets are optional, and with none chosen
/// nobody gets a counter, Omo included.
#[test]
fn omo_attacking_asks_again_and_takes_no_for_an_answer() {
    for chosen in [true, false] {
        let mut e = Duel::new(SEED, steadfast_guard())
            .battlefield(0, &[omo(), forest()])
            .start();
        keep_mulligans(&mut e);
        reach_main_phase(&mut e, P0);
        let omo_id = on_battlefield(&e, P0, omo()).unwrap();
        let forest = on_battlefield(&e, P0, forest()).unwrap();
        attack_with(&mut e, omo_id);
        let (at_land, at_creature) = if chosen {
            (vec![forest], vec![omo_id])
        } else {
            (vec![], vec![])
        };
        aim(&mut e, &[forest], &at_land);
        aim(&mut e, &[omo_id], &at_creature);
        pass_until(&mut e, stack_is_empty);
        let expected = u16::from(chosen);
        assert_eq!(
            (everything(&e, forest), everything(&e, omo_id)),
            (expected, expected)
        );
        assert_eq!(
            subtypes_of(&e, omo_id).contains(creature::GOBLIN),
            chosen,
            "Omo may be the creature"
        );
    }
}

/// A land that is a creature can be both targets. It gets one counter, and is
/// every land type but no other creature type.
#[test]
fn omo_leaves_the_creature_types_of_a_land_creature_alone() {
    let mut e = Duel::new(SEED, steadfast_guard())
        .battlefield(0, &[omo(), dryad_arbor()])
        .start();
    keep_mulligans(&mut e);
    reach_main_phase(&mut e, P0);
    let omo_id = on_battlefield(&e, P0, omo()).unwrap();
    let arbor = on_battlefield(&e, P0, dryad_arbor()).unwrap();
    attack_with(&mut e, omo_id);
    aim(&mut e, &[arbor], &[arbor]);
    aim(&mut e, &[omo_id, arbor], &[arbor]);
    pass_until(&mut e, stack_is_empty);
    assert_eq!(everything(&e, arbor), 1);
    assert_eq!(
        subtypes_of(&e, arbor),
        SubtypeSet::EVERY_LAND_TYPE.union(SubtypeSet::from_slice(&[creature::DRYAD]))
    );
}
