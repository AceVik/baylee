//! Nemata, Primeval Warden before the revision 9 correction. `COMPAT(rules_revision 9)`

use crate::generated_tokens;
use baylee_cards_dsl::prelude::*;
use baylee_core::generated::subtypes;

static COST1: Filter = Filter::And(&[
    Filter::HasSubtype(subtypes::creature::SAPROLING),
    Filter::ControlledByYou,
]);

card!(
    index = index::NEMATA_PRIMEVAL_WARDEN,
    oracle_id = "f72558f5-ac5c-4efa-b01b-439bc0bbf18d",
    scryfall_id = "adcd556d-351f-4faf-9456-0e47def69a69",
    color_identity = ColorSet::from_slice(&[Color::Black, Color::Green]),
    commander = CommanderRule::Legendary,
    keywords = KeywordSet::REACH,
    coverage = Coverage::Generated,
    faces = &[face!(
        name = "Nemata, Primeval Warden",
        mana_cost = mana!("{2}{B}{G}"),
        types = TypeSet::CREATURE,
        supertypes = SupertypeSet::LEGENDARY,
        subtypes = &[subtypes::creature::TREEFOLK],
        power = Some(3),
        toughness = Some(4),
    ),],
    abilities = &[
        AbilityDef::Replacement(ReplacementRule::ExileInsteadOfGraveyardWithRider {
            filter: &Filter::CREATURE,
            origin: Some(ZoneRef::Battlefield),
            owner: None,
            controller_lki: Some(PlayerRel::EachOpponent),
            damaged_by: DamagedByScope::Any,
            link_to_source: false,
            rider: GraveyardExileRider::CreateToken {
                token: &generated_tokens::SAPROLING_1_1_GREEN,
                count: 1
            }
        }),
        activated!(
            cost!("{G}", Sacrifice(&COST1)),
            &[Effect::PumpFilter {
                filter: &Filter::This,
                controlled_by: None,
                power: Amount::Fixed(2),
                toughness: Amount::Fixed(2),
                keywords: KeywordSet::EMPTY,
                duration: Duration::UntilEndOfTurn
            }]
        ),
        activated!(
            cost!("{1}{B}", Sacrifice(&COST1), Sacrifice(&COST1)),
            &[Effect::draw(1)]
        ),
    ],
);
