//! Aloy, Savior of Meridian — {3}{G}{U} — Legendary Creature — Human Warrior
//! Oracle: Vigilance, reach
//! Oracle: In You, All Things Are Possible — Whenever one or more artifact creatures you control attack, discover X, where X is the greatest power among them. (Exile cards from the top of your library until you exile a nonland card with that mana value or less. Cast it without paying its mana cost or put it into your hand. Put the rest on the bottom in a random order.)
//! Set: SLD #2221 — Secret Lair Drop | Scryfall ID: 90dee895-037c-45f9-ac4f-b2277da85459 | Oracle ID: f0554a8f-32de-4069-9f47-5e06ceb3f09d
// IMPLEMENTED — written by hand from the Oracle text.

use baylee_cards_dsl::prelude::*;
use baylee_core::generated::subtypes;

static YOUR_MACHINE: Filter =
    Filter::And(&[Filter::ARTIFACT, Filter::CREATURE, Filter::ControlledByYou]);

card!(
    index = index::ALOY_SAVIOR_OF_MERIDIAN,
    oracle_id = "f0554a8f-32de-4069-9f47-5e06ceb3f09d",
    scryfall_id = "90dee895-037c-45f9-ac4f-b2277da85459",
    color_identity = ColorSet::from_slice(&[Color::Blue, Color::Green]),
    commander = CommanderRule::Legendary,
    keywords = KeywordSet::VIGILANCE.union(KeywordSet::REACH),
    coverage = Coverage::Implemented,
    faces = &[face!(
        name = "Aloy, Savior of Meridian",
        mana_cost = mana!("{3}{G}{U}"),
        types = TypeSet::CREATURE,
        supertypes = SupertypeSet::LEGENDARY,
        subtypes = &[subtypes::creature::HUMAN, subtypes::creature::WARRIOR],
        power = Some(3),
        toughness = Some(5)
    )],
    abilities = &[triggered!(
        Trigger::AttackWithThese {
            n: 1,
            filter: &YOUR_MACHINE
        },
        &[Effect::DiscoverAmount {
            mana_value: Amount::GreatestPowerFound
        }]
    )],
);
