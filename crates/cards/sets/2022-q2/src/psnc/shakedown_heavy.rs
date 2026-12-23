//! Shakedown Heavy — {2}{B} — Creature — Ogre Warrior
//! Oracle: Menace
//! Oracle: Whenever this creature attacks, defending player may have you draw a card. If they do, untap this creature and remove it from combat.
//! Set: SNC #95 — Streets of New Capenna | Scryfall ID: ce418184-a672-46bc-a17d-c559614defb5 | Oracle ID: 77b24f10-93af-44b9-af78-3a2f5ab32251
// IMPLEMENTED — written by hand from the Oracle text.

use baylee_cards_dsl::prelude::*;
use baylee_core::generated::subtypes;

card!(
    index = index::SHAKEDOWN_HEAVY,
    oracle_id = "77b24f10-93af-44b9-af78-3a2f5ab32251",
    scryfall_id = "ce418184-a672-46bc-a17d-c559614defb5",
    color_identity = ColorSet::from_slice(&[Color::Black]),
    keywords = KeywordSet::MENACE,
    coverage = Coverage::Implemented,
    faces = &[face!(
        name = "Shakedown Heavy",
        mana_cost = mana!("{2}{B}"),
        types = TypeSet::CREATURE,
        subtypes = &[subtypes::creature::OGRE, subtypes::creature::WARRIOR],
        power = Some(6),
        toughness = Some(4),
    ),],
    abilities = &[triggered!(
        Trigger::Attacks(&Filter::This),
        &[Effect::MayDoFor {
            player: PlayerRel::DefendingPlayer,
            effects: &[
                Effect::draw(1),
                Effect::UntapSelf,
                Effect::RemoveEventObjectFromCombat { unblock: false }
            ]
        }]
    ),],
);
