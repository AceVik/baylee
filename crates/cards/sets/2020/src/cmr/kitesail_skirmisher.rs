//! Kitesail Skirmisher — {3}{U} — Creature — Human Pirate
//! Oracle: Flying
//! Oracle: Whenever this creature attacks, another target creature attacking the same player or planeswalker gains flying until end of turn.
//! Oracle: Encore {4}{U} ({4}{U}, Exile this card from your graveyard: For each opponent, create a token copy that attacks that opponent this turn if able. They gain haste. Sacrifice them at the beginning of the next end step. Activate only as a sorcery.)
//! Set: CMR #77 — Commander Legends | Scryfall ID: fcd356b3-29a9-4526-93a0-33375f65744b | Oracle ID: 462269c7-ca16-4aa7-bf52-f7fcda25a05b
// IMPLEMENTED — written by hand from the Oracle text.

use baylee_cards_dsl::prelude::*;
use baylee_core::generated::subtypes;

static BESIDE_IT: Filter = Filter::And(&[Filter::CREATURE, Filter::Is(Trait::AttacksWithSource)]);

card!(
    index = index::KITESAIL_SKIRMISHER,
    oracle_id = "462269c7-ca16-4aa7-bf52-f7fcda25a05b",
    scryfall_id = "fcd356b3-29a9-4526-93a0-33375f65744b",
    color_identity = ColorSet::from_slice(&[Color::Blue]),
    coverage = Coverage::Implemented,
    keywords = KeywordSet::FLYING,
    faces = &[face!(
        name = "Kitesail Skirmisher",
        mana_cost = mana!("{3}{U}"),
        types = TypeSet::CREATURE,
        subtypes = &[subtypes::creature::HUMAN, subtypes::creature::PIRATE],
        power = Some(3),
        toughness = Some(1),
    ),],
    abilities = &[
        encore!("{4}{U}"),
        triggered!(
            Trigger::Attacks(&Filter::This),
            &[Effect::ModifyTargets {
                modifier: Modifier::AddKeyword(KeywordSet::FLYING),
                duration: Duration::UntilEndOfTurn
            }],
            targets = Some(TargetReq::one(TargetSpec::Object(&BESIDE_IT)))
        ),
    ],
);
