//! Other shapes of a change of control, played by cards nobody printed.
//!
//! - "The player who has the most cards in hand gains control of this": one
//!   player with strictly the most, asked as it triggers and as it resolves
//!   (*Sokenzan Renegade*); "each player who controls the most lands" takes
//!   everybody who is tied (*Tectonic Hellion*).
//! - Two players gain control of what the other controls at one time, and
//!   nothing comes straight back (*Twist Allegiance*).
//! - A permanent and a spell change places only between two players and only
//!   while both are there (CR 701.12b, *Perplexing Chimera*).
//! - A borrowed Equipment is unattached when it goes back, unless somebody
//!   else's creature wears it by then (*Stolen Uniform*).
//! - Control "for as long as they're the monarch" ends with the crown (CR
//!   611.2b, *Garland, Royal Kidnapper*).
//! - "Attacks the player with the most life or tied for most life" is about
//!   the player attacked (*Preacher of the Schism*).

use super::*;
use baylee_cards_dsl::{
    Amount, Condition, DelayedObservation, DelayedTriggerWhen, Duration, Filter, MostOf, PlayerRel,
    StepKind, TargetSlot, TargetSpec, TradedPermanents, Trigger, TriggerRemember, triggered,
};
use baylee_core::ids::Defender;

const RENEGADE: u32 = 7644;
const PRIMOC: u32 = 7645;
const BEAR: u32 = 7646;
const TOOLS: u32 = 7647;
const CHIMERA: u32 = 7648;
const SWORD: u32 = 7649;
const PREACHER: u32 = 7650;
const RITE: u32 = 7651;
const FIELD: u32 = 7652;

const TRADE: u32 = 0;
const BORROW: u32 = 1;
const CROWN_ME: u32 = 2;
const CROWN_THEM: u32 = 3;
const WHILE_CROWNED: u32 = 4;
const TAKE_FOR_GOOD: u32 = 5;
const LOSE_FIELDS: u32 = 6;

static A_CREATURE: TargetReq = TargetReq::one(TargetSpec::Object(&Filter::CREATURE));
static EQUIPMENT: Filter =
    Filter::HasSubtype(baylee_core::generated::subtypes::artifact::EQUIPMENT);
static MY_CREATURE: Filter = Filter::And(&[Filter::CREATURE, Filter::ControlledByYou]);
static WORN: Filter = Filter::AttachedTo(&MY_CREATURE);

static RENEGADE_ABILITIES: &[AbilityDef] = &[triggered!(
    Trigger::StepBegin {
        step: StepKind::Upkeep,
        whose: PlayerRel::You,
    },
    &[Effect::ChangeController {
        new_controller: PlayerRel::HasTheMost(MostOf::CardsInHand),
    }],
    condition = Some(Condition::APlayerHasTheMost(MostOf::CardsInHand))
)];
static PRIMOC_ABILITIES: &[AbilityDef] = &[triggered!(
    Trigger::StepBegin {
        step: StepKind::Upkeep,
        whose: PlayerRel::You,
    },
    &[Effect::ChangeController {
        new_controller: PlayerRel::HasTheMost(MostOf::Controlled(&Filter::CREATURE)),
    }],
    condition = Some(Condition::APlayerHasTheMost(MostOf::Controlled(
        &Filter::CREATURE
    )))
)];
static CHIMERA_ABILITIES: &[AbilityDef] = &[triggered!(
    Trigger::SpellCast(&Filter::CREATURE),
    &[
        Effect::ExchangeControlWithSpell {
            spell: TargetSpec::EventObject,
        },
        Effect::IfCondition {
            condition: Condition::AmountCompare {
                left: &Amount::ThisWay(baylee_cards_dsl::ThisWay::ControlChanged),
                op: baylee_cards_dsl::AmountCmp::AtLeast,
                right: &Amount::Fixed(1),
            },
            then: &[Effect::gain_life(5)],
            otherwise: &[],
        },
    ]
)];
static PREACHER_ABILITIES: &[AbilityDef] = &[triggered!(
    Trigger::Attacks(&RICHEST),
    &[Effect::gain_life(1)]
)];
static RICHEST: Filter = Filter::And(&[
    Filter::This,
    Filter::AttackingPlayer(PlayerRel::MostLifeOrTied),
]);

