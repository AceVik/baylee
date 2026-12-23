//! Objects with the same name as the asking permanent
//! (`Filter::SameNameAsSource`, CR 201.2a) and a permanent that is the colour
//! it chose (`Modifier::SetColorToChosen`, CR 105.3).

use super::*;
use baylee_cards_dsl::prelude::{activated, cost, static_ability};
use baylee_cards_dsl::{
    Amount, Color, ColorSet, Duration, EnterModifier, Filter, Modifier, TargetSpec,
};
use baylee_core::mana::ManaColor;

const SINGER: u32 = 9851;
const BEAR: u32 = 9852;
const TWIN: u32 = 9853;
const GOLEM: u32 = 9854;

static NAMESAKE: Filter = Filter::And(&[Filter::CREATURE, Filter::SameNameAsSource]);
static SINGER_AB: &[AbilityDef] = &[activated!(
    cost!("{0}"),
    &[Effect::PumpFilter {
        filter: &NAMESAKE,
        controlled_by: None,
        power: Amount::Fixed(3),
        toughness: Amount::Fixed(3),
        keywords: KeywordSet::EMPTY,
        duration: Duration::UntilEndOfTurn,
    }]
)];
static TWIN_AB: &[AbilityDef] = &[activated!(
    cost!("{0}"),
    &[Effect::Destroy {
        target: TargetSpec::Object(&NAMESAKE),
        no_regen: false,
    }],
    targets = Some(TargetReq::one(TargetSpec::Object(&NAMESAKE)))
)];
static GOLEM_AB: &[AbilityDef] = &[static_ability!(Filter::This, Modifier::SetColorToChosen)];

fn cards() -> Vec<&'static CardDef> {
    vec![
        card(
            SINGER,
            creature_face("Singer", "{0}", 2, 2),
            KeywordSet::EMPTY,
            SINGER_AB,
        ),
        card(
            BEAR,
            creature_face("Bear", "{0}", 2, 2),
            KeywordSet::EMPTY,
            &[],
        ),
        card(
            TWIN,
            creature_face("Bear", "{0}", 1, 1),
            KeywordSet::EMPTY,
            TWIN_AB,
        ),
        card(
            GOLEM,
            FaceDef {
                enter_modifiers: &[EnterModifier::ChooseColor],
                ..creature_face("Golem", "{0}", 4, 4)
            },
            KeywordSet::EMPTY,
            GOLEM_AB,
        ),
    ]
}

fn power(engine: &Bench, id: ObjectId) -> Option<i16> {
    engine.state().object(id)?.characteristics().power
}

/// Itself and every creature of that name, whoever controls it.
#[test]
fn every_creature_of_the_sources_name_is_meant() {
    let mut engine = bench(
        9_851,
        cards(),
        [Seat::with(&[SINGER, SINGER, BEAR]), Seat::with(&[SINGER])],
    );
    to_main(&mut engine, me());
    let singers = objects(&engine, ZoneLocation::Battlefield, SINGER);
    assert_eq!(singers.len(), 3);
    let bear = the(&engine, ZoneLocation::Battlefield, BEAR);
    activate(&mut engine, me(), singers[0], 0);
    settle(&mut engine, me());
    for singer in singers {
        assert_eq!(power(&engine, singer), Some(5));
    }
    assert_eq!(power(&engine, bear), Some(2));
}

/// The name decides, not the card: a card of another number with that name is
/// a target, a creature of another name is none.
#[test]
fn a_target_needs_the_name_of_the_source() {
    let mut engine = bench(
        9_852,
        cards(),
        [Seat::with(&[TWIN]), Seat::with(&[BEAR, SINGER])],
    );
    to_main(&mut engine, me());
    let twin = the(&engine, ZoneLocation::Battlefield, TWIN);
    let bear = the(&engine, ZoneLocation::Battlefield, BEAR);
    let singer = the(&engine, ZoneLocation::Battlefield, SINGER);
    activate(&mut engine, me(), twin, 0);
    let Pending::ChooseTargets { options: legal, .. } = engine.pending() else {
        panic!("asks for the target: {:?}", engine.pending());
    };
    assert!(legal.contains(&bear) && legal.contains(&twin) && !legal.contains(&singer));
}

/// It is the chosen colour and no other, also for what counts colours.
#[test]
fn the_permanent_is_the_colour_it_chose() {
    let mut engine = bench(
        9_853,
        cards(),
        [Seat::with(&[]).holding(&[GOLEM]), Seat::with(&[])],
    );
    to_main(&mut engine, me());
    let golem = the(&engine, ZoneLocation::Hand(me()), GOLEM);
    engine
        .apply(me(), PlayerAction::CastSpell { card: golem })
        .expect("free");
    walk_until(&mut engine, |e| {
        matches!(e.pending(), Pending::ChooseColor { .. })
    });
    engine
        .apply(me(), PlayerAction::ChooseColor(ManaColor::Red))
        .expect("a colour");
    settle(&mut engine, me());
    let golem = the(&engine, ZoneLocation::Battlefield, GOLEM);
    let colors = engine
        .state()
        .object(golem)
        .expect("it entered")
        .characteristics()
        .colors;
    assert_eq!(colors, ColorSet::of(Color::Red));
}
