//! Genestealer Patriarch as rules revision 5 holds it: the token
//! copies the card in the graveyard and not the creature as it died. Fixed in
//! revision 6 (`COMPAT(rules_revision 6)`). A verbatim copy of the definition
//! from before the fix, so a record from before it replays with the hashes it
//! holds. Never edit.

use baylee_cards_dsl::prelude::*;
use baylee_core::generated::subtypes;

static TARGET1: Filter = Filter::And(&[Filter::CREATURE, Filter::ControlledByDefendingPlayer]);

static TRIGGER2: Filter = Filter::And(&[
    Filter::CREATURE,
    Filter::CountersAtLeast(counters::INFECTION, 1),
]);

card!(
    index = index::GENESTEALER_PATRIARCH,
    oracle_id = "785ef850-4cd7-4e7d-88f2-7b6368c91a9c",
    scryfall_id = "a0df01d1-6131-4ef7-abea-ba084f3b0954",
    color_identity = ColorSet::from_slice(&[Color::Blue]),
    coverage = Coverage::Generated,
    faces = &[face!(
        name = "Genestealer Patriarch",
        mana_cost = mana!("{4}{U}"),
        types = TypeSet::CREATURE,
        subtypes = &[subtypes::creature::TYRANID],
        power = Some(4),
        toughness = Some(4),
    ),],
    abilities = &[
        triggered!(
            Trigger::Attacks(&Filter::This),
            &[Effect::AddCounter {
                kind: counters::INFECTION,
                amount: Amount::Fixed(1)
            }],
            targets = Some(TargetReq::one(TargetSpec::Object(&TARGET1)))
        ),
        triggered!(
            Trigger::Dies(&TRIGGER2),
            &[Effect::CreateTokenCopy {
                target: TargetSpec::EventObject,
                controller: PlayerRel::You,
                amount: Amount::Fixed(1),
                mods: &[CopyMod::AddSubtype(subtypes::creature::TYRANID)],
                tapped: false,
                attacking: false,
                haste_until_eot: false,
                cleanup: CopyCleanup::None
            }]
        ),
    ],
);
