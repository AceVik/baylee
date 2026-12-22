//! `cards/creatures/mv_2/deeproot_wayfinder.rs`, played.

#[allow(clippy::wildcard_imports)] // the parent's vocabulary and helpers
use super::*;
use baylee_card_testkit::card_tests::legends_kit as kit;
use baylee_core::generated::index;
use baylee_engine::choice::ArrangePrompt;
use kit::{P0, P1};

fn wayfinder() -> CardIndex {
    card_index("3ec767f2-40ba-46c9-b7cd-5821986dda0c")
}

/// Attacks `defender`, blocks with `blocker` if there is one, and tells
/// whether the surveil comes before the second main phase.
fn surveils(e: &mut Engine<RegistryLookup>, defender: Defender, blocker: Option<ObjectId>) -> bool {
    let scout = kit::obj(e, P0, wayfinder());
    assert!(kit::attackers_offered(e).contains(&scout));
    e.apply(
        P0,
        PlayerAction::DeclareAttackers {
            attackers: vec![(scout, defender)],
        },
    )
    .unwrap();
    if let Some(blocker) = blocker {
        pass_until(e, |e| matches!(e.pending(), Pending::ChooseBlockers { .. }));
        kit::block(e, &[(blocker, scout)]);
    }
    pass_until(e, |e| {
        matches!(e.pending(), Pending::Arrange { .. }) || e.state().turn.phase == Phase::SecondMain
    });
    matches!(e.pending(), Pending::Arrange { .. })
}

/// Surveils one Forest into the graveyard, and returns it with the land
/// question that follows.
fn bin_the_forest(e: &mut Engine<RegistryLookup>) -> (ObjectId, Vec<ObjectId>) {
    let Pending::Arrange {
        player,
        cards,
        prompt: ArrangePrompt::Surveil,
        ..
    } = e.pending().clone()
    else {
        panic!("a surveil, got {:?}", e.pending());
    };
    assert_eq!((player, cards.len()), (P0, 1));
    e.apply(P0, look_answer(&cards, &cards)).unwrap();
    let Pending::ChooseCards {
        player: P0,
        options,
        min: 0,
        max: 1,
        ..
    } = e.pending().clone()
    else {
        panic!("you may return one land, got {:?}", e.pending());
    };
    (cards[0], options)
}

#[test]
fn a_hit_on_a_player_surveils_and_may_return_the_land_tapped() {
    for returned in [true, false] {
        let mut e = kit::game_now(SEED, &[wayfinder()], &[], &[index::GRIZZLY_BEARS], &[]);
        let bears = in_hand(&e, P0, index::GRIZZLY_BEARS).unwrap();
        e.dev_state_mut(P0)
            .unwrap()
            .move_object(
                bears,
                ZoneLocation::Graveyard(P0),
                baylee_engine::zone::ZonePosition::Top,
                baylee_engine::event::Cause::Effect,
            )
            .unwrap();
        assert!(surveils(&mut e, Defender::Player(P1), None));
        assert_eq!(kit::life(&e, P1), 18);
        assert_eq!(kit::zone_of(&e, bears), Zone::Graveyard);
        let (forest, options) = bin_the_forest(&mut e);
        assert_eq!(options, [forest], "the land, and no creature card");
        let objects = if returned { vec![forest] } else { vec![] };
        e.apply(P0, PlayerAction::ChooseObjects { objects })
            .unwrap();
        if returned {
            assert_eq!(kit::zone_of(&e, forest), Zone::Battlefield);
            assert!(kit::tapped(&e, forest));
        } else {
            assert_eq!(kit::zone_of(&e, forest), Zone::Graveyard);
        }
    }
}

#[test]
fn a_hit_on_a_battle_does_the_same() {
    let siege = index::INVASION_OF_BELENON;
    let mut e = kit::game_now(SEED, &[wayfinder()], &[], &[siege], &[]);
    kit::float(&mut e, P0, &[(ManaColor::White, 3)]);
    kit::cast_at(&mut e, P0, siege, &[], &[]);
    let battle = kit::obj(&e, P0, siege);
    assert!(surveils(&mut e, Defender::Battle(battle), None));
    assert_eq!(counters_on(&e, battle, CounterKind::Defense), 3);
    assert_eq!(kit::life(&e, P1), 20);
    let (forest, _) = bin_the_forest(&mut e);
    let objects = vec![forest];
    e.apply(P0, PlayerAction::ChooseObjects { objects })
        .unwrap();
    assert_eq!(kit::zone_of(&e, forest), Zone::Battlefield);
}

#[test]
fn a_blocker_or_a_planeswalker_takes_the_damage_without_a_trigger() {
    let mut e = kit::game_now(SEED, &[wayfinder()], &[index::GRIZZLY_BEARS], &[], &[]);
    let bears = kit::obj(&e, P1, index::GRIZZLY_BEARS);
    assert!(!surveils(&mut e, Defender::Player(P1), Some(bears)));
    assert_eq!(kit::zone_of(&e, bears), Zone::Graveyard, "it was dealt 2");

    let walker = index::LILIANA_OF_THE_VEIL;
    let mut e = kit::game_now(SEED, &[wayfinder()], &[walker], &[], &[]);
    let liliana = kit::obj(&e, P1, walker);
    let state = e.dev_state_mut(P1).unwrap();
    let counters = &mut state.object_mut(liliana).unwrap().counters;
    counters.set(CounterKind::Loyalty, 5);
    e.refresh_offer();
    assert!(!surveils(&mut e, Defender::Planeswalker(liliana), None));
    assert_eq!(counters_on(&e, liliana, CounterKind::Loyalty), 3);
}
