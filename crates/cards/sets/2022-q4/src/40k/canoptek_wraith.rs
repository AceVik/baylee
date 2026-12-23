//! Canoptek Wraith — {3} — Artifact Creature — Wraith
//! Oracle: Wraith Form — This creature can't be blocked.
//! Oracle: Transdimensional Scout — When this creature deals combat damage to a player, you may pay {3} and sacrifice it. If you do, choose a land you control. Then search your library for up to two basic land cards which have the same name as the chosen land, put them onto the battlefield tapped, then shuffle.
//! Set: 40K #153 — Warhammer 40,000 Commander | Scryfall ID: 06199f88-720f-484a-953e-9189bafbe173 | Oracle ID: 61849685-b407-4ed0-aafc-ec3a003200b9
// IMPLEMENTED — written by hand from the Oracle text.

use baylee_cards_dsl::prelude::*;
use baylee_core::generated::subtypes;

static THE_SAME_BASIC: Filter =
    Filter::And(&[Filter::BASIC_LAND, Filter::SharesNameWithRemembered]);

card!(
    index = index::CANOPTEK_WRAITH,
    oracle_id = "61849685-b407-4ed0-aafc-ec3a003200b9",
    scryfall_id = "06199f88-720f-484a-953e-9189bafbe173",
    coverage = Coverage::Implemented,
    faces = &[face!(
        name = "Canoptek Wraith",
        mana_cost = mana!("{3}"),
        types = TypeSet::ARTIFACT.union(TypeSet::CREATURE),
        subtypes = &[subtypes::creature::WRAITH],
        power = Some(2),
        toughness = Some(1),
    ),],
    abilities = &[
        static_ability!(Filter::This, Modifier::AddKeyword(KeywordSet::UNBLOCKABLE)),
        // Nothing is offered for a creature that can no longer be sacrificed.
        triggered!(
            Trigger::DealsCombatDamageToPlayer(&Filter::This),
            &[Effect::IfCondition {
                condition: Condition::CanSacrifice(&Filter::This),
                then: &[Effect::PlayerMayPayManaThen {
                    player: PlayerRel::You,
                    cost: mana!("{3}"),
                    effects: &[Effect::SacrificeSelfThen {
                        then: &[Effect::CaptureAffected {
                            first: &[Effect::ChooseCardEx {
                                chooser: PlayerRel::You,
                                zone: ChooseZone::Battlefield,
                                filter: &Filter::YOUR_LAND,
                                min: 1,
                                max: Amount::Fixed(1),
                                reveal_chosen: false,
                                movement: ChooseMove::None,
                                not_chosen_movement: ChooseMove::None,
                                then: &[],
                                for_unchosen: &[]
                            }],
                            then: &[Effect::SearchLibraryUpTo {
                                filter: &THE_SAME_BASIC,
                                count: Amount::Fixed(2),
                                find: &Find::BATTLEFIELD_TAPPED
                            }]
                        }]
                    }]
                }],
                otherwise: &[]
            }]
        ),
    ],
);
