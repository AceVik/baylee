//! Baru, Wurmspeaker — {2}{G}{G} — Legendary Creature — Human Druid
//! Oracle: Wurms you control get +2/+2 and have trample.
//! Oracle: {7}{G}, {T}: Create a 4/4 green Wurm creature token. This ability costs {X} less to activate, where X is the greatest power among Wurms you control.
//! Set: DMC #26 — Dominaria United Commander | Scryfall ID: 2cae4149-d8ef-4772-9db4-cb576bef61b5 | Oracle ID: 1cf27d78-d6ae-4fa2-9c8d-c277913f821c
// IMPLEMENTED — written by hand from the Oracle text.

use crate::generated_tokens;
use baylee_cards_dsl::prelude::*;
use baylee_core::generated::subtypes;

static YOUR_WURMS: Filter = Filter::And(&[
    Filter::HasSubtype(subtypes::creature::WURM),
    Filter::ControlledByYou,
]);

card!(
    index = index::BARU_WURMSPEAKER,
    oracle_id = "1cf27d78-d6ae-4fa2-9c8d-c277913f821c",
    scryfall_id = "2cae4149-d8ef-4772-9db4-cb576bef61b5",
    color_identity = ColorSet::from_slice(&[Color::Green]),
    commander = CommanderRule::Legendary,
    coverage = Coverage::Implemented,
    faces = &[face!(
        name = "Baru, Wurmspeaker",
        mana_cost = mana!("{2}{G}{G}"),
        types = TypeSet::CREATURE,
        supertypes = SupertypeSet::LEGENDARY,
        subtypes = &[subtypes::creature::HUMAN, subtypes::creature::DRUID],
        power = Some(3),
        toughness = Some(3),
    ),],
    abilities = &[
        static_ability!(YOUR_WURMS, Modifier::ModifyPT(2, 2)),
        static_ability!(YOUR_WURMS, Modifier::AddKeyword(KeywordSet::TRAMPLE)),
        activated!(
            cost!("{7}{G}", TapSelf),
            &[Effect::CreateToken {
                token: &generated_tokens::WURM_4_4_GREEN
            }],
            cost_reduction = Some(CostReduction::PerCount {
                amount: Amount::GreatestPowerAmong(&YOUR_WURMS),
                each: 1
            })
        ),
    ],
);
