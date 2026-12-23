//! `Effect::PlayRemembered`: "you may play one of those cards", "its owner
//! may play it. A spell cast this way costs {2} more", "pay life equal to
//! its mana value rather than its mana cost".

use super::*;
use crate::zone::Zone;
use baylee_cards_dsl::{
    AltCastPrice, Duration, Filter, PlayerRel, TargetSpec, ZonePlayCastRider, ZonePlayGrant,
};

const DRIVER: u32 = 99_780;
const ROCK: u32 = 99_781;
const GEM: u32 = 99_782;
const FIELD: u32 = 99_783;
const DEAR: u32 = 99_784;

const NONTOKEN: TargetSpec = TargetSpec::Object(&Filter::Another);

/// Exiles one or two chosen permanents and lets `grant` say who may play
/// them.
macro_rules! exile_then {
    ($count:expr, $filter:expr, $grant:expr, $duration:expr, $limit:expr) => {
        free(
            &[Effect::CaptureAffected {
                first: &[Effect::Exile { target: NONTOKEN }],
                then: &[Effect::PlayRemembered {
                    filter: $filter,
                    grant: $grant,
                    duration: $duration,
                    limit: $limit,
                }],
            }],
            Some(TargetReq::exactly(NONTOKEN, $count)),
        )
    };
}

const ONE_OF_TWO: u32 = 0;
const FOR_LIFE: u32 = 1;
const OWNERS_PAY_MORE: u32 = 2;
const GEMS_ONLY: u32 = 3;
const OPPONENTS_PAY_MORE: u32 = 4;
const THEIRS: Filter = Filter::OwnedBy(PlayerRel::EachOpponent);
static DRIVE: &[AbilityDef] = &[
    exile_then!(
        2,
        &Filter::Any,
        ZonePlayGrant::exiled().with_lands(),
        Duration::UntilEndOfTurn,
        Some(1)
    ),
    exile_then!(
        1,
        &Filter::Any,
        ZonePlayGrant::exiled().priced(AltCastPrice::PayLifeEqualToManaValue),
        Duration::UntilEndOfTurn,
        None
    ),
    exile_then!(
        2,
        &Filter::Any,
        ZonePlayGrant::exiled()
            .with_lands()
            .to_owners(PlayerRel::EachPlayer)
            .priced(AltCastPrice::NormalPlus(Cost {
                mana: baylee_core::mana!("{2}"),
                parts: &[]
            }))
            .riding(ZonePlayCastRider::LandsEnterTapped),
        Duration::Indefinitely,
        None
    ),
    exile_then!(
        2,
        &Filter::And(&[Filter::Reference, Filter::CREATURE]),
        ZonePlayGrant::exiled(),
        Duration::UntilEndOfTurn,
        None
    ),
    // "Its owner may play it. A spell cast by an opponent this way costs {2}
    // more to cast."
    free(
        &[Effect::CaptureAffected {
            first: &[Effect::Exile { target: NONTOKEN }],
            then: &[
                Effect::PlayRemembered {
                    filter: &Filter::Not(&THEIRS),
                    grant: ZonePlayGrant::exiled()
                        .with_lands()
                        .to_owners(PlayerRel::EachPlayer),
                    duration: Duration::Indefinitely,
                    limit: None,
                },
                Effect::PlayRemembered {
                    filter: &THEIRS,
                    grant: ZonePlayGrant::exiled()
                        .with_lands()
                        .priced(AltCastPrice::NormalPlus(Cost {
                            mana: baylee_core::mana!("{2}"),
                            parts: &[],
                        }))
                        .to_owners(PlayerRel::EachPlayer),
                    duration: Duration::Indefinitely,
                    limit: None,
                },
            ],
        }],
        Some(TargetReq::exactly(NONTOKEN, 2)),
    ),
];

fn cards() -> Vec<&'static CardDef> {
    let plain = |index, face, abilities| card(index, face, KeywordSet::EMPTY, abilities);
    vec![
        plain(DRIVER, face("Driver", "{0}", TypeSet::ARTIFACT), DRIVE),
        plain(ROCK, face("Rock", "{0}", TypeSet::ARTIFACT), &[]),
        plain(GEM, creature_face("Gem", "{0}", 1, 1), &[]),
        plain(DEAR, creature_face("Dear", "{3}", 3, 3), &[]),
        plain(FIELD, face("Field", "{0}", TypeSet::LAND), &[]),
    ]
}

/// The first seat's main phase, the driver used on the other seat's cards.
fn after(seed: u64, ability: u32, theirs: &[u32], exiled: &[u32]) -> (Bench, Vec<ObjectId>) {
    after_at(
        seed,
        [Seat::with(&[DRIVER]), Seat::with(theirs)],
        ability,
        exiled,
    )
}

fn after_at<const N: usize>(
    seed: u64,
    seats: [Seat; N],
    ability: u32,
    exiled: &[u32],
) -> (Bench, Vec<ObjectId>) {
    let mut engine = bench_now(seed, cards(), seats);
    to_main(&mut engine, me());
    let targets: Vec<ObjectId> = exiled
        .iter()
        .map(|index| the(&engine, ZoneLocation::Battlefield, *index))
        .collect();
    let driver = the(&engine, ZoneLocation::Battlefield, DRIVER);
    activate(&mut engine, me(), driver, ability);
    engine
        .apply(
            me(),
            PlayerAction::ChooseTargets {
                objects: targets.clone(),
                players: vec![],
            },
        )
        .expect("the targets are legal");
    settle(&mut engine, me());
    (engine, targets)
}

fn zone(engine: &Bench, card: ObjectId) -> Zone {
    engine.state().object(card).expect("the card").zone
}

