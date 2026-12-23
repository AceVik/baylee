//! What a player is, compared (`DefenderIs::Compared`, `Not`,
//! `DefendingPlayer`): "a player who controls more lands than you", "if
//! defending player has two or fewer cards in hand", against made-up cards and
//! three seats.
use super::*;
use baylee_cards_dsl::{
    AmountCmp, ComparedWith, Condition, CounterKind, DefenderIs, Filter, PlayerMeasure, PlayerRel,
    Trigger, triggered,
};
use baylee_core::ids::Defender;

const BEAR: u32 = 99_801;
const WOLF: u32 = 99_802;
const RELIC: u32 = 99_803;
const WALKER: u32 = 99_804;
const LISTENER: u32 = 99_805;
const BITER: u32 = 99_806;
const SURVEYOR: u32 = 99_807;
const GIFT: u32 = 99_808;

const POISONED: DefenderIs = DefenderIs::Compared {
    what: PlayerMeasure::Counters(CounterKind::Poison),
    op: AmountCmp::AtLeast,
    with: ComparedWith::Number(1),
};
static POISONED_PLAYER: DefenderIs = POISONED;
static ON_THE_PLAYER: Filter = Filter::And(&[Filter::This, Filter::AttackingDefender(POISONED)]);
static ON_ANY_OF_THEIRS: Filter = Filter::And(&[
    Filter::This,
    Filter::AttackingDefender(DefenderIs::DefendingPlayer(&POISONED_PLAYER)),
]);
static LISTENS: &[AbilityDef] = &[
    triggered!(Trigger::Attacks(&ON_THE_PLAYER), &[Effect::gain_life(1)]),
    triggered!(
        Trigger::Attacks(&ON_ANY_OF_THEIRS),
        &[Effect::gain_life(10)]
    ),
];

const MORE_THAN_YOU: DefenderIs = DefenderIs::Compared {
    what: PlayerMeasure::Controls(&Filter::ARTIFACT),
    op: AmountCmp::GreaterThan,
    with: ComparedWith::You,
};
/// "Whenever this deals combat damage to a player, if that player controls
/// more artifacts than you": once as the trigger's own condition, once asked
/// while it resolves.
static BITES: &[AbilityDef] = &[
    triggered!(
        Trigger::DealsCombatDamageToPlayer(&Filter::This),
        &[Effect::gain_life(1)],
        condition = Some(Condition::PlayerIs(PlayerRel::DamagedPlayer, MORE_THAN_YOU))
    ),
    triggered!(
        Trigger::DealsCombatDamageToPlayer(&Filter::This),
        &[Effect::IfCondition {
            condition: Condition::PlayerIs(PlayerRel::DamagedPlayer, MORE_THAN_YOU),
            then: &[Effect::gain_life(10)],
            otherwise: &[Effect::gain_life(100)],
        }]
    ),
];
/// "Whenever an artifact enters, if its controller controls more than you."
static SURVEYS: &[AbilityDef] = &[triggered!(
    Trigger::EntersBattlefield(&Filter::ARTIFACT),
    &[Effect::gain_life(1)],
    condition = Some(Condition::PlayerIs(
        PlayerRel::ControllerOfEvent,
        MORE_THAN_YOU
    ))
)];

/// Two creatures of one creature type; the Listener has none.
fn of_a_kind(name: &'static str) -> FaceDef {
    FaceDef {
        subtypes: &[baylee_core::generated::subtypes::creature::BEAR],
        ..creature_face(name, "{0}", 2, 2)
    }
}

fn cards() -> Vec<&'static CardDef> {
    let plain = |index, face, abilities| card(index, face, KeywordSet::EMPTY, abilities);
    vec![
        plain(BEAR, of_a_kind("Bear"), &[]),
        plain(WOLF, of_a_kind("Wolf"), &[]),
        plain(RELIC, face("Relic", "{0}", TypeSet::ARTIFACT), &[]),
        plain(
            WALKER,
            FaceDef {
                loyalty: Some(9),
                ..face("Walker", "{0}", TypeSet::PLANESWALKER)
            },
            &[],
        ),
        plain(LISTENER, creature_face("Listener", "{0}", 1, 1), LISTENS),
        plain(BITER, creature_face("Biter", "{0}", 1, 1), BITES),
        plain(
            SURVEYOR,
            face("Surveyor", "{0}", TypeSet::ENCHANTMENT),
            SURVEYS,
        ),
        plain(GIFT, face("Gift", "{0}", TypeSet::ARTIFACT), &[]),
    ]
}

/// Whether `who`, of whom only one may be meant, is what `what` says.
#[track_caller]
fn is(engine: &Bench, who: PlayerRel, what: DefenderIs) -> bool {
    let source = the(engine, ZoneLocation::Battlefield, LISTENER);
    crate::eval::condition_holds(engine.state(), me(), source, Condition::PlayerIs(who, what))
}

