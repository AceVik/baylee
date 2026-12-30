//! Jodah, the Unifier before the revision 9 correction. `COMPAT(rules_revision 9)`

use baylee_cards_dsl::prelude::*;
use baylee_core::generated::subtypes;

static COUNTED1: Filter = Filter::And(&[
    Filter::CREATURE,
    Filter::HasSupertype(SupertypeSet::LEGENDARY),
    Filter::ControlledByYou,
]);

static TRIGGER2: Filter = Filter::And(&[
    Filter::HasSupertype(SupertypeSet::LEGENDARY),
    Filter::And(&[Filter::CastFromHand, Filter::ControlledByYou]),
    Filter::ControlledByYou,
]);

static REVEAL_UNTIL3: Filter = Filter::And(&[
    Filter::NONLAND,
    Filter::HasSupertype(SupertypeSet::LEGENDARY),
    Filter::And(&[
        Filter::CmcAtMostAmount(&Amount::EventManaValue),
        Filter::Not(&Filter::CmcEqualsAmount(&Amount::EventManaValue)),
    ]),
]);

card!(
    index = index::JODAH_THE_UNIFIER,
    oracle_id = "490a8045-e160-4ccf-a05e-658ad2b7ac2d",
    scryfall_id = "e4b1aa1e-b4e3-4346-8937-76b312501c70",
    color_identity = ColorSet::from_slice(&[
        Color::Black,
        Color::Green,
        Color::Red,
        Color::Blue,
        Color::White
    ]),
    commander = CommanderRule::Legendary,
    coverage = Coverage::Generated,
    faces = &[face!(
        name = "Jodah, the Unifier",
        mana_cost = mana!("{W}{U}{B}{R}{G}"),
        types = TypeSet::CREATURE,
        supertypes = SupertypeSet::LEGENDARY,
        subtypes = &[subtypes::creature::HUMAN, subtypes::creature::WIZARD],
        power = Some(5),
        toughness = Some(5),
    ),],
    abilities = &[
        static_ability!(
            Filter::And(&[
                Filter::CREATURE,
                Filter::HasSupertype(SupertypeSet::LEGENDARY),
                Filter::ControlledByYou
            ]),
            Modifier::ModifyPTByCount(PtCount::YouControl(&COUNTED1))
        ),
        triggered!(
            Trigger::SpellCast(&TRIGGER2),
            &[Effect::RevealUntilThen {
                library: PlayerRel::You,
                filter: &REVEAL_UNTIL3,
                count: Amount::Fixed(1),
                max_revealed: None,
                exile_while_revealing: true,
                found: RevealUntilFound::Exile,
                rest: RevealUntilRest::BottomRandom,
                then: &[Effect::Play {
                    source: PlaySource::Subject(TargetSpec::EventObject),
                    filter: &Filter::Any,
                    controller: PlayerRel::You,
                    count: PlayCount::One,
                    cost: PlayCostMode::WithoutPayingManaCost,
                    cast_only: true,
                    copy: false,
                    exile_instead_of_graveyard: false,
                    optional: true
                }]
            }]
        ),
    ],
);
