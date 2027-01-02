//! `enchantments/mv_4/desert_warfare.rs`, played.

#[allow(clippy::wildcard_imports)] // the parent's vocabulary and helpers
use super::*;
use baylee_core::generated::index;
use baylee_core::generated::subtypes::creature;
use baylee_core::mana::ManaColor;
use baylee_engine::turn::Step;

const P0: PlayerId = PlayerId::new(0);
const P1: PlayerId = PlayerId::new(1);

fn desert_warfare() -> CardIndex {
    card_index("de301ef8-8ba0-423d-9117-a8492a58d01b")
}
fn desert() -> CardIndex {
    card_index("195107ad-879d-4b02-a44a-a3ba70fedf88")
}
/// Sacrifice a land: you gain 2 life.
fn zuran_orb() -> CardIndex {
    card_index("08cb8a30-9cb4-4517-bee5-8848aa60d1a2")
}
/// Discard a card: it gets +1/+1.
fn wild_mongrel() -> CardIndex {
    card_index("e9441ab3-7a17-4f9b-a873-e5e82f6e9690")
}
/// Mills three cards as it enters.
fn stitcher_s_supplier() -> CardIndex {
    card_index("7fd61a18-6e4f-40c5-aa00-3d101ec1ec82")
}
/// Enchant land; you control enchanted land.
fn annex() -> CardIndex {
    card_index("5f1f49dd-b7ce-494a-9b4b-ac702d3664c5")
}
fn rest_in_peace() -> CardIndex {
    card_index("087f9ad7-e74f-40e2-8102-1ed2925d0418")
}

fn table(
    mine: &[CardIndex],
    hand: &[CardIndex],
    theirs: &[CardIndex],
    their_hand: &[CardIndex],
) -> Engine<RegistryLookup> {
    let mut e = Duel::new(SEED, index::STEADFAST_GUARD)
        .battlefield(0, mine)
        .hand(0, hand)
        .battlefield(1, theirs)
        .hand(1, their_hand)
        .start();
    keep_mulligans(&mut e);
    reach_main_phase(&mut e, P0);
    e
}

fn zone(e: &Engine<RegistryLookup>, id: ObjectId) -> Zone {
    e.state().object(id).unwrap().zone
}

/// Activates ability 0 of `source` and pays for it with `price`.
#[track_caller]
fn give_up(e: &mut Engine<RegistryLookup>, source: CardIndex, price: ObjectId) {
    activate(e, P0, source, 0);
    if matches!(e.pending(), Pending::ChooseCards { .. }) {
        e.apply(
            P0,
            PlayerAction::ChooseObjects {
                objects: vec![price],
            },
        )
        .expect("the price is offered");
    }
    assert_ne!(zone(e, price), Zone::Battlefield);
    assert_ne!(zone(e, price), Zone::Hand);
    // The Mongrel asks for a color as its ability resolves.
    pass_until(e, |e| {
        matches!(e.pending(), Pending::ChooseCastMode { .. }) || stack_is_empty(e)
    });
    if matches!(e.pending(), Pending::ChooseCastMode { .. }) {
        e.apply(P0, PlayerAction::ChooseMode(0)).unwrap();
    }
    pass_until(e, stack_is_empty);
}

/// On to the main phase after the next end step of `seat` has begun and
/// everything in it has resolved.
#[track_caller]
fn through_the_end_step_of(e: &mut Engine<RegistryLookup>, seat: PlayerId) {
    pass_until(e, |e| {
        e.state().turn.active == seat && e.state().turn.step == Step::End
    });
    pass_until(e, |e| {
        stack_is_empty(e) && matches!(e.pending(), Pending::Priority { .. })
    });
}