const fn compared(what: PlayerMeasure, op: AmountCmp, with: ComparedWith) -> DefenderIs {
    DefenderIs::Compared { what, op, with }
}

/// Each number is that player's own, set against a printed number.
#[test]
fn every_measure_reads_its_own_number() {
    let mut engine = bench(
        801,
        cards(),
        [
            Seat::with(&[LISTENER]),
            Seat::with(&[RELIC, RELIC, BEAR])
                .holding(&[BEAR, WOLF])
                .at(13),
        ],
    );
    to_main(&mut engine, me());
    let state = engine.dev_state_mut(me()).expect("dev commands");
    state.players[1].poison = 3;
    state.per_turn.life_lost_amount[1] = 4;
    for (what, number) in [
        (PlayerMeasure::Life, 13),
        (PlayerMeasure::CardsInHand, 2),
        (PlayerMeasure::CardsInGraveyard, 0),
        (PlayerMeasure::Counters(CounterKind::Poison), 3),
        (PlayerMeasure::Controls(&Filter::ARTIFACT), 2),
        (PlayerMeasure::LifeLostThisTurn, 4),
    ] {
        for (op, against, expected) in [
            (AmountCmp::Equal, number, true),
            (AmountCmp::AtLeast, number + 1, false),
            (AmountCmp::LessThan, number + 1, true),
            (AmountCmp::GreaterThan, number, false),
        ] {
            let asked = compared(what, op, ComparedWith::Number(against));
            assert_eq!(
                is(&engine, PlayerRel::Opponent, asked),
                expected,
                "{asked:?}"
            );
        }
    }
}

/// "More than you" asks one player, "more than each other player" all of
/// them, and "than each opponent" only that player's opponents.
#[test]
fn the_other_side_is_you_or_every_other_player() {
    const MORE: AmountCmp = AmountCmp::GreaterThan;
    const RELICS: PlayerMeasure = PlayerMeasure::Controls(&Filter::ARTIFACT);
    // What each of the three controls; whether the second has more than "you"
    // and more than each other player.
    let tables: [(&[u32], &[u32], &[u32], bool, bool); 3] = [
        (&[LISTENER, RELIC], &[RELIC, RELIC], &[], true, true),
        (
            &[LISTENER, RELIC],
            &[RELIC, RELIC],
            &[RELIC, RELIC],
            true,
            false,
        ),
        (&[LISTENER, RELIC], &[RELIC], &[], false, false),
    ];
    for (mine, theirs, thirds, than_me, than_all) in tables {
        let mut engine = bench(
            802,
            cards(),
            [Seat::with(mine), Seat::with(theirs), Seat::with(thirds)],
        );
        to_main(&mut engine, me());
        // Asked as the second player's own ability, so "you" is that player.
        let second = |what| {
            crate::eval::condition_holds(
                engine.state(),
                them(),
                the(&engine, ZoneLocation::Battlefield, LISTENER),
                Condition::PlayerIs(PlayerRel::You, what),
            )
        };
        assert_eq!(
            second(compared(RELICS, MORE, ComparedWith::EachOtherPlayer)),
            than_all,
            "{theirs:?} against {mine:?} and {thirds:?}"
        );
        assert_eq!(
            second(compared(
                RELICS,
                MORE,
                ComparedWith::EachOpponentOfThatPlayer
            )),
            than_all,
            "at a table of three every other player is an opponent"
        );
        let more_than_you = compared(RELICS, MORE, ComparedWith::You);
        let any_opponent = is(&engine, PlayerRel::EachOpponent, more_than_you);
        assert_eq!(any_opponent, than_me, "{theirs:?} against {mine:?}");
        assert!(
            !second(more_than_you),
            "nobody controls more than themselves"
        );
    }
}

/// The most creatures of one player that share a type: two of a kind are two,
/// and a creature without a type is one by itself.
#[test]
fn creatures_that_share_a_type_are_counted_by_type() {
    let mut engine = bench(
        803,
        cards(),
        [Seat::with(&[LISTENER]), Seat::with(&[BEAR, WOLF, RELIC])],
    );
    to_main(&mut engine, me());
    for (who, number) in [(PlayerRel::You, 1), (PlayerRel::Opponent, 2)] {
        let share = |n| {
            compared(
                PlayerMeasure::CreaturesSharingAType,
                AmountCmp::AtLeast,
                ComparedWith::Number(n),
            )
        };
        assert!(is(&engine, who, share(number)), "{who:?}");
        assert!(!is(&engine, who, share(number + 1)), "{who:?}");
    }
}

