//! The Weaver King — {4}{U}{B} — Legendary Creature — Horror Wizard
//! Oracle: Shadow (This creature can block or be blocked by only creatures with shadow.)
//! Oracle: Whenever The Weaver King deals combat damage to a player, they mill that many cards. Then for each opponent, put a creature card from that player's graveyard that was put there from their library this turn onto the battlefield under your control.
//! Set: MBC #56 — Mystery Booster Commander Edition | Scryfall ID: 34390921-6fe4-463a-af1c-2aa5f0bfe82a | Oracle ID: ed1a6d06-436b-45c0-979c-7802246eeb9e
// IMPLEMENTED — written by hand from the Oracle text.

use baylee_cards_dsl::prelude::*;
use baylee_core::generated::subtypes;

static MILLED_CREATURE: Filter = Filter::And(&[
    Filter::CREATURE,
    Filter::EnteredCurrentZoneThisTurn(Some(ZoneRef::Library)),
]);

card!(
    index = index::THE_WEAVER_KING,
    oracle_id = "ed1a6d06-436b-45c0-979c-7802246eeb9e",
    scryfall_id = "34390921-6fe4-463a-af1c-2aa5f0bfe82a",
    color_identity = ColorSet::from_slice(&[Color::Blue, Color::Black]),
    commander = CommanderRule::Legendary,
    keywords = KeywordSet::SHADOW,
    coverage = Coverage::Implemented,
    faces = &[face!(
        name = "The Weaver King",
        mana_cost = mana!("{4}{U}{B}"),
        types = TypeSet::CREATURE,
        supertypes = SupertypeSet::LEGENDARY,
        subtypes = &[subtypes::creature::HORROR, subtypes::creature::WIZARD],
        power = Some(3),
        toughness = Some(6),
    ),],
    abilities = &[triggered!(
        Trigger::DealsCombatDamageToPlayer(&Filter::This),
        &[
            Effect::Mill {
                amount: Amount::EventAmount,
                target: PlayerRel::DamagedPlayer
            },
            Effect::CaptureAffected {
                first: &[Effect::ForEachPlayer {
                    players: PlayerRel::EachOpponent,
                    effects: &[Effect::ChooseCard {
                        chooser: PlayerRel::You,
                        zone: ChooseZone::Graveyard(PlayerRel::EventPlayer),
                        filter: &MILLED_CREATURE,
                        min: 1,
                        max: Amount::Fixed(1),
                        movement: ChooseMove::None,
                        then: &[]
                    }]
                }],
                then: &[Effect::MoveAndModify {
                    subject: MoveSubject::AllInZone {
                        zone: ZoneSel::GraveyardAll,
                        filter: &Filter::IsRemembered
                    },
                    expected_origin: Some(ZoneRef::Graveyard),
                    blink: false,
                    owner_control: false,
                    tapped: false,
                    face: None,
                    counters: None,
                    modifiers: &[],
                    duration: Duration::Indefinitely,
                    attach_source: false,
                    when_source_leaves: None
                }]
            }
        ]
    ),],
);
