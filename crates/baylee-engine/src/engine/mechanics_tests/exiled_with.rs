//! `Effect::LinkRemembered`: a whole graveyard is "exiled with" the permanent
//! that says so.

use super::*;
use crate::zone::Zone;
use baylee_cards_dsl::{
    Amount, ChooseMove, ChooseZone, Condition, Filter, PlayerRel, RepeatDomain, TargetReq,
    TargetSpec, ZoneRef, cost,
};

const DRIVER: u32 = 99_781;
const BEAR: u32 = 99_782;
const OGRE: u32 = 99_783;

const PERMANENT: TargetSpec = TargetSpec::Object(&Filter::Another);

const DESTROY: u32 = 0;
const EXILE: u32 = 1;
const EMPTY: u32 = 2;
const TAKE: u32 = 3;
const HOLD: u32 = 4;
const SWEEP: u32 = 5;
const PRICE: u32 = 6;
const BLINK: u32 = 7;
const EACH_FROM_GRAVEYARD: u32 = 8;
const EACH_FROM_HAND: u32 = 9;
static DRIVE: &[AbilityDef] = &[
    free(
        &[Effect::Destroy {
            target: PERMANENT,
            no_regen: false,
        }],
        Some(TargetReq::exactly(PERMANENT, 1)),
    ),
    free(
        &[Effect::Exile { target: PERMANENT }],
        Some(TargetReq::exactly(PERMANENT, 1)),
    ),
    // "Exile each opponent's graveyard."
    free(
        &[Effect::CaptureAffected {
            first: &[Effect::ExileGraveyard {
                player: PlayerRel::EachOpponent,
            }],
            then: &[Effect::LinkRemembered],
        }],
        None,
    ),
    // "Put a card exiled with this artifact onto the battlefield under your
    // control."
    free(
        &[Effect::ChooseCard {
            chooser: PlayerRel::You,
            zone: ChooseZone::LinkedExile,
            filter: &Filter::Any,
            min: 1,
            max: Amount::Fixed(1),
            movement: ChooseMove::Battlefield { tapped: false },
            then: &[],
        }],
        None,
    ),
    // "You choose a card from target opponent's hand. Exile that card until
    // this artifact leaves the battlefield."
    free(
        &[Effect::IfCondition {
            condition: Condition::SourceInZone(ZoneRef::Battlefield),
            then: &[Effect::CaptureAffected {
                first: &[Effect::ChooseCard {
                    chooser: PlayerRel::You,
                    zone: ChooseZone::Hand(PlayerRel::Chosen),
                    filter: &Filter::Any,
                    min: 1,
                    max: Amount::Fixed(1),
                    movement: ChooseMove::Exile,
                    then: &[],
                }],
                then: &[Effect::HoldRemembered(ZoneRef::Hand)],
            }],
            otherwise: &[],
        }],
        Some(TargetReq::one(TargetSpec::AnyOpponent)),
    ),
    // "Exile all artifacts. You gain 1 life for each card exiled this way."
    free(
        &[Effect::CaptureAffected {
            first: &[Effect::ExileAll {
                filter: &Filter::ARTIFACT,
                linked: false,
            }],
            then: &[Effect::GainLife {
                amount: Amount::RememberedCount,
            }],
        }],
        None,
    ),
    // "Exile a card from your graveyard: You gain 1 life."
    paid(
        cost!(ExileFromGraveyard(&Filter::Any)),
        &[Effect::gain_life(1)],
        None,
    ),
    // "Exile it, then return it to the battlefield under its owner's control."
    free(
        &[Effect::Blink {
            target: PERMANENT,
            owner_control: true,
        }],
        Some(TargetReq::exactly(PERMANENT, 1)),
    ),
    // "Each opponent exiles a card from their graveyard."
    free(
        &[Effect::CaptureAffected {
            first: &[Effect::RepeatEach {
                domain: RepeatDomain::EachOpponent,
                effects: &[chosen_by_each(ChooseZone::Graveyard(
                    PlayerRel::EventPlayer,
                ))],
            }],
            then: &[Effect::MoveRemembered(ChooseMove::ExileLinked)],
        }],
        None,
    ),
    // "Each opponent exiles a card from their hand until this artifact leaves
    // the battlefield."
    free(
        &[Effect::CaptureAffected {
            first: &[Effect::RepeatEach {
                domain: RepeatDomain::EachOpponent,
                effects: &[chosen_by_each(ChooseZone::Hand(PlayerRel::EventPlayer))],
            }],
            then: &[
                Effect::MoveRemembered(ChooseMove::Exile),
                Effect::HoldRemembered(ZoneRef::Hand),
            ],
        }],
        None,
    ),
];

