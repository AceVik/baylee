//! `planeswalkers/mv_2/nissa_steward_of_elements.rs`, played.

#[allow(clippy::wildcard_imports)] // the parent's vocabulary and helpers
use super::*;
use baylee_card_testkit::card_tests::partials_w2c_kit::float;
use baylee_cards_dsl::CounterKind;
use baylee_core::generated::index;
use baylee_core::generated::subtypes::{creature, land};
use baylee_core::mana::ManaColor;
use baylee_core::preset::RULES_REVISION;
use baylee_core::types::TypeSet;

const P0: PlayerId = PlayerId::new(0);
const P1: PlayerId = PlayerId::new(1);

fn nissa() -> CardIndex {
    card_index("fdb96b5c-ecac-4db3-8b9a-24f824149f91")
}
fn bears() -> CardIndex {
    card_index("14c8f55d-d177-4c25-a931-ebeb9e6062a0")
}
fn colossal_dreadmaw() -> CardIndex {
    card_index("08c7db90-c0cf-4482-b7ee-bb033e5996d2")
}
fn doubling_season() -> CardIndex {
    card_index("01546b7d-a233-4176-8843-d732074dc5b6")
}
fn boomerang() -> CardIndex {
    card_index("dc4a4996-108a-4aac-850f-2d9f76403446")
}

fn start(mine: &[CardIndex], hand: &[CardIndex]) -> Engine<RegistryLookup> {
    let mut held = vec![nissa()];
    held.extend(hand);
    let mut e = Duel::new(SEED, index::STEADFAST_GUARD)
        .at_revision(RULES_REVISION)
        .battlefield(0, mine)
        .hand(0, &held)
        .battlefield(1, &[island(), island()])
        .hand(1, &[boomerang()])
        .start();
    keep_mulligans(&mut e);
    reach_main_phase(&mut e, P0);
    e
}

/// Casts Nissa for an X of `x` and lets her resolve.
#[track_caller]
fn cast(e: &mut Engine<RegistryLookup>, x: u32) -> ObjectId {
    float(e, P0, ManaColor::Green, x + 1);
    float(e, P0, ManaColor::Blue, 1);
    let card = in_hand(e, P0, nissa()).unwrap();
    e.apply(P0, PlayerAction::CastSpell { card }).unwrap();
    e.apply(P0, PlayerAction::ChooseNumber(x)).unwrap();
    pass_until(e, stack_is_empty);
    card
}

fn loyalty(e: &Engine<RegistryLookup>, id: ObjectId) -> u16 {
    e.state()
        .object(id)
        .unwrap()
        .counters
        .get(CounterKind::Loyalty)
}

/// Her loyalty is X: none and she is put into the graveyard at once, and
/// Doubling Season doubles it like any loyalty she enters with.
#[test]
fn nissa_enters_with_x_loyalty() {
    for (x, season, expected) in [(3, false, 3), (1, false, 1), (2, true, 4)] {
        let board = if season {
            vec![doubling_season()]
        } else {
            vec![]
        };
        let mut e = start(&board, &[]);
        let id = cast(&mut e, x);
        assert_eq!(e.state().object(id).unwrap().zone, Zone::Battlefield);
        assert_eq!(loyalty(&e, id), expected);
    }
    let mut e = start(&[], &[]);
    let id = cast(&mut e, 0);
    assert_eq!(e.state().object(id).unwrap().zone, Zone::Graveyard);
}

/// +2 scries two: one card away, the other stays.
#[test]
fn nissa_scries() {
    let mut e = start(&[], &[forest(), lightning_bolt()]);
    let id = cast(&mut e, 1);
    let keep = hand_to_library_top(&mut e, P0, forest());
    let away = hand_to_library_top(&mut e, P0, lightning_bolt());
    let library = library_size(&e, P0);
    activate(&mut e, P0, nissa(), 0);
    assert_eq!(loyalty(&e, id), 3);
    pass_until(&mut e, |e| matches!(e.pending(), Pending::Arrange { .. }));
    let Pending::Arrange { cards, piles, .. } = e.pending().clone() else {
        unreachable!()
    };
    assert_eq!((cards.len(), piles), (2, scry_piles(2)));
    e.apply(P0, look_answer(&cards, &[away])).unwrap();
    pass_until(&mut e, stack_is_empty);
    let order = e.state().zones.list(ZoneLocation::Library(P0)).clone();
    assert_eq!((order.len(), order.last()), (library, Some(&keep)));
    assert_eq!(order.first(), Some(&away));
}

/// What a 0 offers of the card on top: `None` if it may not be put down.
#[track_caller]
fn look(e: &mut Engine<RegistryLookup>, take: bool) -> Option<ObjectId> {
    activate(e, P0, nissa(), 1);
    pass_until(e, |e| {
        matches!(e.pending(), Pending::ChooseCards { .. }) || stack_is_empty(e)
    });
    let Pending::ChooseCards {
        player,
        options,
        min,
        ..
    } = e.pending().clone()
    else {
        panic!("the card is shown, fitting or not: {:?}", e.pending())
    };
    assert_eq!((player, min), (P0, 0), "you may");
    let library = e.state().zones.list(ZoneLocation::Library(P0));
    assert_eq!(e.inspected_cards(), &library[library.len() - 1..]);
    let found = options.first().copied();
    e.apply(
        P0,
        PlayerAction::ChooseObjects {
            objects: found.into_iter().filter(|_| take).collect(),
        },
    )
    .unwrap();
    pass_until(e, stack_is_empty);
    found
}

