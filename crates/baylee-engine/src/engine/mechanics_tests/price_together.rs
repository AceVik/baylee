//! A price of several objects at once, paid while an ability resolves
//! (`Effect::PlayerMayPayTogether`).

use super::*;
use baylee_cards_dsl::{Amount, Filter, PlayerRel, PriceTogether, Trigger, cost, triggered};

const LORD: u32 = 99_790;
const GOAT: u32 = 99_791;
const TOME: u32 = 99_792;

static LORDS: &[AbilityDef] = &[
    // "Sacrifice this unless you sacrifice three creatures, pay 3 life and
    // have an opponent draw a card."
    free(
        &[Effect::PlayerMayPayTogether(&PriceTogether {
            player: PlayerRel::You,
            cost: cost!(
                Sacrifice(&Filter::YOUR_CREATURE),
                Sacrifice(&Filter::YOUR_CREATURE),
                Sacrifice(&Filter::YOUR_CREATURE),
                PayLife(3),
            ),
            paid: &[Effect::DrawCardsFor {
                amount: Amount::Fixed(1),
                who: PlayerRel::Opponent,
            }],
            unpaid: &[Effect::SacrificeSelf],
        })],
        None,
    ),
    // "You may have an opponent draw a card. If you do, you gain 2 life."
    free(
        &[Effect::PlayerMayPayTogether(&PriceTogether {
            player: PlayerRel::You,
            cost: Cost::FREE,
            paid: &[
                Effect::DrawCardsFor {
                    amount: Amount::Fixed(1),
                    who: PlayerRel::Opponent,
                },
                Effect::GainLife {
                    amount: Amount::Fixed(2),
                },
            ],
            unpaid: &[],
        })],
        None,
    ),
    // "You may pay {1} and discard a card. If you do, you gain 2 life."
    free(
        &[Effect::PlayerMayPayTogether(&PriceTogether {
            player: PlayerRel::You,
            cost: cost!("{1}", Discard(&Filter::Any)),
            paid: GAIN_TWO,
            unpaid: &[],
        })],
        None,
    ),
    // "You may tap an untapped creature you control and exile a card from
    // your hand. If you do, you gain 2 life."
    free(
        &[Effect::PlayerMayPayTogether(&PriceTogether {
            player: PlayerRel::You,
            cost: cost!(
                TapOther(&Filter::YOUR_CREATURE),
                MoveCard(&baylee_cards_dsl::MoveCost {
                    from: baylee_cards_dsl::CostFrom::YourHand,
                    to: baylee_cards_dsl::CostTo::Exile,
                    filter: &Filter::Any,
                })
            ),
            paid: GAIN_TWO,
            unpaid: &[],
        })],
        None,
    ),
    // "You may collect evidence 2. If you do, you gain 2 life."
    free(
        &[Effect::PlayerMayPayTogether(&PriceTogether {
            player: PlayerRel::You,
            cost: cost!(CollectEvidence(2)),
            paid: GAIN_TWO,
            unpaid: &[],
        })],
        None,
    ),
    // "You may pay {1} and sacrifice this. If you do, you gain 2 life."
    free(
        &[Effect::PlayerMayPayTogether(&PriceTogether {
            player: PlayerRel::You,
            cost: cost!("{1}"),
            paid: &[
                Effect::SacrificeSelf,
                Effect::GainLife {
                    amount: Amount::Fixed(2),
                },
            ],
            unpaid: &[],
        })],
        None,
    ),
    // "You may mill two cards and pay 2 life. If you do, you gain 2 life."
    free(
        &[Effect::PlayerMayPayTogether(&PriceTogether {
            player: PlayerRel::You,
            cost: cost!(PayLife(2), Do(baylee_cards_dsl::CostDeed::Mill(2))),
            paid: GAIN_TWO,
            unpaid: &[],
        })],
        None,
    ),
    // "{T}: Add {C}{C}."
    AbilityDef::Activated {
        cost: Cost::TAP,
        effects: &[Effect::mana(baylee_core::mana::ManaColor::Colorless, 2)],
        targets: None,
        second_targets: None,
        third_targets: None,
        timing: ActivationTiming::InstantSpeed,
        mana_ability: true,
        zone: ActivationZone::Battlefield,
        limit: ActivationLimit::Unlimited,
        x_value: baylee_cards_dsl::ActivationX::Any,
        cost_reduction: None,
    },
];
const MANA_AND_DISCARD: u32 = 2;
const TAP_AND_EXILE: u32 = 3;
const EVIDENCE: u32 = 4;
const MANA_AND_THIS: u32 = 5;
const MILL_AND_LIFE: u32 = 6;
const MAKE_MANA: u32 = 7;
static GAIN_TWO: &[Effect] = &[Effect::GainLife {
    amount: Amount::Fixed(2),
}];
/// "Whenever another creature dies, you gain 1 life."
static GOATS: &[AbilityDef] = &[triggered!(
    Trigger::Dies(&Filter::ANOTHER_CREATURE),
    &[Effect::GainLife {
        amount: Amount::Fixed(1),
    }]
)];

