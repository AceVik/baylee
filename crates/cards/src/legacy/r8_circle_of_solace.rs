//! Circle of Solace before the revision 9 correction. `COMPAT(rules_revision 9)`

use baylee_cards_dsl::prelude::*;

static SOURCE1: Filter = Filter::And(&[
    Filter::InZone(ZoneRef::Battlefield),
    Filter::MatchesChosenTypeOfSource,
]);

card!(
    index = index::CIRCLE_OF_SOLACE,
    oracle_id = "14ebedd1-7a2d-413b-9b76-8610511292a4",
    scryfall_id = "07f567dc-8a60-40e1-b947-199872d8df08",
    color_identity = ColorSet::from_slice(&[Color::White]),
    coverage = Coverage::Implemented,
    faces = &[face!(
        name = "Circle of Solace",
        mana_cost = mana!("{3}{W}"),
        types = TypeSet::ENCHANTMENT,
        enter_modifiers = &[EnterModifier::ChooseSubtype],
    ),],
    abilities = &[activated!(
        cost!("{1}{W}"),
        &[Effect::PreventNextFromMatchingSources {
            target: Some(TargetSpec::Player(PlayerRel::You)),
            sources: &SOURCE1,
            combat_only: false
        }]
    ),],
);
