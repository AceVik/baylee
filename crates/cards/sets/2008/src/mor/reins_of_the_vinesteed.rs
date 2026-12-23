//! Reins of the Vinesteed — {3}{G} — Enchantment — Aura
//! Oracle: Enchant creature
//! Oracle: Enchanted creature gets +2/+2.
//! Oracle: When enchanted creature dies, you may return this card from your graveyard to the battlefield attached to a creature that shares a creature type with that creature.
//! Set: MOR #134 — Morningtide | Scryfall ID: 407a0ef5-a63e-4013-b3d9-b42f2c42c7a4 | Oracle ID: db616096-ce15-4c32-b8ff-0fda4dd3b0de
// IMPLEMENTED — written by hand from the Oracle text.

use baylee_cards_dsl::prelude::*;
use baylee_core::generated::subtypes;

static KIN: Filter = Filter::And(&[
    Filter::CREATURE,
    Filter::Shares(Shared::CreatureType, SharedWith::Reference),
]);

card!(
    index = index::REINS_OF_THE_VINESTEED,
    oracle_id = "db616096-ce15-4c32-b8ff-0fda4dd3b0de",
    scryfall_id = "407a0ef5-a63e-4013-b3d9-b42f2c42c7a4",
    color_identity = ColorSet::from_slice(&[Color::Green]),
    coverage = Coverage::Implemented,
    faces = &[face!(
        name = "Reins of the Vinesteed",
        mana_cost = mana!("{3}{G}"),
        types = TypeSet::ENCHANTMENT,
        subtypes = &[subtypes::enchantment::AURA],
    ),],
    abilities = &[
        spell!(
            &[Effect::AttachSelf {
                target: TargetSpec::Object(&Filter::CREATURE)
            }],
            targets = Some(TargetReq::one(TargetSpec::Object(&Filter::CREATURE)))
        ),
        static_ability!(
            Filter::And(&[Filter::CREATURE, Filter::AttachedToBySource]),
            Modifier::ModifyPT(2, 2)
        ),
        triggered!(
            Trigger::Dies(&Filter::AttachedToBySource),
            &[Effect::MayDo {
                effects: &[Effect::PutOntoBattlefieldAttached {
                    subject: DefinedObjects::Spec(TargetSpec::ThisObject),
                    host: AttachHost::ChosenPermanent(&KIN),
                    owner_control: false,
                    tapped: false
                }]
            }]
        ),
    ],
);
