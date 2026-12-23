//! Silver Surfer, Galactus's Herald — {5} — Legendary Creature — Alien Hero
//! Oracle: Flying
//! Oracle: When Silver Surfer enters, you may search your library for a card named Galactus, Devourer of Worlds, reveal it, put it into your hand, then shuffle.
//! Oracle: Whenever Silver Surfer deals combat damage to a player, until the end of your next turn, target creature attacks that player each combat if able.
//! Set: MSC #10 — Marvel Super Heroes Commander | Scryfall ID: b463462f-8044-4e57-b96e-408a9f4e0974 | Oracle ID: be02005c-0e37-4dba-ac8e-3c69d06bbec2
// IMPLEMENTED — written by hand from the Oracle text.

use baylee_cards_dsl::prelude::*;
use baylee_core::generated::subtypes;

static GALACTUS: Filter = Filter::Named("Galactus, Devourer of Worlds");

card!(
    index = index::SILVER_SURFER_GALACTUS_S_HERALD,
    oracle_id = "be02005c-0e37-4dba-ac8e-3c69d06bbec2",
    scryfall_id = "b463462f-8044-4e57-b96e-408a9f4e0974",
    commander = CommanderRule::Legendary,
    keywords = KeywordSet::FLYING,
    coverage = Coverage::Implemented,
    faces = &[face!(
        name = "Silver Surfer, Galactus's Herald",
        mana_cost = mana!("{5}"),
        types = TypeSet::CREATURE,
        supertypes = SupertypeSet::LEGENDARY,
        subtypes = &[subtypes::creature::ALIEN, subtypes::creature::HERO],
        power = Some(4),
        toughness = Some(5)
    )],
    abilities = &[
        triggered!(
            Trigger::ETB,
            &[Effect::SearchLibrary {
                filter: &GALACTUS,
                finds: &[Find::HAND],
                optional: true
            }]
        ),
        triggered!(
            Trigger::DealsCombatDamageToPlayer(&Filter::This),
            &[Effect::ModifyTargets {
                modifier: Modifier::MustAttackPlayer(PlayerRel::EventPlayer),
                duration: Duration::UntilEndOfYourNextTurn
            }],
            targets = Some(TargetReq::one(TargetSpec::Object(&Filter::CREATURE)))
        )
    ],
);