/// An attack on the poisoned player's planeswalker is none on the player
/// (CR 508.3a), but its defending player is that player (CR 508.5).
#[test]
fn the_defending_player_of_a_planeswalker_is_its_controller() {
    for (poison, at_the_walker, expected) in [(0, false, 0), (1, false, 11), (1, true, 10)] {
        let mut engine = bench(
            804,
            cards(),
            [Seat::with(&[LISTENER]), Seat::with(&[WALKER])],
        );
        to_main(&mut engine, me());
        engine.dev_state_mut(me()).expect("dev commands").players[1].poison = poison;
        walk_until(
            &mut engine,
            |e| matches!(e.pending(), Pending::ChooseAttackers { player, .. } if *player == me()),
        );
        let attacker = the(&engine, ZoneLocation::Battlefield, LISTENER);
        let defender = if at_the_walker {
            Defender::Planeswalker(the(&engine, ZoneLocation::Battlefield, WALKER))
        } else {
            Defender::Player(them())
        };
        let before = life(&engine, me());
        engine
            .apply(
                me(),
                PlayerAction::DeclareAttackers {
                    attackers: vec![(attacker, defender)],
                },
            )
            .expect("a legal attack");
        super::lane_triggers2_events::finish(&mut engine);
        assert_eq!(life(&engine, me()) - before, expected);
    }
}

/// "That player" of a trigger is the one dealt the damage, in the trigger's
/// condition and while it resolves: of two opponents, the one with more
/// artifacts than "you" and the one without.
#[test]
fn that_player_of_a_trigger_is_the_one_the_event_was_about() {
    for (attacked, expected) in [(them(), 11), (PlayerId::new(2), 100)] {
        let mut engine = bench(
            805,
            cards(),
            [
                Seat::with(&[BITER, RELIC]),
                Seat::with(&[RELIC, RELIC]),
                Seat::with(&[RELIC]),
            ],
        );
        to_main(&mut engine, me());
        walk_until(
            &mut engine,
            |e| matches!(e.pending(), Pending::ChooseAttackers { player, .. } if *player == me()),
        );
        let biter = the(&engine, ZoneLocation::Battlefield, BITER);
        let before = life(&engine, me());
        engine
            .apply(
                me(),
                PlayerAction::DeclareAttackers {
                    attackers: vec![(biter, Defender::Player(attacked))],
                },
            )
            .expect("a legal attack");
        super::lane_triggers2_events::finish(&mut engine);
        assert_eq!(life(&engine, me()) - before, expected, "{attacked:?}");
    }
}

/// The controller of what entered is asked, after it entered: a second
/// artifact beside your one is more than yours, a first is not.
#[test]
fn the_controller_of_what_entered_is_compared() {
    for (theirs, expected) in [(&[RELIC][..], 1), (&[][..], 0)] {
        let mut engine = bench(
            806,
            cards(),
            [
                Seat::with(&[SURVEYOR, RELIC]),
                Seat::with(theirs).holding(&[GIFT]),
            ],
        );
        to_main(&mut engine, them());
        let before = life(&engine, me());
        let gift = the(&engine, ZoneLocation::Hand(them()), GIFT);
        engine
            .apply(them(), PlayerAction::CastSpell { card: gift })
            .expect("the artifact is cast");
        super::lane_triggers2_events::finish(&mut engine);
        assert_eq!(life(&engine, me()) - before, expected);
    }
}

/// Only the next card of the pile counts as directly above: a creature card
/// two places up does not, though it is above.
#[test]
fn directly_above_is_the_next_card_of_the_graveyard() {
    let mut engine = bench(
        807,
        cards(),
        [
            Seat::with(&[RELIC, BEAR, GIFT, WOLF]),
            Seat::with(&[LISTENER]),
        ],
    );
    to_main(&mut engine, me());
    let pile = [RELIC, BEAR, GIFT, WOLF].map(|index| {
        let id = the(&engine, ZoneLocation::Battlefield, index);
        engine
            .dev_state_mut(me())
            .expect("dev commands")
            .move_object(
                id,
                ZoneLocation::Graveyard(me()),
                crate::zone::ZonePosition::Top,
                crate::event::Cause::DevCommand,
            )
            .expect("into the graveyard")
    });
    let above =
        |source, condition| crate::eval::condition_holds(engine.state(), me(), source, condition);
    let next = Condition::GraveyardCardDirectlyAbove(&Filter::CREATURE);
    let [relic, bear, gift, wolf] = pile;
    assert!(above(relic, next), "the Bear lies on it");
    assert!(
        !above(bear, next),
        "the Gift lies on it, the Wolf higher up"
    );
    assert!(above(
        bear,
        Condition::GraveyardCardsAbove(&Filter::CREATURE, 1)
    ));
    assert!(above(gift, next));
    assert!(!above(wolf, next), "nothing lies on it");
}
