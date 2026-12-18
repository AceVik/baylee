//! Hargilde, Kindly Runechanter as rules revision 2 holds it: the definition
//! the reader wrote before reader rules this file had not been regenerated
//! through, until the full run of 17.12.2026. Fixed in revision 3
//! (`COMPAT(rules_revision 3)`). A verbatim copy of the definition from before
//! the fix, so a record from before it replays with the hashes it holds. Never
//! edit.

use baylee_cards_dsl::prelude::*;
use baylee_core::generated::subtypes;

card!(
    index = index::HARGILDE_KINDLY_RUNECHANTER,
    oracle_id = "747009e7-da07-48c7-b838-687f19b884ea",
    scryfall_id = "59e1fa94-056a-4570-97b3-17e964077965",
    color_identity = ColorSet::from_slice(&[Color::Blue, Color::White]),
    commander = CommanderRule::Legendary,
    partner = PartnerKind::FriendsForever,
    coverage = Coverage::Generated,
    faces = &[face!(
        name = "Hargilde, Kindly Runechanter",
        mana_cost = mana!("{2}{W}{U}"),
        types = TypeSet::CREATURE,
        supertypes = SupertypeSet::LEGENDARY,
        subtypes = &[subtypes::creature::HUMAN],
        power = Some(2),
        toughness = Some(3),
    ),],
    abilities = &[mana_ability!(&[Effect::mana(ManaColor::Colorless, 2)
        .restricted_for(
            &Filter::ARTIFACT,
            SpendRider::None,
            ManaUse::SpellsOrAbilities
        )]),],
);
