//! Gorma, the Gullet — {1}{B}{G} — Legendary Creature — Pest Frog
//! Oracle: Lifelink
//! Oracle: Whenever another creature you control dies, put a +1/+1 counter on Gorma.
//! Oracle: Nontoken creatures you control enter with an additional +1/+1 counter on them for each creature that died under your control this turn.
//! Set: SOC #3 — Secrets of Strixhaven Commander | Scryfall ID: 86f97dd8-8647-4938-aee0-690bb715f88b | Oracle ID: ae5f30cc-a22e-4fbb-9510-e9429de3623c
// IMPLEMENTED — written by hand from the Oracle text.

use baylee_cards_dsl::prelude::*;
use baylee_core::generated::subtypes;

static NONTOKEN_CREATURE: Filter = Filter::And(&[
    Filter::CREATURE,
    Filter::ControlledByYou,
    Filter::Not(&Filter::IsToken),
]);
// As they last existed on the battlefield: whose they were there is what counts, not whose graveyard they went to.
static DIED_UNDER_YOU: Amount = Amount::EnteredThisTurn {
    filter: &Filter::YOUR_CREATURE,
    from: Some(ZoneRef::Battlefield),
    to: ZoneRef::Graveyard,
    owner_or_ctrl: PlayerRel::EachPlayer,
    exclude_source: false,
};

card!(
    index = index::GORMA_THE_GULLET,
    oracle_id = "ae5f30cc-a22e-4fbb-9510-e9429de3623c",
    scryfall_id = "86f97dd8-8647-4938-aee0-690bb715f88b",
    color_identity = ColorSet::from_slice(&[Color::Black, Color::Green]),
    commander = CommanderRule::Legendary,
    keywords = KeywordSet::LIFELINK,
    coverage = Coverage::Implemented,
    faces = &[face!(
        name = "Gorma, the Gullet",
        mana_cost = mana!("{1}{B}{G}"),
        types = TypeSet::CREATURE,
        supertypes = SupertypeSet::LEGENDARY,
        subtypes = &[subtypes::creature::PEST, subtypes::creature::FROG],
        power = Some(1),
        toughness = Some(1)
    )],
    abilities = &[
        triggered!(
            Trigger::Dies(&Filter::ANOTHER_CREATURE_YOU_CONTROL),
            &[Effect::AddCounter {
                kind: CounterKind::P1P1,
                amount: Amount::Fixed(1)
            }]
        ),
        static_ability!(
            NONTOKEN_CREATURE,
            Modifier::AdditionalCounterOnEntryByCount {
                kind: CounterKind::P1P1,
                count: PtCount::Of(&DIED_UNDER_YOU)
            }
        )
    ],
);
