//! `creatures/mv_8/terastodon.rs`, played.

#[allow(clippy::wildcard_imports)] // the parent's vocabulary and helpers
use super::*;
use baylee_card_testkit::card_tests::partials_w2c_kit::float;
use baylee_core::generated::index;
use baylee_core::generated::subtypes::creature;
use baylee_core::mana::ManaColor;

const P0: PlayerId = PlayerId::new(0);
const P1: PlayerId = PlayerId::new(1);

fn terastodon() -> CardIndex {
    card_index("17975a20-2c13-4325-be1e-0bcda5063a2d")
}

fn table(mine: &[CardIndex], hand: &[CardIndex], theirs: &[CardIndex]) -> Engine<RegistryLookup> {
    let mut held = vec![terastodon()];
    held.extend(hand);
    let mut e = Duel::new(SEED, steadfast_guard())
        .battlefield(0, mine)
        .hand(0, &held)
        .battlefield(1, theirs)
        .start();
    keep_mulligans(&mut e);
    reach_main_phase(&mut e, P0);
    e
}

/// Casts it, names `targets` as its ability goes on the stack and says
/// `destroy` as it resolves.
#[track_caller]
fn stomp(e: &mut Engine<RegistryLookup>, targets: &[ObjectId], destroy: bool) -> Vec<ObjectId> {
    float(e, P0, ManaColor::Green, 8);
    cast_with_floating(e, P0, terastodon());
    pass_until(e, |e| matches!(e.pending(), Pending::ChooseTargets { .. }));
    let Pending::ChooseTargets {
        player,
        options,
        min,
        max,
        ..
    } = e.pending().clone()
    else {
        unreachable!()
    };
    assert_eq!((player, min), (P0, 0));
    assert_eq!(usize::try_from(max).unwrap(), 3.min(options.len()));
    e.apply(
        P0,
        PlayerAction::ChooseTargets {
            objects: targets.to_vec(),
            players: vec![],
        },
    )
    .expect("noncreature permanents");
    pass_until(e, |e| {
        matches!(e.pending(), Pending::YesNo { .. }) || stack_is_empty(e)
    });
    for target in targets {
        let object = e.state().object(*target).unwrap();
        assert_eq!(object.zone, Zone::Battlefield, "nothing before the yes");
    }
    if matches!(e.pending(), Pending::YesNo { .. }) {
        e.apply(P0, PlayerAction::YesNo(destroy)).unwrap();
    }
    pass_until(e, stack_is_empty);
    options
}

#[track_caller]
fn elephants(e: &Engine<RegistryLookup>) -> (usize, usize) {
    let of = |seat| {
        let tokens: Vec<_> = tokens_of(e, seat)
            .into_iter()
            .filter(|id| types(e, *id).contains(baylee_core::types::TypeSet::CREATURE))
            .collect();
        for token in &tokens {
            let seen = e.state().object(*token).unwrap().characteristics();
            assert!(seen.subtypes.contains(creature::ELEPHANT));
            assert!(seen.colors.contains(baylee_core::color::Color::Green));
            assert_eq!(pt(e, *token), (3, 3));
        }
        tokens.len()
    };
    (of(P0), of(P1))
}

/// Up to three permanents that are no creatures, whoever controls them; each
/// player gets an Elephant for each they lost.
#[test]
fn terastodon_trades_permanents_for_elephants() {
    let mut e = table(
        &[forest(), index::ORNITHOPTER],
        &[],
        &[island(), index::SOL_RING, steadfast_guard()],
    );
    let forest = on_battlefield(&e, P0, forest()).unwrap();
    let island = on_battlefield(&e, P1, island()).unwrap();
    let ring = on_battlefield(&e, P1, index::SOL_RING).unwrap();
    let options = stomp(&mut e, &[forest, island, ring], true);
    assert_eq!(options.len(), 3, "no creature, an artifact one neither");
    for id in [forest, island, ring] {
        assert_eq!(e.state().object(id).unwrap().zone, Zone::Graveyard);
    }
    assert_eq!(elephants(&e), (1, 2));
    let id = on_battlefield(&e, P0, terastodon()).unwrap();
    assert_eq!(pt(&e, id), (9, 9));
}

/// The choice is made as the ability resolves. A no, or no targets, destroys
/// nothing and nobody gets an Elephant.
#[test]
fn terastodon_need_not_destroy_anything() {
    for named in [true, false] {
        let mut e = table(&[], &[], &[island()]);
        let island = on_battlefield(&e, P1, island()).unwrap();
        let targets = if named { vec![island] } else { vec![] };
        stomp(&mut e, &targets, !named);
        assert_eq!(e.state().object(island).unwrap().zone, Zone::Battlefield);
        assert_eq!(elephants(&e), (0, 0));
    }
}

/// An indestructible permanent is not put into a graveyard, and one that is
/// exiled instead neither. Only what was gets an Elephant.
#[test]
fn terastodon_gives_no_elephant_for_what_reached_no_graveyard() {
    let mut e = table(&[], &[], &[index::DARKSTEEL_CITADEL, island()]);
    let citadel = on_battlefield(&e, P1, index::DARKSTEEL_CITADEL).unwrap();
    let land = on_battlefield(&e, P1, island()).unwrap();
    stomp(&mut e, &[citadel, land], true);
    assert_eq!(e.state().object(citadel).unwrap().zone, Zone::Battlefield);
    assert_eq!(elephants(&e), (0, 1));

    let mut e = table(&[index::REST_IN_PEACE], &[], &[island(), forest()]);
    let land = on_battlefield(&e, P1, island()).unwrap();
    let forest = on_battlefield(&e, P1, forest()).unwrap();
    stomp(&mut e, &[land, forest], true);
    assert_eq!(e.state().object(land).unwrap().zone, Zone::Exile);
    assert_eq!(elephants(&e), (0, 0));
}

/// A token goes to the graveyard before it is gone (CR 111.7), and a stolen
/// permanent had the controller who stole it.
#[test]
fn terastodon_pays_the_player_who_controlled_the_permanent() {
    let mut e = table(&[], &[index::ANNEX, index::STRIKE_IT_RICH], &[island()]);
    let island = on_battlefield(&e, P1, island()).unwrap();
    float(&mut e, P0, ManaColor::Red, 1);
    cast_with_floating(&mut e, P0, index::STRIKE_IT_RICH);
    pass_until(&mut e, stack_is_empty);
    let treasure = tokens_of(&e, P0)[0];
    float(&mut e, P0, ManaColor::Blue, 4);
    cast_with_floating(&mut e, P0, index::ANNEX);
    if matches!(e.pending(), Pending::ChooseTargets { .. }) {
        e.apply(
            P0,
            PlayerAction::ChooseTargets {
                objects: vec![island],
                players: vec![],
            },
        )
        .unwrap();
    }
    pass_until(&mut e, stack_is_empty);
    assert_eq!(e.state().object(island).unwrap().controller, P0);
    stomp(&mut e, &[treasure, island], true);
    assert!(
        e.state()
            .zones
            .contains(island, ZoneLocation::Graveyard(P1))
    );
    assert_eq!(elephants(&e), (2, 0));
}