const fn chosen_by_each(zone: ChooseZone) -> Effect {
    Effect::ChooseCard {
        chooser: PlayerRel::EventPlayer,
        zone,
        filter: &Filter::Any,
        min: 1,
        max: Amount::Fixed(1),
        movement: ChooseMove::None,
        then: &[],
    }
}

fn table(seed: u64) -> Bench {
    table_at(baylee_core::preset::RULES_REVISION, seed)
}

fn table_at(revision: u16, seed: u64) -> Bench {
    seated(
        revision,
        seed,
        [
            Seat::with(&[DRIVER, DRIVER]),
            Seat::with(&[BEAR, OGRE]).holding(&[BEAR, OGRE]),
        ],
    )
}

fn seated<const N: usize>(revision: u16, seed: u64, seats: [Seat; N]) -> Bench {
    let plain = |index, face, abilities| card(index, face, KeywordSet::EMPTY, abilities);
    let cards = vec![
        plain(DRIVER, face("Driver", "{0}", TypeSet::ARTIFACT), DRIVE),
        plain(BEAR, creature_face("Bear", "{0}", 2, 2), &[]),
        plain(OGRE, creature_face("Ogre", "{0}", 3, 3), &[]),
    ];
    let mut engine = bench_at(revision, seed, cards, seats);
    to_main(&mut engine, me());
    engine
}

fn aim(engine: &mut Bench, driver: ObjectId, ability: u32, target: ObjectId) {
    activate(engine, me(), driver, ability);
    engine
        .apply(
            me(),
            PlayerAction::ChooseTargets {
                objects: vec![target],
                players: vec![],
            },
        )
        .expect("the permanent is a target");
    settle(engine, me());
}

/// Activates the ability that takes a card, and gives the cards it offers.
fn offered(engine: &mut Bench, driver: ObjectId) -> Vec<ObjectId> {
    activate(engine, me(), driver, TAKE);
    for player in [me(), them()] {
        if matches!(engine.pending(), Pending::Priority { .. }) {
            engine
                .apply(player, PlayerAction::PassPriority)
                .expect("priority is passed");
        }
    }
    match engine.pending().clone() {
        Pending::ChooseCards { options, .. } => options,
        _ => Vec::new(),
    }
}

/// The creature that died was exiled with the first artifact; the one that
/// was exiled by itself was not, and the second artifact has none.
#[test]
fn a_graveyard_is_exiled_with_the_permanent_that_did_it() {
    let mut engine = table(811);
    let bear = the(&engine, ZoneLocation::Battlefield, BEAR);
    let ogre = the(&engine, ZoneLocation::Battlefield, OGRE);
    let [first, second] = objects(&engine, ZoneLocation::Battlefield, DRIVER)[..] else {
        panic!("two artifacts are on the battlefield");
    };
    aim(&mut engine, first, EXILE, ogre);
    aim(&mut engine, first, DESTROY, bear);
    activate(&mut engine, me(), first, EMPTY);
    settle(&mut engine, me());
    for card in [bear, ogre] {
        assert_eq!(
            engine.state().object(card).map(|card| card.zone),
            Some(Zone::Exile)
        );
    }
    assert_eq!(offered(&mut engine, second), vec![]);
    assert_eq!(offered(&mut engine, first), vec![bear]);
    engine
        .apply(
            me(),
            PlayerAction::ChooseObjects {
                objects: vec![bear],
            },
        )
        .expect("the bear is taken");
    let bear = engine.state().object(bear).expect("the bear is there");
    assert_eq!((bear.zone, bear.controller), (Zone::Battlefield, me()));
}

/// Aims the ability that holds a card of the other player's hand.
fn hold(engine: &mut Bench, driver: ObjectId) {
    activate(engine, me(), driver, HOLD);
    engine
        .apply(
            me(),
            PlayerAction::ChooseTargets {
                objects: vec![],
                players: vec![them()],
            },
        )
        .expect("the opponent is a target");
}

fn pass_both(engine: &mut Bench) {
    for player in [me(), them()] {
        engine
            .apply(player, PlayerAction::PassPriority)
            .expect("priority is passed");
    }
}

