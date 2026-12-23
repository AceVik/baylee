//! Tales of the Ancestors — {3}{U} — Sorcery
//! Oracle: Each player with fewer cards in hand than the player with the most cards in hand draws cards equal to the difference.
//! Oracle: Foretell {1}{U} (During your turn, you may pay {2} and exile this card from your hand face down. Cast it on a later turn for its foretell cost.)
//! Set: KHC #8 — Kaldheim Commander | Scryfall ID: c286a74c-3714-4190-8322-84b161debe39 | Oracle ID: 49e3c192-862f-483e-abd1-e22863ea88dd
// IMPLEMENTED — written by hand from the Oracle text.

use baylee_cards_dsl::prelude::*;

static MOST_CARDS_IN_A_HAND: Amount = Amount::Sum {
    left: &Amount::HandSize(PlayerRel::You),
    right: &Amount::Difference {
        left: &Amount::HighestOpponentHandSize,
        right: &Amount::HandSize(PlayerRel::You),
    },
};

card!(
    index = index::TALES_OF_THE_ANCESTORS,
    oracle_id = "49e3c192-862f-483e-abd1-e22863ea88dd",
    scryfall_id = "c286a74c-3714-4190-8322-84b161debe39",
    color_identity = ColorSet::from_slice(&[Color::Blue]),
    coverage = Coverage::Implemented,
    faces = &[face!(
        name = "Tales of the Ancestors",
        mana_cost = mana!("{3}{U}"),
        types = TypeSet::SORCERY,
        foretell = Some(mana!("{1}{U}")),
    ),],
    abilities = &[spell!(&[Effect::DrawCardsFor {
        who: PlayerRel::EachPlayer,
        amount: Amount::Difference {
            left: &MOST_CARDS_IN_A_HAND,
            right: &Amount::HandSize(PlayerRel::Recipient)
        }
    }]),],
);
