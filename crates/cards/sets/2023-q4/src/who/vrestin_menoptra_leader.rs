//! Vrestin, Menoptra Leader — {X}{G}{G}{W} — Legendary Creature — Alien Insect Scout
//! Oracle: Flying
//! Oracle: Vrestin enters with X +1/+1 counters on it.
//! Oracle: When Vrestin enters, create X 1/1 green and white Alien Insect creature tokens with flying.
//! Oracle: Whenever you attack with one or more Insects, put a +1/+1 counter on each of them.
//! Set: WHO #166 — Doctor Who | Scryfall ID: b117d388-ac94-4e20-84f0-f4d242121d7f | Oracle ID: 1db6a042-303e-4b76-bb6c-63df846fd6c9
// IMPLEMENTED — written by hand from the Oracle text.

use crate::generated_tokens;
use baylee_cards_dsl::prelude::*;
use baylee_core::generated::subtypes;

static YOUR_INSECTS: Filter = Filter::And(&[
    Filter::HasSubtype(subtypes::creature::INSECT),
    Filter::ControlledByYou,
]);

card!(
    index = index::VRESTIN_MENOPTRA_LEADER,
    oracle_id = "1db6a042-303e-4b76-bb6c-63df846fd6c9",
    scryfall_id = "b117d388-ac94-4e20-84f0-f4d242121d7f",
    color_identity = ColorSet::from_slice(&[Color::Green, Color::White]),
    commander = CommanderRule::Legendary,
    keywords = KeywordSet::FLYING,
    coverage = Coverage::Implemented,
    faces = &[face!(
        name = "Vrestin, Menoptra Leader",
        mana_cost = mana!("{X}{G}{G}{W}"),
        types = TypeSet::CREATURE,
        supertypes = SupertypeSet::LEGENDARY,
        subtypes = &[
            subtypes::creature::ALIEN,
            subtypes::creature::INSECT,
            subtypes::creature::SCOUT
        ],
        power = Some(0),
        toughness = Some(0),
        enter_modifiers = &[EnterModifier::WithCounters {
            kind: CounterKind::P1P1,
            amount: Amount::X
        }],
    ),],
    abilities = &[
        triggered!(
            Trigger::ETB,
            &[Effect::CreateTokenN {
                token: &generated_tokens::ALIEN_INSECT_1_1_GREEN_WHITE_FLYING,
                amount: Amount::X
            }]
        ),
        triggered!(
            Trigger::AtOnce {
                what: AtOnce::Attack(AttackedTargetKind::Any),
                filter: &YOUR_INSECTS
            },
            &[Effect::AddCounterFilter {
                filter: &Filter::IsRemembered,
                kind: CounterKind::P1P1,
                amount: Amount::Fixed(1)
            }]
        ),
    ],
);
