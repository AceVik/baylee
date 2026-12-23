//! Drach'Nyen — {4}{B}{R} — Legendary Artifact — Equipment
//! Oracle: Echo of the First Murder — When Drach'Nyen enters, exile up to one target creature.
//! Oracle: Daemon Sword — Equipped creature has menace and gets +X/+0, where X is the exiled card's power.
//! Oracle: Equip {2} ({2}: Attach to target creature you control. Equip only as a sorcery.)
//! Set: 40K #117 — Warhammer 40,000 Commander | Scryfall ID: 41de390d-5c16-4e83-9c09-4e55fcb8c8e8 | Oracle ID: aaf4a72b-9606-4d8c-a286-fbce4aa08f97
// IMPLEMENTED — written by hand from the Oracle text.

use baylee_cards_dsl::prelude::*;
use baylee_core::generated::subtypes;

card!(
    index = index::DRACH_NYEN,
    oracle_id = "aaf4a72b-9606-4d8c-a286-fbce4aa08f97",
    scryfall_id = "41de390d-5c16-4e83-9c09-4e55fcb8c8e8",
    color_identity = ColorSet::from_slice(&[Color::Black, Color::Red]),
    coverage = Coverage::Implemented,
    faces = &[face!(
        name = "Drach'Nyen",
        mana_cost = mana!("{4}{B}{R}"),
        types = TypeSet::ARTIFACT,
        supertypes = SupertypeSet::LEGENDARY,
        subtypes = &[subtypes::artifact::EQUIPMENT],
    ),],
    abilities = &[
        triggered!(
            Trigger::ETB,
            &[Effect::ExileTargetsWithSource],
            targets = Some(TargetReq::up_to(TargetSpec::Object(&Filter::CREATURE), 1))
        ),
        static_ability!(
            Filter::And(&[Filter::CREATURE, Filter::AttachedToBySource]),
            Modifier::AddKeyword(KeywordSet::MENACE)
        ),
        static_ability!(
            Filter::And(&[Filter::CREATURE, Filter::AttachedToBySource]),
            Modifier::ModifyPTByAmount {
                power: Amount::OfCardsInZone {
                    what: CardsNumber::TotalPower,
                    zone: ZoneSel::LinkedExile,
                    filter: &Filter::Any,
                },
                toughness: Amount::Fixed(0),
            }
        ),
        equip!(cost!("{2}")),
    ],
);