static TOOLS_ABILITIES: &[AbilityDef] = &[
    free(
        &[Effect::TradeAll(&TradedPermanents {
            with: PlayerRel::Chosen,
            filter: &Filter::CREATURE,
            duration: Duration::UntilEndOfTurn,
            untap: true,
            haste_until_eot: true,
        })],
        Some(TargetReq::one(TargetSpec::AnyOpponent)),
    ),
    AbilityDef::Activated {
        cost: Cost::FREE,
        effects: &[
            Effect::WithSecondTarget(&[Effect::GainControlEx {
                target: TargetSpec::Object(&EQUIPMENT),
                to: PlayerRel::You,
                duration: Duration::UntilEndOfTurn,
                untap: false,
                haste_until_eot: false,
            }]),
            Effect::AttachSlot {
                object: TargetSlot::Second,
                to: TargetSlot::First,
                optional: false,
            },
            Effect::WithSecondTarget(&[Effect::RegisterDelayedTrigger {
                when: DelayedTriggerWhen::OnObservation {
                    watch: TriggerRemember::FirstTarget,
                    observation: DelayedObservation::YouLoseControl,
                    this_turn_only: true,
                },
                condition: Some(&Condition::ObjectMatches {
                    what: &TargetSpec::EventObject,
                    filter: &WORN,
                }),
                targets: None,
                remember: TriggerRemember::FirstTarget,
                effects: &[Effect::Unattach {
                    target: TargetSpec::EventObject,
                }],
            }]),
        ],
        targets: Some(TargetReq::one(TargetSpec::Object(&MY_CREATURE))),
        second_targets: Some(TargetReq::one(TargetSpec::Object(&EQUIPMENT))),
        third_targets: None,
        timing: ActivationTiming::InstantSpeed,
        mana_ability: false,
        zone: ActivationZone::Battlefield,
        limit: ActivationLimit::Unlimited,
        x_value: baylee_cards_dsl::ActivationX::Any,
        cost_reduction: None,
    },
    free(&[Effect::BecomeMonarch(PlayerRel::You)], None),
    free(&[Effect::BecomeMonarch(PlayerRel::Opponent)], None),
    free(
        &[Effect::IfCondition {
            condition: Condition::IsMonarch(PlayerRel::EachOpponent),
            then: &[Effect::GainControlEx {
                target: TargetSpec::Object(&Filter::CREATURE),
                to: PlayerRel::You,
                duration: Duration::UntilTheMonarchChanges,
                untap: false,
                haste_until_eot: false,
            }],
            otherwise: &[],
        }],
        Some(A_CREATURE),
    ),
    free(
        &[Effect::GainControlEx {
            target: TargetSpec::Object(&Filter::Any),
            to: PlayerRel::You,
            duration: Duration::Indefinitely,
            untap: false,
            haste_until_eot: false,
        }],
        Some(TargetReq::one(TargetSpec::Object(&Filter::Any))),
    ),
    free(
        &[Effect::SacrificeAmountForPlayers {
            who: PlayerRel::HasTheMostOrTied(MostOf::Controlled(&FIELDS)),
            filter: &FIELDS,
            amount: Amount::Fixed(1),
        }],
        None,
    ),
];
static FIELDS: Filter = Filter::And(&[Filter::LAND, Filter::ControlledByYou]);