/// The card goes back to the hand it came from as the artifact is destroyed,
/// with no ability on the stack in between.
#[test]
fn a_card_of_a_hand_goes_back_there_when_the_source_leaves() {
    let mut engine = table(812);
    let [first, second] = objects(&engine, ZoneLocation::Battlefield, DRIVER)[..] else {
        panic!("two artifacts are on the battlefield");
    };
    let held = engine.state().zones.list(ZoneLocation::Hand(them()))[0];
    hold(&mut engine, first);
    pass_both(&mut engine);
    engine
        .apply(
            me(),
            PlayerAction::ChooseObjects {
                objects: vec![held],
            },
        )
        .expect("a card of that hand");
    assert_eq!(
        engine.state().object(held).map(|c| c.zone),
        Some(Zone::Exile)
    );
    aim(&mut engine, second, DESTROY, first);
    let held = engine.state().object(held).expect("the card is there");
    assert_eq!((held.zone, held.controller), (Zone::Hand, them()));
}

/// An artifact destroyed in response holds nothing (CR 610.3b).
#[test]
fn a_source_that_is_gone_exiles_no_card() {
    let mut engine = table(813);
    let [first, second] = objects(&engine, ZoneLocation::Battlefield, DRIVER)[..] else {
        panic!("two artifacts are on the battlefield");
    };
    let hand = engine
        .state()
        .zones
        .list(ZoneLocation::Hand(them()))
        .clone();
    assert!(!hand.is_empty());
    hold(&mut engine, first);
    aim(&mut engine, second, DESTROY, first);
    settle(&mut engine, me());
    assert_eq!(
        *engine.state().zones.list(ZoneLocation::Hand(them())),
        *hand
    );
}

/// CR 610.3: what an artifact held comes back as it leaves, by an effect of
/// its own. The sweep that took the artifact did not move that card.
#[test]
fn a_card_that_comes_back_is_not_moved_this_way() {
    for (revision, counted) in [(baylee_core::preset::RULES_REVISION, 2), (5, 3)] {
        let mut engine = table_at(revision, 814);
        let artifacts = objects(&engine, ZoneLocation::Battlefield, DRIVER);
        let held = engine.state().zones.list(ZoneLocation::Hand(them()))[0];
        hold(&mut engine, artifacts[0]);
        pass_both(&mut engine);
        engine
            .apply(
                me(),
                PlayerAction::ChooseObjects {
                    objects: vec![held],
                },
            )
            .expect("a card of that hand");
        let before = life(&engine, me());
        activate(&mut engine, me(), artifacts[1], SWEEP);
        settle(&mut engine, me());
        assert_eq!(
            engine.state().object(held).map(|c| c.zone),
            Some(Zone::Hand)
        );
        assert_eq!(life(&engine, me()), before + counted, "revision {revision}");
    }
}

/// A card exiled to pay for an ability is exiled with its source as well
/// (CR 607.2a). Before rules revision 6 it was not.
#[test]
fn a_card_exiled_as_the_price_is_exiled_with_the_source() {
    for revision in [baylee_core::preset::RULES_REVISION, 5] {
        let mut engine = table_at(revision, 815);
        let [first, second] = objects(&engine, ZoneLocation::Battlefield, DRIVER)[..] else {
            panic!("two artifacts are on the battlefield");
        };
        let price = engine.state().zones.list(ZoneLocation::Library(me()))[0];
        engine
            .state
            .move_object(
                price,
                ZoneLocation::Graveyard(me()),
                crate::zone::ZonePosition::Top,
                crate::event::Cause::DevCommand,
            )
            .expect("the card is milled");
        engine.refresh_offer();
        activate(&mut engine, me(), first, PRICE);
        if matches!(engine.pending(), Pending::ChooseCards { .. }) {
            engine
                .apply(
                    me(),
                    PlayerAction::ChooseObjects {
                        objects: vec![price],
                    },
                )
                .expect("the card pays");
        }
        settle(&mut engine, me());
        assert_eq!(
            engine.state().object(price).map(|card| card.zone),
            Some(Zone::Exile)
        );
        assert_eq!(offered(&mut engine, second), vec![]);
        settle(&mut engine, me());
        let expected = if revision == 5 { vec![] } else { vec![price] };
        assert_eq!(offered(&mut engine, first), expected, "revision {revision}");
    }
}

