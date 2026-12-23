//! Volo, Guide to Monsters — {2}{G}{U} — Legendary Creature — Human Wizard
//! Oracle: Whenever you cast a creature spell that doesn't share a creature type with a creature you control or a creature card in your graveyard, copy that spell. (A copy of a creature spell becomes a token.)
//! Set: AFR #238 — Adventures in the Forgotten Realms | Scryfall ID: c9ae01f9-7461-47b4-aa1e-93bd6ff1bf9e | Oracle ID: f105960e-6609-4192-afc0-e243013b7cc1
// IMPLEMENTED — written by hand from the Oracle text.

use baylee_cards_dsl::prelude::*;
use baylee_core::generated::subtypes;

static A_NEW_KIND: Filter = Filter::And(&[
    Filter::YOUR_CREATURE,
    Filter::Not(&Filter::Shares(
        Shared::CreatureType,
        SharedWith::AnotherPermanent(&Filter::YOUR_CREATURE),
    )),
    Filter::Not(&Filter::Shares(
        Shared::CreatureType,
        SharedWith::CardInYourGraveyard(&Filter::CREATURE),
    )),
]);

card!(
    index = index::VOLO_GUIDE_TO_MONSTERS,
    oracle_id = "f105960e-6609-4192-afc0-e243013b7cc1",
    scryfall_id = "c9ae01f9-7461-47b4-aa1e-93bd6ff1bf9e",
    color_identity = ColorSet::from_slice(&[Color::Blue, Color::Green]),
    commander = CommanderRule::Legendary,
    coverage = Coverage::Implemented,
    faces = &[face!(
        name = "Volo, Guide to Monsters",
        mana_cost = mana!("{2}{G}{U}"),
        types = TypeSet::CREATURE,
        supertypes = SupertypeSet::LEGENDARY,
        subtypes = &[subtypes::creature::HUMAN, subtypes::creature::WIZARD],
        power = Some(3),
        toughness = Some(2),
    ),],
    abilities = &[triggered!(
        Trigger::SpellCast(&A_NEW_KIND),
        &[Effect::CopyTargetSpell { mods: &[] }],
        targets = Some(TargetReq::one(TargetSpec::EventObject))
    ),],
);