fn cards() -> Vec<&'static CardDef> {
    let body = |index, name, abilities| {
        card(
            index,
            creature_face(name, "{0}", 2, 2),
            KeywordSet::EMPTY,
            abilities,
        )
    };
    vec![
        body(RENEGADE, "Renegade", RENEGADE_ABILITIES),
        body(PRIMOC, "Primoc", PRIMOC_ABILITIES),
        body(BEAR, "Bear", &[]),
        body(CHIMERA, "Chimera", CHIMERA_ABILITIES),
        body(PREACHER, "Preacher", PREACHER_ABILITIES),
        card(
            TOOLS,
            face("Tools", "{0}", TypeSet::ARTIFACT),
            KeywordSet::EMPTY,
            TOOLS_ABILITIES,
        ),
        card(
            SWORD,
            FaceDef {
                subtypes: baylee_core::types::SubtypeSet::EMPTY
                    .with(baylee_core::generated::subtypes::artifact::EQUIPMENT),
                ..face("Sword", "{0}", TypeSet::ARTIFACT)
            },
            KeywordSet::EMPTY,
            &[],
        ),
        card(
            RITE,
            face("Rite", "{0}", TypeSet::INSTANT),
            KeywordSet::EMPTY,
            &[],
        ),
        card(
            FIELD,
            face("Field", "", TypeSet::LAND),
            KeywordSet::EMPTY,
            &[],
        ),
    ]
}

fn table<const N: usize>(seats: [Seat; N]) -> Bench {
    bench_now(7_644, cards(), seats)
}

fn on_board(engine: &Bench, index: u32) -> ObjectId {
    the(engine, ZoneLocation::Battlefield, index)
}

fn who_controls(engine: &Bench, id: ObjectId) -> PlayerId {
    engine.state().object(id).expect("there").controller
}

/// Uses one of the tools on these objects, one group after the other.
fn tool(engine: &mut Bench, index: u32, aimed: &[ObjectId]) {
    let tools = on_board(engine, TOOLS);
    activate(engine, me(), tools, index);
    for &id in aimed {
        engine
            .apply(
                me(),
                PlayerAction::ChooseTargets {
                    objects: vec![id],
                    players: vec![],
                },
            )
            .expect("a legal target");
    }
    if index == TRADE && matches!(engine.pending(), Pending::ChooseTargets { .. }) {
        engine
            .apply(
                me(),
                PlayerAction::ChooseTargets {
                    objects: vec![],
                    players: vec![them()],
                },
            )
            .expect("an opponent");
    }
    settle(engine, me());
}

#[test]
fn whoever_holds_the_most_cards_takes_it() {
    // They draw for their first turn, so by my second upkeep they hold one
    // more than I do.
    let mut engine = table([
        Seat::with(&[RENEGADE]).at(20),
        Seat::default().holding(&[RITE]).at(20),
    ]);
    let renegade = on_board(&engine, RENEGADE);
    to_main(&mut engine, them());
    assert_eq!(who_controls(&engine, renegade), them());
}

#[test]
fn nobody_takes_it_while_two_are_tied() {
    let engine = {
        let mut engine = table([
            Seat::with(&[RENEGADE]).holding(&[RITE]).at(20),
            Seat::default().holding(&[RITE]).at(20),
        ]);
        to_main(&mut engine, me());
        engine
    };
    let renegade = on_board(&engine, RENEGADE);
    assert_eq!(triggered(&engine, renegade), 0, "it does not even trigger");
    assert_eq!(who_controls(&engine, renegade), me());
}

#[test]
fn the_most_creatures_are_counted_for_each_player() {
    for (theirs, holder) in [
        (&[BEAR, BEAR][..], them()),
        (&[BEAR][..], me()),
        (&[TOOLS, SWORD, SWORD][..], me()),
    ] {
        let mut engine = table([Seat::with(&[PRIMOC]).at(20), Seat::with(theirs).at(20)]);
        let primoc = on_board(&engine, PRIMOC);
        to_main(&mut engine, me());
        assert_eq!(who_controls(&engine, primoc), holder, "{theirs:?}");
    }
}

