//! Massimo, the Magician — {U}{R}{W} — Legendary Creature — Cat Wizard
//! Oracle: Whenever Massimo or another creature you control enters, exile up to one target instant or sorcery card with mana value 1 from your graveyard. If a card is exiled this way, that creature gains "Whenever this creature deals combat damage to a player, copy the exiled card. You may cast the copy without paying its mana cost."
//! Set: MBC #45 — Mystery Booster Commander Edition | Scryfall ID: bed6b0c6-6e25-4129-9d11-3e80157ddb42 | Oracle ID: aa27c281-b909-4274-8216-6fd0be78b3c9
// IMPLEMENTED — written by hand from the Oracle text.

use baylee_cards_dsl::prelude::*;
use baylee_core::generated::subtypes;

static MASSIMO_OR_YOUR_CREATURE: Filter = Filter::Or(&[Filter::This, Filter::YOUR_CREATURE]);

static SPELL_FOR_ONE: Filter = Filter::And(&[
    Filter::INSTANT_OR_SORCERY,
    Filter::CmcAtLeast(1),
    Filter::CmcAtMost(1),
]);

const SPELL_CARD: TargetSpec = TargetSpec::CardInGraveyard(&SPELL_FOR_ONE, PlayerRel::You);

/// "Whenever this creature deals combat damage to a player, copy the exiled
/// card. You may cast the copy without paying its mana cost."
static COPIES_ITS_CARD: AbilityDef = triggered!(
    Trigger::DealsCombatDamageToPlayer(&Filter::This),
    &[Effect::Play {
        source: PlaySource::OfGrant,
        filter: &Filter::Any,
        controller: PlayerRel::You,
        count: PlayCount::One,
        cost: PlayCostMode::WithoutPayingManaCost,
        cast_only: true,
        copy: true,
        exile_instead_of_graveyard: false,
        optional: true,
    }]
);

card!(
    index = index::MASSIMO_THE_MAGICIAN,
    oracle_id = "aa27c281-b909-4274-8216-6fd0be78b3c9",
    scryfall_id = "bed6b0c6-6e25-4129-9d11-3e80157ddb42",
    color_identity = ColorSet::from_slice(&[Color::White, Color::Blue, Color::Red]),
    commander = CommanderRule::Legendary,
    coverage = Coverage::Implemented,
    faces = &[face!(
        name = "Massimo, the Magician",
        mana_cost = mana!("{U}{R}{W}"),
        types = TypeSet::CREATURE,
        supertypes = SupertypeSet::LEGENDARY,
        subtypes = &[subtypes::creature::CAT, subtypes::creature::WIZARD],
        power = Some(3),
        toughness = Some(2),
    ),],
    abilities = &[triggered!(
        Trigger::EntersBattlefield(&MASSIMO_OR_YOUR_CREATURE),
        &[Effect::CaptureAffected {
            first: &[Effect::exile(SPELL_CARD)],
            then: &[Effect::GrantAboutRemembered {
                target: TargetSpec::EventObject,
                ability: &COPIES_ITS_CARD
            }]
        }],
        targets = Some(TargetReq::up_to_one(SPELL_CARD))
    ),],
);
