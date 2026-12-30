//! Commander Mustard before the revision 9 correction. `COMPAT(rules_revision 9)`

use baylee_cards_dsl::prelude::*;
use baylee_core::generated::subtypes;

static ANIMATE_ALL1: Filter = Filter::And(&[
    Filter::HasSubtype(subtypes::creature::SOLDIER),
    Filter::ControlledByYou,
]);

static GRANTED_TRIGGER_2: AbilityDef = triggered!(
    Trigger::Attacks(&Filter::This),
    &[Effect::LoseLife {
        amount: Amount::Fixed(1),
        target: PlayerRel::DefendingPlayer
    }]
);

card!(
    index = index::COMMANDER_MUSTARD,
    oracle_id = "3fdbe867-63cd-42c5-9843-46b0992b9628",
    scryfall_id = "c1fa8c23-5501-476f-9614-162d7bd95b23",
    color_identity = ColorSet::from_slice(&[Color::Red, Color::White]),
    commander = CommanderRule::Legendary,
    keywords = KeywordSet::VIGILANCE,
    coverage = Coverage::Generated,
    faces = &[face!(
        name = "Commander Mustard",
        mana_cost = mana!("{3}{R}{W}"),
        types = TypeSet::CREATURE,
        supertypes = SupertypeSet::LEGENDARY,
        subtypes = &[subtypes::creature::HUMAN, subtypes::creature::SOLDIER],
        power = Some(5),
        toughness = Some(5),
    ),],
    abilities = &[
        static_ability!(
            Filter::And(&[
                Filter::HasSubtype(subtypes::creature::SOLDIER),
                Filter::Another,
                Filter::ControlledByYou
            ]),
            Modifier::AddKeyword(
                KeywordSet::VIGILANCE
                    .union(KeywordSet::TRAMPLE)
                    .union(KeywordSet::HASTE)
            )
        ),
        activated!(
            cost!("{2}{R}{W}"),
            &[Effect::continuous(
                &ANIMATE_ALL1,
                Modifier::GrantTriggeredDefinition(&GRANTED_TRIGGER_2),
                Duration::UntilEndOfTurn
            )]
        ),
    ],
);
