//! Clone Legion as rules revision 2 holds it: the definition the reader wrote
//! before reader rules this file had not been regenerated through, until the
//! full run of 17.12.2026. Fixed in revision 3 (`COMPAT(rules_revision 3)`). A
//! verbatim copy of the definition from before the fix, so a record from before
//! it replays with the hashes it holds. Never edit.

use baylee_cards_dsl::prelude::*;

static COPY_EACH1: Filter =
    Filter::And(&[Filter::CREATURE, Filter::ControlledBy(PlayerRel::Chosen)]);

card!(
    index = index::CLONE_LEGION,
    oracle_id = "690bd111-5b32-4156-b650-9afad3d6ef3d",
    scryfall_id = "f5ebe939-fef3-4085-808c-41ff97e83a7e",
    color_identity = ColorSet::from_slice(&[Color::Blue]),
    coverage = Coverage::Generated,
    faces = &[face!(
        name = "Clone Legion",
        mana_cost = mana!("{7}{U}{U}"),
        types = TypeSet::SORCERY,
    ),],
    abilities = &[spell!(
        &[Effect::RepeatEachObject {
            zone: ZoneSel::Battlefield,
            filter: &COPY_EACH1,
            only_found: false,
            then: &[Effect::CreateTokenCopy {
                target: TargetSpec::EventObject,
                controller: PlayerRel::Chosen,
                amount: Amount::Fixed(1),
                mods: &[],
                tapped: false,
                attacking: false,
                haste_until_eot: false,
                cleanup: CopyCleanup::None
            }]
        }],
        targets = Some(TargetReq::one(TargetSpec::AnyPlayer))
    ),],
);
