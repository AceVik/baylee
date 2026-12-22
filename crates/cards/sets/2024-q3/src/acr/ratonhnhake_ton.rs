//! Ratonhnhaké꞉ton — {W}{U}{B} — Legendary Creature — Human Assassin
//! Oracle: As long as Ratonhnhaké꞉ton hasn't dealt damage yet, it has hexproof and can't be blocked.
//! Oracle: Whenever Ratonhnhaké꞉ton deals combat damage to a player, create a 1/1 black Assassin creature token with menace. When you do, return target Equipment card from your graveyard to the battlefield, then attach it to that token.
//! Set: ACR #62 — Assassin's Creed | Scryfall ID: 2b16a212-602c-4839-9e34-fc5c5b0388f0 | Oracle ID: a37f8381-83a4-4b6b-8176-c90f6a61da74
// IMPLEMENTED — written by hand from the Oracle text.

use crate::generated_tokens;
use baylee_cards_dsl::prelude::*;
use baylee_core::generated::subtypes;

static EQUIPMENT_CARD: Filter = Filter::HasSubtype(subtypes::artifact::EQUIPMENT);

static UNTIL_IT_HAS_DEALT_DAMAGE: Filter =
    Filter::And(&[Filter::This, Filter::Not(&Filter::HasDealtDamage)]);

card!(
    index = index::RATONHNHAKE_TON,
    oracle_id = "a37f8381-83a4-4b6b-8176-c90f6a61da74",
    scryfall_id = "2b16a212-602c-4839-9e34-fc5c5b0388f0",
    color_identity = ColorSet::from_slice(&[Color::White, Color::Blue, Color::Black]),
    commander = CommanderRule::Legendary,
    coverage = Coverage::Implemented,
    faces = &[face!(
        name = "Ratonhnhaké꞉ton",
        mana_cost = mana!("{W}{U}{B}"),
        types = TypeSet::CREATURE,
        supertypes = SupertypeSet::LEGENDARY,
        subtypes = &[subtypes::creature::HUMAN, subtypes::creature::ASSASSIN],
        power = Some(3),
        toughness = Some(3),
    ),],
    abilities = &[
        static_ability!(
            UNTIL_IT_HAS_DEALT_DAMAGE,
            Modifier::AddKeyword(KeywordSet::HEXPROOF)
        ),
        static_ability!(
            UNTIL_IT_HAS_DEALT_DAMAGE,
            Modifier::AddKeyword(KeywordSet::UNBLOCKABLE)
        ),
        triggered!(
            Trigger::DealsCombatDamageToPlayer(&Filter::This),
            &[
                Effect::CreateToken {
                    token: &generated_tokens::ASSASSIN_1_1_BLACK_MENACE
                },
                // Remembering the token is also the condition: where none was
                // created nobody did, and the ability does not trigger.
                Effect::ReflexiveTrigger {
                    when: ReflexiveWhen::Always,
                    once: true,
                    condition: None,
                    targets: Some(TargetReq::one(TargetSpec::CardInGraveyard(
                        &EQUIPMENT_CARD,
                        PlayerRel::You
                    ))),
                    remember: TriggerRemember::EachCreatedToken,
                    effects: &[Effect::PutOntoBattlefieldAttached {
                        subject: DefinedObjects::Spec(TargetSpec::CardInGraveyard(
                            &EQUIPMENT_CARD,
                            PlayerRel::You
                        )),
                        host: AttachHost::Spec(TargetSpec::EventObject),
                        owner_control: false,
                        tapped: false
                    }]
                }
            ]
        ),
    ],
);
