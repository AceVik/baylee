//! Crackling Drake — {U}{U}{R}{R} — Creature — Drake
//! Oracle: Flying
//! Oracle: Crackling Drake's power is equal to the total number of instant and sorcery cards you own in exile and in your graveyard.
//! Oracle: When this creature enters, draw a card.
//! Set: RVR #174 — Ravnica Remastered | Scryfall ID: 73957e3b-504d-4ac7-a69c-0b81cb9af402 | Oracle ID: c8b4eba6-88ce-42d7-a235-5a4765a4a981
// IMPLEMENTED — written by hand from the Oracle text.

use baylee_cards_dsl::prelude::*;
use baylee_core::generated::subtypes;

static YOUR_SPELL_CARD: Filter = Filter::And(&[Filter::INSTANT_OR_SORCERY, Filter::OwnedByYou]);
static IN_EXILE: PtCount = PtCount::Of(&Amount::CountOf {
    zone: ZoneSel::ExileAll,
    filter: &YOUR_SPELL_CARD,
});
static IN_YOUR_GRAVEYARD: PtCount = PtCount::InGraveyards {
    who: PlayerRel::You,
    filter: &Filter::INSTANT_OR_SORCERY,
};

card!(
    index = index::CRACKLING_DRAKE,
    oracle_id = "c8b4eba6-88ce-42d7-a235-5a4765a4a981",
    scryfall_id = "73957e3b-504d-4ac7-a69c-0b81cb9af402",
    color_identity = ColorSet::from_slice(&[Color::Blue, Color::Red]),
    keywords = KeywordSet::FLYING,
    coverage = Coverage::Implemented,
    faces = &[face!(
        name = "Crackling Drake",
        mana_cost = mana!("{U}{U}{R}{R}"),
        types = TypeSet::CREATURE,
        subtypes = &[subtypes::creature::DRAKE],
        power = Some(0),
        toughness = Some(4),
    ),],
    abilities = &[
        static_ability!(
            Filter::This,
            Modifier::CharacteristicPTSeparate {
                power: PtCount::Sum(&IN_EXILE, &IN_YOUR_GRAVEYARD),
                toughness: PtCount::Fixed(4)
            }
        ),
        triggered!(Trigger::ETB, &[Effect::draw(1)]),
    ],
);
