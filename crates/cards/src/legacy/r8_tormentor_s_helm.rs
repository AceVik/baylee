//! Tormentor's Helm before the revision 9 correction. `COMPAT(rules_revision 9)`

use baylee_cards_dsl::prelude::*;
use baylee_core::generated::subtypes;

static TRIGGER1: Filter = Filter::And(&[Filter::CREATURE, Filter::AttachedToBySource]);

card!(
    index = index::TORMENTOR_S_HELM,
    oracle_id = "4f5f0988-0b1f-4f4b-bcee-cc76fa484d9e",
    scryfall_id = "2318d4f8-309e-4645-b6d1-46572edd6996",
    color_identity = ColorSet::from_slice(&[Color::Red]),
    coverage = Coverage::Generated,
    faces = &[face!(
        name = "Tormentor's Helm",
        mana_cost = mana!("{R}"),
        types = TypeSet::ARTIFACT,
        subtypes = &[subtypes::artifact::EQUIPMENT],
    ),],
    abilities = &[
        equip!(cost!("{1}")),
        static_ability!(
            Filter::And(&[Filter::CREATURE, Filter::AttachedToBySource]),
            Modifier::ModifyPT(1, 1)
        ),
        triggered!(
            Trigger::ControlledBecomesBlocked(&TRIGGER1),
            &[Effect::DealDamage {
                amount: Amount::Fixed(1),
                target: TargetSpec::Player(PlayerRel::DefendingPlayer)
            }]
        ),
    ],
);
