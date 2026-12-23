//! Olivia, Crimson Bride — {4}{B}{R} — Legendary Creature — Vampire Noble
//! Oracle: Flying, haste
//! Oracle: Whenever Olivia attacks, return target creature card from your graveyard to the battlefield tapped and attacking. It gains "When you don't control a legendary Vampire, exile this creature."
//! Set: VOW #245 — Innistrad: Crimson Vow | Scryfall ID: 301dacc9-ef92-4515-b907-a70d6c3fd73e | Oracle ID: 8922a91e-3d15-4351-8d77-e0d6bc4de82e
// IMPLEMENTED — written by hand from the Oracle text.

use baylee_cards_dsl::prelude::*;
use baylee_core::generated::subtypes;

static YOUR_DEAD_CREATURE: TargetSpec =
    TargetSpec::CardInGraveyard(&Filter::CREATURE, PlayerRel::You);

static LEGENDARY_VAMPIRE: Filter = Filter::And(&[
    Filter::HasSupertype(SupertypeSet::LEGENDARY),
    Filter::HasSubtype(subtypes::creature::VAMPIRE),
]);

static WITHOUT_A_LEGENDARY_VAMPIRE: AbilityDef = triggered!(
    Trigger::State(&Condition::Not(&Condition::ControlCount(
        &LEGENDARY_VAMPIRE,
        1
    ))),
    &[Effect::ExileSource]
);

card!(
    index = index::OLIVIA_CRIMSON_BRIDE,
    oracle_id = "8922a91e-3d15-4351-8d77-e0d6bc4de82e",
    scryfall_id = "301dacc9-ef92-4515-b907-a70d6c3fd73e",
    color_identity = ColorSet::from_slice(&[Color::Black, Color::Red]),
    commander = CommanderRule::Legendary,
    keywords = KeywordSet::FLYING.union(KeywordSet::HASTE),
    coverage = Coverage::Implemented,
    faces = &[face!(
        name = "Olivia, Crimson Bride",
        mana_cost = mana!("{4}{B}{R}"),
        types = TypeSet::CREATURE,
        supertypes = SupertypeSet::LEGENDARY,
        subtypes = &[subtypes::creature::VAMPIRE, subtypes::creature::NOBLE],
        power = Some(3),
        toughness = Some(4),
    ),],
    abilities = &[triggered!(
        Trigger::Attacks(&Filter::This),
        &[Effect::CaptureAffected {
            first: &[Effect::PutOntoBattlefieldAttacking {
                subject: DefinedObjects::Spec(YOUR_DEAD_CREATURE),
                owner_control: false,
                tapped: true
            }],
            then: &[Effect::ModifyFilter {
                filter: &Filter::IsRemembered,
                controlled_by: None,
                modifier: Modifier::GrantTriggeredDefinition(&WITHOUT_A_LEGENDARY_VAMPIRE),
                duration: Duration::Indefinitely
            }]
        }],
        targets = Some(TargetReq::one(YOUR_DEAD_CREATURE))
    ),],
);