/// A sacrificed Desert comes back at the end step, and so does one that is
/// discarded or milled. A Desert that is destroyed, another player's and a
/// land that is no Desert do not.
#[test]
fn deserts_come_back_at_your_end_step() {
    let mut e = table(
        &[
            desert_warfare(),
            zuran_orb(),
            wild_mongrel(),
            desert(),
            desert(),
            forest(),
        ],
        &[
            desert(),
            desert(),
            forest(),
            lightning_bolt(),
            stitcher_s_supplier(),
        ],
        &[desert()],
        &[desert()],
    );
    let [sacrificed, destroyed] = mine(&e, P0, desert(), Zone::Battlefield)[..] else {
        panic!("two Deserts")
    };
    let woods = on_battlefield(&e, P0, forest()).unwrap();
    give_up(&mut e, zuran_orb(), sacrificed);
    give_up(&mut e, zuran_orb(), woods);
    bury(&mut e, &[destroyed]);
    let discarded = in_hand(&e, P0, desert()).unwrap();
    give_up(&mut e, wild_mongrel(), discarded);

    // Three cards for the Supplier: a Desert, a Forest and a Bolt.
    let milled = hand_to_library_top(&mut e, P0, desert());
    let milled_forest = hand_to_library_top(&mut e, P0, forest());
    hand_to_library_top(&mut e, P0, lightning_bolt());
    float(&mut e, P0, ManaColor::Black, 1);
    cast_with_floating(&mut e, P0, stitcher_s_supplier());
    pass_until(&mut e, stack_is_empty);
    // A Desert of the other player's that goes the same way is not mine.
    let theirs = hand_to(&mut e, P1, desert(), ZoneLocation::Graveyard(P1));
    pass_until(&mut e, stack_is_empty);

    let back = [sacrificed, discarded, milled];
    for id in back.into_iter().chain([destroyed, woods, milled_forest]) {
        assert_eq!(zone(&e, id), Zone::Graveyard);
    }
    through_the_end_step_of(&mut e, P0);
    for id in back {
        let object = e.state().object(id).unwrap();
        assert_eq!((object.zone, object.controller), (Zone::Battlefield, P0));
        assert!(!is_tapped(&e, id));
    }
    for id in [destroyed, woods, milled_forest, theirs] {
        assert_eq!(zone(&e, id), Zone::Graveyard);
    }
}

/// "Your next end step": not the other player's, and not the one that is
/// already going on.
#[test]
fn a_desert_sacrificed_in_an_end_step_waits_a_turn() {
    let mut e = table(&[desert_warfare(), zuran_orb(), desert()], &[], &[], &[]);
    pass_until(&mut e, |e| {
        e.state().turn.step == Step::End
            && matches!(e.pending(), Pending::Priority { player, .. } if *player == P0)
    });
    let desert = on_battlefield(&e, P0, desert()).unwrap();
    give_up(&mut e, zuran_orb(), desert);
    assert_eq!(zone(&e, desert), Zone::Graveyard);
    through_the_end_step_of(&mut e, P1);
    assert_eq!(zone(&e, desert), Zone::Graveyard, "their end step");
    through_the_end_step_of(&mut e, P0);
    assert_eq!(zone(&e, desert), Zone::Battlefield);
}

/// A card that left the graveyard is another object, wherever it is and even
/// if it came back (CR 400.7).
#[test]
fn a_desert_that_moved_on_stays_where_it_is() {
    for back_again in [false, true] {
        let mut e = table(&[desert_warfare(), zuran_orb(), desert()], &[], &[], &[]);
        let desert = on_battlefield(&e, P0, desert()).unwrap();
        give_up(&mut e, zuran_orb(), desert);
        let state = e.dev_state_mut(P0).unwrap();
        let mut moves = vec![ZoneLocation::Exile(P0)];
        if back_again {
            moves.push(ZoneLocation::Graveyard(P0));
        }
        for to in moves {
            state
                .move_object(
                    desert,
                    to,
                    baylee_engine::zone::ZonePosition::Top,
                    baylee_engine::event::Cause::Effect,
                )
                .unwrap();
        }
        through_the_end_step_of(&mut e, P0);
        let expected = if back_again {
            Zone::Graveyard
        } else {
            Zone::Exile
        };
        assert_eq!(zone(&e, desert), expected);
    }
}

/// A Desert that is exiled as it is sacrificed is "that card" in exile, the
/// public zone it went to (CR 400.7). One that is exiled as it would be milled
/// or discarded never was put into the graveyard.
#[test]
fn a_sacrificed_desert_is_found_in_exile() {
    let mut e = table(
        &[
            desert_warfare(),
            rest_in_peace(),
            zuran_orb(),
            wild_mongrel(),
            desert(),
        ],
        &[desert()],
        &[],
        &[],
    );
    let sacrificed = on_battlefield(&e, P0, desert()).unwrap();
    let discarded = in_hand(&e, P0, desert()).unwrap();
    give_up(&mut e, zuran_orb(), sacrificed);
    give_up(&mut e, wild_mongrel(), discarded);
    assert_eq!(zone(&e, sacrificed), Zone::Exile);
    assert_eq!(zone(&e, discarded), Zone::Exile);
    through_the_end_step_of(&mut e, P0);
    assert_eq!(zone(&e, sacrificed), Zone::Battlefield);
    assert_eq!(zone(&e, discarded), Zone::Exile);
}

