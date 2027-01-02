//! Osgood, Operation Double as rules revision 9 holds it: a card cast from
//! another player's hand counts as cast from "your hand". Fixed in revision 10
//! (`COMPAT(rules_revision 10)`). A verbatim copy of the definition from before
//! the fix, so a record from before it replays with the hashes it holds. Never
//! edit.

use crate::generated_tokens;
use baylee_cards_dsl::prelude::*;
use baylee_core::generated::subtypes;

static SPEND_ABILITY1: Filter =
    Filter::And(&[Filter::ARTIFACT, Filter::InZone(ZoneRef::Battlefield)]);

static TRIGGER2: Filter =
    Filter::And(&[Filter::Not(&Filter::CastFromHand), Filter::ControlledByYou]);

card!(
    index = index::OSGOOD_OPERATION_DOUBLE,
    oracle_id = "292aafef-8945-4827-90b2-1dd9764e517b",
    scryfall_id = "d180a882-84d9-4e38-8aed-1fc6ecd1df72",
    color_identity = ColorSet::from_slice(&[Color::Blue]),
    commander = CommanderRule::Legendary,
    coverage = Coverage::Implemented,
    faces = &[face!(
        name = "Osgood, Operation Double",
        mana_cost = mana!("{2}{U}{U}"),
        types = TypeSet::CREATURE,
        supertypes = SupertypeSet::LEGENDARY,
        subtypes = &[
            subtypes::creature::HUMAN,
            subtypes::creature::ALIEN,
            subtypes::creature::SHAPESHIFTER
        ],
        power = Some(2),
        toughness = Some(2),
    ),],
    abilities = &[
        triggered!(
            Trigger::SpellCast(&Filter::This),
            &[Effect::CreateTokenCopy {
                target: TargetSpec::EventObject,
                controller: PlayerRel::You,
                amount: Amount::Fixed(1),
                mods: &[CopyMod::RemoveSupertype(SupertypeSet::LEGENDARY)],
                tapped: false,
                attacking: false,
                haste_until_eot: false,
                cleanup: CopyCleanup::None
            }]
        ),
        mana_ability!(&[Effect::mana(ManaColor::Colorless, 1)
            .restricted_for(
                &Filter::ARTIFACT,
                SpendRider::None,
                ManaUse::SpellsOrAbilities
            )
            .for_abilities_matching(&SPEND_ABILITY1)]),
        triggered!(
            Trigger::SpellCast(&TRIGGER2),
            &[Effect::CreateToken {
                token: &generated_tokens::CLUE
            }]
        ),
    ],
);
