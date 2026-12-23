//! Storm the Citadel — {4}{G} — Sorcery
//! Oracle: Until end of turn, creatures you control get +2/+2 and gain "Whenever this creature deals combat damage to a player or planeswalker, destroy target artifact or enchantment defending player controls."
//! Set: WAR #178 — War of the Spark | Scryfall ID: 04b3b12e-bef7-409e-86b3-9e90640e598c | Oracle ID: bd4810a4-8f86-4d1c-82f1-cbcd7e9479d6
// IMPLEMENTED — written by hand from the Oracle text.

use baylee_cards_dsl::prelude::*;

static STORMS: AbilityDef = triggered!(
    Trigger::DealsCombatDamageToPlayerOrPlaneswalker(&Filter::This),
    &[Effect::destroy(TargetSpec::ObjectOfEventPlayer(
        &Filter::ARTIFACT_OR_ENCHANTMENT
    ))],
    targets = Some(TargetReq::one(TargetSpec::ObjectOfEventPlayer(
        &Filter::ARTIFACT_OR_ENCHANTMENT
    )))
);

card!(
    index = index::STORM_THE_CITADEL,
    oracle_id = "bd4810a4-8f86-4d1c-82f1-cbcd7e9479d6",
    scryfall_id = "04b3b12e-bef7-409e-86b3-9e90640e598c",
    color_identity = ColorSet::from_slice(&[Color::Green]),
    coverage = Coverage::Implemented,
    faces = &[face!(
        name = "Storm the Citadel",
        mana_cost = mana!("{4}{G}"),
        types = TypeSet::SORCERY,
    ),],
    abilities = &[spell!(&[
        Effect::PumpFilter {
            filter: &Filter::YOUR_CREATURE,
            controlled_by: None,
            power: Amount::Fixed(2),
            toughness: Amount::Fixed(2),
            keywords: KeywordSet::EMPTY,
            duration: Duration::UntilEndOfTurn
        },
        Effect::ModifyFilter {
            filter: &Filter::YOUR_CREATURE,
            controlled_by: None,
            modifier: Modifier::GrantTriggeredDefinition(&STORMS),
            duration: Duration::UntilEndOfTurn
        },
    ])],
);
