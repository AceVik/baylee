//! Worlds Within Worlds — {5}{G}{U} — Sorcery
//! Oracle: Exile all creatures. Each player may put any number of creature cards from their hand onto the battlefield. Then put all cards exiled this way into their owners' hands. Exile Worlds Within Worlds.
//! Set: MSH #241 — Marvel Super Heroes | Scryfall ID: 4765e39c-cbf2-4605-9bf1-3baad7d92cfb | Oracle ID: e25062ba-7176-4d59-ac3e-26d19b26f02a
// IMPLEMENTED — written by hand from the Oracle text.

use baylee_cards_dsl::prelude::*;

/// Every player chooses in turn order, then all the cards enter at once
/// (CR 101.4).
const EACH_PLAYER_PUTS_CREATURES: Effect = Effect::CaptureAffected {
    first: &[Effect::ForEachPlayer {
        players: PlayerRel::EachPlayer,
        effects: &[Effect::ChooseCard {
            chooser: PlayerRel::EventPlayer,
            zone: ChooseZone::Hand(PlayerRel::EventPlayer),
            filter: &Filter::CREATURE,
            min: 0,
            max: Amount::Fixed(255),
            movement: ChooseMove::None,
            then: &[],
        }],
    }],
    then: &[Effect::MoveAndModify {
        subject: MoveSubject::AllInZone {
            zone: ZoneSel::HandOf(PlayerRel::EachPlayer),
            filter: &Filter::IsRemembered,
        },
        expected_origin: Some(ZoneRef::Hand),
        blink: false,
        owner_control: true,
        tapped: false,
        face: None,
        counters: None,
        modifiers: &[],
        duration: Duration::Indefinitely,
        attach_source: false,
        when_source_leaves: None,
    }],
};

card!(
    index = index::WORLDS_WITHIN_WORLDS,
    oracle_id = "e25062ba-7176-4d59-ac3e-26d19b26f02a",
    scryfall_id = "4765e39c-cbf2-4605-9bf1-3baad7d92cfb",
    color_identity = ColorSet::from_slice(&[Color::Blue, Color::Green]),
    coverage = Coverage::Implemented,
    faces = &[face!(
        name = "Worlds Within Worlds",
        mana_cost = mana!("{5}{G}{U}"),
        types = TypeSet::SORCERY,
    ),],
    abilities = &[spell!(&[
        Effect::CaptureAffected {
            first: &[Effect::ExileAll {
                filter: &Filter::CREATURE,
                linked: false
            }],
            then: &[
                EACH_PLAYER_PUTS_CREATURES,
                Effect::MoveRemembered(ChooseMove::Hand)
            ]
        },
        Effect::ExileSource,
    ]),],
);
