//! Faldorn, Dread Wolf Herald — {1}{R}{G} — Legendary Creature — Human Druid
//! Oracle: Whenever you cast a spell from exile or a land you control enters from exile, create a 2/2 green Wolf creature token.
//! Oracle: {1}, {T}, Discard a card: Exile the top card of your library. You may play it this turn.
//! Set: CLB #647 — Commander Legends: Battle for Baldur's Gate | Scryfall ID: 213e530e-33a9-4358-b43b-4a276a7e7190 | Oracle ID: d8e6294d-51cc-44ff-8bc6-b0a168e4f423
// IMPLEMENTED — written by hand from the Oracle text.

use crate::generated_tokens;
use baylee_cards_dsl::prelude::*;
use baylee_core::generated::subtypes;

static SPELL_FROM_EXILE: Filter = Filter::And(&[
    Filter::ControlledByYou,
    Filter::CastFromZone(ZoneRef::Exile),
]);

static LAND_FROM_EXILE: Filter = Filter::And(&[
    Filter::LAND,
    Filter::ControlledByYou,
    Filter::EnteredCurrentZoneThisTurn(Some(ZoneRef::Exile)),
]);

const A_WOLF: Effect = Effect::CreateToken {
    token: &generated_tokens::WOLF_2_2_GREEN,
};

card!(
    index = index::FALDORN_DREAD_WOLF_HERALD,
    oracle_id = "d8e6294d-51cc-44ff-8bc6-b0a168e4f423",
    scryfall_id = "213e530e-33a9-4358-b43b-4a276a7e7190",
    color_identity = ColorSet::from_slice(&[Color::Green, Color::Red]),
    commander = CommanderRule::Legendary,
    coverage = Coverage::Implemented,
    faces = &[face!(
        name = "Faldorn, Dread Wolf Herald",
        mana_cost = mana!("{1}{R}{G}"),
        types = TypeSet::CREATURE,
        supertypes = SupertypeSet::LEGENDARY,
        subtypes = &[subtypes::creature::HUMAN, subtypes::creature::DRUID],
        power = Some(3),
        toughness = Some(3),
    ),],
    abilities = &[
        triggered!(Trigger::SpellCast(&SPELL_FROM_EXILE), &[A_WOLF]),
        triggered!(Trigger::EntersBattlefield(&LAND_FROM_EXILE), &[A_WOLF]),
        activated!(
            cost!("{1}", TapSelf, Discard(&Filter::Any)),
            &[Effect::ExileTopToPlay {
                who: PlayerRel::You,
                play: ExilePlay {
                    count: 1,
                    window: PlayWindow::ThisTurn,
                    free: false,
                    mana_any_type: false,
                    spell_types: None
                }
            }]
        ),
    ],
);
