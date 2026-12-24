//! "Put a +1/+1 counter on each of them", "it gains haste", "sacrifice it at
//! the beginning of the next end step": what a resolution says about the cards
//! it has just returned, also of a card that waited before it entered, for the
//! others or for an answer about itself (CR 400.7j, 608.2c).
//!
//! `COMPAT(rules_revision 7)`: below it such a card was lost to the rest of
//! the resolution. Until revision 5 only an entry that asks something waited;
//! from revision 6 on several cards of one instruction do.

use super::*;
use baylee_cards_dsl::{Duration, EnterModifier, Modifier};
use baylee_core::generated::subtypes::enchantment::AURA;

/// A body that enters with two counters, one whose player names an opponent
/// as it enters, and an Aura with nothing to enchant.
const ARMED: u32 = 99_722;
const ASKING: u32 = 99_723;
const HOMELESS: u32 = 99_724;

const MY_CARDS: TargetSpec = TargetSpec::CardInGraveyard(&Filter::Any, PlayerRel::You);
const BACK: Effect = Effect::GraveyardToBattlefield {
    target: MY_CARDS,
    owner_control: false,
    counters: None,
};

static GIFTED: &[AbilityDef] = &[spell!(
    &[
        BACK,
        Effect::AddCounter {
            kind: CounterKind::P1P1,
            amount: Amount::Fixed(1),
        },
    ],
    targets = Some(TargetReq::up_to(MY_CARDS, 3))
)];

static LENT: &[AbilityDef] = &[spell!(
    &[
        BACK,
        Effect::ModifyTargets {
            modifier: Modifier::AddKeyword(KeywordSet::HASTE),
            duration: Duration::Indefinitely,
        },
        Effect::AtNextEndStep {
            effects: &[Effect::SacrificeObject {
                target: TargetSpec::EventObject,
            }],
        },
    ],
    targets = Some(TargetReq::one(MY_CARDS))
)];

static HOUSEBOUND: &[AbilityDef] = &[spell!(
    &[Effect::AttachSelf {
        target: TargetSpec::Object(&Filter::PLANESWALKER),
    }],
    targets = Some(TargetReq::one(TargetSpec::Object(&Filter::PLANESWALKER)))
)];

fn entering(index: u32, modifiers: &'static [EnterModifier]) -> &'static CardDef {
    card(
        index,
        FaceDef {
            enter_modifiers: modifiers,
            ..creature_face("Entering Body", "{1}", 1, 9)
        },
        KeywordSet::EMPTY,
        &[],
    )
}

/// Casts `spell` at `revision`, returning these cards of my graveyard.
fn after(revision: u16, spell: &'static [AbilityDef], graveyard: &[u32]) -> (Bench, Vec<ObjectId>) {
    let mut cards = bodies();
    cards.extend([
        entering(
            ARMED,
            &[EnterModifier::WithCounters {
                kind: CounterKind::P1P1,
                amount: Amount::Fixed(2),
            }],
        ),
        entering(ASKING, &[EnterModifier::ChooseOpponent]),
        card(
            HOMELESS,
            FaceDef {
                subtypes: &[AURA],
                ..face("Homeless Vestment", "{1}", TypeSet::ENCHANTMENT)
            },
            KeywordSet::EMPTY,
            HOUSEBOUND,
        ),
        sorcery(spell),
    ]);
    let mine = Seat::with(&[]).holding(&[graveyard, &[SPELL]].concat());
    let mut engine = bench_at(revision, 7201, cards, [mine, Seat::default()]);
    to_main(&mut engine, me());
    let buried = bury(&mut engine, graveyard);
    cast(&mut engine);
    choose(&mut engine, &buried);
    while !engine.state().zones.stack_is_empty() {
        let (player, answer) = match engine.pending().clone() {
            Pending::Priority { player, .. } => (player, PlayerAction::PassPriority),
            Pending::ChoosePlayer { player, .. } => (player, PlayerAction::ChoosePlayer(them())),
            // In which order they enter.
            Pending::ChooseCards {
                player, options, ..
            } => (
                player,
                PlayerAction::ChooseObjects {
                    objects: options[..1].to_vec(),
                },
            ),
            other => panic!("nothing else is asked: {other:?}"),
        };
        engine.apply(player, answer).expect("the answer is taken");
    }
    engine.state.refresh_characteristics();
    (engine, buried)
}

/// The power of each of them, on the battlefield.
fn powers(revision: u16, graveyard: &[u32]) -> Vec<i16> {
    let (engine, returned) = after(revision, GIFTED, graveyard);
    let power = |id: &ObjectId| {
        assert_eq!(zone_of(&engine, *id), Zone::Battlefield);
        let body = engine.state().object(*id).expect("on the battlefield");
        body.characteristics().power.expect("a creature")
    };
    returned.iter().map(power).collect()
}

/// "Return up to three target creature cards. Put a +1/+1 counter on each of
/// them" (*Scout for Survivors*).
#[test]
fn each_of_several_gets_its_counter() {
    let several = [BODY + 1, BODY + 2];
    assert_eq!(powers(5, &several), [2, 3]);
    assert_eq!(powers(6, &several), [1, 2], "as revision 6 played it");
    assert_eq!(powers(7, &several), [2, 3]);
}

/// The one card that waited for an answer about its own entry, alone and
/// beside one that enters with counters of its own.
#[test]
fn a_card_that_asked_as_it_entered_gets_its_counter() {
    for revision in [5, 6, 7] {
        assert_eq!(powers(revision, &[ARMED]), [1 + 2 + 1], "at {revision}");
    }
    for revision in [5, 6] {
        assert_eq!(powers(revision, &[ASKING]), [1], "as {revision} played it");
    }
    assert_eq!(powers(7, &[ASKING]), [2]);
    assert_eq!(powers(7, &[ARMED, ASKING]), [4, 2]);
}

/// "It gains haste. Sacrifice it at the beginning of the next end step": below
/// revision 7 a card that had asked stayed, and without haste.
#[test]
fn a_card_that_asked_as_it_entered_is_lent_like_any_other() {
    for (revision, found) in [(5, false), (6, false), (7, true)] {
        let (mut engine, returned) = after(revision, LENT, &[ASKING]);
        let body = engine.state().object(returned[0]).expect("it entered");
        assert_eq!(body.zone, Zone::Battlefield);
        assert_eq!(
            body.characteristics().keywords.contains(KeywordSet::HASTE),
            found,
            "at {revision}"
        );
        walk_until(&mut engine, |e| e.state().turn.active != me());
        let zone = if found {
            Zone::Graveyard
        } else {
            Zone::Battlefield
        };
        assert_eq!(zone_of(&engine, returned[0]), zone, "at {revision}");
    }
}

/// An Aura that finds nothing to enchant stays where it is (CR 303.4g), and
/// the card it was to enter with is found all the same.
#[test]
fn a_card_that_stays_behind_holds_up_nobody() {
    let (engine, moved) = after(7, GIFTED, &[BODY + 1, HOMELESS]);
    assert_eq!(zone_of(&engine, moved[0]), Zone::Battlefield);
    assert_eq!(zone_of(&engine, moved[1]), Zone::Graveyard);
    let body = engine.state().object(moved[0]).expect("it entered");
    assert_eq!(body.characteristics().power, Some(2));
}
