//! A trigger may still read the old creature but cannot put counters on
//! the new one (CR 400.7, 608.2h).

use super::*;
use baylee_cards_dsl::{
    Amount, CounterKind, FaceDownSpec, Filter, Modifier, PlayerRel, TargetSpec, Trigger, ZoneRef,
    static_ability, triggered,
};
use baylee_core::{generated::subtypes::creature, preset::RULES_REVISION};

const OBSERVER: u32 = 91_250;
const SUBJECT: u32 = 91_251;
const BLINK: u32 = 91_252;
const TARGET: TargetSpec = TargetSpec::Object(&Filter::CREATURE);
static RETURN: &[AbilityDef] = &[free(
    &[Effect::blink_to_owner(TARGET)],
    Some(TargetReq::one(TARGET)),
)];

fn board(
    revision: u16,
    watching: &'static [AbilityDef],
    creature: &'static CardDef,
    seat: Seat,
) -> Bench {
    let cards = vec![
        card(
            OBSERVER,
            face("Observer", "{0}", TypeSet::ENCHANTMENT),
            KeywordSet::EMPTY,
            watching,
        ),
        card(
            BLINK,
            face("Portal", "{0}", TypeSet::ARTIFACT),
            KeywordSet::EMPTY,
            RETURN,
        ),
        creature,
    ];
    let mut engine = bench_at(revision, 9125, cards, [seat, Seat::default()]);
    to_main(&mut engine, me());
    engine
}

fn counters(engine: &Bench, object: ObjectId) -> u16 {
    engine
        .state()
        .object(object)
        .unwrap()
        .counters
        .get(CounterKind::P1P1)
}

/// Pass the spell or activation, leaving only the triggered ability.
fn pass_both(engine: &mut Bench) {
    for seat in [me(), them()] {
        engine.apply(seat, PlayerAction::PassPriority).unwrap();
    }
}

fn respond(engine: &mut Bench, object: ObjectId) {
    let &[trigger] = engine.state().zones.list(ZoneLocation::Stack).as_slice() else {
        panic!("one trigger waiting");
    };
    let before = engine.state().source_identity(object).unwrap();
    let portal = the(engine, ZoneLocation::Battlefield, BLINK);
    activate(engine, me(), portal, 0);
    engine
        .apply(
            me(),
            PlayerAction::ChooseTargets {
                objects: vec![object],
                players: vec![],
            },
        )
        .unwrap();
    pass_both(engine);
    assert!(
        engine
            .state()
            .zones
            .contains(object, ZoneLocation::Battlefield)
    );
    assert_ne!(engine.state().source_identity(object), Some(before));
    assert!(engine.state().zones.contains(trigger, ZoneLocation::Stack));
    settle(engine, me());
    assert!(engine.journal().entries().iter().any(|entry| matches!(
        entry.event,
        GameEvent::StackObjectResolved { object } if object == trigger
    )));
}

/// Count the other Zombies that entered this turn. After the blink there
/// are three entries, two of them by the same card.
#[test]
fn each_zombie_entry_counts_the_others_but_only_affects_itself() {
    static ZOMBIE: Filter = Filter::HasSubtype(creature::ZOMBIE);
    static WATCH: &[AbilityDef] = &[triggered!(
        Trigger::EntersBattlefield(&Filter::And(&[ZOMBIE, Filter::ControlledByYou])),
        &[Effect::AddCounterFilter {
            filter: &Filter::Reference,
            kind: CounterKind::P1P1,
            amount: Amount::SaturatingSub {
                base: &Amount::EnteredThisTurn {
                    filter: &ZOMBIE,
                    from: None,
                    to: ZoneRef::Battlefield,
                    owner_or_ctrl: PlayerRel::You,
                    exclude_source: false,
                },
                subtract: 1,
            }
        }]
    )];
    for (revision, expected) in [(RULES_REVISION, 2), (8, 4)] {
        let mut zombie = creature_face("Walker", "{0}", 2, 2);
        zombie.subtypes = &[creature::ZOMBIE];
        let mut engine = board(
            revision,
            WATCH,
            card(SUBJECT, zombie, KeywordSet::EMPTY, &[]),
            Seat::with(&[OBSERVER, BLINK]).holding(&[SUBJECT, SUBJECT]),
        );
        let [first, second] = objects(&engine, ZoneLocation::Hand(me()), SUBJECT)[..] else {
            panic!("two Zombies in hand");
        };
        engine
            .apply(me(), PlayerAction::CastSpell { card: first })
            .unwrap();
        settle(&mut engine, me());
        assert_eq!(counters(&engine, first), 0);
        engine
            .apply(me(), PlayerAction::CastSpell { card: second })
            .unwrap();
        pass_both(&mut engine);
        respond(&mut engine, second);
        assert_eq!(counters(&engine, second), expected);
    }
}

