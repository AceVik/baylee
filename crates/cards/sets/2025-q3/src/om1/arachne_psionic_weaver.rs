//! Arachne, Psionic Weaver — {2}{W} — Legendary Creature — Spider Human Hero
//! Oracle: Web-slinging {W} (You may cast this spell for {W} if you also return a tapped creature you control to its owner's hand.)
//! Oracle: As Arachne enters, look at an opponent's hand, then choose a card type other than creature.
//! Oracle: Spells of the chosen type cost {1} more to cast.
//! Set: SPM #2 — Marvel's Spider-Man | Scryfall ID: 7c1f871a-bd85-402e-b474-1deb64c18a52 | Oracle ID: 28d500ea-720f-4332-891e-404fb03acb5c
// IMPLEMENTED — written by hand from the Oracle text.

use baylee_cards_dsl::prelude::*;
use baylee_core::generated::subtypes;

static WEB: Filter = Filter::And(&[Filter::YOUR_CREATURE, Filter::Tapped]);

card!(
    index = index::ARACHNE_PSIONIC_WEAVER,
    oracle_id = "28d500ea-720f-4332-891e-404fb03acb5c",
    scryfall_id = "7c1f871a-bd85-402e-b474-1deb64c18a52",
    color_identity = ColorSet::from_slice(&[Color::White]),
    commander = CommanderRule::Legendary,
    coverage = Coverage::Implemented,
    faces = &[face!(
        name = "Arachne, Psionic Weaver",
        mana_cost = mana!("{2}{W}"),
        types = TypeSet::CREATURE,
        supertypes = SupertypeSet::LEGENDARY,
        subtypes = &[
            subtypes::creature::SPIDER,
            subtypes::creature::HUMAN,
            subtypes::creature::HERO
        ],
        power = Some(3),
        toughness = Some(3),
        alternative_costs = &[AlternativeCost {
            cost: cost!("{W}", ReturnToHand(&WEB)),
            condition: AltCondition::Always
        }],
        enter_modifiers = &[
            EnterModifier::LookAtOpponentHand,
            EnterModifier::ChooseCardTypeExcept(TypeSet::CREATURE)
        ]
    )],
    abilities = &[static_ability!(
        Filter::OfSourceChosenCardType,
        Modifier::SpellsCostMore(1)
    )],
);
