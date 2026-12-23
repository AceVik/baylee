//! What one target may do, done to a group of them: a color or a protection
//! chosen once for all, a pair exchanged by one mode of several, several
//! permanents exiled until the source leaves, and targets measured by their
//! own controller's graveyard.

use super::*;
use crate::choice::CastModeKind;
use crate::zone::{Zone, ZoneLocation};
use baylee_cards_dsl::prelude::{mode, spell, triggered};
use baylee_cards_dsl::{
    Amount, ColorSubject, CounterKind, Duration, EnterModifier, ExileUntil, Filter, ModeCount,
    SpellMode, TargetSpec, Trigger,
};
use baylee_core::color::{Color, ColorSet};
use baylee_core::mana::ManaColor;

const SOURCE: u32 = 99_730;
const BODY: u32 = 99_731;
const RELIC: u32 = 99_732;
const DEAR: u32 = 99_733;
const RIG: u32 = 99_734;
const BLACK: u32 = 99_735;

const CREATURES: TargetSpec = TargetSpec::Object(&Filter::CREATURE);
const ARTIFACTS: TargetSpec = TargetSpec::Object(&Filter::ARTIFACT);

fn plain(index: u32, face: baylee_cards_dsl::FaceDef) -> &'static CardDef {
    card(index, face, KeywordSet::EMPTY, &[])
}

/// "{0}: Return target permanent to its owner's hand".
fn rig() -> &'static CardDef {
    static ABILITIES: &[AbilityDef] = &[free(
        &[Effect::bounce(TargetSpec::Object(&Filter::Any))],
        Some(TargetReq::one(TargetSpec::Object(&Filter::Any))),
    )];
    card(
        RIG,
        face("Group Rig", "{0}", TypeSet::ENCHANTMENT),
        KeywordSet::EMPTY,
        ABILITIES,
    )
}

fn board<const N: usize>(seed: u64, source: &'static CardDef, seats: [Seat; N]) -> Bench {
    let cards = vec![
        source,
        rig(),
        plain(BODY, creature_face("Group Body", "{1}", 2, 2)),
        plain(RELIC, face("Group Relic", "{1}", TypeSet::ARTIFACT)),
        plain(DEAR, creature_face("Group Dear", "{3}", 2, 2)),
        plain(BLACK, creature_face("Group Black", "{B}", 2, 2)),
    ];
    let mut engine = bench(seed, cards, seats);
    to_main(&mut engine, me());
    engine
}

