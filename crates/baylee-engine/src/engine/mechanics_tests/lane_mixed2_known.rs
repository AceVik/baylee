//! Lasting effects that go on knowing a number or a name of the moment they
//! began (`Effect::Knowing`, CR 608.2h).

use super::*;
use crate::event::Cause;
use crate::zone::ZonePosition;
use baylee_cards_dsl::{
    Amount, AttackTaxTarget, Duration, Filter, Knowing, Modifier, PlayerRel, TargetReq, TargetSpec,
    ZoneSel, spell,
};

const CARD: u32 = 9950;
const FIELD: u32 = 9951;
const RUNT: u32 = 9952;
const GIANT: u32 = 9953;
const OTHER: u32 = 9954;

static NUMBER: Amount = Amount::EventManaValue;
static WEAK: Filter = Filter::And(&[Filter::CREATURE, Filter::PowerAtMostAmount(&NUMBER)]);
static LANDS: Amount = Amount::CountOf {
    filter: &Filter::And(&[Filter::LAND, Filter::ControlledByYou]),
    zone: ZoneSel::Battlefield,
};

/// "Count the lands you control. Creatures with power less than or equal to
/// that number can't attack or block this turn."
static HOLD: &[AbilityDef] = &[spell!(&[Effect::Knowing {
    known: Knowing::Number(LANDS),
    effects: &[
        Effect::continuous(&WEAK, Modifier::CantAttack, Duration::UntilEndOfTurn),
        Effect::continuous(
            &WEAK,
            Modifier::CantBlock(&Filter::Any),
            Duration::UntilEndOfTurn,
        ),
    ],
}])];

/// "Count the lands you control. Creatures can't attack this turn unless
/// their controller pays that much for each of them."
static TAX: &[AbilityDef] = &[spell!(&[Effect::Knowing {
    known: Knowing::Number(LANDS),
    effects: &[Effect::continuous(
        &Filter::CREATURE,
        Modifier::AttackManaTax {
            target: AttackTaxTarget::AnyDefender,
            amount: Amount::EventManaValue,
        },
        Duration::UntilEndOfTurn,
    )],
}])];

static SAME: Filter = Filter::And(&[Filter::NONLAND, Filter::NamedBySource]);

/// "Return target creature to its owner's hand. That player can't cast spells
/// with the same name as that creature until your next turn."
static LOCK: &[AbilityDef] = &[AbilityDef::Spell {
    effects: &[
        Effect::NameOf {
            card: TargetSpec::Object(&Filter::CREATURE),
        },
        Effect::ReturnToHand {
            target: TargetSpec::Object(&Filter::CREATURE),
        },
        Effect::Knowing {
            known: Knowing::Name,
            effects: &[Effect::continuous(
                &Filter::Any,
                Modifier::PlayersCantCast {
                    who: PlayerRel::OwnerOfTarget,
                    filter: &SAME,
                },
                Duration::UntilYourNextTurn,
            )],
        },
    ],
    targets: Some(TargetReq::one(TargetSpec::Object(&Filter::CREATURE))),
    second_targets: None,
    third_targets: None,
    condition: None,
}];

/// The same for everybody and for lands too, of a name nobody has given.
static NAMELESS: &[AbilityDef] = &[spell!(&[Effect::Knowing {
    known: Knowing::Name,
    effects: &[Effect::continuous(
        &Filter::Any,
        Modifier::PlayersCantPlay(&Filter::NamedBySource),
        Duration::UntilYourNextTurn,
    )],
}])];

fn begin(seed: u64, abilities: &'static [AbilityDef], mine: Seat, theirs: Seat) -> Bench {
    let make = |index, face, abilities| card(index, face, KeywordSet::EMPTY, abilities);
    let mut flash = creature_face("Runt", "{0}", 2, 2);
    flash.keywords = KeywordSet::FLASH;
    bench_now(
        seed,
        vec![
            make(CARD, face("Rite", "{0}", TypeSet::SORCERY), abilities),
            make(FIELD, face("Field", "", TypeSet::LAND), &[]),
            make(RUNT, flash, &[]),
            make(GIANT, creature_face("Giant", "{0}", 5, 5), &[]),
            make(OTHER, face("Other", "{0}", TypeSet::ARTIFACT), &[]),
        ],
        [mine, theirs],
    )
}

fn cast(engine: &mut Bench) {
    to_main(engine, me());
    let rite = the(engine, ZoneLocation::Hand(me()), CARD);
    engine
        .apply(me(), PlayerAction::CastSpell { card: rite })
        .expect("the spell is offered");
}

fn attackers(engine: &mut Bench) -> Vec<ObjectId> {
    walk_until(engine, |e| {
        matches!(e.pending(), Pending::ChooseAttackers { .. })
            || e.state().turn.phase == crate::turn::Phase::SecondMain
    });
    match engine.pending() {
        Pending::ChooseAttackers { attackers, .. } => attackers.clone(),
        _ => Vec::new(),
    }
}

