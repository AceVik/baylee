//! Dancing Sword — {1}{W} — Artifact — Equipment
//! Oracle: Equipped creature gets +2/+1.
//! Oracle: When equipped creature dies, you may have this Equipment become a 2/1 Construct artifact creature with flying and ward {1}. If you do, it isn't an Equipment.
//! Oracle: Equip {1}
//! Set: AFR #8 — Adventures in the Forgotten Realms | Scryfall ID: 9c3d7824-1297-408c-a11f-0622cab9c4c3 | Oracle ID: da3b12d1-8867-4063-b50d-3b2f5ce0549f
// IMPLEMENTED — written by hand from the Oracle text.

use baylee_cards_dsl::prelude::*;
use baylee_core::generated::subtypes;

card!(
    index = index::DANCING_SWORD,
    oracle_id = "da3b12d1-8867-4063-b50d-3b2f5ce0549f",
    scryfall_id = "9c3d7824-1297-408c-a11f-0622cab9c4c3",
    color_identity = ColorSet::from_slice(&[Color::White]),
    coverage = Coverage::Implemented,
    faces = &[face!(
        name = "Dancing Sword",
        mana_cost = mana!("{1}{W}"),
        types = TypeSet::ARTIFACT,
        subtypes = &[subtypes::artifact::EQUIPMENT],
    ),],
    abilities = &[
        static_ability!(Filter::AttachedToBySource, Modifier::ModifyPT(2, 1)),
        triggered!(
            Trigger::Dies(&Filter::AttachedToBySource),
            &[Effect::MayDo {
                effects: &[
                    Effect::ModifySource {
                        modifier: Modifier::BecomeTypes {
                            types: TypeSet::ARTIFACT.union(TypeSet::CREATURE),
                            subtypes: &[subtypes::creature::CONSTRUCT]
                        },
                        duration: Duration::Indefinitely
                    },
                    Effect::ModifySource {
                        modifier: Modifier::SetPT(2, 1),
                        duration: Duration::Indefinitely
                    },
                    Effect::ModifySource {
                        modifier: Modifier::AddKeyword(KeywordSet::FLYING),
                        duration: Duration::Indefinitely
                    },
                    Effect::ModifySource {
                        modifier: Modifier::GrantTriggered {
                            trigger: Trigger::Ward,
                            effects: &[Effect::PlayerMayPayOr {
                                player: PlayerRel::ControllerOfTarget,
                                mana: Amount::Fixed(1),
                                effect: &Effect::CounterTargetSpellOrAbility
                            }],
                            target: None
                        },
                        duration: Duration::Indefinitely
                    },
                ]
            }]
        ),
        equip!("{1}"),
    ],
);
