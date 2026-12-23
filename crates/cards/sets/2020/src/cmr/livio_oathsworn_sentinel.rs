//! Livio, Oathsworn Sentinel — {1}{W} — Legendary Creature — Human Knight
//! Oracle: {1}{W}: Choose another target creature. Its controller may exile it with an aegis counter on it.
//! Oracle: {2}{W}, {T}: Return all exiled cards with aegis counters on them to the battlefield under their owners' control.
//! Oracle: Partner (You can have two commanders if both have partner.)
//! Set: CMR #31 — Commander Legends | Scryfall ID: 02bce846-8049-4d5c-b0ad-8abd484e5a27 | Oracle ID: 53c6f2cf-ed3e-4c0c-ad42-56a6ce1622b6
// IMPLEMENTED — written by hand from the Oracle text.

use baylee_cards_dsl::prelude::*;
use baylee_core::generated::subtypes;

card!(
    index = index::LIVIO_OATHSWORN_SENTINEL,
    oracle_id = "53c6f2cf-ed3e-4c0c-ad42-56a6ce1622b6",
    scryfall_id = "02bce846-8049-4d5c-b0ad-8abd484e5a27",
    color_identity = ColorSet::from_slice(&[Color::White]),
    commander = CommanderRule::Legendary,
    keywords = KeywordSet::PARTNER,
    coverage = Coverage::Implemented,
    faces = &[face!(
        name = "Livio, Oathsworn Sentinel",
        mana_cost = mana!("{1}{W}"),
        types = TypeSet::CREATURE,
        supertypes = SupertypeSet::LEGENDARY,
        subtypes = &[subtypes::creature::HUMAN, subtypes::creature::KNIGHT],
        power = Some(2),
        toughness = Some(2),
    ),],
    abilities = &[
        activated!(
            cost!("{1}{W}"),
            &[Effect::MayDoFor {
                player: PlayerRel::ControllerOfTarget,
                effects: &[Effect::ExileTargetsWithCounters {
                    target: TargetSpec::Object(&Filter::ANOTHER_CREATURE),
                    kind: counters::AEGIS,
                    n: 1
                }]
            }],
            target = Some(TargetSpec::Object(&Filter::ANOTHER_CREATURE))
        ),
        activated!(
            cost!("{2}{W}", TapSelf),
            &[Effect::MoveAndModify {
                subject: MoveSubject::AllInZone {
                    zone: ZoneSel::ExileAll,
                    filter: &Filter::HasCounter(counters::AEGIS)
                },
                expected_origin: Some(ZoneRef::Exile),
                blink: false,
                owner_control: true,
                tapped: false,
                face: None,
                counters: None,
                modifiers: &[],
                duration: Duration::Indefinitely,
                attach_source: false,
                when_source_leaves: None
            }]
        ),
    ],
);
