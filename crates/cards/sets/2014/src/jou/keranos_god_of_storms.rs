//! Keranos, God of Storms — {3}{U}{R} — Legendary Enchantment Creature — God
//! Oracle: Indestructible
//! Oracle: As long as your devotion to blue and red is less than seven, Keranos isn't a creature.
//! Oracle: Reveal the first card you draw on each of your turns. Whenever you reveal a land card this way, draw a card. Whenever you reveal a nonland card this way, Keranos deals 3 damage to any target.
//! Set: JOU #151 — Journey into Nyx | Scryfall ID: ab70c262-37a9-4dcd-80bb-d4422368eade | Oracle ID: 2bd6f13a-ae02-426d-8f99-c20c5c08cf55
// IMPLEMENTED

use baylee_cards_dsl::prelude::*;
use baylee_core::generated::subtypes;

card!(
    index = index::KERANOS_GOD_OF_STORMS,
    oracle_id = "2bd6f13a-ae02-426d-8f99-c20c5c08cf55",
    scryfall_id = "ab70c262-37a9-4dcd-80bb-d4422368eade",
    color_identity = ColorSet::from_slice(&[Color::Red, Color::Blue]),
    commander = CommanderRule::Legendary,
    keywords = KeywordSet::INDESTRUCTIBLE,
    coverage = Coverage::Implemented,
    faces = &[face!(
        name = "Keranos, God of Storms",
        mana_cost = mana!("{3}{U}{R}"),
        types = TypeSet::ENCHANTMENT.union(TypeSet::CREATURE),
        supertypes = SupertypeSet::LEGENDARY,
        subtypes = &[subtypes::creature::GOD],
        power = Some(6),
        toughness = Some(5),
    ),],
    abilities = &[
        static_ability!(
            Filter::This,
            Modifier::RemoveType(TypeSet::CREATURE),
            condition = Some(Condition::Not(&Condition::AmountAtLeast(
                Amount::Devotion {
                    who: PlayerRel::You,
                    colors: ColorSet::from_slice(&[Color::Blue, Color::Red])
                },
                7
            )))
        ),
        static_ability!(Filter::This, Modifier::RevealsFirstDrawOnOwnTurns),
        triggered!(Trigger::DrawRevealed(&Filter::LAND), &[Effect::draw(1)]),
        triggered!(
            Trigger::DrawRevealed(&Filter::NONLAND),
            &[Effect::DealDamage {
                amount: Amount::Fixed(3),
                target: TargetSpec::AnyTarget
            }],
            targets = Some(TargetReq::one(TargetSpec::AnyTarget))
        ),
    ],
);
