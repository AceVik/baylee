//! Hokori, Dust Drinker — {2}{W}{W} — Legendary Creature — Spirit
//! Oracle: Lands don't untap during their controllers' untap steps.
//! Oracle: At the beginning of each player's upkeep, that player untaps a land they control.
//! Set: BOK #7 — Betrayers of Kamigawa | Scryfall ID: 5a03f5d5-d5c3-4a7d-8d44-e60b498b4ed5 | Oracle ID: d2aaf485-8c74-4a27-b80b-f600c20d8b9c
// IMPLEMENTED — written by hand from the Oracle text.

use baylee_cards_dsl::prelude::*;
use baylee_core::generated::subtypes;

static A_LAND_OF_THEIRS: Filter = Filter::And(&[Filter::LAND, Filter::ControlledByActivePlayer]);

card!(
    index = index::HOKORI_DUST_DRINKER,
    oracle_id = "d2aaf485-8c74-4a27-b80b-f600c20d8b9c",
    scryfall_id = "5a03f5d5-d5c3-4a7d-8d44-e60b498b4ed5",
    color_identity = ColorSet::from_slice(&[Color::White]),
    commander = CommanderRule::Legendary,
    coverage = Coverage::Implemented,
    faces = &[face!(
        name = "Hokori, Dust Drinker",
        mana_cost = mana!("{2}{W}{W}"),
        types = TypeSet::CREATURE,
        supertypes = SupertypeSet::LEGENDARY,
        subtypes = &[subtypes::creature::SPIRIT],
        power = Some(2),
        toughness = Some(2),
    ),],
    abilities = &[
        static_ability!(Filter::LAND, Modifier::DoesNotUntap),
        triggered!(
            Trigger::StepBegin {
                step: StepKind::Upkeep,
                whose: PlayerRel::EachPlayer
            },
            &[Effect::CaptureAffected {
                first: &[Effect::ChooseCardEx {
                    chooser: PlayerRel::ActivePlayer,
                    zone: ChooseZone::Battlefield,
                    filter: &A_LAND_OF_THEIRS,
                    min: 1,
                    max: Amount::Fixed(1),
                    reveal_chosen: false,
                    movement: ChooseMove::None,
                    not_chosen_movement: ChooseMove::None,
                    then: &[],
                    for_unchosen: &[]
                }],
                then: &[Effect::UntapAll {
                    filter: &Filter::IsRemembered
                }]
            }]
        ),
    ],
);
