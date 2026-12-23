//! Dance of the Manse — {X}{W}{U} — Sorcery
//! Oracle: Return up to X target artifact and/or non-Aura enchantment cards each with mana value X or less from your graveyard to the battlefield. If X is 6 or more, those permanents are 4/4 creatures in addition to their other types.
//! Set: NEC #136 — Neon Dynasty Commander | Scryfall ID: 4b32891f-ea17-4543-92ea-54097996a3cb | Oracle ID: fdfac093-a5c0-47b4-9052-e0af517d83cf
// IMPLEMENTED — written by hand from the Oracle text.

use baylee_cards_dsl::prelude::*;
use baylee_core::generated::subtypes;

static DANCER: Filter = Filter::And(&[
    Filter::Or(&[
        Filter::ARTIFACT,
        Filter::And(&[
            Filter::ENCHANTMENT,
            Filter::Not(&Filter::HasSubtype(subtypes::enchantment::AURA)),
        ]),
    ]),
    Filter::CmcAtMostX,
]);

card!(
    index = index::DANCE_OF_THE_MANSE,
    oracle_id = "fdfac093-a5c0-47b4-9052-e0af517d83cf",
    scryfall_id = "4b32891f-ea17-4543-92ea-54097996a3cb",
    color_identity = ColorSet::from_slice(&[Color::Blue, Color::White]),
    coverage = Coverage::Implemented,
    faces = &[face!(
        name = "Dance of the Manse",
        mana_cost = mana!("{X}{W}{U}"),
        types = TypeSet::SORCERY,
    ),],
    abilities = &[spell!(
        &[Effect::IfCondition {
            condition: Condition::AmountAtLeast(Amount::X, 6),
            then: &[Effect::MoveAndModify {
                subject: MoveSubject::Target(TargetSpec::CardInGraveyard(&DANCER, PlayerRel::You)),
                expected_origin: Some(ZoneRef::Graveyard),
                blink: false,
                owner_control: false,
                tapped: false,
                face: None,
                counters: None,
                modifiers: &[Modifier::AddType(TypeSet::CREATURE), Modifier::SetPT(4, 4)],
                duration: Duration::Indefinitely,
                attach_source: false,
                when_source_leaves: None
            }],
            otherwise: &[Effect::MoveAndModify {
                subject: MoveSubject::Target(TargetSpec::CardInGraveyard(&DANCER, PlayerRel::You)),
                expected_origin: Some(ZoneRef::Graveyard),
                blink: false,
                owner_control: false,
                tapped: false,
                face: None,
                counters: None,
                modifiers: &[],
                duration: Duration::Indefinitely,
                attach_source: false,
                when_source_leaves: None
            }]
        }],
        targets = Some(TargetReq::up_to_x(TargetSpec::CardInGraveyard(
            &DANCER,
            PlayerRel::You
        )))
    ),],
);
