//! `sorceries/mv_3/march_from_velis_vel.rs`, played.

#[allow(clippy::wildcard_imports)] // the parent's vocabulary and helpers
use super::*;
use baylee_card_testkit::card_tests::partials_w2c_kit::float;
use baylee_cards_dsl::counters::EVERYTHING;
use baylee_core::generated::index;
use baylee_core::generated::subtypes::{ALL_LAND_TYPES, land};
use baylee_core::ids::SubtypeId;
use baylee_core::mana::ManaColor;
use baylee_core::types::{SubtypeSet, TypeSet};

const P0: PlayerId = PlayerId::new(0);
const P1: PlayerId = PlayerId::new(1);

fn march() -> CardIndex {
    card_index("25ba6f57-3d50-4c3e-ab55-284e91d684a6")
}
fn bears() -> CardIndex {
    card_index("14c8f55d-d177-4c25-a931-ebeb9e6062a0")
}
fn desert() -> CardIndex {
    card_index("195107ad-879d-4b02-a44a-a3ba70fedf88")
}
fn simic_guildgate() -> CardIndex {
    card_index("e8705df9-6439-4930-91b6-229f818559af")
}
fn hydroid_krasis() -> CardIndex {
    card_index("6bd872b2-5c40-4e11-9a7f-0136a51b0642")
}
fn omo() -> CardIndex {
    card_index("021b91ea-18d8-4b50-97da-dd003380cd68")
}

fn table(mine: &[CardIndex]) -> Engine<RegistryLookup> {
    let mut e = Duel::new(SEED, index::STEADFAST_GUARD)
        .battlefield(0, mine)
        .battlefield(1, &[bears(), desert()])
        .hand(0, &[march()])
        .start();
    keep_mulligans(&mut e);
    reach_main_phase(&mut e, P0);
    e
}

/// Casts the March from where it is at `target` and names `kind`.
#[track_caller]
fn cast(e: &mut Engine<RegistryLookup>, card: ObjectId, target: ObjectId, kind: SubtypeId) {
    e.apply(P0, PlayerAction::CastSpell { card })
        .expect("the March is castable");
    let Pending::ChooseTargets { options, .. } = e.pending().clone() else {
        panic!("a target is asked for: {:?}", e.pending())
    };
    for option in options {
        let object = e.state().object(option).unwrap();
        assert_eq!(object.controller, P0, "a creature of mine");
    }
    e.apply(
        P0,
        PlayerAction::ChooseTargets {
            objects: vec![target],
            players: vec![],
        },
    )
    .expect("my creature");
    pass_until(e, |e| matches!(e.pending(), Pending::ChooseSubtype { .. }));
    let Pending::ChooseSubtype { player, options } = e.pending().clone() else {
        unreachable!()
    };
    assert_eq!(player, P0);
    assert_eq!(
        SubtypeSet::from_slice(&options).union(SubtypeSet::BASIC_LANDS),
        ALL_LAND_TYPES
    );
    assert!(!options.contains(&land::FOREST), "nonbasic");
    e.apply(P0, PlayerAction::ChooseSubtype(kind)).unwrap();
    pass_until(e, stack_is_empty);
}

fn name(e: &Engine<RegistryLookup>, id: ObjectId) -> String {
    let name = e.state().object(id).unwrap().characteristics().name;
    e.state().names.get(name).to_string()
}

