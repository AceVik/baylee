//! Memoricide before the revision 9 correction. `COMPAT(rules_revision 9)`

use baylee_cards_dsl::prelude::*;

card!(
    index = index::MEMORICIDE,
    oracle_id = "deeb942b-cf50-43f7-90a9-bdce4e42123a",
    scryfall_id = "acc5b944-a9fe-4a64-bf11-51817a26f22b",
    color_identity = ColorSet::from_slice(&[Color::Black]),
    coverage = Coverage::Generated,
    faces = &[face!(
        name = "Memoricide",
        mana_cost = mana!("{3}{B}"),
        types = TypeSet::SORCERY,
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
