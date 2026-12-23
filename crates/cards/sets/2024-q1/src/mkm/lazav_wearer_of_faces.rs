//! Lazav, Wearer of Faces — {U}{B} — Legendary Creature — Shapeshifter Detective
//! Oracle: Whenever Lazav attacks, exile target card from a graveyard, then investigate. (Create a Clue token. It's an artifact with "{2}, Sacrifice this token: Draw a card.")
//! Oracle: Whenever you sacrifice a Clue, you may have Lazav become a copy of a creature card exiled with it until end of turn.
//! Set: MKM #216 — Murders at Karlov Manor | Scryfall ID: cc264d1d-689d-41ac-b624-3fc7bb890e58 | Oracle ID: 4ec0b64d-c793-47a6-9c26-9ad4d9e9c182
// IMPLEMENTED — written by hand from the Oracle text.

use crate::generated_tokens;
use baylee_cards_dsl::prelude::*;
use baylee_core::generated::subtypes;

static A_CLUE: Filter = Filter::HasSubtype(subtypes::artifact::CLUE);

card!(
    index = index::LAZAV_WEARER_OF_FACES,
    oracle_id = "4ec0b64d-c793-47a6-9c26-9ad4d9e9c182",
    scryfall_id = "cc264d1d-689d-41ac-b624-3fc7bb890e58",
    color_identity = ColorSet::from_slice(&[Color::Blue, Color::Black]),
    commander = CommanderRule::Legendary,
    coverage = Coverage::Implemented,
    faces = &[face!(
        name = "Lazav, Wearer of Faces",
        mana_cost = mana!("{U}{B}"),
        types = TypeSet::CREATURE,
        supertypes = SupertypeSet::LEGENDARY,
        subtypes = &[
            subtypes::creature::SHAPESHIFTER,
            subtypes::creature::DETECTIVE
        ],
        power = Some(2),
        toughness = Some(3),
    ),],
    abilities = &[
        triggered!(
            Trigger::Attacks(&Filter::This),
            &[
                Effect::exile_linked(TargetSpec::CardInGraveyard(
                    &Filter::Any,
                    PlayerRel::EachPlayer
                )),
                Effect::CreateToken {
                    token: &generated_tokens::CLUE
                }
            ],
            targets = Some(TargetReq::one(TargetSpec::CardInGraveyard(
                &Filter::Any,
                PlayerRel::EachPlayer
            )))
        ),
        triggered!(
            Trigger::Sacrificed {
                who: PlayerRel::You,
                filter: &A_CLUE
            },
            &[Effect::ChooseCardEx {
                chooser: PlayerRel::You,
                zone: ChooseZone::LinkedExile,
                filter: &Filter::CREATURE,
                min: 0,
                max: Amount::Fixed(1),
                reveal_chosen: false,
                movement: ChooseMove::None,
                not_chosen_movement: ChooseMove::None,
                then: &[Effect::BecomeCopy {
                    subject: TargetSlot::This,
                    subject_filter: None,
                    original: TargetSpec::EventObject,
                    original_is_second_target: false,
                    until_eot: true,
                    mods: &[]
                }],
                for_unchosen: &[]
            }]
        ),
    ],
);
