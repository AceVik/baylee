//! Mantle of the Ancients — {3}{W}{W} — Enchantment — Aura
//! Oracle: Enchant creature you control
//! Oracle: When this Aura enters, return any number of target Aura and/or Equipment cards from your graveyard to the battlefield attached to enchanted creature.
//! Oracle: Enchanted creature gets +1/+1 for each Aura and Equipment attached to it.
//! Set: AFC #8 — Forgotten Realms Commander | Scryfall ID: 867124fc-c8e4-4e0e-be41-b74a6bb34e86 | Oracle ID: 7424560f-557f-4bc9-a3e7-eb890c73aaa3
// IMPLEMENTED — written by hand from the Oracle text.

use baylee_cards_dsl::prelude::*;
use baylee_core::generated::subtypes;

static AURA_OR_EQUIPMENT: Filter = Filter::Or(&[
    Filter::HasSubtype(subtypes::enchantment::AURA),
    Filter::HasSubtype(subtypes::artifact::EQUIPMENT),
]);
static ENCHANTED: Filter = Filter::And(&[Filter::CREATURE, Filter::AttachedToBySource]);
static ON_IT: Filter = Filter::And(&[
    AURA_OR_EQUIPMENT,
    Filter::AttachedTo(&Filter::AttachedToBySource),
]);
static RETURNING: TargetSpec = TargetSpec::CardInGraveyard(&AURA_OR_EQUIPMENT, PlayerRel::You);

card!(
    index = index::MANTLE_OF_THE_ANCIENTS,
    oracle_id = "7424560f-557f-4bc9-a3e7-eb890c73aaa3",
    scryfall_id = "867124fc-c8e4-4e0e-be41-b74a6bb34e86",
    color_identity = ColorSet::from_slice(&[Color::White]),
    coverage = Coverage::Implemented,
    faces = &[face!(
        name = "Mantle of the Ancients",
        mana_cost = mana!("{3}{W}{W}"),
        types = TypeSet::ENCHANTMENT,
        subtypes = &[subtypes::enchantment::AURA],
    ),],
    abilities = &[
        spell!(
            &[Effect::AttachSelf {
                target: TargetSpec::Object(&Filter::YOUR_CREATURE)
            }],
            targets = Some(TargetReq::one(TargetSpec::Object(&Filter::YOUR_CREATURE)))
        ),
        // An Aura that can't enchant that creature stays in the graveyard (CR 303.4i).
        triggered!(
            Trigger::ETB,
            &[Effect::PutOntoBattlefieldAttached {
                subject: DefinedObjects::Spec(RETURNING),
                host: AttachHost::HostOfSource,
                owner_control: false,
                tapped: false
            }],
            targets = Some(TargetReq::up_to(RETURNING, 99))
        ),
        static_ability!(
            ENCHANTED,
            Modifier::ModifyPTByCount(PtCount::OnBattlefield(&ON_IT))
        ),
    ],
);
