//! Necromantic Selection — {4}{B}{B}{B} — Sorcery
//! Oracle: Destroy all creatures, then return a creature card put into a graveyard this way to the battlefield under your control. It's a black Zombie in addition to its other colors and types. Exile Necromantic Selection.
//! Set: TDC #189 — Tarkir: Dragonstorm Commander | Scryfall ID: 2002d779-9ea2-432b-8c15-d61995b8adda | Oracle ID: b48a149c-aead-43b2-a99e-c964d6d28aa0
// IMPLEMENTED — written by hand from the Oracle text.

use baylee_cards_dsl::prelude::*;
use baylee_core::generated::subtypes;

static FALLEN: Filter = Filter::And(&[
    Filter::NONTOKEN_CREATURE,
    Filter::InZone(ZoneRef::Graveyard),
]);

card!(
    index = index::NECROMANTIC_SELECTION,
    oracle_id = "b48a149c-aead-43b2-a99e-c964d6d28aa0",
    scryfall_id = "2002d779-9ea2-432b-8c15-d61995b8adda",
    color_identity = ColorSet::from_slice(&[Color::Black]),
    coverage = Coverage::Implemented,
    faces = &[face!(
        name = "Necromantic Selection",
        mana_cost = mana!("{4}{B}{B}{B}"),
        types = TypeSet::SORCERY,
    ),],
    abilities = &[spell!(&[
        Effect::CaptureAffected {
            first: &[Effect::DestroyAll {
                filter: &Filter::CREATURE,
                no_regen: false
            }],
            then: &[Effect::ChooseCardEx {
                chooser: PlayerRel::You,
                zone: ChooseZone::Remembered,
                filter: &FALLEN,
                min: 1,
                max: Amount::Fixed(1),
                reveal_chosen: false,
                movement: ChooseMove::None,
                not_chosen_movement: ChooseMove::None,
                then: &[Effect::MoveAndModify {
                    subject: MoveSubject::Target(TargetSpec::EventObject),
                    expected_origin: Some(ZoneRef::Graveyard),
                    blink: false,
                    owner_control: false,
                    tapped: false,
                    face: None,
                    counters: None,
                    modifiers: &[
                        Modifier::AddColor(ColorSet::from_slice(&[Color::Black])),
                        Modifier::AddSubtype(subtypes::creature::ZOMBIE)
                    ],
                    duration: Duration::Indefinitely,
                    attach_source: false,
                    when_source_leaves: None
                }],
                for_unchosen: &[]
            }]
        },
        Effect::ExileSource
    ]),],
);
