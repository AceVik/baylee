//! Horn of Gondor before the revision 9 correction. `COMPAT(rules_revision 9)`

use crate::generated_tokens;
use baylee_cards_dsl::prelude::*;
use baylee_core::generated::subtypes;

static COUNT1: Filter = Filter::And(&[
    Filter::CREATURE,
    Filter::HasSubtype(subtypes::creature::HUMAN),
    Filter::ControlledByYou,
]);

card!(
    index = index::HORN_OF_GONDOR,
    oracle_id = "88777fc0-286d-47fc-8e94-1e289b4964c4",
    scryfall_id = "b14eaeec-d7ce-462a-90d3-2ae5ff605fdb",
    coverage = Coverage::Generated,
    faces = &[face!(
        name = "Horn of Gondor",
        mana_cost = mana!("{3}"),
        types = TypeSet::ARTIFACT,
        supertypes = SupertypeSet::LEGENDARY,
    ),],
    abilities = &[
        triggered!(
            Trigger::ETB,
            &[Effect::CreateToken {
                token: &generated_tokens::HUMAN_SOLDIER_1_1_WHITE
            }]
        ),
        activated!(
            cost!("{3}", TapSelf),
            &[Effect::CreateTokenN {
                token: &generated_tokens::HUMAN_SOLDIER_1_1_WHITE,
                amount: Amount::CountOf {
                    filter: &COUNT1,
                    zone: ZoneSel::Battlefield
                }
            }]
        ),
    ],
);
