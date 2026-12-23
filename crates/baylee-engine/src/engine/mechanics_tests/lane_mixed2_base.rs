//! Cards that ask for a base power (CR 208.4b), each the only one of its game
//! that does: the record is kept because this card reads it, or not at all.

use super::*;
use baylee_cards_dsl::parts::{Part, Parts};
use baylee_cards_dsl::{
    Amount, AmountCmp, Condition, CounterKind, EnterModifier, Filter, Modifier, PtCount, TargetReq,
    TargetSpec, Trigger, equip, static_ability, triggered,
};

const ASKER: u32 = 9900;
const BEAR: u32 = 9901;
const RUNT: u32 = 9902;

static STRONGER: Filter = Filter::And(&[
    Filter::CREATURE,
    Filter::ControlledByYou,
    Filter::PowerAgainstBase(AmountCmp::GreaterThan),
]);

fn vanilla(index: u32, name: &'static str, power: i16, toughness: i16) -> &'static CardDef {
    card(
        index,
        creature_face(name, "{0}", power, toughness),
        KeywordSet::EMPTY,
        &[],
    )
}

/// A game of `asker` and creatures without abilities, in my first main phase.
fn alone(seed: u64, asker: &'static CardDef, mine: &[u32], hand: &[u32]) -> Bench {
    let cards = vec![
        asker,
        vanilla(BEAR, "Bear", 2, 2),
        vanilla(RUNT, "Runt", 1, 1),
    ];
    let mut engine = bench_now(
        seed,
        cards,
        [Seat::with(mine).holding(hand), Seat::default()],
    );
    assert!(
        engine.state().per_turn.track_base_pt.0,
        "the card was seen to ask"
    );
    to_main(&mut engine, me());
    engine
}

fn grow(engine: &mut Bench, id: ObjectId, counters: u16) {
    let state = engine.dev_state_mut(me()).expect("dev commands");
    state
        .object_mut(id)
        .expect("on the battlefield")
        .counters
        .set(CounterKind::P1P1, counters);
    state.invalidate_projections();
    state.refresh_characteristics();
}

/// Attacks with these and no other, and plays on to the second main phase.
fn attack(engine: &mut Bench, attackers: &[ObjectId]) {
    walk_until(
        engine,
        |e| matches!(e.pending(), Pending::ChooseAttackers { player, .. } if *player == me()),
    );
    let attackers = attackers
        .iter()
        .map(|id| (*id, baylee_core::ids::Defender::Player(them())))
        .collect();
    engine
        .apply(me(), PlayerAction::DeclareAttackers { attackers })
        .expect("the attack is legal");
    walk_until(engine, |e| e.state().turn.phase == Phase::SecondMain);
}

fn hand(engine: &Bench) -> usize {
    engine.state().zones.list(ZoneLocation::Hand(me())).len()
}

fn size(engine: &Bench, id: ObjectId) -> (i16, i16) {
    let c = engine.state().object(id).unwrap().characteristics();
    (c.power.unwrap(), c.toughness.unwrap())
}

/// "Whenever one or more creatures you control each with power greater than its
/// base power deals combat damage to a player, draw a card."
#[test]
fn one_or_more_creatures_above_their_base_power_draw_once() {
    static ABILITIES: &[AbilityDef] = &[
        static_ability!(
            Filter::Any,
            Modifier::OpponentsCantCast(&Filter::Any),
            condition = Some(Condition::YourTurn)
        ),
        triggered!(
            Trigger::OneOrMoreDealCombatDamageToPlayer(&STRONGER),
            &[Effect::draw(1)]
        ),
    ];
    let asker = || {
        card(
            ASKER,
            creature_face("Exemplar", "{0}", 3, 3),
            KeywordSet::EMPTY,
            ABILITIES,
        )
    };
    for (grown, drawn) in [(0, 0), (1, 1), (2, 1)] {
        let mut engine = alone(9900, asker(), &[ASKER, BEAR], &[]);
        let team = [ASKER, BEAR].map(|index| the(&engine, ZoneLocation::Battlefield, index));
        for id in &team[..grown] {
            grow(&mut engine, *id, 1);
        }
        let before = hand(&engine);
        attack(&mut engine, &team);
        assert_eq!(hand(&engine) - before, drawn, "{grown} with a counter");
    }
}

/// "When this creature enters, target creature gets +2/+0. Whenever a creature
/// you control with power greater than its base power deals combat damage to a
/// player, draw a card. This ability triggers only once each turn."
#[test]
fn a_creature_raised_as_this_one_enters_draws_once_a_turn() {
    static ABILITIES: &[AbilityDef] = &[
        triggered!(
            Trigger::ETB,
            &[Effect::PumpTarget {
                power: Amount::Fixed(2),
                toughness: Amount::Fixed(0),
                keywords: KeywordSet::EMPTY,
                duration: baylee_cards_dsl::Duration::UntilEndOfTurn,
            }],
            targets = Some(TargetReq::one(TargetSpec::Object(&Filter::CREATURE)))
        ),
        triggered!(
            Trigger::DealsCombatDamageToPlayer(&STRONGER),
            &[Effect::draw(1)],
            once_per_turn = true
        ),
    ];
    let asker = || {
        card(
            ASKER,
            creature_face("Elastic", "{0}", 2, 2),
            KeywordSet::REACH,
            ABILITIES,
        )
    };
    for (raised, drawn) in [(true, 1), (false, 0)] {
        let mut engine = alone(9901, asker(), &[BEAR, BEAR], &[ASKER]);
        let elastic = the(&engine, ZoneLocation::Hand(me()), ASKER);
        let bears = objects(&engine, ZoneLocation::Battlefield, BEAR);
        engine
            .apply(me(), PlayerAction::CastSpell { card: elastic })
            .expect("a free spell is cast");
        walk_until(&mut engine, |e| {
            matches!(e.pending(), Pending::ChooseTargets { .. })
        });
        let target = if raised { bears[0] } else { elastic };
        engine
            .apply(
                me(),
                PlayerAction::ChooseTargets {
                    objects: vec![target],
                    players: vec![],
                },
            )
            .expect("a legal target");
        settle(&mut engine, me());
        assert_eq!(size(&engine, target), (4, 2));
        // A second one above its base power, and still one card.
        if raised {
            grow(&mut engine, bears[1], 1);
        }
        let before = hand(&engine);
        attack(&mut engine, &bears);
        assert_eq!(hand(&engine) - before, drawn, "raised: {raised}");
    }
}

/// "Equipped creature gets +1/+1 for each creature you control with base power
/// or toughness 1."
#[test]
fn an_equipment_counts_the_creatures_whose_base_size_is_one() {
    static ONES: Filter = Filter::Or(&[
        Filter::And(&[
            Filter::CREATURE,
            Filter::BasePower(AmountCmp::Equal, 1),
            Filter::ControlledByYou,
        ]),
        Filter::And(&[
            Filter::CREATURE,
            Filter::BaseToughness(AmountCmp::Equal, 1),
            Filter::ControlledByYou,
        ]),
    ]);
    static ABILITIES: &[AbilityDef] = &[
        equip!("{0}"),
        static_ability!(
            Filter::And(&[Filter::CREATURE, Filter::AttachedToBySource]),
            Modifier::ModifyPTByCount(PtCount::YouControl(&ONES))
        ),
    ];
    let sword = card(
        ASKER,
        FaceDef {
            subtypes: &[baylee_core::generated::subtypes::artifact::EQUIPMENT],
            ..face("Sword", "{0}", TypeSet::ARTIFACT)
        },
        KeywordSet::EMPTY,
        ABILITIES,
    );
    let mut engine = alone(9902, sword, &[ASKER, BEAR, RUNT, RUNT], &[]);
    let sword = the(&engine, ZoneLocation::Battlefield, ASKER);
    let bear = the(&engine, ZoneLocation::Battlefield, BEAR);
    let runts = objects(&engine, ZoneLocation::Battlefield, RUNT);
    // A 1/1 with a counter is a 2/2 whose base power is 1.
    grow(&mut engine, runts[0], 1);
    activate(&mut engine, me(), sword, 0);
    engine
        .apply(
            me(),
            PlayerAction::ChooseTargets {
                objects: vec![bear],
                players: vec![],
            },
        )
        .expect("a creature of mine");
    settle(&mut engine, me());
    assert_eq!(size(&engine, runts[0]), (2, 2));
    assert_eq!(size(&engine, bear), (4, 4), "both count, grown or not");
}

/// "Enters with twice X +1/+1 counters. Whenever one or more creatures you
/// control with base power 0 deal combat damage to a player, create a 0/0 token
/// with that many +1/+1 counters."
#[test]
fn a_creature_of_counters_leaves_a_token_as_big_as_its_damage() {
    use baylee_cards::generated_tokens::FRACTAL_0_0_BLUE_GREEN;
    static ZEROS: Filter = Filter::And(&[
        Filter::CREATURE,
        Filter::ControlledByYou,
        Filter::BasePower(AmountCmp::Equal, 0),
    ]);
    static ABILITIES: &[AbilityDef] = &[triggered!(
        Trigger::OneOrMoreDealCombatDamageToPlayer(&ZEROS),
        &[Effect::CreateTokenThenCounters {
            token: &FRACTAL_0_0_BLUE_GREEN,
            kind: CounterKind::P1P1,
            amount: Amount::EventAmount,
        }]
    )];
    let primo = card(
        ASKER,
        FaceDef {
            enter_modifiers: &[EnterModifier::WithCounters {
                kind: CounterKind::P1P1,
                amount: Amount::DoubleX,
            }],
            ..creature_face("Unbounded", "{X}", 0, 0)
        },
        KeywordSet::TRAMPLE,
        ABILITIES,
    );
    let cards = vec![primo, vanilla(BEAR, "Bear", 2, 2)];
    let mut engine = bench_now(
        9903,
        cards,
        [
            Seat::with(&[forest(), forest(), BEAR]).holding(&[ASKER]),
            Seat::default(),
        ],
    );
    to_main(&mut engine, me());
    float_all(&mut engine, me());
    let primo = the(&engine, ZoneLocation::Hand(me()), ASKER);
    engine
        .apply(me(), PlayerAction::CastSpell { card: primo })
        .expect("two mana are there");
    engine
        .apply(me(), PlayerAction::ChooseNumber(2))
        .expect("X is 2");
    settle(&mut engine, me());
    assert_eq!(size(&engine, primo), (4, 4));
    let bear = the(&engine, ZoneLocation::Battlefield, BEAR);
    let tokens = |engine: &Bench| -> Vec<(i16, i16)> {
        engine
            .state()
            .zones
            .list(ZoneLocation::Battlefield)
            .iter()
            .filter(|id| {
                engine
                    .state()
                    .object(**id)
                    .is_some_and(|o| o.token.is_some())
            })
            .map(|id| size(engine, *id))
            .collect()
    };
    // It came this turn, so the bear attacks alone and leaves nothing.
    attack(&mut engine, &[bear]);
    assert_eq!(tokens(&engine), []);
    let turn = engine.state().turn.number;
    walk_until(&mut engine, |e| e.state().turn.number > turn + 1);
    attack(&mut engine, &[primo, bear]);
    assert_eq!(tokens(&engine), [(4, 4)], "the bear's damage is not in it");
}

/// Every card of the pool is searched to its last field: what the search meets
/// is what the definition spells out, as often as it stands there.
#[test]
fn the_search_meets_every_part_of_every_card() {
    struct Count<'a>(&'a [&'a str], Vec<usize>);
    impl core::fmt::Write for Count<'_> {
        fn write_str(&mut self, text: &str) -> core::fmt::Result {
            for (name, seen) in self.0.iter().zip(&mut self.1) {
                *seen += usize::from(*name == text);
            }
            Ok(())
        }
    }
    // Names no other enum of the DSL has, or the two counts would differ.
    let names = [
        "ControlledByYou",
        "ControlledByActivePlayer",
        "DoubleX",
        "DrawCards",
    ];
    let mut cards = 0;
    let mut all = 0;
    for def in baylee_cards::all() {
        use core::fmt::Write;
        let mut text = Count(&names, vec![0; names.len()]);
        write!(text, "{def:?}").expect("counting never fails");
        let mut met = vec![0; names.len()];
        def.any_part(&mut |part| {
            let place = match part {
                Part::Filter(Filter::ControlledByYou) => Some(0),
                Part::Filter(Filter::ControlledByActivePlayer) => Some(1),
                Part::Amount(Amount::DoubleX) => Some(2),
                Part::Effect(Effect::DrawCards { .. }) => Some(3),
                _ => None,
            };
            if let Some(place) = place {
                met[place] += 1;
            }
            false
        });
        assert_eq!(met, text.1, "{}", def.faces[0].name);
        cards += 1;
        all += met.iter().sum::<usize>();
    }
    assert!(cards > 1000 && all > cards / 2, "{all} parts of {cards}");
}

/// "All creature cards in all graveyards that were put there from the
/// battlefield this turn" (Thrilling Encore): what came back to me, and whether
/// the game counts the turn's moves as something it reads, although the card
/// says so only in what it moves.
fn raised_this_turn(revision: u16) -> ((usize, usize), bool) {
    use baylee_cards_dsl::{Duration, MoveSubject, ZoneRef, ZoneSel, spell};
    const SLAY: u32 = 9903;
    static FELL_THIS_TURN: Filter = Filter::And(&[
        Filter::CREATURE,
        Filter::EnteredCurrentZoneThisTurn(Some(ZoneRef::Battlefield)),
    ]);
    static ENCORE: &[AbilityDef] = &[spell!(&[Effect::MoveAndModify {
        subject: MoveSubject::AllInZone {
            zone: ZoneSel::GraveyardAll,
            filter: &FELL_THIS_TURN,
        },
        expected_origin: Some(ZoneRef::Graveyard),
        blink: false,
        owner_control: false,
        tapped: false,
        face: None,
        counters: None,
        modifiers: &[],
        duration: Duration::Indefinitely,
        attach_source: false,
        when_source_leaves: None,
    }])];
    static SLAYS: &[AbilityDef] = &[spell!(&[Effect::DestroyAll {
        filter: &Filter::CREATURE,
        no_regen: false,
    }])];
    let sorcery = |index, name, abilities| {
        card(
            index,
            face(name, "{0}", TypeSet::SORCERY),
            KeywordSet::EMPTY,
            abilities,
        )
    };
    let mut engine = bench_at(
        revision,
        9907,
        vec![
            sorcery(ASKER, "Encore", ENCORE),
            sorcery(SLAY, "Slay", SLAYS),
            vanilla(BEAR, "Bear", 2, 2),
            vanilla(RUNT, "Runt", 1, 1),
        ],
        [
            Seat::with(&[BEAR]).holding(&[SLAY, ASKER]),
            Seat::with(&[RUNT]),
        ],
    );
    to_main(&mut engine, me());
    for spell in [SLAY, ASKER] {
        let card = the(&engine, ZoneLocation::Hand(me()), spell);
        engine
            .apply(me(), PlayerAction::CastSpell { card })
            .expect("a free spell is cast");
        settle(&mut engine, me());
    }
    let mine = |index| {
        objects(&engine, ZoneLocation::Battlefield, index)
            .into_iter()
            .filter(|id| {
                engine
                    .state()
                    .object(*id)
                    .is_some_and(|o| o.controller == me())
            })
            .count()
    };
    (
        (mine(BEAR), mine(RUNT)),
        engine.state().per_turn.zone_changes.tracked,
    )
}

#[test]
fn what_a_card_moves_is_searched_for_what_it_asks() {
    assert_eq!(raised_this_turn(6), ((1, 1), true));
    // A recorded game keeps its hashes, which did not have the moves.
    assert_eq!(raised_this_turn(5), ((1, 1), false));
}