/// My Deserts become Bears with haste until end of turn and can attack; a land
/// of another type, one of another player's and the Bears themselves do not
/// change. The copies take what is printed on the Bears, not their counter.
/// Then the card comes back from the graveyard for {4}{U} and is exiled.
#[test]
fn the_march_turns_deserts_into_hasty_bears_twice() {
    let mut e = table(&[bears(), desert(), desert(), simic_guildgate(), forest()]);
    let original = on_battlefield(&e, P0, bears()).unwrap();
    let deserts = mine(&e, P0, desert(), Zone::Battlefield);
    let others = [
        on_battlefield(&e, P0, simic_guildgate()).unwrap(),
        on_battlefield(&e, P0, forest()).unwrap(),
        on_battlefield(&e, P1, desert()).unwrap(),
    ];
    let state = e.dev_state_mut(P0).unwrap();
    let counters = &mut state.object_mut(original).unwrap().counters;
    counters.add(baylee_cards_dsl::CounterKind::P1P1, 1);
    state.refresh_characteristics();
    float(&mut e, P0, ManaColor::Blue, 3);
    let card = in_hand(&e, P0, march()).unwrap();
    cast(&mut e, card, original, land::DESERT);

    for id in &deserts {
        assert_eq!(name(&e, *id), "Grizzly Bears");
        assert_eq!(types(&e, *id), TypeSet::CREATURE, "no land any more");
        assert_eq!(pt(&e, *id), (2, 2));
        assert!(keywords(&e, *id).contains(KeywordSet::HASTE));
    }
    for id in others {
        assert!(types(&e, id).contains(TypeSet::LAND));
        assert!(!types(&e, id).contains(TypeSet::CREATURE));
        assert!(!keywords(&e, id).contains(KeywordSet::HASTE));
    }
    assert_eq!(pt(&e, original), (3, 3));
    assert!(!keywords(&e, original).contains(KeywordSet::HASTE));

    pass_until(&mut e, |e| {
        matches!(e.pending(), Pending::ChooseAttackers { .. })
    });
    e.apply(
        P0,
        PlayerAction::DeclareAttackers {
            attackers: deserts
                .iter()
                .map(|id| (*id, Defender::Player(P1)))
                .collect(),
        },
    )
    .expect("the lands that were there attack");
    pass_until(&mut e, |e| {
        e.state().turn.phase == Phase::SecondMain && stack_is_empty(e)
    });
    assert_eq!(e.state().players[1].life, 16);

    // The next turn they are Deserts again, and the graveyard offers the card.
    reach_their_main_phase(&mut e, P1);
    for id in &deserts {
        assert_eq!(name(&e, *id), "Desert");
        assert_eq!(types(&e, *id), TypeSet::LAND);
        assert!(!keywords(&e, *id).contains(KeywordSet::HASTE));
    }
    reach_their_main_phase(&mut e, P0);
    let card = in_graveyard(&e, P0, march()).expect("cast once");
    float(&mut e, P0, ManaColor::Blue, 4);
    assert!(!priority_offer(&e).castable.contains(&card), "{{4}}{{U}}");
    float(&mut e, P0, ManaColor::Blue, 1);
    cast(&mut e, card, original, land::GATE);
    assert_eq!(name(&e, others[0]), "Grizzly Bears");
    assert_eq!(name(&e, deserts[0]), "Desert", "not that type");
    assert_eq!(e.state().object(card).unwrap().zone, Zone::Exile);
}

/// A land with an everything counter is of whatever type is named, and only
/// what is copiable is copied: a Krasis of five counters makes lands of 0/0,
/// which die.
#[test]
fn the_march_reads_the_lands_as_they_are_and_copies_what_is_printed() {
    for survives in [true, false] {
        let mut e = Duel::new(SEED, index::STEADFAST_GUARD)
            .battlefield(0, &[omo(), bears(), forest(), simic_guildgate()])
            .hand(0, &[march(), hydroid_krasis()])
            .start();
        keep_mulligans(&mut e);
        reach_main_phase(&mut e, P0);
        let target = if survives {
            on_battlefield(&e, P0, bears()).unwrap()
        } else {
            let krasis = in_hand(&e, P0, hydroid_krasis()).unwrap();
            float(&mut e, P0, ManaColor::Green, 7);
            float(&mut e, P0, ManaColor::Blue, 1);
            e.apply(P0, PlayerAction::CastSpell { card: krasis })
                .unwrap();
            e.apply(P0, PlayerAction::ChooseNumber(5)).unwrap();
            pass_until(&mut e, stack_is_empty);
            assert_eq!(pt(&e, krasis), (5, 5));
            krasis
        };
        let forest = on_battlefield(&e, P0, forest()).unwrap();
        let gate = on_battlefield(&e, P0, simic_guildgate()).unwrap();
        let state = e.dev_state_mut(P0).unwrap();
        state
            .object_mut(forest)
            .unwrap()
            .counters
            .add(EVERYTHING, 1);
        state.refresh_characteristics();
        float(&mut e, P0, ManaColor::Blue, 3);
        let card = in_hand(&e, P0, march()).unwrap();
        cast(&mut e, card, target, land::SPHERE);
        let expected = if survives {
            Zone::Battlefield
        } else {
            Zone::Graveyard
        };
        assert_eq!(e.state().object(forest).unwrap().zone, expected);
        if survives {
            assert_eq!(name(&e, forest), "Grizzly Bears");
        }
        assert_eq!(name(&e, gate), "Simic Guildgate");
    }
}
