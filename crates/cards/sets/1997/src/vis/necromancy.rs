//! Necromancy — {2}{B} — Enchantment
//! Oracle: You may cast this spell as though it had flash. If you cast it any time a sorcery couldn't have been cast, the controller of the permanent it becomes sacrifices it at the beginning of the next cleanup step.
//! Oracle: When this enchantment enters, if it's on the battlefield, it becomes an Aura with "enchant creature put onto the battlefield with Necromancy." Put target creature card from a graveyard onto the battlefield under your control and attach this enchantment to it. When this enchantment leaves the battlefield, that creature's controller sacrifices it.
//! Set: MKC #131 — Murders at Karlov Manor Commander | Scryfall ID: 3dd34a1a-e76b-46ee-be8d-5f7f4a092648 | Oracle ID: 699b192c-f3f2-4ac5-9ca9-e35bcf08ad8a
// IMPLEMENTED — written by hand from the Oracle text.

use baylee_cards_dsl::prelude::*;

const GRAVEYARD_CREATURE: TargetSpec =
    TargetSpec::CardInGraveyard(&Filter::CREATURE, PlayerRel::EachPlayer);

card!(
    index = index::NECROMANCY,
    oracle_id = "699b192c-f3f2-4ac5-9ca9-e35bcf08ad8a",
    scryfall_id = "3dd34a1a-e76b-46ee-be8d-5f7f4a092648",
    color_identity = ColorSet::from_slice(&[Color::Black]),
    coverage = Coverage::Implemented,
    faces = &[face!(
        name = "Necromancy",
        mana_cost = mana!("{2}{B}"),
        types = TypeSet::ENCHANTMENT,
    ),],
    abilities = &[
        static_ability!(
            Filter::This,
            Modifier::GrantFlash {
                who: PlayerRel::You,
                filter: &Filter::This
            },
            zone = ZoneRef::NotBattlefield
        ),
        static_ability!(
            Filter::This,
            Modifier::Rule(StaticRule::SacrificedAfterFlash)
        ),
        // It becomes an Aura as the creature enters, enchanting that creature
        // and nothing else; without a creature it stays what it is.
        triggered!(
            Trigger::ETB,
            &[Effect::MoveAndModify {
                subject: MoveSubject::Target(GRAVEYARD_CREATURE),
                expected_origin: Some(ZoneRef::Graveyard),
                blink: false,
                owner_control: false,
                tapped: false,
                face: None,
                counters: None,
                modifiers: &[],
                duration: Duration::Indefinitely,
                attach_source: true,
                when_source_leaves: Some(SourceLeaveAction::Sacrifice)
            }],
            targets = Some(TargetReq::one(GRAVEYARD_CREATURE)),
            condition = Some(Condition::SourceMatches(&Filter::InZone(
                ZoneRef::Battlefield
            )))
        ),
    ],
);
