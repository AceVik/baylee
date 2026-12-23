//! Mana spent as though it were of any colour on some spells and abilities
//! alone (`Modifier::SpendManaOn`, CR 609.4b).

use super::*;
use baylee_cards_dsl::prelude::{activated, cost, static_ability};
use baylee_cards_dsl::{Filter, Modifier};
use baylee_core::mana::ManaColor;

const OATH: u32 = 9861;
const WALKER: u32 = 9862;
const BEAR: u32 = 9863;
const STAFF: u32 = 9864;
const PLAIN_STAFF: u32 = 9865;
const EYE: u32 = 9866;

static OATH_AB: &[AbilityDef] = &[static_ability!(
    Filter::Any,
    Modifier::SpendManaOn {
        filter: &Filter::PLANESWALKER,
        spells: true,
        abilities: false,
        from: None,
        any_type: false,
    }
)];
static STAFF_AB: &[AbilityDef] = &[
    static_ability!(
        Filter::Any,
        Modifier::SpendManaOn {
            filter: &Filter::This,
            spells: false,
            abilities: true,
            from: Some(ManaColor::Blue),
            any_type: false,
        }
    ),
    activated!(cost!("{G}"), &[Effect::gain_life(1)]),
    activated!(cost!("{C}"), &[Effect::gain_life(1)]),
];
static PLAIN_STAFF_AB: &[AbilityDef] = &[
    activated!(cost!("{G}"), &[Effect::gain_life(1)]),
    activated!(cost!("{C}"), &[Effect::gain_life(1)]),
];
static EYE_AB: &[AbilityDef] = &[
    static_ability!(
        Filter::Any,
        Modifier::SpendManaOn {
            filter: &Filter::This,
            spells: false,
            abilities: true,
            from: None,
            any_type: true,
        }
    ),
    activated!(cost!("{C}"), &[Effect::gain_life(1)]),
];

fn cards() -> Vec<&'static CardDef> {
    let artifact = |index, name, abilities| {
        card(
            index,
            face(name, "{1}", TypeSet::ARTIFACT),
            KeywordSet::EMPTY,
            abilities,
        )
    };
    vec![
        artifact(OATH, "Oath", OATH_AB),
        card(
            WALKER,
            FaceDef {
                loyalty: Some(3),
                ..face("Walker", "{G}", TypeSet::PLANESWALKER)
            },
            KeywordSet::EMPTY,
            &[],
        ),
        card(
            BEAR,
            creature_face("Bear", "{G}", 2, 2),
            KeywordSet::EMPTY,
            &[],
        ),
        artifact(STAFF, "Staff", STAFF_AB),
        artifact(PLAIN_STAFF, "Plain Staff", PLAIN_STAFF_AB),
        artifact(EYE, "Eye", EYE_AB),
    ]
}

/// The spell of the named type is castable with any mana, another is not; the
/// opponent has nothing of it.
#[test]
fn only_the_named_spells_take_any_mana() {
    for (mine, theirs, castable) in [(&[OATH][..], &[][..], true), (&[], &[OATH], false)] {
        let mut engine = bench(
            9_861,
            cards(),
            [
                Seat::with(mine).holding(&[WALKER, BEAR]),
                Seat::with(theirs),
            ],
        );
        to_main(&mut engine, me());
        add_pool(&mut engine, me(), ManaColor::Red, 1);
        let walker = the(&engine, ZoneLocation::Hand(me()), WALKER);
        let bear = the(&engine, ZoneLocation::Hand(me()), BEAR);
        let (_, legal) = offer(&engine);
        assert_eq!(legal.castable.contains(&walker), castable);
        assert!(!legal.castable.contains(&bear));
        if castable {
            engine
                .apply(me(), PlayerAction::CastSpell { card: walker })
                .expect("red mana pays for it");
            settle(&mut engine, me());
            the(&engine, ZoneLocation::Battlefield, WALKER);
        }
    }
}

/// Said of its own abilities, of one kind of mana, and of colours only unless
/// it says "any type".
#[test]
fn only_its_own_abilities_take_the_named_mana() {
    for (mana, staff_green) in [(ManaColor::Blue, true), (ManaColor::Red, false)] {
        let mut engine = bench(
            9_862,
            cards(),
            [Seat::with(&[STAFF, PLAIN_STAFF, EYE]), Seat::default()],
        );
        to_main(&mut engine, me());
        add_pool(&mut engine, me(), mana, 1);
        let staff = the(&engine, ZoneLocation::Battlefield, STAFF);
        let plain = the(&engine, ZoneLocation::Battlefield, PLAIN_STAFF);
        let eye = the(&engine, ZoneLocation::Battlefield, EYE);
        let (_, legal) = offer(&engine);
        assert_eq!(legal.abilities.contains(&(staff, 1)), staff_green);
        assert!(
            !legal.abilities.contains(&(staff, 2)),
            "colourless is no colour"
        );
        assert!(!legal.abilities.iter().any(|(source, _)| *source == plain));
        assert!(legal.abilities.contains(&(eye, 1)), "any type");
        let start = life(&engine, me());
        activate(&mut engine, me(), eye, 1);
        settle(&mut engine, me());
        assert_eq!(life(&engine, me()), start + 1);
    }
}