/// What `seat` may cast or play among `cards` now, with the mana it holds.
fn open(engine: &Bench, seat: PlayerId, cards: &[ObjectId]) -> Vec<bool> {
    let (player, legal) = offer(engine);
    assert_eq!(player, seat);
    cards
        .iter()
        .map(|card| legal.castable.contains(card) || legal.lands.contains(card))
        .collect()
}

fn cast(engine: &mut Bench, seat: PlayerId, card: ObjectId) {
    engine
        .apply(seat, PlayerAction::CastSpell { card })
        .expect("the card may be cast");
    settle(engine, seat);
}

/// "You may play one of those cards": the first one played ends it for the
/// other.
#[test]
fn one_of_those_cards_is_one() {
    let (mut engine, both) = after(780, ONE_OF_TWO, &[ROCK, GEM], &[ROCK, GEM]);
    assert_eq!(open(&engine, me(), &both), [true, true]);
    cast(&mut engine, me(), both[0]);
    assert_eq!(zone(&engine, both[0]), Zone::Battlefield);
    assert_eq!(open(&engine, me(), &both), [false, false]);
    assert_eq!(zone(&engine, both[1]), Zone::Exile);
}

/// A land played this way is the one card too.
#[test]
fn a_land_played_is_the_one_card() {
    let (mut engine, both) = after(781, ONE_OF_TWO, &[FIELD, GEM], &[FIELD, GEM]);
    assert_eq!(open(&engine, me(), &both), [true, true]);
    engine
        .apply(me(), PlayerAction::PlayLand { card: both[0] })
        .expect("the land may be played");
    settle(&mut engine, me());
    assert_eq!(zone(&engine, both[0]), Zone::Battlefield);
    let field = engine.state().object(both[0]).expect("the Field");
    assert!(!field.status.contains(crate::object::Status::TAPPED));
    assert_eq!(open(&engine, me(), &both), [false, false]);
}

/// The permission is over with the turn.
#[test]
fn the_permission_ends_with_the_turn() {
    let (mut engine, both) = after(782, ONE_OF_TWO, &[ROCK, GEM], &[ROCK, GEM]);
    to_main(&mut engine, them());
    to_main(&mut engine, me());
    assert_eq!(open(&engine, me(), &both), [false, false]);
}

/// The owner, and nobody else, plays the card as long as it stays exiled;
/// each spell costs {2} more, a land enters tapped.
#[test]
fn its_owner_pays_two_more() {
    let theirs = [ROCK, FIELD, forest(), forest()];
    let (mut engine, both) = after(783, OWNERS_PAY_MORE, &theirs, &[ROCK, FIELD]);
    assert_eq!(open(&engine, me(), &both), [false, false]);
    to_main(&mut engine, them());
    assert_eq!(open(&engine, them(), &both), [false, true], "no mana yet");
    float_all(&mut engine, them());
    assert_eq!(open(&engine, them(), &both), [true, true]);
    cast(&mut engine, them(), both[0]);
    assert_eq!(zone(&engine, both[0]), Zone::Battlefield);
    assert_eq!(
        engine.state().players[1].mana_pool.total(),
        0,
        "both Forests paid for it"
    );
    engine
        .apply(them(), PlayerAction::PlayLand { card: both[1] })
        .expect("the owner plays the land");
    settle(&mut engine, them());
    let field = engine.state().object(both[1]).expect("the Field");
    assert_eq!(field.zone, Zone::Battlefield);
    assert!(field.status.contains(crate::object::Status::TAPPED));
}

/// Only the spells the sentence names.
#[test]
fn a_restriction_reads_the_card_itself() {
    let (engine, both) = after(784, GEMS_ONLY, &[ROCK, GEM], &[ROCK, GEM]);
    assert_eq!(open(&engine, me(), &both), [false, true]);
}

/// The price is life equal to the mana value and no mana, and a player who
/// has less life than that cannot pay it (CR 119.4).
#[test]
fn life_equal_to_its_mana_value_is_the_price() {
    let (mut engine, dear) = after(785, FOR_LIFE, &[DEAR], &[DEAR]);
    assert_eq!(open(&engine, me(), &dear), [true]);
    let before = life(&engine, me());
    cast(&mut engine, me(), dear[0]);
    assert_eq!(zone(&engine, dear[0]), Zone::Battlefield);
    assert_eq!(life(&engine, me()), before - 3);

    let (mut poor, dear) = after(786, FOR_LIFE, &[DEAR], &[DEAR]);
    poor.dev_state_mut(me()).expect("dev commands").players[0].life = 2;
    poor.apply(me(), PlayerAction::CastSpell { card: dear[0] })
        .expect_err("two life do not pay three");
    assert_eq!(zone(&poor, dear[0]), Zone::Exile);
}

/// Whoever owns the card may play it: a teammate at its own price, an
/// opponent for {2} more.
#[test]
fn a_teammate_plays_it_for_no_more() {
    let mate = them();
    let foe = PlayerId::new(2);
    let (mut engine, both) = after_at(
        787,
        [
            Seat::with(&[DRIVER]).on(1),
            Seat::with(&[ROCK]).on(1),
            Seat::with(&[GEM, forest(), forest()]).on(2),
        ],
        OPPONENTS_PAY_MORE,
        &[ROCK, GEM],
    );
    assert_eq!(open(&engine, me(), &both), [false, false]);
    to_main(&mut engine, mate);
    assert_eq!(open(&engine, mate, &both), [true, false]);
    to_main(&mut engine, foe);
    assert_eq!(open(&engine, foe, &both), [false, false], "no mana yet");
    float_all(&mut engine, foe);
    assert_eq!(open(&engine, foe, &both), [false, true]);
}
