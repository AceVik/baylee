//! Sentences a script spreads over several steps: a card from the hand with
//! the counters of its kind, a draw for each player who fell short, and what
//! the player who had a stolen permanent gets. And {X} in a mana cost
//! (`Filter::XInManaCost`).

use super::*;
use baylee_cards_dsl::{ChooseMove, ChooseZone, Condition, MoveSubject, ThisWay, ZoneRef};
use baylee_core::generated::subtypes::artifact;

const PLAIN: u32 = 99_800;
const SHIP: u32 = 99_801;
const BOTH: u32 = 99_802;
const TRICK: u32 = 99_803;
const HYDRA: u32 = 99_804;

const SPACECRAFT: Filter = Filter::HasSubtype(artifact::SPACECRAFT);
static CREW: Filter = Filter::Or(&[Filter::CREATURE, SPACECRAFT]);
const IN_HAND: Filter = Filter::InZone(ZoneRef::Hand);
static ONLY_CREATURE: Filter = Filter::And(&[IN_HAND, Filter::CREATURE, Filter::Not(&SPACECRAFT)]);
static ONLY_SHIP: Filter = Filter::And(&[IN_HAND, SPACECRAFT, Filter::NONCREATURE]);
static OF_BOTH: Filter = Filter::And(&[IN_HAND, Filter::CREATURE, SPACECRAFT]);

const TWO: Amount = Amount::Fixed(2);

const fn enter(kind: CounterKind) -> Effect {
    Effect::MoveAndModify {
        subject: MoveSubject::Target(TargetSpec::EventObject),
        expected_origin: Some(ZoneRef::Hand),
        blink: false,
        owner_control: false,
        tapped: false,
        face: None,
        counters: Some((kind, TWO)),
        modifiers: &[],
        duration: baylee_cards_dsl::Duration::Indefinitely,
        attach_source: false,
        when_source_leaves: None,
    }
}

static BY_KIND: &[Effect] = &[
    Effect::IfEventObjectMatches {
        filter: &ONLY_CREATURE,
        then: &[enter(CounterKind::P1P1)],
    },
    Effect::IfEventObjectMatches {
        filter: &ONLY_SHIP,
        then: &[enter(CounterKind::Charge)],
    },
    Effect::IfEventObjectMatches {
        filter: &OF_BOTH,
        then: &[
            enter(CounterKind::P1P1),
            Effect::AddCounterFilter {
                filter: &Filter::Reference,
                kind: CounterKind::Charge,
                amount: TWO,
            },
        ],
    },
];

fn ships() -> Vec<&'static CardDef> {
    let plain = creature_face("Ensign", "{4}", 1, 1);
    let mut ship = face("Shuttle", "{4}", TypeSet::ARTIFACT);
    ship.subtypes = &[artifact::SPACECRAFT];
    let mut both = creature_face("Living Ship", "{4}", 1, 1);
    both.types = TypeSet::ARTIFACT.union(TypeSet::CREATURE);
    both.subtypes = &[artifact::SPACECRAFT];
    [(PLAIN, plain), (SHIP, ship), (BOTH, both)]
        .into_iter()
        .map(|(index, face)| card(index, face, KeywordSet::EMPTY, &[]))
        .collect()
}

/// "You may put a creature or Spacecraft card from your hand onto the
/// battlefield. It enters with …": each card with what is said of its kind,
/// one of both kinds with both, and none at all for who declines.
#[test]
fn a_card_enters_with_the_counters_of_its_kind() {
    static GATE: &[AbilityDef] = &[free(
        &[Effect::ChooseCard {
            chooser: PlayerRel::You,
            zone: ChooseZone::Hand(PlayerRel::You),
            filter: &CREW,
            min: 0,
            max: Amount::Fixed(1),
            movement: ChooseMove::None,
            then: BY_KIND,
        }],
        None,
    )];
    for (index, plus, charge) in [(PLAIN, 2, 0), (SHIP, 0, 2), (BOTH, 2, 2), (TRICK, 0, 0)] {
        let mut cards = ships();
        cards.push(permanent("{0}", GATE));
        cards.push(card(
            TRICK,
            face("Trick", "{4}", TypeSet::INSTANT),
            KeywordSet::EMPTY,
            &[],
        ));
        let mut engine = bench(
            7700,
            cards,
            [
                Seat::with(&[SPELL]).holding(&[PLAIN, SHIP, BOTH, TRICK]),
                Seat::default(),
            ],
        );
        to_main(&mut engine, me());
        let source = the(&engine, ZoneLocation::Battlefield, SPELL);
        let wanted = the(&engine, ZoneLocation::Hand(me()), index);
        activate(&mut engine, me(), source, 0);
        walk_until(&mut engine, |e| {
            matches!(e.pending(), Pending::ChooseCards { .. })
        });
        let Pending::ChooseCards {
            options, min: 0, ..
        } = engine.pending().clone()
        else {
            panic!("an offer, not {:?}", engine.pending())
        };
        assert_eq!(options.len(), 3, "the instant is neither");
        let taken = if options.contains(&wanted) {
            vec![wanted]
        } else {
            vec![]
        };
        engine
            .apply(me(), PlayerAction::ChooseObjects { objects: taken })
            .expect("one or none");
        settle(&mut engine, me());
        if index == TRICK {
            assert_eq!(objects(&engine, ZoneLocation::Battlefield, SPELL).len(), 1);
            assert_eq!(
                engine.state().zones.list(ZoneLocation::Hand(me())).len(),
                4,
                "nothing was put"
            );
            continue;
        }
        let arrived = the(&engine, ZoneLocation::Battlefield, index);
        let counters = &engine.state().object(arrived).expect("it entered").counters;
        assert_eq!(
            [
                counters.get(CounterKind::P1P1),
                counters.get(CounterKind::Charge)
            ],
            [plus, charge],
            "card {index}"
        );
    }
}

