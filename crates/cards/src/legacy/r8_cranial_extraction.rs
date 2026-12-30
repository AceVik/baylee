//! Cranial Extraction before the revision 9 correction. `COMPAT(rules_revision 9)`

use baylee_cards_dsl::prelude::*;
use baylee_core::generated::subtypes;

card!(
    index = index::CRANIAL_EXTRACTION,
    oracle_id = "33528049-6ef7-4ace-89e1-b83993492193",
    scryfall_id = "a8cad7a3-777e-4c84-b404-5f504844ab3b",
    color_identity = ColorSet::from_slice(&[Color::Black]),
    coverage = Coverage::Generated,
    faces = &[face!(
        name = "Cranial Extraction",
        mana_cost = mana!("{3}{B}"),
        types = TypeSet::SORCERY,
        subtypes = &[subtypes::spell::ARCANE],
    ),],
    abilities = &[spell!(
        &[
            Effect::ChooseCardName {
                player: PlayerRel::You,
                types: TypeSet::EMPTY,
                excluded_types: TypeSet::LAND,
                excluded_supertypes: SupertypeSet::EMPTY,
                remember: false
            },
            Effect::LookAtChosenHand,
            Effect::ChooseCardEx {
                chooser: PlayerRel::You,
                zone: ChooseZone::Graveyard(PlayerRel::Chosen),
                filter: &Filter::NamedBySource,
                min: 0,
                max: Amount::Fixed(0),
                reveal_chosen: false,
                movement: ChooseMove::None,
                not_chosen_movement: ChooseMove::Exile,
                then: &[],
                for_unchosen: &[]
            },
            Effect::ChooseCardEx {
                chooser: PlayerRel::You,
                zone: ChooseZone::Hand(PlayerRel::Chosen),
                filter: &Filter::NamedBySource,
                min: 0,
                max: Amount::Fixed(0),
                reveal_chosen: false,
                movement: ChooseMove::None,
                not_chosen_movement: ChooseMove::Exile,
                then: &[],
                for_unchosen: &[]
            },
            Effect::SearchLibraryOf {
                library: PlayerRel::Chosen,
                owner_searches: false,
                filter: &Filter::NamedBySource,
                mana_value: None,
                finds: &[Find::EXILE.any_number()],
                optional: true
            }
        ],
        targets = Some(TargetReq::one(TargetSpec::AnyPlayer))
    ),],
);
