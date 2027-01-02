//! Undead Alchemist as rules revision 9 holds it: a creature type names
//! creatures only, and not kindred permanents. Fixed in revision 10
//! (`COMPAT(rules_revision 10)`). A verbatim copy of the definition from before
//! the fix, so a record from before it replays with the hashes it holds. Never
//! edit.

use crate::generated_tokens;
use baylee_cards_dsl::prelude::*;
use baylee_core::generated::subtypes;

static SOURCE1: Filter = Filter::And(&[
    Filter::CREATURE,
    Filter::HasSubtype(subtypes::creature::ZOMBIE),
    Filter::ControlledByYou,
]);

static TRIGGER2: Filter =
    Filter::And(&[Filter::CREATURE, Filter::OwnedBy(PlayerRel::EachOpponent)]);

card!(
    index = index::UNDEAD_ALCHEMIST,
    oracle_id = "3807e6fe-0555-4b09-aef2-efd58abaf669",
    scryfall_id = "b7231a1c-f3aa-4346-9eb1-63e35ab3001c",
    color_identity = ColorSet::from_slice(&[Color::Blue]),
    coverage = Coverage::Generated,
    faces = &[face!(
        name = "Undead Alchemist",
        mana_cost = mana!("{3}{U}"),
        types = TypeSet::CREATURE,
        subtypes = &[subtypes::creature::ZOMBIE],
        power = Some(4),
        toughness = Some(2),
    ),],
    abilities = &[
        static_ability!(
            Filter::Any,
            Modifier::ReplaceOrPreventDamageWithThen {
                sources: &SOURCE1,
                recipients: DamageRecipients::Players(PlayerRel::EachPlayer),
                combat: Some(true),
                is_replacement: true,
                then: DamageRider::new(&[Effect::Mill {
                    amount: Amount::ThisWay(ThisWay::DamagePrevented),
                    target: PlayerRel::DamagedPlayer
                }])
            }
        ),
        triggered!(
            Trigger::PutIntoGraveyard {
                origin: Some(ZoneRef::Library),
                filter: &TRIGGER2
            },
            &[
                Effect::ExileEventCardFromGraveyard,
                Effect::CreateToken {
                    token: &generated_tokens::ZOMBIE_2_2_BLACK
                }
            ]
        ),
    ],
);