/// The Lord and `goats` Goats of mine at `life`.
fn board(goats: usize, life: i32) -> Bench {
    let mut mine = vec![LORD];
    mine.extend(std::iter::repeat_n(GOAT, goats));
    let mut engine = bench_at(
        baylee_core::preset::RULES_REVISION,
        790,
        vec![
            card(
                LORD,
                face("Lord", "{0}", TypeSet::ARTIFACT),
                KeywordSet::EMPTY,
                LORDS,
            ),
            card(
                GOAT,
                creature_face("Goat", "{0}", 1, 1),
                KeywordSet::EMPTY,
                GOATS,
            ),
            card(
                TOME,
                face("Tome", "{2}", TypeSet::ARTIFACT),
                KeywordSet::EMPTY,
                &[],
            ),
        ],
        [Seat::with(&mine).holding(&[TOME]).at(life), Seat::with(&[])],
    );
    to_main(&mut engine, me());
    engine
}

/// Activates the Lord's ability and answers whether the price is paid;
/// `None` when nothing is asked.
#[track_caller]
fn ask(engine: &mut Bench, index: u32, yes: bool) -> Option<()> {
    let lord = the(engine, ZoneLocation::Battlefield, LORD);
    activate(engine, me(), lord, index);
    walk_until(engine, |e| {
        matches!(e.pending(), Pending::YesNo { .. })
            || (e.state().zones.stack_is_empty() && matches!(e.pending(), Pending::Priority { .. }))
    });
    let Pending::YesNo { player, .. } = engine.pending() else {
        return None;
    };
    assert_eq!(*player, me());
    engine
        .apply(me(), PlayerAction::YesNo(yes))
        .expect("an answer");
    Some(())
}

fn hand_of(engine: &Bench, seat: PlayerId) -> usize {
    engine.state().zones.list(ZoneLocation::Hand(seat)).len()
}

/// Three creatures go at once, so each sees the other two die (CR 603.10a);
/// the life and the draw go with them, and the Lord stays.
#[test]
fn everything_is_paid_at_once() {
    let mut engine = board(4, 20);
    let goats = objects(&engine, ZoneLocation::Battlefield, GOAT);
    let drawn = hand_of(&engine, them());
    assert!(ask(&mut engine, 0, true).is_some());
    let Pending::ChooseCards {
        options, min, max, ..
    } = engine.pending().clone()
    else {
        panic!("the creatures are asked for: {:?}", engine.pending())
    };
    assert_eq!((options.len(), min, max), (4, 3, 3));
    engine
        .apply(
            me(),
            PlayerAction::ChooseObjects {
                objects: goats[..3].to_vec(),
            },
        )
        .expect("three creatures pay");
    settle(&mut engine, me());
    assert_eq!(objects(&engine, ZoneLocation::Battlefield, GOAT).len(), 1);
    assert_eq!(objects(&engine, ZoneLocation::Battlefield, LORD).len(), 1);
    // Three dying Goats see two others each, the fourth sees three.
    assert_eq!(life(&engine, me()), 20 - 3 + 3 * 2 + 3);
    assert_eq!(hand_of(&engine, them()), drawn + 1);
}

/// Declined, nothing is paid and the Lord goes.
#[test]
fn a_declined_price_costs_nothing() {
    let mut engine = board(3, 20);
    assert!(ask(&mut engine, 0, false).is_some());
    settle(&mut engine, me());
    assert_eq!(objects(&engine, ZoneLocation::Battlefield, GOAT).len(), 3);
    assert!(objects(&engine, ZoneLocation::Battlefield, LORD).is_empty());
    assert_eq!(life(&engine, me()), 20);
}

/// Too few creatures, or too little life, and the player is not asked
/// (CR 118.3).
#[test]
fn a_price_out_of_reach_is_not_asked() {
    for (goats, life) in [(2, 20), (3, 2)] {
        let mut engine = board(goats, life);
        assert!(ask(&mut engine, 0, true).is_none());
        assert_eq!(
            objects(&engine, ZoneLocation::Battlefield, GOAT).len(),
            goats
        );
        assert!(objects(&engine, ZoneLocation::Battlefield, LORD).is_empty());
    }
}

/// A price that is only another player's draw.
#[test]
fn another_players_draw_alone_is_a_price() {
    let mut engine = board(0, 20);
    let drawn = hand_of(&engine, them());
    assert!(ask(&mut engine, 1, true).is_some());
    settle(&mut engine, me());
    assert_eq!(hand_of(&engine, them()), drawn + 1);
    assert_eq!(life(&engine, me()), 22);
    assert!(ask(&mut engine, 1, false).is_some());
    settle(&mut engine, me());
    assert_eq!(hand_of(&engine, them()), drawn + 1);
    assert_eq!(life(&engine, me()), 22);
}

/// Pays with `cards` when objects are asked for.
#[track_caller]
fn name(engine: &mut Bench, cards: &[ObjectId]) -> Vec<ObjectId> {
    let Pending::ChooseCards { options, .. } = engine.pending().clone() else {
        panic!("which objects, not {:?}", engine.pending());
    };
    engine
        .apply(
            me(),
            PlayerAction::ChooseObjects {
                objects: cards.to_vec(),
            },
        )
        .expect("they pay");
    options
}

