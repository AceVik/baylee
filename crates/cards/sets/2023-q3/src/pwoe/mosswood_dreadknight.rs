//! Mosswood Dreadknight // Dread Whispers — {1}{G} — Creature — Human Knight // Sorcery — Adventure
//! Oracle: Trample
//! Oracle: When this creature dies, you may cast it from your graveyard as an Adventure until the end of your next turn.
//! Oracle: You draw a card and you lose 1 life. (Then exile this card. You may cast the creature later from exile.)
//! Set: WOE #231 — Wilds of Eldraine | Scryfall ID: 9869ac70-5907-45fa-952c-31aef70c5066 | Oracle ID: 5783facf-d26e-4aae-a753-b9dc553361c1
//! Face: Mosswood Dreadknight — {1}{G} — Creature — Human Knight
//! Face: Dread Whispers — {1}{B} — Sorcery — Adventure
// IMPLEMENTED — written by hand from the Oracle text.

use baylee_cards_dsl::prelude::*;
use baylee_core::generated::subtypes;

card!(
    index = index::MOSSWOOD_DREADKNIGHT,
    oracle_id = "5783facf-d26e-4aae-a753-b9dc553361c1",
    scryfall_id = "9869ac70-5907-45fa-952c-31aef70c5066",
    color_identity = ColorSet::from_slice(&[Color::Black, Color::Green]),
    coverage = Coverage::Implemented,
    faces = &[
        face!(
            name = "Mosswood Dreadknight",
            mana_cost = mana!("{1}{G}"),
            types = TypeSet::CREATURE,
            subtypes = &[subtypes::creature::HUMAN, subtypes::creature::KNIGHT],
            power = Some(3),
            toughness = Some(2),
            keywords = KeywordSet::TRAMPLE,
            abilities = &[triggered!(
                Trigger::Dies(&Filter::This),
                &[Effect::PermitDeadCard(
                    ExilePermission::cast(PlayWindow::ThroughYourNextTurn)
                        .with_spell_types(TypeSet::SORCERY)
                )]
            ),],
        ),
        face!(
            name = "Dread Whispers",
            mana_cost = mana!("{1}{B}"),
            types = TypeSet::SORCERY,
            subtypes = &[subtypes::spell::ADVENTURE],
            adventure = true,
            abilities = &[spell!(&[
                Effect::draw(1),
                Effect::LoseLife {
                    amount: Amount::Fixed(1),
                    target: PlayerRel::You,
                },
            ]),],
        ),
    ],
);
