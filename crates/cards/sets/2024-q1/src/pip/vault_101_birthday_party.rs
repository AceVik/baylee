//! Vault 101: Birthday Party — {3}{W} — Enchantment — Saga
//! Oracle: (As this Saga enters and after your draw step, add a lore counter. Sacrifice after III.)
//! Oracle: I — Create a 1/1 white Human Soldier creature token and a Food token. (A Food token is an artifact with "{2}, {T}, Sacrifice this token: You gain 3 life.")
//! Oracle: II, III — You may put an Aura or Equipment card from your hand or graveyard onto the battlefield. If an Equipment is put onto the battlefield this way, you may attach it to a creature you control.
//! Set: PIP #28 — Fallout | Scryfall ID: fc513659-ea88-4d04-82bd-5bb2e740d957 | Oracle ID: 77322d69-330e-4b00-b984-62c6d45c9540
// IMPLEMENTED — written by hand from the Oracle text.

use crate::tokens;
use baylee_cards_dsl::prelude::*;
use baylee_core::generated::subtypes;

static AURA_OR_EQUIPMENT: Filter = Filter::Or(&[
    Filter::HasSubtype(subtypes::enchantment::AURA),
    Filter::HasSubtype(subtypes::artifact::EQUIPMENT),
]);
static PRESENT: &[Effect] = &[Effect::ChooseCardEx {
    chooser: PlayerRel::You,
    zone: ChooseZone::AnyOf(&[
        ChooseZone::Hand(PlayerRel::You),
        ChooseZone::Graveyard(PlayerRel::You),
    ]),
    filter: &AURA_OR_EQUIPMENT,
    min: 0,
    max: Amount::Fixed(1),
    reveal_chosen: false,
    movement: ChooseMove::Battlefield { tapped: false },
    not_chosen_movement: ChooseMove::None,
    then: &[Effect::IfCondition {
        condition: Condition::ObjectMatches {
            target: TargetSpec::EventObject,
            filter: &Filter::HasSubtype(subtypes::artifact::EQUIPMENT),
        },
        then: &[Effect::MoveAttachment {
            attachment: TargetSpec::EventObject,
            recipient_filter: &Filter::YOUR_CREATURE,
            must_change_recipient: false,
            optional: true,
            then_if_moved: &[],
        }],
        otherwise: &[],
    }],
    for_unchosen: &[],
}];

card!(
    index = index::VAULT_101_BIRTHDAY_PARTY,
    oracle_id = "77322d69-330e-4b00-b984-62c6d45c9540",
    scryfall_id = "fc513659-ea88-4d04-82bd-5bb2e740d957",
    color_identity = ColorSet::from_slice(&[Color::White]),
    coverage = Coverage::Implemented,
    faces = &[face!(
        name = "Vault 101: Birthday Party",
        mana_cost = mana!("{3}{W}"),
        types = TypeSet::ENCHANTMENT,
        subtypes = &[subtypes::enchantment::SAGA],
    ),],
    abilities = &[
        chapter!(
            1,
            &[
                Effect::CreateToken {
                    token: &tokens::HUMAN_SOLDIER_1_1_WHITE
                },
                Effect::CreateToken {
                    token: &tokens::FOOD
                }
            ]
        ),
        chapter!(2, PRESENT),
        chapter!(3, PRESENT),
    ],
);
