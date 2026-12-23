//! Reality Scramble — {2}{R}{R} — Sorcery
//! Oracle: Put target permanent you own on the bottom of your library. Reveal cards from the top of your library until you reveal a card that shares a card type with that permanent. Put that card onto the battlefield and the rest on the bottom of your library in a random order.
//! Oracle: Retrace (You may cast this card from your graveyard by discarding a land card in addition to paying its other costs.)
//! Set: C18 #25 — Commander 2018 | Scryfall ID: 34337c23-5dad-4ea3-84e9-aae7e34b2b17 | Oracle ID: afad2e76-4b53-4884-8f96-ba68b0808990

use baylee_cards_dsl::prelude::*;

card!(
    index = index::REALITY_SCRAMBLE,
    oracle_id = "afad2e76-4b53-4884-8f96-ba68b0808990",
    scryfall_id = "34337c23-5dad-4ea3-84e9-aae7e34b2b17",
    color_identity = ColorSet::from_slice(&[Color::Red]),
    keywords = KeywordSet::RETRACE,
    coverage = Coverage::Implemented,
    faces = &[face!(
        name = "Reality Scramble",
        mana_cost = mana!("{2}{R}{R}"),
        types = TypeSet::SORCERY,
    ),],
    abilities = &[spell!(
        &[
            Effect::PutTargetOnBottomOfLibrary,
            Effect::RevealUntilThen {
                library: PlayerRel::You,
                filter: &Filter::SharesCardTypeWithReference,
                count: Amount::Fixed(1),
                max_revealed: None,
                exile_while_revealing: false,
                found: RevealUntilFound::Battlefield {
                    tapped: false,
                    under_your_control: true
                },
                rest: RevealUntilRest::BottomRandom,
                then: &[]
            }
        ],
        targets = Some(TargetReq::one(TargetSpec::Object(&Filter::OwnedByYou)))
    )],
);
