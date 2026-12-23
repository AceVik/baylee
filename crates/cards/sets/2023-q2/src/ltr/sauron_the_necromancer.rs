//! Sauron, the Necromancer — {3}{B}{B} — Legendary Creature — Avatar Horror
//! Oracle: Menace
//! Oracle: Whenever Sauron attacks, exile target creature card from your graveyard. Create a tapped and attacking token that's a copy of that card, except it's a 3/3 black Wraith with menace. At the beginning of the next end step, exile that token unless Sauron is your Ring-bearer.
//! Set: LTR #106 — The Lord of the Rings: Tales of Middle-earth | Scryfall ID: 377d65d8-21c8-4292-97db-610e0173ba59 | Oracle ID: 8dcd7e2b-75a9-476a-a0a0-798613e8dad6
// IMPLEMENTED — written by hand from the Oracle text.

use baylee_cards_dsl::prelude::*;
use baylee_core::generated::subtypes;

card!(
    index = index::SAURON_THE_NECROMANCER,
    oracle_id = "8dcd7e2b-75a9-476a-a0a0-798613e8dad6",
    scryfall_id = "377d65d8-21c8-4292-97db-610e0173ba59",
    color_identity = ColorSet::from_slice(&[Color::Black]),
    commander = CommanderRule::Legendary,
    keywords = KeywordSet::MENACE,
    coverage = Coverage::Implemented,
    faces = &[face!(
        name = "Sauron, the Necromancer",
        mana_cost = mana!("{3}{B}{B}"),
        types = TypeSet::CREATURE,
        supertypes = SupertypeSet::LEGENDARY,
        subtypes = &[subtypes::creature::AVATAR, subtypes::creature::HORROR],
        power = Some(4),
        toughness = Some(4),
    ),],
    abilities = &[triggered!(
        Trigger::Attacks(&Filter::This),
        &[
            Effect::exile(TargetSpec::CardInGraveyard(
                &Filter::CREATURE,
                PlayerRel::You
            )),
            Effect::CreateTokenCopy {
                target: TargetSpec::CardInGraveyard(&Filter::CREATURE, PlayerRel::You),
                controller: PlayerRel::You,
                amount: Amount::Fixed(1),
                mods: &[
                    CopyMod::SetPT(3, 3),
                    CopyMod::SetColor(ColorSet::from_slice(&[Color::Black])),
                    CopyMod::SetCreatureTypes(&[subtypes::creature::WRAITH]),
                    CopyMod::AddKeyword(KeywordSet::MENACE)
                ],
                tapped: true,
                attacking: true,
                haste_until_eot: false,
                cleanup: CopyCleanup::None
            },
            Effect::RegisterDelayedTrigger {
                when: DelayedTriggerWhen::AtStep {
                    step: DelayedStep::EndStep,
                    whose: None,
                    this_turn_only: false,
                    recurring: false
                },
                condition: None,
                targets: None,
                remember: TriggerRemember::EachCreatedToken,
                effects: &[Effect::IfCondition {
                    condition: Condition::SourceMatches(&Filter::YOUR_RING_BEARER),
                    then: &[],
                    otherwise: &[Effect::exile(TargetSpec::EventObject)]
                }]
            }
        ],
        targets = Some(TargetReq::one(TargetSpec::CardInGraveyard(
            &Filter::CREATURE,
            PlayerRel::You
        )))
    ),],
);
