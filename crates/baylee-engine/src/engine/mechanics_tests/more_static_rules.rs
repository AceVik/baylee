//! Four rules a static ability changes: what a creature counts for when it
//! crews (`StaticRule::TapsWithPower`), two loyalty abilities a turn
//! (`StaticRule::LoyaltyTwice`), a spell nobody copies
//! (`StaticRule::CantBeCopied`), equip at instant speed
//! (`StaticRule::EquipsAsAnInstant`).

use super::*;
use baylee_cards_dsl::prelude::{equip, spell, static_ability};
use baylee_cards_dsl::{CostPart, Filter, Modifier, StaticRule, TapPower, TapUse, TargetSpec};
use baylee_core::generated::subtypes;

const OX: u32 = 9881;
const MECHANIC: u32 = 9882;
const CART: u32 = 9883;
const MOUNT: u32 = 9884;
const OATH: u32 = 9885;
const WALKER: u32 = 9886;
const BLADE: u32 = 9887;
const SHIKARI: u32 = 9888;
const BEAR: u32 = 9889;
const PLAIN_SPELL: u32 = 9890;
const SHY_SPELL: u32 = 9891;
const COPIER: u32 = 9892;

static OX_AB: &[AbilityDef] = &[static_ability!(
    Filter::This,
    Modifier::Rule(StaticRule::TapsWithPower {
        uses: &[TapUse::CrewVehicle],
        value: TapPower::Toughness,
    })
)];
static MECHANIC_AB: &[AbilityDef] = &[static_ability!(
    Filter::This,
    Modifier::Rule(StaticRule::TapsWithPower {
        uses: &[TapUse::CrewVehicle, TapUse::SaddleMount],
        value: TapPower::More(2),
    })
)];
static OATH_AB: &[AbilityDef] = &[static_ability!(
    Filter::And(&[Filter::PLANESWALKER, Filter::ControlledByYou]),
    Modifier::Rule(StaticRule::LoyaltyTwice)
)];
static WALKER_AB: &[AbilityDef] = &[AbilityDef::Loyalty {
    cost: 1,
    effects: &[Effect::gain_life(1)],
    targets: None,
    second_targets: None,
    third_targets: None,
}];
static BLADE_AB: &[AbilityDef] = &[equip!("{0}")];
static SHIKARI_AB: &[AbilityDef] = &[static_ability!(
    Filter::Any,
    Modifier::Rule(StaticRule::EquipsAsAnInstant)
)];
static PLAIN_SPELL_AB: &[AbilityDef] = &[spell!(&[Effect::gain_life(1)])];
static SHY_SPELL_AB: &[AbilityDef] = &[
    static_ability!(
        Filter::This,
        Modifier::Rule(StaticRule::CantBeCopied),
        zone = baylee_cards_dsl::ZoneRef::Stack
    ),
    spell!(&[Effect::gain_life(1)]),
];
static COPIER_AB: &[AbilityDef] = &[baylee_cards_dsl::prelude::activated!(
    baylee_cards_dsl::prelude::cost!("{0}"),
    &[Effect::CopyTargetSpell { mods: &[] }],
    targets = Some(TargetReq::one(TargetSpec::Spell(&Filter::Any)))
)];
fn cards() -> Vec<&'static CardDef> {
    let creature = |index, name, power, toughness, abilities| {
        card(
            index,
            creature_face(name, "{0}", power, toughness),
            KeywordSet::EMPTY,
            abilities,
        )
    };
    let artifact = |index, name, kinds: &'static [_], abilities| {
        card(
            index,
            FaceDef {
                subtypes: kinds,
                ..face(name, "{0}", TypeSet::ARTIFACT)
            },
            KeywordSet::EMPTY,
            abilities,
        )
    };
    let instant = |index, name, abilities| {
        card(
            index,
            face(name, "{0}", TypeSet::INSTANT),
            KeywordSet::EMPTY,
            abilities,
        )
    };
    vec![
        creature(OX, "Ox", 0, 6, OX_AB),
        creature(MECHANIC, "Mechanic", 1, 1, MECHANIC_AB),
        creature(SHIKARI, "Shikari", 2, 2, SHIKARI_AB),
        creature(BEAR, "Bear", 2, 2, &[]),
        artifact(CART, "Cart", &[subtypes::artifact::VEHICLE], &[]),
        card(
            MOUNT,
            FaceDef {
                subtypes: &[subtypes::creature::MOUNT],
                ..creature_face("Mount", "{0}", 3, 3)
            },
            KeywordSet::EMPTY,
            &[],
        ),
        artifact(OATH, "Oath", &[], OATH_AB),
        card(
            WALKER,
            FaceDef {
                loyalty: Some(3),
                ..face("Walker", "{0}", TypeSet::PLANESWALKER)
            },
            KeywordSet::EMPTY,
            WALKER_AB,
        ),
        artifact(BLADE, "Blade", &[subtypes::artifact::EQUIPMENT], BLADE_AB),
        instant(PLAIN_SPELL, "Plain Spell", PLAIN_SPELL_AB),
        instant(SHY_SPELL, "Shy Spell", SHY_SPELL_AB),
        artifact(COPIER, "Copier", &[], COPIER_AB),
    ]
}

