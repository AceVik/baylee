//! Thousand-Faced Shadow — {U} — Creature — Human Ninja
//! Oracle: Ninjutsu {2}{U}{U} ({2}{U}{U}, Return an unblocked attacker you control to hand: Put this card onto the battlefield from your hand tapped and attacking.)
//! Oracle: Flying
//! Oracle: When this creature enters from your hand, if it's attacking, create a token that's a copy of another target attacking creature. The token enters tapped and attacking.
//! Set: NEO #86 — Kamigawa: Neon Dynasty | Scryfall ID: 89a698a5-f4ac-4b04-96dc-32e1eeef6ac7 | Oracle ID: 98636623-bbc6-4935-a2bb-2234691eb6d8
// IMPLEMENTED — written by hand from the Oracle text.

use baylee_cards_dsl::prelude::*;
use baylee_core::generated::subtypes;

static ANOTHER_ATTACKER: Filter =
    Filter::And(&[Filter::CREATURE, Filter::Attacking, Filter::Another]);

card!(
    index = index::THOUSAND_FACED_SHADOW,
    oracle_id = "98636623-bbc6-4935-a2bb-2234691eb6d8",
    scryfall_id = "89a698a5-f4ac-4b04-96dc-32e1eeef6ac7",
    color_identity = ColorSet::from_slice(&[Color::Blue]),
    keywords = KeywordSet::FLYING,
    coverage = Coverage::Implemented,
    faces = &[face!(
        name = "Thousand-Faced Shadow",
        mana_cost = mana!("{U}"),
        types = TypeSet::CREATURE,
        subtypes = &[subtypes::creature::HUMAN, subtypes::creature::NINJA],
        power = Some(1),
        toughness = Some(1),
    ),],
    abilities = &[
        activated!(
            cost!("{2}{U}{U}", ReturnUnblockedAttacker),
            &[Effect::PutNinjutsuOntoBattlefield],
            zone = ActivationZone::Hand,
            condition = Some(Condition::InCombatAfterBlockers)
        ),
        triggered!(
            Trigger::EnteredThisFrom(ZoneRef::Hand),
            &[Effect::CreateTokenCopy {
                target: TargetSpec::Object(&ANOTHER_ATTACKER),
                controller: PlayerRel::You,
                amount: Amount::Fixed(1),
                mods: &[],
                tapped: true,
                attacking: true,
                haste_until_eot: false,
                cleanup: CopyCleanup::None
            }],
            targets = Some(TargetReq::one(TargetSpec::Object(&ANOTHER_ATTACKER))),
            condition = Some(Condition::SourceMatches(&Filter::Attacking))
        ),
    ],
);