/// The card is named before the mana is asked for, the mana can be made then
/// (CR 605.3a), and a player who stops there has paid nothing.
#[test]
fn mana_is_asked_for_once_the_card_is_named() {
    for pays in [true, false] {
        let mut engine = board(0, 20);
        let lord = the(&engine, ZoneLocation::Battlefield, LORD);
        let hand = engine.state().zones.list(ZoneLocation::Hand(me())).clone();
        assert!(ask(&mut engine, MANA_AND_DISCARD, true).is_some());
        assert_eq!(name(&mut engine, &hand[..1]), hand);
        assert!(matches!(
            engine.pending(),
            Pending::YesNo {
                prompt: crate::choice::YesNoPrompt::PayMana { .. },
                ..
            }
        ));
        assert_eq!(hand_of(&engine, me()), hand.len(), "nothing is paid yet");
        engine
            .apply(me(), PlayerAction::YesNo(pays))
            .expect("an answer");
        if pays {
            // A mana ability, before the mana is spent (CR 605.3a).
            engine
                .apply(
                    me(),
                    PlayerAction::ActivateAbility {
                        source: lord,
                        ability_index: MAKE_MANA,
                    },
                )
                .expect("mana for the price");
        }
        settle(&mut engine, me());
        let gone = usize::from(pays);
        assert_eq!(hand_of(&engine, me()), hand.len() - gone);
        assert_eq!(life(&engine, me()), if pays { 22 } else { 20 });
    }
}

/// Two kinds of object are two questions, and both are paid.
#[test]
fn a_creature_is_tapped_and_a_card_exiled() {
    let mut engine = board(1, 20);
    let goat = the(&engine, ZoneLocation::Battlefield, GOAT);
    let hand = engine.state().zones.list(ZoneLocation::Hand(me())).clone();
    assert!(ask(&mut engine, TAP_AND_EXILE, true).is_some());
    assert_eq!(name(&mut engine, &[goat]), [goat]);
    assert_eq!(name(&mut engine, &hand[..1]), hand);
    settle(&mut engine, me());
    let tapped = crate::object::Status::TAPPED;
    let goat = engine.state().object(goat).expect("in play");
    assert!(goat.status.contains(tapped));
    assert_eq!(
        engine.state().zones.list(ZoneLocation::Exile(me())),
        &hand[..1]
    );
    assert_eq!(life(&engine, me()), 22);
    // The Goat is tapped now: nobody is asked.
    assert!(ask(&mut engine, TAP_AND_EXILE, true).is_none());
}

/// Evidence is a total mana value and no number of cards (CR 701.59a).
#[test]
fn evidence_is_collected_for_a_price() {
    let mut engine = board(0, 20);
    assert!(
        ask(&mut engine, EVIDENCE, true).is_none(),
        "an empty graveyard"
    );
    let tome = the(&engine, ZoneLocation::Hand(me()), TOME);
    engine
        .state
        .move_object(
            tome,
            ZoneLocation::Graveyard(me()),
            crate::zone::ZonePosition::Top,
            crate::event::Cause::Effect,
        )
        .expect("the card moves");
    engine.refresh_offer();
    assert!(ask(&mut engine, EVIDENCE, true).is_some());
    assert_eq!(name(&mut engine, &[tome]), [tome]);
    settle(&mut engine, me());
    assert_eq!(
        engine.state().zones.list(ZoneLocation::Exile(me())),
        &[tome]
    );
    assert_eq!(life(&engine, me()), 22);
}

/// "Sacrifice this" is part of the price: with this gone nobody is asked, and
/// with it paid it is gone.
#[test]
fn this_is_sacrificed_with_the_mana() {
    let mut engine = board(0, 20);
    let lord = the(&engine, ZoneLocation::Battlefield, LORD);
    activate(&mut engine, me(), lord, MANA_AND_THIS);
    activate(&mut engine, me(), lord, MAKE_MANA);
    walk_until(&mut engine, |e| {
        matches!(e.pending(), Pending::YesNo { .. })
    });
    assert_eq!(objects(&engine, ZoneLocation::Battlefield, LORD), [lord]);
    engine
        .apply(me(), PlayerAction::YesNo(true))
        .expect("the mana is there");
    settle(&mut engine, me());
    assert!(objects(&engine, ZoneLocation::Battlefield, LORD).is_empty());
    assert_eq!(life(&engine, me()), 22);
}

/// Cards milled and life paid ask nothing beyond the yes.
#[test]
fn milling_and_life_are_paid_with_a_yes() {
    let mut engine = board(0, 20);
    let library = |e: &Bench| e.state().zones.list(ZoneLocation::Library(me())).len();
    let before = library(&engine);
    assert!(ask(&mut engine, MILL_AND_LIFE, true).is_some());
    settle(&mut engine, me());
    assert_eq!(library(&engine), before - 2);
    assert_eq!(life(&engine, me()), 20);
    assert!(ask(&mut engine, MILL_AND_LIFE, false).is_some());
    settle(&mut engine, me());
    assert_eq!((library(&engine), life(&engine, me())), (before - 2, 20));
}