#[test]
fn untapping_counts_power_only_on_the_original_creature() {
    static WATCH: &[AbilityDef] = &[triggered!(
        Trigger::BecomesUntapped(&Filter::And(&[
            Filter::YOUR_CREATURE,
            Filter::CmcAtLeast(5)
        ])),
        &[Effect::AddCounterFilter {
            filter: &Filter::Reference,
            kind: CounterKind::P1P1,
            amount: Amount::EventPower
        }]
    )];
    static UNTAP: &[AbilityDef] = &[free(&[Effect::UntapSelf], None)];
    for (revision, blink, expected) in [
        (RULES_REVISION, false, 3),
        (RULES_REVISION, true, 0),
        (8, true, 3),
    ] {
        let creature = card(
            SUBJECT,
            creature_face("Sleeper", "{5}", 3, 3),
            KeywordSet::EMPTY,
            UNTAP,
        );
        let mut engine = board(
            revision,
            WATCH,
            creature,
            Seat::with(&[OBSERVER, BLINK, SUBJECT]),
        );
        let subject = the(&engine, ZoneLocation::Battlefield, SUBJECT);
        engine.state.set_tapped(subject, true);
        engine.refresh_offer();
        activate(&mut engine, me(), subject, 0);
        pass_both(&mut engine);
        if blink {
            respond(&mut engine, subject);
        } else {
            settle(&mut engine, me());
        }
        assert_eq!(counters(&engine, subject), expected);
    }
}

static SELF_COUNTER: &[Effect] = &[Effect::AddCounter {
    kind: CounterKind::P1P1,
    amount: Amount::Fixed(1),
}];

#[test]
fn a_granted_face_up_trigger_does_not_follow_the_card() {
    static GRANT: &[AbilityDef] = &[static_ability!(
        Filter::YOUR_CREATURE,
        Modifier::GrantTriggered {
            trigger: Trigger::TurnedFaceUp,
            effects: SELF_COUNTER,
            target: None
        }
    )];
    for blink in [false, true] {
        let mut spy = creature_face("Spy", "{1}", 1, 1);
        spy.rare = rare(FaceRare {
            morph: Some(ManaCost::ZERO),
            ..FaceRare::NONE
        });
        let mut engine = board(
            RULES_REVISION,
            GRANT,
            card(SUBJECT, spy, KeywordSet::EMPTY, &[]),
            Seat::with(&[OBSERVER, BLINK, SUBJECT]),
        );
        let subject = the(&engine, ZoneLocation::Battlefield, SUBJECT);
        assert!(
            engine
                .state
                .turn_permanent_face_down(subject, FaceDownSpec::DEFAULT)
        );
        engine.refresh_offer();
        activate(&mut engine, me(), subject, crate::choice::TURN_FACE_UP);
        if blink {
            respond(&mut engine, subject);
        } else {
            settle(&mut engine, me());
        }
        assert_eq!(counters(&engine, subject), u16::from(!blink));
    }
}

#[test]
fn transforming_preserves_identity_but_blinking_the_phyrexian_does_not() {
    static FRONT: &[AbilityDef] = &[free(&[Effect::TransformSource], None)];
    static GRANT: &[AbilityDef] = &[static_ability!(
        Filter::And(&[
            Filter::HasSubtype(creature::PHYREXIAN),
            Filter::ControlledByYou
        ]),
        Modifier::GrantTriggered {
            trigger: Trigger::TransformsIntoThis,
            effects: SELF_COUNTER,
            target: None
        }
    )];
    for blink in [false, true] {
        let mut front = creature_face("Scout", "{1}", 1, 1);
        front.abilities = FRONT;
        let mut back = creature_face("Convert", "{0}", 2, 2);
        back.castable_from_hand = false;
        back.subtypes = &[creature::PHYREXIAN];
        let creature = super::transforms::double_faced(SUBJECT, front, back);
        let mut engine = board(
            RULES_REVISION,
            GRANT,
            creature,
            Seat::with(&[OBSERVER, BLINK, SUBJECT]),
        );
        let subject = the(&engine, ZoneLocation::Battlefield, SUBJECT);
        let original = engine.state().source_identity(subject);
        activate(&mut engine, me(), subject, 0);
        pass_both(&mut engine);
        assert_eq!(engine.state().source_identity(subject), original);
        if blink {
            respond(&mut engine, subject);
        } else {
            settle(&mut engine, me());
        }
        assert_eq!(counters(&engine, subject), u16::from(!blink));
    }
}