fn board(mine: &[u32], hand: &[u32]) -> Bench {
    let mut engine = bench(
        9_881,
        cards(),
        [Seat::with(mine).holding(hand), Seat::with(&[BLADE, BEAR])],
    );
    to_main(&mut engine, me());
    engine
}

fn cast(engine: &mut Bench, index: u32) -> ObjectId {
    let id = the(engine, ZoneLocation::Hand(me()), index);
    engine
        .apply(me(), PlayerAction::CastSpell { card: id })
        .expect("free");
    id
}

/// Toughness in place of power is said of Vehicles alone, the bonus of both.
#[test]
fn a_creature_counts_for_more_when_it_crews() {
    let engine = board(&[OX, MECHANIC, CART, MOUNT], &[]);
    let at = |index| the(&engine, ZoneLocation::Battlefield, index);
    let weight = |creature, source, part| {
        super::super::cost_wizard::PowerPayment::new(engine.state(), at(source), &part)
            .weight(at(creature))
    };
    assert_eq!(weight(OX, CART, CostPart::Crew(3)), 6);
    assert_eq!(weight(OX, MOUNT, CostPart::Saddle(3)), 0);
    assert_eq!(weight(MECHANIC, CART, CostPart::Crew(3)), 3);
    assert_eq!(weight(MECHANIC, MOUNT, CostPart::Saddle(3)), 3);
    assert_eq!(weight(MOUNT, CART, CostPart::Crew(3)), 3);
}

/// Once each turn, twice with the rule, and two of those are still twice.
#[test]
fn a_planeswalker_acts_twice_a_turn() {
    for (mine, times) in [
        (&[WALKER][..], 1),
        (&[WALKER, OATH], 2),
        (&[WALKER, OATH, OATH], 2),
    ] {
        let mut engine = board(mine, &[]);
        let start = life(&engine, me());
        let walker = the(&engine, ZoneLocation::Battlefield, WALKER);
        for done in 0..=times {
            let (_, legal) = offer(&engine);
            assert_eq!(
                legal.abilities.contains(&(walker, 0)),
                done < times,
                "{done} of {times}"
            );
            if done < times {
                activate(&mut engine, me(), walker, 0);
                settle(&mut engine, me());
            }
        }
        assert_eq!(life(&engine, me()), start + times);
    }
}

/// A copy of it is not made, and the original resolves; another spell is
/// copied.
#[test]
fn a_spell_that_cant_be_copied_resolves_once() {
    for (spell, gained) in [(PLAIN_SPELL, 2), (SHY_SPELL, 1)] {
        let mut engine = board(&[COPIER], &[spell]);
        let start = life(&engine, me());
        let id = cast(&mut engine, spell);
        let copier = the(&engine, ZoneLocation::Battlefield, COPIER);
        activate(&mut engine, me(), copier, 0);
        engine
            .apply(
                me(),
                PlayerAction::ChooseTargets {
                    objects: vec![id],
                    players: vec![],
                },
            )
            .expect("a spell is a legal target");
        settle(&mut engine, me());
        assert_eq!(life(&engine, me()), start + gained);
    }
}

/// In response to a spell, for the rule's controller and nobody else.
#[test]
fn equip_waits_for_no_empty_stack() {
    for (mine, open) in [(&[BLADE, BEAR][..], false), (&[BLADE, BEAR, SHIKARI], true)] {
        let mut engine = board(mine, &[PLAIN_SPELL]);
        let mut blades = objects(&engine, ZoneLocation::Battlefield, BLADE);
        blades.sort_by_key(|id| engine.state().object(*id).map(|o| o.controller != me()));
        let (_, legal) = offer(&engine);
        assert!(legal.abilities.contains(&(blades[0], 0)));
        cast(&mut engine, PLAIN_SPELL);
        let (_, legal) = offer(&engine);
        assert_eq!(legal.abilities.contains(&(blades[0], 0)), open);
        engine
            .apply(me(), PlayerAction::PassPriority)
            .expect("priority");
        let (player, legal) = offer(&engine);
        assert_eq!(player, them());
        assert!(!legal.abilities.contains(&(blades[1], 0)));
    }
}
