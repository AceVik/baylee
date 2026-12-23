//! Holy Avenger — {2}{W} — Artifact — Equipment
//! Oracle: Equipped creature has double strike.
//! Oracle: Whenever equipped creature deals combat damage, you may put an Aura card from your hand onto the battlefield attached to it.
//! Oracle: Equip {2}{W}
//! Set: AFC #6 — Forgotten Realms Commander | Scryfall ID: 4d64d158-3477-4530-9596-2d4e4eceb11a | Oracle ID: 86df1de7-967a-4420-847f-7a77d0217a15
// IMPLEMENTED — written by hand from the Oracle text.

use baylee_cards_dsl::prelude::*;
use baylee_core::generated::subtypes;

static EQUIPPED: Filter = Filter::And(&[Filter::CREATURE, Filter::AttachedToBySource]);

card!(
    index = index::HOLY_AVENGER,
    oracle_id = "86df1de7-967a-4420-847f-7a77d0217a15",
    scryfall_id = "4d64d158-3477-4530-9596-2d4e4eceb11a",
    color_identity = ColorSet::from_slice(&[Color::White]),
    coverage = Coverage::Implemented,
    faces = &[face!(
        name = "Holy Avenger",
        mana_cost = mana!("{2}{W}"),
        types = TypeSet::ARTIFACT,
        subtypes = &[subtypes::artifact::EQUIPMENT],
    ),],
    abilities = &[
        static_ability!(EQUIPPED, Modifier::AddKeyword(KeywordSet::DOUBLE_STRIKE)),
        // An Aura that can't enchant that creature stays in the hand (CR 303.4i).
        triggered!(
            Trigger::DealsCombatDamage(&EQUIPPED),
            &[Effect::CaptureAffected {
                first: &[Effect::ChooseCardEx {
                    chooser: PlayerRel::You,
                    zone: ChooseZone::Hand(PlayerRel::You),
                    filter: &Filter::HasSubtype(subtypes::enchantment::AURA),
                    min: 0,
                    max: Amount::Fixed(1),
                    reveal_chosen: false,
                    movement: ChooseMove::None,
                    not_chosen_movement: ChooseMove::None,
                    then: &[],
                    for_unchosen: &[]
                }],
                then: &[Effect::PutOntoBattlefieldAttached {
                    subject: DefinedObjects::Remembered,
                    host: AttachHost::Spec(TargetSpec::EventObject),
                    owner_control: false,
                    tapped: false
                }]
            }]
        ),
        equip!(cost!("{2}{W}")),
    ],
);
