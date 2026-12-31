//! Monstrosity of the Lake before the revision 9 correction. `COMPAT(rules_revision 9)`

use baylee_cards_dsl::prelude::*;
use baylee_core::generated::subtypes;

static SEARCH1: Filter = Filter::HasSubtype(subtypes::land::ISLAND);

card!(
    index = index::MONSTROSITY_OF_THE_LAKE,
    oracle_id = "c5f52c7f-5dba-4d4c-8acc-068732964031",
    scryfall_id = "d72aa8fc-6808-4865-879e-417a300c40de",
    color_identity = ColorSet::from_slice(&[Color::Blue]),
    commander = CommanderRule::Legendary,
    coverage = Coverage::Generated,
    faces = &[face!(
        name = "Monstrosity of the Lake",
        mana_cost = mana!("{4}{U}"),
        types = TypeSet::CREATURE,
        supertypes = SupertypeSet::LEGENDARY,
        subtypes = &[subtypes::creature::KRAKEN],
        power = Some(4),
        toughness = Some(6),
    ),],
    abilities = &[
        activated!(
            cost!("{2}", DiscardSelf),
            &[Effect::SearchLibrary {
                filter: &SEARCH1,
                finds: &[Find::HAND],
                optional: false
            }],
            zone = ActivationZone::Hand
        ),
        triggered!(
            Trigger::ETB,
            &[Effect::PlayerMayPayThen {
                player: PlayerRel::You,
                mana: Amount::Fixed(5),
                effects: &[Effect::CaptureAffected {
                    first: &[Effect::TapAll {
                        filter: &Filter::OPPONENT_CREATURE
                    }],
                    then: &[Effect::AddCounterFilter {
                        filter: &Filter::IsRemembered,
                        kind: CounterKind::Stun,
                        amount: Amount::Fixed(1)
                    }]
                }]
            }]
        ),
    ],
);
