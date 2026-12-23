//! `Filter::DealtExcessDamageThisTurn` against made-up cards: "if that
//! creature was dealt excess damage this turn" (CR 120.10).

use super::*;
use baylee_cards_dsl::{Amount, Filter, Modifier, TargetSpec, static_ability};

/// "Creatures that were dealt excess damage this turn have flying."
const BANNER: u32 = 99_807;
/// "{0}: This deals 1 damage to target creature." and the same with 3.
const ARCHER: u32 = 99_808;
/// The same, with deathtouch.
const VIPER: u32 = 99_809;
/// 2/3 and indestructible, so lethal damage leaves it to be looked at.
const ROCK: u32 = 99_810;

const ONE: u32 = 0;
const THREE: u32 = 1;
const fn shot(amount: i32) -> AbilityDef {
    free(
        if amount == 1 {
            &[Effect::DealDamage {
                amount: Amount::Fixed(1),
                target: TargetSpec::Object(&Filter::CREATURE),
            }]
        } else {
            &[Effect::DealDamage {
                amount: Amount::Fixed(3),
                target: TargetSpec::Object(&Filter::CREATURE),
            }]
        },
        Some(TargetReq::one(TargetSpec::Object(&Filter::CREATURE))),
    )
}
static SHOTS: &[AbilityDef] = &[shot(1), shot(3)];
static BANNERS: &[AbilityDef] = &[static_ability!(
    Filter::And(&[Filter::CREATURE, Filter::DealtExcessDamageThisTurn]),
    Modifier::AddKeyword(KeywordSet::FLYING)
)];

fn cards() -> Vec<&'static CardDef> {
    let none = KeywordSet::EMPTY;
    let archer = creature_face("Archer", "{0}", 1, 9);
    let viper = creature_face("Viper", "{0}", 1, 9);
    let rock = creature_face("Rock", "{0}", 2, 3);
    vec![
        card(
            BANNER,
            face("Banner", "{0}", TypeSet::ARTIFACT),
            none,
            BANNERS,
        ),
        card(ARCHER, archer, none, SHOTS),
        card(VIPER, viper, KeywordSet::DEATHTOUCH, SHOTS),
        card(ROCK, rock, KeywordSet::INDESTRUCTIBLE, &[]),
    ]
}

fn board(seed: u64, mine: &[u32]) -> Bench {
    let mut engine = bench(seed, cards(), [Seat::with(mine), Seat::with(&[ROCK])]);
    to_main(&mut engine, me());
    engine
}

fn on_board(engine: &Bench, index: u32) -> ObjectId {
    the(engine, ZoneLocation::Battlefield, index)
}

/// Shoots Rock.
#[track_caller]
fn shoot(engine: &mut Bench, shooter: u32, ability: u32) {
    let (source, rock) = (on_board(engine, shooter), on_board(engine, ROCK));
    activate(engine, me(), source, ability);
    engine
        .apply(
            me(),
            PlayerAction::ChooseTargets {
                objects: vec![rock],
                players: vec![],
            },
        )
        .expect("Rock is a creature");
    settle(engine, me());
}

fn marked(engine: &Bench) -> bool {
    let rock = engine.state().object(on_board(engine, ROCK)).unwrap();
    rock.characteristics().keywords.contains(KeywordSet::FLYING)
}

/// Exactly lethal damage is no excess; the next point on top of it is, and
/// it is one of the turn.
#[test]
fn what_lies_beyond_lethal_damage_is_excess_for_the_turn() {
    let mut engine = board(807, &[BANNER, ARCHER]);
    shoot(&mut engine, ARCHER, THREE);
    assert!(!marked(&engine), "three on a toughness of three");
    shoot(&mut engine, ARCHER, ONE);
    assert!(marked(&engine));
    shoot(&mut engine, ARCHER, ONE);
    assert_eq!(engine.state().per_turn.dealt_excess_damage.items.len(), 1);
    to_main(&mut engine, them());
    assert!(!marked(&engine), "the next turn");
}

/// Damage already marked counts: two and then two on a toughness of three.
#[test]
fn damage_already_marked_counts() {
    let mut engine = board(808, &[BANNER, ARCHER]);
    shoot(&mut engine, ARCHER, ONE);
    assert!(!marked(&engine));
    shoot(&mut engine, ARCHER, THREE);
    assert!(marked(&engine));
}

/// Any damage of a source with deathtouch is lethal, so all but one point of
/// it is excess.
#[test]
fn one_point_of_a_deathtouch_source_is_lethal() {
    let mut engine = board(809, &[BANNER, VIPER]);
    shoot(&mut engine, VIPER, ONE);
    assert!(!marked(&engine));
    let mut engine = board(810, &[BANNER, VIPER]);
    shoot(&mut engine, VIPER, THREE);
    assert!(marked(&engine));
}

/// Nothing is kept while no card asks.
#[test]
fn nothing_is_kept_without_a_card_that_asks() {
    let mut engine = board(811, &[ARCHER]);
    shoot(&mut engine, ARCHER, THREE);
    shoot(&mut engine, ARCHER, ONE);
    let kept = &engine.state().per_turn.dealt_excess_damage;
    assert!(!kept.tracked && kept.items.is_empty());
}
