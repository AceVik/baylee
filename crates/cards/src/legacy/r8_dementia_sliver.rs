//! Dementia Sliver before the revision 9 correction. `COMPAT(rules_revision 9)`

use baylee_cards_dsl::prelude::*;
use baylee_core::generated::subtypes;

static GRANTED_ACTIVATED_1: AbilityDef = activated!(
    Cost::TAP,
    &[Effect::RevealRandomDiscardNamed {
        player: PlayerRel::Chosen,
        count: Amount::Fixed(1)
    }],
    target = Some(TargetSpec::AnyOpponent),
    condition = Some(Condition::YourTurn)
);

card!(
    index = index::DEMENTIA_SLIVER,
    oracle_id = "d09b57c5-255b-41a5-959b-90d0fdc9752c",
    scryfall_id = "955028d2-33df-4295-8ee3-572e5979b04c",
    color_identity = ColorSet::from_slice(&[Color::Black, Color::Blue]),
    coverage = Coverage::Generated,
    faces = &[face!(
        name = "Dementia Sliver",
        mana_cost = mana!("{3}{U}{B}"),
        types = TypeSet::CREATURE,
        subtypes = &[subtypes::creature::SLIVER],
        power = Some(3),
        toughness = Some(3),
    ),],
    abilities = &[static_ability!(
        Filter::HasSubtype(subtypes::creature::SLIVER),
        Modifier::GrantActivatedDefinition(&GRANTED_ACTIVATED_1)
    ),],
);