#[test]
fn everybody_tied_for_the_most_gives_one_up() {
    for (theirs, left) in [(2, (1, 1)), (1, (1, 1)), (3, (2, 2))] {
        let mut engine = table([
            Seat::with(&[TOOLS, FIELD, FIELD]).at(20),
            Seat::with(&[FIELD; 3][..theirs]).at(20),
        ]);
        to_main(&mut engine, me());
        let tools = on_board(&engine, TOOLS);
        activate(&mut engine, me(), tools, LOSE_FIELDS);
        for _ in 0..20 {
            if let Pending::ChooseCards {
                player, options, ..
            } = engine.pending().clone()
            {
                engine
                    .apply(
                        player,
                        PlayerAction::ChooseObjects {
                            objects: vec![options[0]],
                        },
                    )
                    .expect("one of them");
            } else if engine.state().zones.stack_is_empty() {
                break;
            } else {
                let pending = engine.pending().clone();
                assert!(walk_past(&mut engine, &pending), "{pending:?}");
            }
        }
        let of = |seat| {
            objects(&engine, ZoneLocation::Battlefield, FIELD)
                .into_iter()
                .filter(|id| who_controls(&engine, *id) == seat)
                .count()
        };
        assert_eq!((of(me()), of(them())), left, "against {theirs}");
    }
}

#[test]
fn both_sides_change_hands_at_once_and_go_back_at_end_of_turn() {
    let mut engine = table([
        Seat::with(&[TOOLS, BEAR]).at(20),
        Seat::with(&[PREACHER, PRIMOC, SWORD]).at(20),
    ]);
    to_main(&mut engine, me());
    let (bear, preacher, primoc, sword) = (
        on_board(&engine, BEAR),
        on_board(&engine, PREACHER),
        on_board(&engine, PRIMOC),
        on_board(&engine, SWORD),
    );
    tool(&mut engine, TRADE, &[]);
    let who = |engine: &Bench| [bear, preacher, primoc, sword].map(|id| who_controls(engine, id));
    assert_eq!(who(&engine), [them(), me(), me(), them()]);
    for id in [bear, preacher, primoc] {
        assert!(
            engine
                .state()
                .object(id)
                .unwrap()
                .characteristics()
                .keywords
                .contains(KeywordSet::HASTE)
        );
    }
    to_main(&mut engine, them());
    assert_eq!(who(&engine), [me(), them(), them(), them()]);
}

/// They cast a bear while I control the chimera; who has the two after.
fn against_the_chimera(seats: [Seat; 2]) -> (Bench, ObjectId) {
    let mut engine = table(seats);
    let chimera = on_board(&engine, CHIMERA);
    to_main(&mut engine, them());
    let bear = the(&engine, ZoneLocation::Hand(them()), BEAR);
    engine
        .apply(them(), PlayerAction::CastSpell { card: bear })
        .expect("castable");
    settle(&mut engine, them());
    (engine, chimera)
}

#[test]
fn the_spell_and_the_permanent_change_places() {
    let (engine, chimera) = against_the_chimera([
        Seat::with(&[CHIMERA]).at(20),
        Seat::default().holding(&[BEAR]).at(20),
    ]);
    assert_eq!(who_controls(&engine, chimera), them());
    let bear = on_board(&engine, BEAR);
    assert_eq!(who_controls(&engine, bear), me());
    assert_eq!(engine.state().object(bear).unwrap().owner, them());
    assert_eq!(life(&engine, me()), 25, "and so they did");
}

#[test]
fn nothing_is_exchanged_when_one_player_has_both() {
    let (engine, chimera) = against_the_chimera([
        Seat::default().at(20),
        Seat::with(&[CHIMERA]).holding(&[BEAR]).at(20),
    ]);
    assert_eq!(who_controls(&engine, chimera), them());
    let bear = on_board(&engine, BEAR);
    assert_eq!(who_controls(&engine, bear), them());
    assert_eq!(life(&engine, them()), 20);
}

