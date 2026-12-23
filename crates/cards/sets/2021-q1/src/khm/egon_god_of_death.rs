//! Egon, God of Death // Throne of Death — {2}{B} — Legendary Creature — God // Legendary Artifact
//! Oracle: Deathtouch
//! Oracle: At the beginning of your upkeep, exile two cards from your graveyard. If you can't, sacrifice Egon and draw a card.
//! Oracle: At the beginning of your upkeep, mill a card.
//! Oracle: {2}{B}, {T}, Exile a creature card from your graveyard: Draw a card.
//! Set: KHM #92 — Kaldheim | Scryfall ID: 9dfdb73d-b001-4a59-b79e-8c8c1baea116 | Oracle ID: 8fa7bd8f-f712-4dd1-9ffb-e30dfe744389
//! Face: Egon, God of Death — {2}{B} — Legendary Creature — God
//! Face: Throne of Death — {B} — Legendary Artifact
// IMPLEMENTED — written by hand from the Oracle text.

use baylee_cards_dsl::prelude::*;
use baylee_core::generated::subtypes;

card!(
    index = index::EGON_GOD_OF_DEATH,
    oracle_id = "8fa7bd8f-f712-4dd1-9ffb-e30dfe744389",
    scryfall_id = "9dfdb73d-b001-4a59-b79e-8c8c1baea116",
    color_identity = ColorSet::from_slice(&[Color::Black]),
    commander = CommanderRule::Legendary,
    keywords = KeywordSet::DEATHTOUCH,
    coverage = Coverage::Implemented,
    faces = &[
        face!(
            name = "Egon, God of Death",
            mana_cost = mana!("{2}{B}"),
            types = TypeSet::CREATURE,
            supertypes = SupertypeSet::LEGENDARY,
            subtypes = &[subtypes::creature::GOD],
            power = Some(6),
            toughness = Some(6),
        ),
        face!(
            name = "Throne of Death",
            mana_cost = mana!("{B}"),
            types = TypeSet::ARTIFACT,
            supertypes = SupertypeSet::LEGENDARY,
            abilities = &[
                triggered!(
                    Trigger::StepBegin {
                        step: StepKind::Upkeep,
                        whose: PlayerRel::You
                    },
                    &[Effect::Mill {
                        amount: Amount::Fixed(1),
                        target: PlayerRel::You
                    }]
                ),
                activated!(
                    cost!("{2}{B}", TapSelf, ExileFromGraveyard(&Filter::CREATURE)),
                    &[Effect::draw(1)]
                ),
            ],
        ),
    ],
    abilities = &[triggered!(
        Trigger::StepBegin {
            step: StepKind::Upkeep,
            whose: PlayerRel::You
        },
        // CR 609.3: with one card there, that card is exiled, and "can't" is still true.
        &[Effect::CaptureAffected {
            first: &[Effect::ChooseCard {
                chooser: PlayerRel::You,
                zone: ChooseZone::Graveyard(PlayerRel::You),
                filter: &Filter::Any,
                min: 2,
                max: Amount::Fixed(2),
                movement: ChooseMove::Exile,
                then: &[]
            }],
            then: &[Effect::IfCondition {
                condition: Condition::AmountAtLeast(Amount::RememberedCount, 2),
                then: &[],
                otherwise: &[Effect::SacrificeSelf, Effect::draw(1)]
            }]
        }]
    ),],
);
