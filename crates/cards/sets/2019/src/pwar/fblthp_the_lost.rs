//! Fblthp, the Lost — {1}{U} — Legendary Creature — Homunculus
//! Oracle: When Fblthp enters, draw a card. If it entered from your library or was cast from your library, draw two cards instead.
//! Oracle: When Fblthp becomes the target of a spell, shuffle Fblthp into its owner's library.
//! Set: RVR #44 — Ravnica Remastered | Scryfall ID: 79b2c547-0d9e-4fd7-a399-347ad908c70b | Oracle ID: ba5a7ac0-b625-42e9-af05-2680a01a95ed
// IMPLEMENTED — written by hand from the Oracle text.

use baylee_cards_dsl::prelude::*;
use baylee_core::generated::subtypes;

static FROM_LIBRARY: Filter = Filter::EnteredCurrentZoneThisTurn(Some(ZoneRef::Library));

/// "If it entered from your library or was cast from your library."
static YOUR_LIBRARY: Condition = Condition::All(&[
    Condition::SourceMatches(&Filter::OwnedByYou),
    Condition::Any(&[
        Condition::SourceMatches(&FROM_LIBRARY),
        Condition::SourceCastFromZone(ZoneRef::Library),
    ]),
]);

card!(
    index = index::FBLTHP_THE_LOST,
    oracle_id = "ba5a7ac0-b625-42e9-af05-2680a01a95ed",
    scryfall_id = "79b2c547-0d9e-4fd7-a399-347ad908c70b",
    color_identity = ColorSet::from_slice(&[Color::Blue]),
    commander = CommanderRule::Legendary,
    coverage = Coverage::Implemented,
    faces = &[face!(
        name = "Fblthp, the Lost",
        mana_cost = mana!("{1}{U}"),
        types = TypeSet::CREATURE,
        supertypes = SupertypeSet::LEGENDARY,
        subtypes = &[subtypes::creature::HOMUNCULUS],
        power = Some(1),
        toughness = Some(1),
    ),],
    abilities = &[
        // One sentence with "instead": exactly one of the two ever triggers, by where
        // he came from as he entered.
        triggered!(
            Trigger::ETB,
            &[Effect::draw(1)],
            condition = Some(Condition::TriggerOnly(&Condition::Not(&YOUR_LIBRARY)))
        ),
        triggered!(
            Trigger::ETB,
            &[Effect::draw(2)],
            condition = Some(Condition::TriggerOnly(&YOUR_LIBRARY))
        ),
        triggered!(
            Trigger::BecomesTargetEx {
                target: Some(&Filter::This),
                you: false,
                any_player: false,
                source: TargetSourceKind::Spell,
                source_controller: None,
                first_time_each_turn: false
            },
            &[
                Effect::PutSourceOnTopOfLibrary,
                Effect::ShuffleLibrary {
                    who: PlayerRel::OwnerOfSource
                }
            ]
        ),
    ],
);