fn wearer(engine: &Bench, sword: ObjectId) -> Option<ObjectId> {
    engine.state().object(sword).expect("there").attached_to
}

#[test]
fn a_borrowed_sword_comes_off_as_it_goes_back() {
    let mut engine = table([
        Seat::with(&[TOOLS, BEAR]).at(20),
        Seat::with(&[SWORD]).at(20),
    ]);
    to_main(&mut engine, me());
    let (bear, sword) = (on_board(&engine, BEAR), on_board(&engine, SWORD));
    tool(&mut engine, BORROW, &[bear, sword]);
    assert_eq!(who_controls(&engine, sword), me());
    assert_eq!(wearer(&engine, sword), Some(bear));
    to_main(&mut engine, them());
    assert_eq!(who_controls(&engine, sword), them());
    assert_eq!(wearer(&engine, sword), None);
}

#[test]
fn my_own_sword_stays_where_it_is() {
    let mut engine = table([
        Seat::with(&[TOOLS, BEAR, SWORD]).at(20),
        Seat::default().at(20),
    ]);
    to_main(&mut engine, me());
    let (bear, sword) = (on_board(&engine, BEAR), on_board(&engine, SWORD));
    tool(&mut engine, BORROW, &[bear, sword]);
    to_main(&mut engine, them());
    assert_eq!(who_controls(&engine, sword), me());
    assert_eq!(wearer(&engine, sword), Some(bear), "I never lost it");
}

#[test]
fn a_captive_is_free_once_the_crown_moves() {
    let mut engine = table([Seat::with(&[TOOLS]).at(20), Seat::with(&[BEAR]).at(20)]);
    to_main(&mut engine, me());
    let bear = on_board(&engine, BEAR);
    tool(&mut engine, WHILE_CROWNED, &[bear]);
    assert_eq!(who_controls(&engine, bear), them(), "nobody wears it");
    tool(&mut engine, CROWN_THEM, &[]);
    tool(&mut engine, WHILE_CROWNED, &[bear]);
    assert_eq!(who_controls(&engine, bear), me());
    // The same player becoming it again changes nothing.
    tool(&mut engine, CROWN_THEM, &[]);
    assert_eq!(who_controls(&engine, bear), me());
    tool(&mut engine, CROWN_ME, &[]);
    assert_eq!(who_controls(&engine, bear), them());
    tool(&mut engine, CROWN_THEM, &[]);
    assert_eq!(
        who_controls(&engine, bear),
        them(),
        "it does not begin again"
    );
}

#[test]
fn it_is_the_player_attacked_who_has_the_most_life() {
    let third = PlayerId::new(2);
    for (attacked, gained) in [(them(), 0), (third, 1)] {
        let mut engine = table([
            Seat::with(&[PREACHER]).at(20),
            Seat::default().at(19),
            Seat::default().at(20),
        ]);
        walk_until(&mut engine, |e| {
            matches!(e.pending(), Pending::ChooseAttackers { .. })
        });
        let preacher = on_board(&engine, PREACHER);
        engine
            .apply(
                me(),
                PlayerAction::DeclareAttackers {
                    attackers: vec![(preacher, Defender::Player(attacked))],
                },
            )
            .expect("it may attack either");
        walk_until(&mut engine, |e| e.state().turn.phase == Phase::SecondMain);
        assert_eq!(life(&engine, me()), 20 + gained, "attacking {attacked:?}");
    }
}

#[test]
fn control_for_good_is_not_undone_by_the_crown() {
    let mut engine = table([Seat::with(&[TOOLS]).at(20), Seat::with(&[BEAR]).at(20)]);
    to_main(&mut engine, me());
    let bear = on_board(&engine, BEAR);
    tool(&mut engine, TAKE_FOR_GOOD, &[bear]);
    tool(&mut engine, CROWN_THEM, &[]);
    tool(&mut engine, CROWN_ME, &[]);
    assert_eq!(who_controls(&engine, bear), me());
}
