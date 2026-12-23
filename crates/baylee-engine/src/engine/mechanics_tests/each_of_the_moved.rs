//! "…, then for each of them …" of what an instruction moved, played by
//! cards nobody printed.
//!
//! - Each creature exiled is spoken of as it last was on the battlefield:
//!   its controller gains life equal to its power (CR 608.2h).
//! - "For each permanent put into a graveyard this way, its controller
//!   creates …": one that was not destroyed makes none.
//! - "If they do", of a permanent given to another player: the player who
//!   gave one that is gone draws nothing.

use super::*;
use baylee_cards_dsl::{
    Amount, AmountCmp, Condition, Duration, Filter, PlayerRel, TargetSpec, ThisWay, TokenDef, spell,
};

const ALTAR: u32 = 7614;
const OGRE: u32 = 7615;
const IMP: u32 = 7616;
const ROCK: u32 = 7617;
const GIFT: u32 = 7618;

const CREATURE: TargetSpec = TargetSpec::Object(&Filter::CREATURE);
static ELEPHANT: TokenDef = TokenDef {
    name: "Elephant",
    types: TypeSet::CREATURE,
    power: Some(3),
    toughness: Some(3),
    ..TokenDef::DEFAULT
};
static ALTAR_ABILITIES: &[AbilityDef] = &[
    free(
        &[Effect::CaptureAffected {
            first: &[Effect::exile(CREATURE)],
            then: &[Effect::ForEachRemembered {
                filter: &Filter::Any,
                effects: &[Effect::GainLifeFor {
                    amount: Amount::EventPower,
                    who: PlayerRel::EventPlayer,
                }],
            }],
        }],
        Some(TargetReq::up_to(CREATURE, 3)),
    ),
    free(
        &[
            Effect::destroy(CREATURE),
            Effect::CreateTokensFor {
                player: PlayerRel::EachPlayer,
                token: &ELEPHANT,
                amount: Amount::ThisWayBy {
                    what: ThisWay::Died(&Filter::Any),
                    who: PlayerRel::Recipient,
                },
            },
        ],
        Some(TargetReq::up_to(CREATURE, 3)),
    ),
    free(&[Effect::destroy_all(&Filter::YOUR_CREATURE)], None),
];
static GIFT_ABILITIES: &[AbilityDef] = &[spell!(
    &[
        Effect::WithSecondTarget(&[Effect::GainControlEx {
            target: CREATURE,
            to: PlayerRel::FirstTargetPlayerOrController,
            duration: Duration::Indefinitely,
            untap: false,
            haste_until_eot: false,
        }]),
        Effect::IfCondition {
            condition: Condition::AmountCompare {
                left: &Amount::ThisWay(ThisWay::ControlChanged),
                op: AmountCmp::AtLeast,
                right: &Amount::Fixed(1),
            },
            then: &[Effect::gain_life(5)],
            otherwise: &[],
        },
    ],
    targets = Some(TargetReq::one(TargetSpec::AnyOpponent)),
    second_targets = Some(TargetReq::one(TargetSpec::Object(&Filter::YOUR_CREATURE)))
)];

fn table(mine: &[u32]) -> Bench {
    let body = |index, name, size, keywords| {
        card(index, creature_face(name, "{0}", size, size), keywords, &[])
    };
    let mut engine = bench_now(
        7_614,
        vec![
            card(
                ALTAR,
                face("Altar", "{0}", TypeSet::ARTIFACT),
                KeywordSet::EMPTY,
                ALTAR_ABILITIES,
            ),
            body(OGRE, "Ogre", 5, KeywordSet::EMPTY),
            body(IMP, "Imp", 1, KeywordSet::EMPTY),
            body(ROCK, "Rock", 4, KeywordSet::INDESTRUCTIBLE),
            card(
                GIFT,
                face("Gift", "{0}", TypeSet::INSTANT),
                KeywordSet::EMPTY,
                GIFT_ABILITIES,
            ),
        ],
        [
            Seat::with(mine).holding(&[GIFT]).at(20),
            Seat::with(&[OGRE, ROCK]).at(20),
            Seat::with(&[IMP]).at(20),
        ],
    );
    to_main(&mut engine, me());
    engine
}

/// Uses the altar's ability on every creature there may be a target.
fn on_all(engine: &mut Bench, index: u32) {
    let altar = the(engine, ZoneLocation::Battlefield, ALTAR);
    activate(engine, me(), altar, index);
    if let Pending::ChooseTargets { options, .. } = engine.pending().clone() {
        engine
            .apply(
                me(),
                PlayerAction::ChooseTargets {
                    objects: options,
                    players: vec![],
                },
            )
            .expect("up to three targets");
    }
    settle(engine, me());
}

#[test]
fn each_controller_gains_the_power_of_their_own() {
    let mut engine = table(&[ALTAR]);
    on_all(&mut engine, 0);
    let third = PlayerId::new(2);
    assert_eq!(
        [me(), them(), third].map(|p| life(&engine, p)),
        [20, 29, 21],
        "five and four for one player, one for the other"
    );
}

#[test]
fn what_was_not_destroyed_makes_no_token() {
    let mut engine = table(&[ALTAR]);
    on_all(&mut engine, 1);
    let tokens = |player| {
        engine
            .state()
            .battlefield_seen()
            .filter_map(|id| engine.state().object(id))
            .filter(|o| !o.is_card() && o.controller == player)
            .count()
    };
    let third = PlayerId::new(2);
    assert_eq!([me(), them(), third].map(tokens), [0, 1, 1]);
}

#[test]
fn a_gift_that_is_gone_is_no_gift() {
    for (gone, after) in [(false, 25), (true, 20)] {
        let mut engine = table(&[ALTAR, OGRE]);
        let gift = the(&engine, ZoneLocation::Hand(me()), GIFT);
        engine
            .apply(me(), PlayerAction::CastSpell { card: gift })
            .expect("castable");
        engine
            .apply(me(), PlayerAction::ChoosePlayer(them()))
            .expect("an opponent");
        if let Pending::ChooseTargets { options, .. } = engine.pending().clone() {
            engine
                .apply(
                    me(),
                    PlayerAction::ChooseTargets {
                        objects: options[..1].to_vec(),
                        players: vec![],
                    },
                )
                .expect("the ogre");
        }
        if gone {
            let altar = the(&engine, ZoneLocation::Battlefield, ALTAR);
            activate(&mut engine, me(), altar, 2);
        }
        settle(&mut engine, me());
        assert_eq!(life(&engine, me()), after, "gone: {gone}");
    }
}