fn instant(abilities: &'static [AbilityDef]) -> &'static CardDef {
    card(
        SOURCE,
        face("Group Spell", "{0}", TypeSet::INSTANT),
        KeywordSet::EMPTY,
        abilities,
    )
}

fn cast(engine: &mut Bench) {
    let held = the(engine, ZoneLocation::Hand(me()), SOURCE);
    engine
        .apply(me(), PlayerAction::CastSpell { card: held })
        .expect("the spell is offered");
}

/// The options and the bounds of the target question that comes next.
#[track_caller]
fn asked(engine: &mut Bench) -> (Vec<ObjectId>, u32, u32) {
    walk_until(engine, |e| {
        matches!(e.pending(), Pending::ChooseTargets { .. })
    });
    let Pending::ChooseTargets {
        options, min, max, ..
    } = engine.pending()
    else {
        unreachable!("walked to it")
    };
    (options.clone(), *min, *max)
}

#[track_caller]
fn name(engine: &mut Bench, objects: &[ObjectId]) {
    asked(engine);
    engine
        .apply(
            me(),
            PlayerAction::ChooseTargets {
                objects: objects.to_vec(),
                players: vec![],
            },
        )
        .expect("targets within the question");
}

fn controller(engine: &Bench, id: ObjectId) -> PlayerId {
    engine.state().object(id).expect("it is there").controller
}

/// Two modes that each exchange control of two targets: each has a pair of its
/// own, an artifact creature may be in both, and a pair that lost one of the
/// two does nothing, whatever the other mode names (CR 608.2b, 701.12a).
#[test]
fn each_mode_exchanges_its_own_pair() {
    static MODES: &[SpellMode] = &[
        mode!(
            &[Effect::ExchangeControl],
            targets = Some(TargetReq::exactly(CREATURES, 2))
        ),
        mode!(
            &[Effect::ExchangeControl],
            targets = Some(TargetReq::exactly(ARTIFACTS, 2))
        ),
    ];
    static ABILITIES: &[AbilityDef] = &[AbilityDef::ModalSpell {
        choose: ModeCount::ONE_OR_MORE,
        modes: MODES,
    }];
    for lost in [false, true] {
        let mut engine = board(
            7501,
            instant(ABILITIES),
            [
                Seat::with(&[BODY, RELIC, RIG]).holding(&[SOURCE]),
                Seat::with(&[DEAR, RELIC]),
            ],
        );
        let at = |index| objects(&engine, ZoneLocation::Battlefield, index);
        let (mine, theirs, relics) = (at(BODY)[0], at(DEAR)[0], at(RELIC));
        cast(&mut engine);
        let Pending::ChooseCastMode { options, .. } = engine.pending() else {
            panic!("a mode question, not {:?}", engine.pending())
        };
        let both = options
            .iter()
            .position(|option| option.kind == CastModeKind::Modes(0b11))
            .expect("both modes");
        engine
            .apply(me(), PlayerAction::ChooseMode(both))
            .expect("both modes are offered");
        name(&mut engine, &[mine, theirs]);
        name(&mut engine, &relics);
        if lost {
            let rig = the(&engine, ZoneLocation::Battlefield, RIG);
            activate(&mut engine, me(), rig, 0);
            name(&mut engine, &[theirs]);
        }
        settle(&mut engine, me());
        let owner = |id: ObjectId| engine.state().object(id).expect("it is there").owner;
        let swapped = |id| controller(&engine, id) != owner(id);
        assert_eq!(swapped(mine), !lost);
        assert!(relics.iter().all(|&relic| swapped(relic)));
    }
}

/// "Choose a color. X target creatures gain protection from the chosen color
/// until end of turn", and "any number of target creatures become the color
/// of your choice until end of turn": one choice for all of them, and one
/// that left is not given it.
#[test]
fn a_group_is_given_one_chosen_color() {
    static SHELTER: &[AbilityDef] = &[spell!(
        &[
            Effect::ChooseColor,
            Effect::GrantProtectionFromChosenColorUntilEot {
                filter: &Filter::This,
            },
        ],
        targets = Some(TargetReq::exactly(CREATURES, 2))
    )];
    let mut engine = board(
        7502,
        instant(SHELTER),
        [
            Seat::with(&[BODY, BODY, BODY]).holding(&[SOURCE]),
            Seat::with(&[BLACK]),
        ],
    );
    let bodies = objects(&engine, ZoneLocation::Battlefield, BODY);
    let black = the(&engine, ZoneLocation::Battlefield, BLACK);
    cast(&mut engine);
    name(&mut engine, &bodies[..2]);
    walk_until(&mut engine, |e| {
        matches!(e.pending(), Pending::ChooseColor { .. })
    });
    engine
        .apply(me(), PlayerAction::ChooseColor(ManaColor::Black))
        .expect("a color");
    settle(&mut engine, me());
    let sheltered: Vec<_> = bodies
        .iter()
        .map(|&id| {
            let state = engine.state();
            let from = state.object(black).expect("it is there");
            crate::eval::protected_from_object(state, id, from)
        })
        .collect();
    assert_eq!(sheltered, [true, true, false]);

    static PAINT: &[AbilityDef] = &[spell!(
        &[Effect::ChooseColors {
            subject: ColorSubject::EachTarget,
            max: 1,
            duration: Duration::UntilEndOfTurn,
        }],
        targets = Some(TargetReq::up_to(CREATURES, 255))
    )];
    let mut engine = board(
        7503,
        instant(PAINT),
        [
            Seat::with(&[BODY, BODY, BODY, RIG]).holding(&[SOURCE]),
            Seat::with(&[BLACK]),
        ],
    );
    let bodies = objects(&engine, ZoneLocation::Battlefield, BODY);
    let black = the(&engine, ZoneLocation::Battlefield, BLACK);
    let rig = the(&engine, ZoneLocation::Battlefield, RIG);
    cast(&mut engine);
    name(&mut engine, &[bodies[0], bodies[1], black]);
    activate(&mut engine, me(), rig, 0);
    name(&mut engine, &bodies[..1]);
    walk_until(&mut engine, |e| {
        matches!(e.pending(), Pending::ChooseCastMode { .. })
    });
    let Pending::ChooseCastMode { options, .. } = engine.pending() else {
        unreachable!("walked to it")
    };
    let blue = options
        .iter()
        .position(|option| option.kind == CastModeKind::Colors(ColorSet::of(Color::Blue)))
        .expect("blue");
    engine
        .apply(me(), PlayerAction::ChooseMode(blue))
        .expect("a color");
    settle(&mut engine, me());
    let colors = |engine: &Bench, id: ObjectId| {
        engine
            .state()
            .object(id)
            .expect("it is there")
            .characteristics()
            .colors
    };
    let blue = ColorSet::of(Color::Blue);
    assert_eq!(colors(&engine, bodies[1]), blue);
    assert_eq!(colors(&engine, black), blue);
    for untouched in [bodies[0], bodies[2]] {
        assert_eq!(colors(&engine, untouched), ColorSet::EMPTY);
    }
    to_main(&mut engine, them());
    assert_eq!(colors(&engine, black), ColorSet::of(Color::Black));
}

/// "For each counter on it, exile up to one target … until this leaves the
/// battlefield": as many targets as it has counters when the ability is put
/// on the stack, and all of them come back.
#[test]
fn a_group_is_exiled_until_the_source_leaves() {
    static ABILITIES: &[AbilityDef] = &[triggered!(
        Trigger::ETB,
        &[Effect::exile_until(
            CREATURES,
            ExileUntil::SourceLeavesBattlefield
        )],
        targets = Some(TargetReq::up_to_amount(
            CREATURES,
            &Amount::CountersOnSource(CounterKind::Charge)
        ))
    )];
    let source = card(
        SOURCE,
        baylee_cards_dsl::FaceDef {
            enter_modifiers: &[EnterModifier::WithCounters {
                kind: CounterKind::Charge,
                amount: Amount::Fixed(2),
            }],
            ..face("Group Field", "{0}", TypeSet::ENCHANTMENT)
        },
        KeywordSet::EMPTY,
        ABILITIES,
    );
    let mut engine = board(
        7504,
        source,
        [
            Seat::with(&[RIG]).holding(&[SOURCE]),
            Seat::with(&[BODY, BODY, BODY]),
        ],
    );
    let bodies = objects(&engine, ZoneLocation::Battlefield, BODY);
    cast(&mut engine);
    let (options, min, max) = asked(&mut engine);
    assert_eq!((options.len(), min, max), (3, 0, 2));
    name(&mut engine, &bodies[..2]);
    settle(&mut engine, me());
    let zones = |engine: &Bench| -> Vec<Zone> {
        bodies
            .iter()
            .map(|&id| engine.state().object(id).expect("it is there").zone)
            .collect()
    };
    assert_eq!(
        zones(&engine),
        [Zone::Exile, Zone::Exile, Zone::Battlefield]
    );
    let (rig, field) = (
        the(&engine, ZoneLocation::Battlefield, RIG),
        the(&engine, ZoneLocation::Battlefield, SOURCE),
    );
    activate(&mut engine, me(), rig, 0);
    name(&mut engine, &[field]);
    settle(&mut engine, me());
    assert_eq!(zones(&engine), [Zone::Battlefield; 3]);
    assert!(bodies.iter().all(|&id| controller(&engine, id) == them()));
}

/// "Destroy target creature with mana value less than or equal to the number
/// of cards in its controller's graveyard": each is measured by the graveyard
/// of whoever controls it, and once more on resolution.
#[test]
fn a_target_is_measured_by_its_own_controllers_graveyard() {
    static MEASURED: Filter =
        Filter::And(&[Filter::CREATURE, Filter::CmcAtMostControllersGraveyard]);
    static ABILITIES: &[AbilityDef] = &[spell!(
        &[Effect::destroy(TargetSpec::Object(&MEASURED))],
        targets = Some(TargetReq::one(TargetSpec::Object(&MEASURED)))
    )];
    for emptied in [false, true] {
        let mut engine = board(
            7505,
            instant(ABILITIES),
            [
                Seat::with(&[BODY]).holding(&[SOURCE]),
                Seat::with(&[BODY, DEAR]),
            ],
        );
        let mut discard = |player: PlayerId, to: ZoneLocation| {
            let from = match to {
                ZoneLocation::Graveyard(_) => ZoneLocation::Library(player),
                _ => ZoneLocation::Graveyard(player),
            };
            let card = *engine.state().zones.list(from).last().expect("a card");
            engine
                .state
                .move_object(
                    card,
                    to,
                    crate::zone::ZonePosition::Top,
                    crate::event::Cause::Effect,
                )
                .expect("it moves");
        };
        // One card of theirs: enough for the {1}, not for the {3}.
        discard(them(), ZoneLocation::Graveyard(them()));
        engine.pending = Pending::Priority {
            player: me(),
            legal: Box::new(engine.compute_legal(me())),
        };
        let theirs = objects(&engine, ZoneLocation::Battlefield, BODY)
            .into_iter()
            .find(|&id| controller(&engine, id) == them())
            .expect("a body of theirs");
        cast(&mut engine);
        assert_eq!(asked(&mut engine), (vec![theirs], 1, 1));
        name(&mut engine, &[theirs]);
        if emptied {
            let card = *engine
                .state()
                .zones
                .list(ZoneLocation::Graveyard(them()))
                .last()
                .expect("a card");
            engine
                .state
                .move_object(
                    card,
                    ZoneLocation::Exile(them()),
                    crate::zone::ZonePosition::Top,
                    crate::event::Cause::Effect,
                )
                .expect("it moves");
        }
        settle(&mut engine, me());
        let lives = engine
            .state()
            .object(theirs)
            .is_some_and(|o| o.zone == Zone::Battlefield);
        assert_eq!(lives, emptied);
    }
}
