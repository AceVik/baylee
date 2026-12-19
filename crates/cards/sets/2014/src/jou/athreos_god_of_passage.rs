//! Athreos, God of Passage — {1}{W}{B} — Legendary Enchantment Creature — God
//! Oracle: Indestructible
//! Oracle: As long as your devotion to white and black is less than seven, Athreos isn't a creature.
//! Oracle: Whenever another creature you own dies, return it to your hand unless target opponent pays 3 life.
//! Set: JOU #146 — Journey into Nyx | Scryfall ID: 52705c53-883e-4b6a-9c08-3fa35f6f17d5 | Oracle ID: af206aed-1f58-4f5a-ba42-0e0d1f282940
// IMPLEMENTED

use baylee_cards_dsl::prelude::*;
use baylee_core::generated::subtypes;

static ANOTHER_CREATURE_YOU_OWN: Filter =
    Filter::And(&[Filter::CREATURE, Filter::Another, Filter::OwnedByYou]);

card!(
    index = index::ATHREOS_GOD_OF_PASSAGE,
    oracle_id = "af206aed-1f58-4f5a-ba42-0e0d1f282940",
    scryfall_id = "52705c53-883e-4b6a-9c08-3fa35f6f17d5",
    color_identity = ColorSet::from_slice(&[Color::Black, Color::White]),
    commander = CommanderRule::Legendary,
    keywords = KeywordSet::INDESTRUCTIBLE,
    coverage = Coverage::Implemented,
    faces = &[face!(
        name = "Athreos, God of Passage",
        mana_cost = mana!("{1}{W}{B}"),
        types = TypeSet::ENCHANTMENT.union(TypeSet::CREATURE),
        supertypes = SupertypeSet::LEGENDARY,
        subtypes = &[subtypes::creature::GOD],
        power = Some(5),
        toughness = Some(4),
    ),],
    abilities = &[
        static_ability!(
            Filter::This,
            Modifier::RemoveType(TypeSet::CREATURE),
            condition = Some(Condition::Not(&Condition::AmountAtLeast(
                Amount::Devotion {
                    who: PlayerRel::You,
                    colors: ColorSet::from_slice(&[Color::White, Color::Black])
                },
                7
            )))
        ),
        triggered!(
            Trigger::Dies(&ANOTHER_CREATURE_YOU_OWN),
            &[Effect::PlayerMayPayLifeOr {
                player: PlayerRel::TargetPlayerOrController,
                life: Amount::Fixed(3),
                effect: &Effect::GraveyardToHand {
                    target: TargetSpec::EventObject
                }
            }],
            targets = Some(TargetReq::one(TargetSpec::AnyOpponent))
        ),
    ],
);
