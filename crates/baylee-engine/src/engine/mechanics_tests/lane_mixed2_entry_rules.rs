//! Which rules about triggering an entry is asked about: those that stand right
//! after it (CR 603.2, 603.6a), not those the scan for triggers finds.

use super::*;
use baylee_cards_dsl::{
    Amount, Filter, ReplacementRule, Trigger, TriggerEventKind, spell, triggered,
};

const PARADE: u32 = 9910;
const GREETER: u32 = 9911;
const ORB: u32 = 9912;
const HERALD: u32 = 9913;
const ECHO: u32 = 9914;
const RAISE: u32 = 9915;
const RAISE_THEN_BREAK: u32 = 9916;

fn cards() -> Vec<&'static CardDef> {
    static PARADE_ABILITIES: &[AbilityDef] = &[spell!(&[
        Effect::EachPlayerMayPutFromHandOntoBattlefieldRepeatUntilNone {
            filter: &Filter::Any,
        }
    ])];
    static GREETER_ABILITIES: &[AbilityDef] = &[triggered!(
        Trigger::ETB,
        &[Effect::GainLife {
            amount: Amount::Fixed(1),
        }]
    )];
    static ORB_ABILITIES: &[AbilityDef] = &[AbilityDef::Replacement(
        ReplacementRule::EntryTriggerSuppress(&Filter::CREATURE),
    )];
    static HERALD_ABILITIES: &[AbilityDef] =
        &[AbilityDef::Replacement(ReplacementRule::TriggerSuppress {
            source_filter: &Filter::YOUR_CREATURE,
            event: TriggerEventKind::EntersBattlefield,
        })];
    static ECHO_ABILITIES: &[AbilityDef] = &[AbilityDef::Replacement(
        ReplacementRule::TriggerMultiplier {
            source_filter: &Filter::YOUR_CREATURE,
            event: TriggerEventKind::EntersBattlefield,
        },
    )];
    static ALL_BACK: Effect = Effect::YourGraveyardToBattlefield {
        filter: &Filter::Any,
        tapped: false,
    };
    static RAISE_ABILITIES: &[AbilityDef] = &[spell!(&[ALL_BACK])];
    static RAISE_THEN_BREAK_ABILITIES: &[AbilityDef] = &[spell!(&[
        ALL_BACK,
        Effect::DestroyAll {
            filter: &Filter::ARTIFACT,
            no_regen: false,
        },
    ])];
    let artifact = |index, name, abilities| {
        card(
            index,
            face(name, "{0}", TypeSet::ARTIFACT),
            KeywordSet::EMPTY,
            abilities,
        )
    };
    let sorcery = |index, name, abilities| {
        card(
            index,
            face(name, "{0}", TypeSet::SORCERY),
            KeywordSet::EMPTY,
            abilities,
        )
    };
    vec![
        sorcery(PARADE, "Parade", PARADE_ABILITIES),
        sorcery(RAISE, "Raise", RAISE_ABILITIES),
        sorcery(RAISE_THEN_BREAK, "Raze", RAISE_THEN_BREAK_ABILITIES),
        card(
            GREETER,
            creature_face("Greeter", "{0}", 1, 1),
            KeywordSet::EMPTY,
            GREETER_ABILITIES,
        ),
        artifact(ORB, "Orb", ORB_ABILITIES),
        artifact(HERALD, "Herald", HERALD_ABILITIES),
        artifact(ECHO, "Echo", ECHO_ABILITIES),
    ]
}

/// The life I gain from putting these onto the battlefield one after another
/// with one spell.
fn one_by_one(revision: u16, order: &[u32]) -> i32 {
    let mut hand = order.to_vec();
    hand.push(PARADE);
    let mut engine = bench_at(
        revision,
        9910,
        cards(),
        [Seat::default().holding(&hand), Seat::default()],
    );
    to_main(&mut engine, me());
    let parade = the(&engine, ZoneLocation::Hand(me()), PARADE);
    engine
        .apply(me(), PlayerAction::CastSpell { card: parade })
        .expect("a free spell is cast");
    for index in order {
        walk_until(
            &mut engine,
            |e| matches!(e.pending(), Pending::ChooseCards { player, .. } if *player == me()),
        );
        let chosen = objects(&engine, ZoneLocation::Hand(me()), *index)[0];
        engine
            .apply(
                me(),
                PlayerAction::ChooseObjects {
                    objects: vec![chosen],
                },
            )
            .expect("a permanent card of my hand");
    }
    settle(&mut engine, me());
    life(&engine, me()) - 20
}

/// With Eureka a creature enters, and Torpor Orb after it: the ability had
/// triggered. The other way round it does not.
#[test]
fn a_rule_that_arrives_later_takes_no_trigger_back() {
    for (order, gained) in [
        ([GREETER, ORB].as_slice(), 1),
        (&[ORB, GREETER], 0),
        (&[GREETER, HERALD], 1),
        (&[HERALD, GREETER], 0),
        (&[GREETER, ECHO], 1),
        (&[ECHO, GREETER], 2),
        (&[GREETER, ORB, GREETER], 1),
    ] {
        assert_eq!(one_by_one(6, order), gained, "{order:?}");
    }
    // A recorded game keeps what it played.
    assert_eq!(one_by_one(5, &[GREETER, HERALD]), 0);
    assert_eq!(one_by_one(5, &[GREETER, ECHO]), 2);
}

/// Entering together is entering under the rule, and a rule that is destroyed
/// after the entry stood for it.
#[test]
fn a_rule_stands_for_what_enters_with_it_and_until_it_leaves() {
    for (spell, board, dead, gained) in [
        (RAISE, vec![], vec![GREETER], 1),
        (RAISE, vec![], vec![GREETER, ORB], 0),
        (RAISE_THEN_BREAK, vec![ORB], vec![GREETER], 0),
        (RAISE_THEN_BREAK, vec![ECHO], vec![GREETER], 2),
        (RAISE_THEN_BREAK, vec![], vec![GREETER], 1),
    ] {
        let mut hand = dead.clone();
        hand.push(spell);
        let mut engine = bench_now(
            9911,
            cards(),
            [Seat::with(&board).holding(&hand), Seat::default()],
        );
        to_main(&mut engine, me());
        for index in &dead {
            let card = the(&engine, ZoneLocation::Hand(me()), *index);
            engine
                .dev_state_mut(me())
                .expect("dev commands")
                .move_object(
                    card,
                    ZoneLocation::Graveyard(me()),
                    crate::zone::ZonePosition::Top,
                    crate::event::Cause::Effect,
                )
                .expect("into the graveyard");
        }
        engine.refresh_offer();
        let raise = the(&engine, ZoneLocation::Hand(me()), spell);
        engine
            .apply(me(), PlayerAction::CastSpell { card: raise })
            .expect("a free spell is cast");
        settle(&mut engine, me());
        assert_eq!(
            life(&engine, me()) - 20,
            gained,
            "{spell} with {board:?} on the battlefield and {dead:?} dead"
        );
    }
}