/// An artifact that left and came back in response is another one: the one the
/// ability came from is gone, and no card is exiled (CR 610.3b).
#[test]
fn a_source_that_came_back_exiles_no_card() {
    for (revision, asked) in [(baylee_core::preset::RULES_REVISION, false), (5, true)] {
        let mut engine = table_at(revision, 815);
        let artifacts = objects(&engine, ZoneLocation::Battlefield, DRIVER);
        hold(&mut engine, artifacts[0]);
        aim(&mut engine, artifacts[1], BLINK, artifacts[0]);
        walk_until(&mut engine, |e| {
            matches!(e.pending(), Pending::ChooseCards { .. }) || e.state().zones.stack_is_empty()
        });
        assert_eq!(
            matches!(engine.pending(), Pending::ChooseCards { .. }),
            asked,
            "revision {revision}"
        );
    }
}

/// The next question is this player's, about these cards.
fn asked(engine: &mut Bench, seat: u8) -> Vec<ObjectId> {
    walk_until(engine, |e| {
        matches!(e.pending(), Pending::ChooseCards { .. })
    });
    let Pending::ChooseCards {
        player, options, ..
    } = engine.pending().clone()
    else {
        unreachable!()
    };
    assert_eq!(player, PlayerId::new(seat));
    options
}

fn choose(engine: &mut Bench, seat: u8, card: ObjectId) {
    engine
        .apply(
            PlayerId::new(seat),
            PlayerAction::ChooseObjects {
                objects: vec![card],
            },
        )
        .expect("one of the cards offered");
}

fn zone(engine: &Bench, card: ObjectId) -> Zone {
    engine.state().object(card).expect("the card").zone
}

/// Every opponent chooses before a card moves, and the cards move as one
/// (CR 101.4).
#[test]
fn all_choose_and_then_the_cards_go_together() {
    let now = baylee_core::preset::RULES_REVISION;
    let mut engine = seated(
        now,
        816,
        [
            Seat::with(&[DRIVER, DRIVER]),
            Seat::with(&[BEAR]),
            Seat::with(&[OGRE]),
        ],
    );
    let driver = objects(&engine, ZoneLocation::Battlefield, DRIVER)[0];
    let cards = [BEAR, OGRE].map(|card| the(&engine, ZoneLocation::Battlefield, card));
    for card in cards {
        aim(&mut engine, driver, DESTROY, card);
        settle(&mut engine, me());
    }
    activate(&mut engine, me(), driver, EACH_FROM_GRAVEYARD);
    assert_eq!(asked(&mut engine, 1), [cards[0]]);
    choose(&mut engine, 1, cards[0]);
    assert_eq!(asked(&mut engine, 2), [cards[1]]);
    assert_eq!(zone(&engine, cards[0]), Zone::Graveyard, "not before all");
    choose(&mut engine, 2, cards[1]);
    settle(&mut engine, me());
    assert_eq!(cards.map(|card| zone(&engine, card)), [Zone::Exile; 2]);
    let mut linked = offered(&mut engine, driver);
    linked.sort_unstable();
    let mut both = cards.to_vec();
    both.sort_unstable();
    assert_eq!(linked, both, "both are exiled with the artifact");
}

/// Cards of several hands, held by one artifact and given back as it leaves.
#[test]
fn cards_of_all_hands_are_held_together() {
    let now = baylee_core::preset::RULES_REVISION;
    let mut engine = seated(
        now,
        817,
        [
            Seat::with(&[DRIVER, DRIVER]),
            Seat::default().holding(&[BEAR, OGRE]),
            Seat::default().holding(&[BEAR, OGRE]),
        ],
    );
    let [first, second] = objects(&engine, ZoneLocation::Battlefield, DRIVER)[..] else {
        panic!("two artifacts are on the battlefield");
    };
    activate(&mut engine, me(), first, EACH_FROM_HAND);
    let mut held = Vec::new();
    for seat in [1, 2] {
        let options = asked(&mut engine, seat);
        assert!(held.iter().all(|&card| zone(&engine, card) == Zone::Hand));
        held.push(options[0]);
        choose(&mut engine, seat, options[0]);
    }
    settle(&mut engine, me());
    assert!(held.iter().all(|&card| zone(&engine, card) == Zone::Exile));
    aim(&mut engine, second, DESTROY, first);
    settle(&mut engine, me());
    assert!(held.iter().all(|&card| zone(&engine, card) == Zone::Hand));
}
