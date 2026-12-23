//! Vengeful Pharaoh — {2}{B}{B}{B} — Creature — Zombie
//! Oracle: Deathtouch (Any amount of damage this deals to a creature is enough to destroy it.)
//! Oracle: Whenever combat damage is dealt to you or a planeswalker you control, if this card is in your graveyard, destroy target attacking creature, then put this card on top of your library.
//! Set: M12 #116 — Magic 2012 | Scryfall ID: 12e0ca97-bc57-4084-86b4-e2e06152cb1c | Oracle ID: 7e465cfe-d2ee-4420-87f4-945728f58f87
// IMPLEMENTED — written by hand from the Oracle text.

use baylee_cards_dsl::prelude::*;
use baylee_core::generated::subtypes;

static YOUR_PLANESWALKER: Filter = Filter::And(&[Filter::PLANESWALKER, Filter::ControlledByYou]);

card!(
    index = index::VENGEFUL_PHARAOH,
    oracle_id = "7e465cfe-d2ee-4420-87f4-945728f58f87",
    scryfall_id = "12e0ca97-bc57-4084-86b4-e2e06152cb1c",
    color_identity = ColorSet::from_slice(&[Color::Black]),
    keywords = KeywordSet::DEATHTOUCH,
    coverage = Coverage::Implemented,
    faces = &[face!(
        name = "Vengeful Pharaoh",
        mana_cost = mana!("{2}{B}{B}{B}"),
        types = TypeSet::CREATURE,
        subtypes = &[subtypes::creature::ZOMBIE],
        power = Some(5),
        toughness = Some(4),
    ),],
    abilities = &[triggered!(
        Trigger::DamageAtOnce {
            source: &Filter::Any,
            to: DealtTo::PlayerOrPermanent(PlayerRel::You, &YOUR_PLANESWALKER),
            combat: Some(true),
            once: OncePer::Recipient
        },
        &[
            Effect::destroy(TargetSpec::Object(&Filter::ATTACKING_CREATURE)),
            Effect::PutSourceOnTopOfLibrary,
        ],
        zone = TriggerZone::Graveyard,
        condition = Some(Condition::SourceInZone(ZoneRef::Graveyard)),
        targets = Some(TargetReq::one(TargetSpec::Object(
            &Filter::ATTACKING_CREATURE
        )))
    )],
);
