//! Jaya's Phoenix — {4}{R} — Creature — Phoenix
//! Oracle: Flying, haste
//! Oracle: Whenever this creature deals combat damage to a player or planeswalker, copy the next loyalty ability you activate this turn when you activate it. You may choose new targets for the copy.
//! Oracle: Whenever you cast a planeswalker spell, you may return this card from your graveyard to the battlefield.
//! Set: CMM #738 — Commander Masters | Scryfall ID: aca45c6b-8cce-44db-9f5b-fa66075db6f6 | Oracle ID: c6a67820-5066-462f-a621-1ecab8bf4f97
// IMPLEMENTED — written by hand from the Oracle text.

use baylee_cards_dsl::prelude::*;
use baylee_core::generated::subtypes;

static YOUR_PLANESWALKER_SPELL: Filter =
    Filter::And(&[Filter::PLANESWALKER, Filter::ControlledByYou]);

card!(
    index = index::JAYA_S_PHOENIX,
    oracle_id = "c6a67820-5066-462f-a621-1ecab8bf4f97",
    scryfall_id = "aca45c6b-8cce-44db-9f5b-fa66075db6f6",
    color_identity = ColorSet::from_slice(&[Color::Red]),
    keywords = KeywordSet::FLYING.union(KeywordSet::HASTE),
    coverage = Coverage::Implemented,
    faces = &[face!(
        name = "Jaya's Phoenix",
        mana_cost = mana!("{4}{R}"),
        types = TypeSet::CREATURE,
        subtypes = &[subtypes::creature::PHOENIX],
        power = Some(3),
        toughness = Some(3),
    ),],
    abilities = &[
        triggered!(
            Trigger::DealsCombatDamageToPlayerOrPlaneswalker(&Filter::This),
            &[Effect::RegisterDelayedTrigger {
                when: DelayedTriggerWhen::OnTrigger {
                    trigger: &Trigger::LoyaltyAbilityActivated {
                        filter: &Filter::Any,
                        who: PlayerRel::You
                    },
                    watch: TriggerRemember::None,
                    duration: DelayedDuration::OneShotThisTurn
                },
                condition: None,
                targets: None,
                remember: TriggerRemember::None,
                effects: &[Effect::CopyEventSpellOrAbility]
            }]
        ),
        triggered!(
            Trigger::SpellCast(&YOUR_PLANESWALKER_SPELL),
            &[Effect::MayDo {
                effects: &[Effect::ReturnSourceFromGraveyard {
                    face: None,
                    tapped: false,
                    owner_control: false,
                    counters: None
                }]
            }],
            zone = TriggerZone::Graveyard
        ),
    ],
);