/// "Each opponent discards two cards. For each opponent who didn't discard
/// two nonland cards this way, you draw a card": each is measured by what
/// they discarded themselves, and a hand of one card falls short.
#[test]
fn a_draw_for_each_opponent_who_fell_short() {
    static EXTORT: &[AbilityDef] = &[free(
        &[
            Effect::DiscardForPlayers {
                who: PlayerRel::EachOpponent,
                count: 2,
            },
            Effect::ForEachPlayer {
                players: PlayerRel::EachOpponent,
                effects: &[Effect::IfCondition {
                    condition: Condition::AmountAtLeast(
                        Amount::ThisWayBy {
                            what: ThisWay::DiscardedMatching(&Filter::NONLAND),
                            who: PlayerRel::EventPlayer,
                        },
                        2,
                    ),
                    then: &[],
                    otherwise: &[Effect::draw(1)],
                }],
            },
        ],
        None,
    )];
    let drawn = |second: &[u32], third: &[u32]| {
        let mut cards = ships();
        cards.push(permanent("{0}", EXTORT));
        let mut engine = bench(
            7701,
            cards,
            [
                Seat::with(&[SPELL]),
                Seat::default().holding(second),
                Seat::default().holding(third),
            ],
        );
        to_main(&mut engine, me());
        let source = the(&engine, ZoneLocation::Battlefield, SPELL);
        let hand = |e: &Bench| e.state().zones.list(ZoneLocation::Hand(me())).len();
        let before = hand(&engine);
        activate(&mut engine, me(), source, 0);
        loop {
            walk_until(&mut engine, |e| {
                matches!(e.pending(), Pending::ChooseCards { .. })
                    || e.state().zones.list(ZoneLocation::Stack).is_empty()
            });
            let Pending::ChooseCards {
                player,
                options,
                min,
                ..
            } = engine.pending().clone()
            else {
                break;
            };
            let objects = options.into_iter().take(min as usize).collect();
            engine
                .apply(player, PlayerAction::ChooseObjects { objects })
                .expect("the cards they discard");
        }
        hand(&engine) - before
    };
    assert_eq!(drawn(&[PLAIN, SHIP], &[PLAIN, PLAIN]), 0);
    assert_eq!(drawn(&[PLAIN, SHIP], &[PLAIN]), 1, "one card is not two");
    assert_eq!(drawn(&[], &[PLAIN]), 2);
}

/// The printed cost of a spell with {X} has it whatever X was announced as.
#[test]
fn a_spell_with_x_in_its_mana_cost() {
    static WATCH: &[AbilityDef] = &[triggered!(
        Trigger::SpellCast(&Filter::XInManaCost),
        &[Effect::gain_life(1)]
    )];
    let mut engine = bench(
        7702,
        vec![
            permanent("{0}", WATCH),
            card(
                HYDRA,
                creature_face("Hydra", "{X}", 1, 1),
                KeywordSet::EMPTY,
                &[],
            ),
            card(
                PLAIN,
                creature_face("Ensign", "{0}", 1, 1),
                KeywordSet::EMPTY,
                &[],
            ),
        ],
        [
            Seat::with(&[SPELL]).holding(&[HYDRA, PLAIN]),
            Seat::default(),
        ],
    );
    to_main(&mut engine, me());
    let before = life(&engine, me());
    let plain = the(&engine, ZoneLocation::Hand(me()), PLAIN);
    engine
        .apply(me(), PlayerAction::CastSpell { card: plain })
        .expect("a free creature");
    settle(&mut engine, me());
    assert_eq!(life(&engine, me()), before, "no X in it");
    let hydra = the(&engine, ZoneLocation::Hand(me()), HYDRA);
    engine
        .apply(me(), PlayerAction::CastSpell { card: hydra })
        .expect("a creature for X");
    if matches!(engine.pending(), Pending::ChooseNumber { .. }) {
        announce_x(&mut engine, 0);
    }
    settle(&mut engine, me());
    assert_eq!(
        life(&engine, me()),
        before + 1,
        "X was 0 and is still there"
    );
}