/// Another player's Desert I sacrifice goes to their graveyard and comes back
/// under my control.
#[test]
fn a_stolen_desert_comes_back_to_the_player_who_sacrificed_it() {
    let mut e = table(
        &[desert_warfare(), zuran_orb()],
        &[annex()],
        &[desert()],
        &[],
    );
    let desert = on_battlefield(&e, P1, desert()).unwrap();
    float(&mut e, P0, ManaColor::Blue, 4);
    cast_with_floating(&mut e, P0, annex());
    if matches!(e.pending(), Pending::ChooseTargets { .. }) {
        e.apply(
            P0,
            PlayerAction::ChooseTargets {
                objects: vec![desert],
                players: vec![],
            },
        )
        .unwrap();
    }
    pass_until(&mut e, stack_is_empty);
    assert_eq!(e.state().object(desert).unwrap().controller, P0);
    give_up(&mut e, zuran_orb(), desert);
    assert!(
        e.state()
            .zones
            .contains(desert, ZoneLocation::Graveyard(P1))
    );
    through_the_end_step_of(&mut e, P0);
    let object = e.state().object(desert).unwrap();
    assert_eq!(
        (object.zone, object.owner, object.controller),
        (Zone::Battlefield, P1, P0)
    );
}

/// Five Deserts of mine make five Sand Warriors at the beginning of combat on
/// my turn, which can attack at once; four, or theirs, make none.
#[test]
fn five_deserts_raise_as_many_warriors() {
    for (mine, theirs, warriors) in [(5, 0, 5), (6, 1, 6), (4, 3, 0)] {
        let mut board = vec![desert_warfare()];
        board.extend(vec![desert(); mine]);
        let mut e = table(&board, &[], &vec![desert(); theirs], &[]);
        assert!(tokens_of(&e, P0).is_empty());
        pass_until(&mut e, |e| {
            matches!(e.pending(), Pending::ChooseAttackers { .. })
                || e.state().turn.step == Step::End
        });
        let tokens = tokens_of(&e, P0);
        assert_eq!(tokens.len(), warriors);
        if warriors == 0 {
            continue;
        }
        for token in &tokens {
            let seen = e.state().object(*token).unwrap().characteristics();
            assert_eq!(pt(&e, *token), (1, 1));
            assert!(seen.subtypes.contains(creature::SAND));
            assert!(seen.subtypes.contains(creature::WARRIOR));
            assert_eq!(
                seen.colors,
                ColorSet::from_slice(&[Color::Red, Color::Green, Color::White])
            );
            assert!(keywords(&e, *token).contains(KeywordSet::HASTE));
        }
        e.apply(
            P0,
            PlayerAction::DeclareAttackers {
                attackers: tokens
                    .iter()
                    .map(|token| (*token, Defender::Player(P1)))
                    .collect(),
            },
        )
        .expect("they attack the turn they come");
        pass_until(&mut e, |e| e.state().turn.step == Step::End);
        assert_eq!(
            e.state().players[1].life,
            20 - i32::try_from(warriors).unwrap()
        );
        // Theirs is no combat of mine, and the haste has no end.
        pass_until(&mut e, |e| {
            e.state().turn.active == P1 && e.state().turn.step == Step::End
        });
        assert_eq!(tokens_of(&e, P0).len(), warriors);
        assert!(keywords(&e, tokens[0]).contains(KeywordSet::HASTE));
    }
}

/// Whether there are five is asked again as the ability resolves (CR 603.4):
/// with the fifth Desert sacrificed in response nobody comes.
#[test]
fn a_fifth_desert_lost_in_response_raises_nobody() {
    for lost in [false, true] {
        let mut board = vec![desert_warfare(), zuran_orb()];
        board.extend([desert(); 5]);
        let mut e = table(&board, &[], &[], &[]);
        pass_until(&mut e, |e| {
            e.state().turn.step == Step::CombatBegin
                && !stack_is_empty(e)
                && matches!(e.pending(), Pending::Priority { player: P0, .. })
        });
        if lost {
            let fifth = on_battlefield(&e, P0, desert()).unwrap();
            give_up(&mut e, zuran_orb(), fifth);
        }
        pass_until(&mut e, stack_is_empty);
        assert_eq!(tokens_of(&e, P0).len(), if lost { 0 } else { 5 });
    }
}
