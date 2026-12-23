//! Triggers that have to tell players apart: who is attacked, whose permanent
//! entered, whose graveyard a target lies in, whose source has a chosen name.

use super::*;
use baylee_cards_dsl::prelude::{mana_ability, triggered};
use baylee_cards_dsl::{
    ActivatedUse, Amount, Duration, EnterModifier, Filter, PlayerRel, TargetSpec, Trigger, spell,
};
use baylee_core::ids::{CardIndex, Defender};
use baylee_core::mana::ManaColor;

const WATCH: u32 = 99_890;
const BEAR: u32 = 99_891;
const SPELL: u32 = 99_892;
const TAKE: u32 = 99_893;
const ROCK: u32 = 99_894;
const PEBBLE: u32 = 99_895;

fn watcher(abilities: &'static [AbilityDef]) -> &'static CardDef {
    card(
        WATCH,
        face("Watcher", "{0}", TypeSet::ENCHANTMENT),
        KeywordSet::EMPTY,
        abilities,
    )
}

fn instant(index: u32, abilities: &'static [AbilityDef]) -> &'static CardDef {
    card(
        index,
        face("Test spell", "{0}", TypeSet::INSTANT),
        KeywordSet::EMPTY,
        abilities,
    )
}

/// A creature that is cast like an instant.
fn bear() -> &'static CardDef {
    card(
        BEAR,
        creature_face("Bear", "{0}", 2, 2),
        KeywordSet::FLASH,
        &[],
    )
}

fn cast(engine: &mut Bench, seat: PlayerId, index: u32) -> ObjectId {
    walk_until(
        engine,
        |e| matches!(e.pending(), Pending::Priority { player, .. } if *player == seat),
    );
    let card = objects(engine, ZoneLocation::Hand(seat), index)[0];
    engine
        .apply(seat, PlayerAction::CastSpell { card })
        .expect("the spell can be cast");
    card
}

fn aim(engine: &mut Bench, seat: PlayerId, objects: &[ObjectId]) {
    engine
        .apply(
            seat,
            PlayerAction::ChooseTargets {
                objects: objects.to_vec(),
                players: vec![],
            },
        )
        .unwrap_or_else(|error| panic!("{error:?} for {:?}", engine.pending()));
}

/// "Whenever an opponent attacks you with two or more creatures": another
/// player's trouble is not yours.
#[test]
fn an_attack_on_somebody_else_is_no_attack_on_you() {
    static TWO_AT_YOU: &[AbilityDef] = &[triggered!(
        Trigger::AttackersNumber {
            attackers: &Filter::And(&[
                Filter::CREATURE,
                Filter::ControlledByOpponent,
                Filter::AttackingYou,
            ]),
            min: 2,
            max: None,
        },
        &[Effect::gain_life(100)],
    )];
    let third = PlayerId::new(2);
    for (at, gained) in [
        ([third, third, third], 0),
        ([me(), third, third], 0),
        ([me(), me(), third], 100),
    ] {
        let mut engine = bench_now(
            99_890,
            vec![watcher(TWO_AT_YOU), bear()],
            [
                Seat::with(&[WATCH]),
                Seat::with(&[BEAR, BEAR, BEAR]),
                Seat::default(),
            ],
        );
        walk_until(
            &mut engine,
            |e| matches!(e.pending(), Pending::ChooseAttackers { player, .. } if *player == them()),
        );
        let attackers = objects(&engine, ZoneLocation::Battlefield, BEAR)
            .into_iter()
            .zip(at.map(Defender::Player))
            .collect();
        engine
            .apply(them(), PlayerAction::DeclareAttackers { attackers })
            .expect("a legal attack");
        walk_until(&mut engine, |e| {
            matches!(e.state().turn.phase, Phase::SecondMain)
        });
        let hits = at.iter().filter(|&&seat| seat == me()).count();
        let hits = 2 * i32::try_from(hits).unwrap();
        assert_eq!(life(&engine, me()), 20 + gained - hits, "{at:?}");
    }
}

/// "Whenever a creature an opponent controls enters, this deals 1 damage to
/// that player": the opponent who had it enter, whoever has the creature by
/// then.
#[test]
fn that_player_is_who_had_the_creature_enter() {
    static BURNS_THAT_PLAYER: &[AbilityDef] = &[triggered!(
        Trigger::EntersBattlefield(&Filter::OPPONENT_CREATURE),
        &[Effect::DealDamageToPlayer {
            amount: Amount::Fixed(1),
            who: PlayerRel::ControllerOfEvent,
        }],
    )];
    static TAKES_IT: &[AbilityDef] = &[spell!(
        &[Effect::GainControlEx {
            target: TargetSpec::Object(&Filter::CREATURE),
            to: PlayerRel::You,
            duration: Duration::UntilEndOfTurn,
            untap: false,
            haste_until_eot: false,
        }],
        targets = Some(TargetReq::one(TargetSpec::Object(&Filter::CREATURE)))
    )];
    let third = PlayerId::new(2);
    let now = baylee_core::preset::RULES_REVISION;
    // COMPAT(rules_revision 6): below it, whoever had the creature by then.
    for (revision, taken, burnt) in [
        (now, false, them()),
        (now, true, them()),
        (5, false, them()),
        (5, true, third),
    ] {
        let mut engine = bench_at(
            revision,
            99_891,
            vec![watcher(BURNS_THAT_PLAYER), bear(), instant(TAKE, TAKES_IT)],
            [
                Seat::with(&[WATCH]),
                Seat::default().holding(&[BEAR]),
                Seat::default().holding(&[TAKE]),
            ],
        );
        to_main(&mut engine, them());
        cast(&mut engine, them(), BEAR);
        walk_until(&mut engine, |e| {
            !objects(e, ZoneLocation::Battlefield, BEAR).is_empty()
                && matches!(e.pending(), Pending::Priority { .. })
        });
        assert!(!engine.state().zones.stack_is_empty(), "it triggered");
        let bear = the(&engine, ZoneLocation::Battlefield, BEAR);
        if taken {
            cast(&mut engine, third, TAKE);
            aim(&mut engine, third, &[bear]);
        }
        settle(&mut engine, them());
        let holds_it = engine.state().object(bear).unwrap().controller;
        assert_eq!(holds_it, if taken { third } else { them() });
        for seat in [me(), them(), third] {
            let left = 20 - i32::from(seat == burnt);
            assert_eq!(life(&engine, seat), left, "{revision} {taken} {seat:?}");
        }
    }
}

/// All targets in one graveyard: whose it is gets chosen, and that player is
/// no target.
#[test]
fn whose_graveyard_the_targets_lie_in_is_not_targeted() {
    static AT_AN_OPPONENT: &[AbilityDef] = &[triggered!(
        Trigger::SpellCastAt {
            who: PlayerRel::You,
            spell: &Filter::Any,
            player: Some(PlayerRel::EachOpponent),
            permanent: Some(&Filter::OPPONENT_CREATURE),
            only: false,
        },
        &[Effect::gain_life(100)],
    )];
    static FROM_ONE_GRAVEYARD: &[AbilityDef] = &[spell!(
        &[Effect::gain_life(1)],
        targets = Some(TargetReq::up_to(
            TargetSpec::CardInGraveyard(&Filter::Any, PlayerRel::Chosen),
            2
        ))
    )];
    let mut engine = bench_now(
        99_892,
        vec![
            watcher(AT_AN_OPPONENT),
            instant(SPELL, FROM_ONE_GRAVEYARD),
            bear(),
        ],
        [Seat::with(&[WATCH]).holding(&[SPELL]), Seat::with(&[BEAR])],
    );
    let bear = the(&engine, ZoneLocation::Battlefield, BEAR);
    to_main(&mut engine, me());
    engine
        .state
        .move_object(
            bear,
            ZoneLocation::Graveyard(them()),
            crate::zone::ZonePosition::Top,
            crate::event::Cause::Setup,
        )
        .expect("a card moves");
    let spell = cast(&mut engine, me(), SPELL);
    let buried = the(&engine, ZoneLocation::Graveyard(them()), BEAR);
    aim(&mut engine, me(), &[buried]);
    assert_eq!(
        engine.state().object(spell).unwrap().chosen_player,
        Some(them()),
        "the graveyard was chosen",
    );
    settle(&mut engine, me());
    assert_eq!(life(&engine, me()), 21);
}

/// "Choose a nonland card name as this enters", heard of a mana ability too:
/// it is an ability activated like any other (CR 605.3).
#[test]
fn a_mana_ability_of_the_named_source_is_heard() {
    static NAMED_SPELL_OR_ABILITY: &[AbilityDef] = &[triggered!(
        Trigger::SpellOrAbility {
            who: PlayerRel::EachOpponent,
            spell: Some(&Filter::NamedBySource),
            ability: Some(ActivatedUse {
                source: &Filter::NamedBySource,
                loyalty: None,
                mana: None,
                with_x: false,
                kind: None,
            }),
        },
        &[Effect::LoseLife {
            amount: Amount::Fixed(3),
            target: PlayerRel::EventPlayer,
        }],
    )];
    static MANA: &[AbilityDef] = &[mana_ability!(&[Effect::mana(ManaColor::Green, 1)])];
    let rock = |index, name| {
        card(
            index,
            face(name, "{0}", TypeSet::ARTIFACT),
            KeywordSet::EMPTY,
            MANA,
        )
    };
    let mut entering = face("Watcher", "{0}", TypeSet::ENCHANTMENT);
    entering.enter_modifiers = &[EnterModifier::ChooseCardNameExcept(TypeSet::LAND)];
    let mut engine = bench_now(
        99_893,
        vec![
            card(WATCH, entering, KeywordSet::EMPTY, NAMED_SPELL_OR_ABILITY),
            rock(ROCK, "Rock"),
            rock(PEBBLE, "Pebble"),
        ],
        [
            Seat::with(&[ROCK]).holding(&[WATCH]),
            Seat::with(&[ROCK, PEBBLE]),
        ],
    );
    to_main(&mut engine, me());
    cast(&mut engine, me(), WATCH);
    walk_until(&mut engine, |e| {
        matches!(e.pending(), Pending::ChooseCardName { .. })
    });
    engine
        .apply(
            me(),
            PlayerAction::ChooseCardName {
                card: CardIndex::new(ROCK),
                face: 0,
            },
        )
        .expect("a nonland card name");
    settle(&mut engine, me());
    for (seat, index, lost) in [(me(), ROCK, 0), (them(), PEBBLE, 0), (them(), ROCK, 3)] {
        to_main(&mut engine, seat);
        let source = objects(&engine, ZoneLocation::Battlefield, index)
            .into_iter()
            .find(|id| engine.state().object(*id).unwrap().controller == seat)
            .unwrap();
        activate(&mut engine, seat, source, 0);
        settle(&mut engine, seat);
        assert_eq!(life(&engine, me()), 20);
        assert_eq!(life(&engine, them()), 20 - lost, "{seat:?} {index}");
    }
}
