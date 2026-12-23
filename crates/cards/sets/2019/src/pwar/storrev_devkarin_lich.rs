//! Storrev, Devkarin Lich — {1}{B}{B}{G} — Legendary Creature — Zombie Elf Wizard
//! Oracle: Trample
//! Oracle: Whenever Storrev deals combat damage to a player or planeswalker, return to your hand target creature or planeswalker card in your graveyard that wasn't put there this combat.
//! Set: WAR #219 — War of the Spark | Scryfall ID: 59c906bd-f443-4f4b-b40b-9218e71f1196 | Oracle ID: 159098f1-172f-408e-a962-86763a29a8e1
// IMPLEMENTED — written by hand from the Oracle text.

use baylee_cards_dsl::prelude::*;
use baylee_core::generated::subtypes;

/// "Target creature or planeswalker card in your graveyard that wasn't put
/// there this combat."
static AN_OLDER_ONE: Filter = Filter::And(&[
    Filter::Or(&[Filter::CREATURE, Filter::HasType(TypeSet::PLANESWALKER)]),
    Filter::Not(&Filter::Did(Deed::Arrived(None), Since::ThisCombat)),
]);

card!(
    index = index::STORREV_DEVKARIN_LICH,
    oracle_id = "159098f1-172f-408e-a962-86763a29a8e1",
    scryfall_id = "59c906bd-f443-4f4b-b40b-9218e71f1196",
    color_identity = ColorSet::from_slice(&[Color::Black, Color::Green]),
    commander = CommanderRule::Legendary,
    coverage = Coverage::Implemented,
    keywords = KeywordSet::TRAMPLE,
    faces = &[face!(
        name = "Storrev, Devkarin Lich",
        mana_cost = mana!("{1}{B}{B}{G}"),
        types = TypeSet::CREATURE,
        supertypes = SupertypeSet::LEGENDARY,
        subtypes = &[
            subtypes::creature::ZOMBIE,
            subtypes::creature::ELF,
            subtypes::creature::WIZARD
        ],
        power = Some(5),
        toughness = Some(4),
    ),],
    abilities = &[triggered!(
        Trigger::DealsCombatDamageToPlayerOrPlaneswalker(&Filter::This),
        &[Effect::GraveyardToHand {
            target: TargetSpec::CardInGraveyard(&AN_OLDER_ONE, PlayerRel::You)
        }],
        targets = Some(TargetReq::one(TargetSpec::CardInGraveyard(
            &AN_OLDER_ONE,
            PlayerRel::You
        )))
    ),],
);