/// A land, or a creature whose mana value her loyalty reaches, may be put onto
/// the battlefield. Anything else, and a card she is not given, stays on top.
#[test]
fn nissa_puts_the_top_card_onto_the_battlefield() {
    for (top, x, take, fits) in [
        (forest(), 1, true, true),
        (forest(), 1, false, true),
        (bears(), 2, true, true),
        (bears(), 1, true, false),
        (lightning_bolt(), 5, true, false),
        (colossal_dreadmaw(), 5, true, false),
        (colossal_dreadmaw(), 6, true, true),
    ] {
        let mut e = start(&[], &[top]);
        let id = cast(&mut e, x);
        let card = hand_to_library_top(&mut e, P0, top);
        let offered = look(&mut e, take);
        assert_eq!(offered, fits.then_some(card), "{top:?} for {x}");
        assert_eq!(loyalty(&e, id), u16::try_from(x).unwrap());
        let object = e.state().object(card).unwrap();
        if fits && take {
            assert_eq!((object.zone, object.controller), (Zone::Battlefield, P0));
            assert!(!is_tapped(&e, card));
        } else {
            let library = e.state().zones.list(ZoneLocation::Library(P0));
            assert_eq!(library.last(), Some(&card), "it stays on top");
        }
    }
}

/// Returned to the hand in response, she is asked for the loyalty she last
/// had.
#[test]
fn nissa_remembers_her_loyalty() {
    for (x, fits) in [(2, true), (1, false)] {
        let mut e = start(&[], &[bears()]);
        let id = cast(&mut e, x);
        let card = hand_to_library_top(&mut e, P0, bears());
        activate(&mut e, P0, nissa(), 1);
        pass_until(
            &mut e,
            |e| matches!(e.pending(), Pending::Priority { player, .. } if *player == P1),
        );
        tap_all_mana(&mut e, P1);
        let boomerang = in_hand(&e, P1, boomerang()).unwrap();
        e.apply(P1, PlayerAction::CastSpell { card: boomerang })
            .unwrap();
        e.apply(
            P1,
            PlayerAction::ChooseTargets {
                objects: vec![id],
                players: vec![],
            },
        )
        .unwrap();
        pass_until(&mut e, |e| {
            matches!(e.pending(), Pending::ChooseCards { .. }) || stack_is_empty(e)
        });
        assert_eq!(e.state().object(id).unwrap().zone, Zone::Hand);
        let offered = match e.pending() {
            Pending::ChooseCards { options, .. } => options.contains(&card),
            _ => false,
        };
        assert_eq!(offered, fits, "{x}");
    }
}

/// −6 untaps up to two lands of mine and makes them 5/5 Elementals that fly
/// and attack at once; the next turn they are only lands again.
#[test]
fn nissa_wakes_two_lands() {
    let mut e = start(&[forest(), forest(), forest()], &[]);
    let id = cast(&mut e, 6);
    let lands = mine(&e, P0, forest(), Zone::Battlefield);
    for land in &lands {
        e.apply(P0, PlayerAction::ActivateManaAbility { source: *land })
            .unwrap();
    }
    activate(&mut e, P0, nissa(), 2);
    let Pending::ChooseTargets {
        options, min, max, ..
    } = e.pending().clone()
    else {
        panic!("lands are asked for: {:?}", e.pending())
    };
    assert_eq!((options.len(), min, max), (3, 0, 2), "my lands");
    e.apply(
        P0,
        PlayerAction::ChooseTargets {
            objects: lands[..2].to_vec(),
            players: vec![],
        },
    )
    .unwrap();
    pass_until(&mut e, stack_is_empty);
    assert_eq!(e.state().object(id).unwrap().zone, Zone::Graveyard);
    for land in &lands[..2] {
        assert!(!is_tapped(&e, *land));
        assert_eq!(pt(&e, *land), (5, 5));
        assert_eq!(types(&e, *land), TypeSet::LAND.union(TypeSet::CREATURE));
        let words = keywords(&e, *land);
        assert!(words.contains(KeywordSet::FLYING) && words.contains(KeywordSet::HASTE));
        let subtypes = e.state().object(*land).unwrap().characteristics().subtypes;
        assert!(subtypes.contains(creature::ELEMENTAL) && subtypes.contains(land::FOREST));
    }
    assert!(is_tapped(&e, lands[2]));
    assert_eq!(types(&e, lands[2]), TypeSet::LAND);
    pass_until(&mut e, |e| {
        matches!(e.pending(), Pending::ChooseAttackers { .. })
    });
    e.apply(
        P0,
        PlayerAction::DeclareAttackers {
            attackers: lands[..2]
                .iter()
                .map(|land| (*land, Defender::Player(P1)))
                .collect(),
        },
    )
    .expect("they have haste");
    reach_their_main_phase(&mut e, P1);
    assert_eq!(e.state().players[1].life, 10);
    for land in &lands {
        assert_eq!(types(&e, *land), TypeSet::LAND);
    }
}