/// The number is the one counted as the rite resolved: a land that comes or
/// goes changes nothing, and a creature that enters later is held too.
#[test]
fn a_number_stays_what_it_was_for_creatures_that_come_later() {
    let mut e = begin(
        9950,
        HOLD,
        Seat::with(&[FIELD, FIELD, FIELD, RUNT, GIANT]).holding(&[CARD, FIELD]),
        Seat::default(),
    );
    cast(&mut e);
    settle(&mut e, me());
    for land in objects(&e, ZoneLocation::Battlefield, FIELD) {
        e.dev_state_mut(me())
            .expect("dev commands")
            .move_object(
                land,
                ZoneLocation::Graveyard(me()),
                ZonePosition::Top,
                Cause::Effect,
            )
            .expect("it moves");
    }
    let runt = the(&e, ZoneLocation::Battlefield, RUNT);
    let giant = the(&e, ZoneLocation::Battlefield, GIANT);
    let state = e.state();
    let held = |id| {
        let object = state.object(id).expect("on the battlefield");
        state
            .effects
            .iter()
            .filter(|fx| matches!(fx.modifier, Modifier::CantAttack))
            .any(|fx| crate::effects::applies_to(state, fx, object))
    };
    assert!(held(runt) && !held(giant));
    let legal = attackers(&mut e);
    assert!(legal.contains(&giant) && !legal.contains(&runt));
}

/// Two games that differ only in the number kept are two games.
#[test]
fn the_number_kept_is_part_of_the_state() {
    let mut e = begin(
        9951,
        HOLD,
        Seat::with(&[FIELD, FIELD]).holding(&[CARD]),
        Seat::default(),
    );
    cast(&mut e);
    settle(&mut e, me());
    let two = e.state().snapshot_hash();
    e.state.effects.remove_where(|_| true);
    let none = e.state().snapshot_hash();
    let mut with = |number| {
        let mut state = e.state().clone();
        let timestamp = state.next_timestamp();
        state.effects.register(crate::effects::ContinuousEffect {
            id: baylee_core::ids::EffectId::new(0),
            source: None,
            controller: me(),
            origin: crate::effects::EffectOrigin::Resolution,
            layer: Modifier::CantAttack.layer(),
            timestamp,
            duration: Duration::UntilEndOfTurn,
            filter: crate::effects::EffectFilter::DslKnowing(
                &WEAK,
                crate::effects::Known::Number(number),
                None,
            ),
            modifier: Modifier::CantAttack,
        });
        state.snapshot_hash()
    };
    assert_ne!(two, none);
    assert_ne!(with(2), with(3));
    assert_eq!(with(2), with(2));
}

/// The price is written into the effect as a number.
#[test]
fn a_price_is_fixed_as_the_effect_begins() {
    let mut e = begin(
        9952,
        TAX,
        Seat::with(&[FIELD, FIELD, RUNT]).holding(&[CARD]),
        Seat::default(),
    );
    cast(&mut e);
    settle(&mut e, me());
    let taxes: Vec<_> = e
        .state()
        .effects
        .iter()
        .filter_map(|fx| match fx.modifier {
            Modifier::AttackManaTax { amount, .. } => Some(amount),
            _ => None,
        })
        .collect();
    assert_eq!(taxes, [Amount::Fixed(2)]);
}

/// The owner alone can't cast it again, whatever its other cards are called,
/// until my next turn begins.
#[test]
fn a_returned_creature_cannot_be_cast_again_until_my_next_turn() {
    let mut e = begin(
        9953,
        LOCK,
        Seat::default().holding(&[CARD, RUNT]),
        Seat::with(&[RUNT]).holding(&[OTHER, GIANT]),
    );
    cast(&mut e);
    let runt = the(&e, ZoneLocation::Battlefield, RUNT);
    e.apply(
        me(),
        PlayerAction::ChooseTargets {
            objects: vec![runt],
            players: Vec::new(),
        },
    )
    .expect("a legal target");
    settle(&mut e, me());
    assert_eq!(e.state().object(runt).expect("a card").zone, Zone::Hand);
    // Mine of the same name is not meant.
    let mine = the(&e, ZoneLocation::Hand(me()), RUNT);
    assert!(offer(&e).1.castable.contains(&mine));
    to_main(&mut e, them());
    let (seat, legal) = offer(&e);
    assert_eq!(seat, them());
    let other = the(&e, ZoneLocation::Hand(them()), OTHER);
    let giant = the(&e, ZoneLocation::Hand(them()), GIANT);
    assert!(legal.castable.contains(&other) && legal.castable.contains(&giant));
    assert!(!legal.castable.contains(&runt));
    // It ends as my next turn begins, not with this one.
    to_main(&mut e, me());
    walk_until(&mut e, |e| {
        matches!(e.pending(), Pending::Priority { player, .. } if *player == them())
    });
    assert!(offer(&e).1.castable.contains(&runt));
}

/// Without a name there is nothing to forbid.
#[test]
fn a_name_nobody_gave_forbids_nothing() {
    let mut e = begin(
        9954,
        NAMELESS,
        Seat::default().holding(&[CARD, RUNT, FIELD]),
        Seat::default(),
    );
    cast(&mut e);
    settle(&mut e, me());
    assert_eq!(e.state().effects.iter().count(), 0);
    let (_, legal) = offer(&e);
    let field = the(&e, ZoneLocation::Hand(me()), FIELD);
    let runt = the(&e, ZoneLocation::Hand(me()), RUNT);
    assert!(legal.lands.contains(&field) && legal.castable.contains(&runt));
}
