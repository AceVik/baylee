//! Photon, Lady of Light as rules revision 8 holds it: The permanent returned
//! under the ability controller's control. Fixed in revision 9
//! (`COMPAT(rules_revision 9)`). A verbatim copy of the definition from before
//! the fix, so a record from before it replays with the hashes it holds. Never
//! edit.

use baylee_cards_dsl::prelude::*;
use baylee_core::generated::subtypes;

static TARGET1: Filter = Filter::And(&[Filter::CREATURE, Filter::Another, Filter::ControlledByYou]);

card!(
    index = index::PHOTON_LADY_OF_LIGHT,
    oracle_id = "2d0aa801-1227-4226-8c27-3bdd441857aa",
    scryfall_id = "fa755966-0b96-4747-ba1f-26182d265335",
    color_identity = ColorSet::from_slice(&[Color::White]),
    commander = CommanderRule::Legendary,
    keywords = KeywordSet::FLYING,
    coverage = Coverage::Generated,
    faces = &[face!(
        name = "Photon, Lady of Light",
        mana_cost = mana!("{3}{W}"),
        types = TypeSet::CREATURE,
        supertypes = SupertypeSet::LEGENDARY,
        subtypes = &[subtypes::creature::HUMAN, subtypes::creature::HERO],
        power = Some(3),
        toughness = Some(3),
    ),],
    abilities = &[triggered!(
        Trigger::Attacks(&Filter::This),
        &[Effect::Blink {
            target: TargetSpec::Object(&TARGET1),
            owner_control: false
        }],
        targets = Some(TargetReq::up_to_one(TargetSpec::Object(&TARGET1)))
    ),],
);
