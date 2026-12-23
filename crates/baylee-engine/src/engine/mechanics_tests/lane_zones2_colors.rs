//! A spell becomes the color of a player's choice, and the permanent it
//! becomes keeps it (CR 105.3, 400.7a).
use super::*;
use crate::choice::CastModeKind;
use crate::zone::Zone;
use baylee_cards_dsl::{ColorSubject, Duration, Filter, TargetSpec};
use baylee_core::color::{Color, ColorSet};

const PRISM: u32 = 8790;
const BEAR: u32 = 8791;
const CHARM: u32 = 8792;

/// "Target spell or permanent becomes the color of your choice until end of
/// turn."
static TINTING: &[AbilityDef] = &[free(
    &[Effect::ChooseColors {
        subject: ColorSubject::Target,
        max: 1,
        duration: Duration::UntilEndOfTurn,
    }],
    Some(TargetReq::one(TargetSpec::StackOrBattlefield(&Filter::Any))),
)];

fn table(held: u32) -> (Bench, ObjectId, ObjectId) {
    let cards = vec![
        card(
            PRISM,
            face("Prism", "{0}", TypeSet::ARTIFACT),
            KeywordSet::EMPTY,
            TINTING,
        ),
        card(
            BEAR,
            creature_face("Bear", "{0}", 2, 2),
            KeywordSet::EMPTY,
            &[],
        ),
        card(
            CHARM,
            face("Charm", "{0}", TypeSet::INSTANT),
            KeywordSet::EMPTY,
            &[],
        ),
    ];
    let seats = [Seat::with(&[PRISM]).holding(&[held]), Seat::default()];
    let mut e = bench_now(u64::from(PRISM), cards, seats);
    to_main(&mut e, me());
    let prism = the(&e, ZoneLocation::Battlefield, PRISM);
    let held = the(&e, ZoneLocation::Hand(me()), held);
    (e, prism, held)
}

/// Targets `what` with the ability of `prism`.
fn aim(e: &mut Bench, prism: ObjectId, what: ObjectId) {
    activate(e, me(), prism, 0);
    e.apply(
        me(),
        PlayerAction::ChooseTargets {
            objects: vec![what],
            players: vec![],
        },
    )
    .unwrap();
}

fn colors(e: &Bench, id: ObjectId) -> ColorSet {
    e.state().object(id).unwrap().characteristics().colors
}

fn choose_blue(e: &mut Bench) {
    walk_until(e, |e| matches!(e.pending(), Pending::ChooseCastMode { .. }));
    let Pending::ChooseCastMode { options, .. } = e.pending() else {
        unreachable!()
    };
    assert_eq!(options.len(), 5, "one of the five colors");
    let blue = CastModeKind::Colors(ColorSet::of(Color::Blue));
    let index = options.iter().position(|o| o.kind == blue).unwrap();
    e.apply(me(), PlayerAction::ChooseMode(index)).unwrap();
}

#[test]
fn a_creature_spell_keeps_the_color_chosen_for_it() {
    let (mut e, prism, bear) = table(BEAR);
    e.apply(me(), PlayerAction::CastSpell { card: bear })
        .unwrap();
    assert_eq!(colors(&e, bear), ColorSet::EMPTY);
    aim(&mut e, prism, bear);
    choose_blue(&mut e);
    let object = e.state().object(bear).unwrap();
    assert_eq!(object.zone, Zone::Stack);
    assert_eq!(colors(&e, bear), ColorSet::of(Color::Blue), "a blue spell");
    settle(&mut e, me());
    assert_eq!(e.state().object(bear).unwrap().zone, Zone::Battlefield);
    assert_eq!(colors(&e, bear), ColorSet::of(Color::Blue), "and creature");
    to_main(&mut e, them());
    assert_eq!(colors(&e, bear), ColorSet::EMPTY, "until end of turn");
}

/// A target that has left by then leaves nothing to ask about.
#[test]
fn a_spell_that_is_gone_is_asked_nothing() {
    let (mut e, prism, charm) = table(CHARM);
    e.apply(me(), PlayerAction::CastSpell { card: charm })
        .unwrap();
    aim(&mut e, prism, charm);
    e.state
        .move_object(
            charm,
            ZoneLocation::Graveyard(me()),
            crate::zone::ZonePosition::Top,
            crate::event::Cause::Effect,
        )
        .unwrap();
    settle(&mut e, me());
    assert_eq!(colors(&e, charm), ColorSet::EMPTY);
}
