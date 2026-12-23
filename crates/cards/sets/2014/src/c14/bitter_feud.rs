//! Bitter Feud — {4}{R} — Enchantment
//! Oracle: As this enchantment enters, choose two players.
//! Oracle: If a source controlled by one of the chosen players would deal damage to the other chosen player or a permanent that player controls, that source deals double that damage to that player or permanent instead.
//! Set: CM2 #84 — Commander Anthology Volume II | Scryfall ID: 26387ab4-74da-49d7-965e-352da48d6a90 | Oracle ID: e4add901-3f2b-4f92-bb26-7f599e288802
// IMPLEMENTED — written by hand from the Oracle text.

use baylee_cards_dsl::prelude::*;

static OF_THE_FIRST: Filter = Filter::ControlledBy(PlayerRel::ChosenBySource);
static OF_THE_SECOND: Filter = Filter::ControlledBy(PlayerRel::SecondChosenBySource);

card!(
    index = index::BITTER_FEUD,
    oracle_id = "e4add901-3f2b-4f92-bb26-7f599e288802",
    scryfall_id = "26387ab4-74da-49d7-965e-352da48d6a90",
    color_identity = ColorSet::from_slice(&[Color::Red]),
    coverage = Coverage::Implemented,
    faces = &[face!(
        name = "Bitter Feud",
        mana_cost = mana!("{4}{R}"),
        types = TypeSet::ENCHANTMENT,
        enter_modifiers = &[EnterModifier::ChooseTwoPlayers],
    ),],
    abilities = &[
        static_ability!(
            Filter::Any,
            Modifier::MultiplyDamageFrom {
                sources: &OF_THE_FIRST,
                factor: 2,
                combat_only: false,
                noncombat_only: false,
                recipients: DamageRecipients::PlayersOrTheirPermanents(
                    PlayerRel::SecondChosenBySource
                )
            }
        ),
        static_ability!(
            Filter::Any,
            Modifier::MultiplyDamageFrom {
                sources: &OF_THE_SECOND,
                factor: 2,
                combat_only: false,
                noncombat_only: false,
                recipients: DamageRecipients::PlayersOrTheirPermanents(PlayerRel::ChosenBySource)
            }
        ),
    ],
);
