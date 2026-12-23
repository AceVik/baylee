//! Syr Konrad, the Grim — {3}{B}{B} — Legendary Creature — Human Knight
//! Oracle: Whenever another creature dies, or a creature card is put into a graveyard from anywhere other than the battlefield, or a creature card leaves your graveyard, Syr Konrad deals 1 damage to each opponent.
//! Oracle: {1}{B}: Each player mills a card. (They each put the top card of their library into their graveyard.)
//! Set: DSC #158 — Duskmourn: House of Horror Commander | Scryfall ID: 443a4eac-f972-4027-aed4-552d4edc2ce1 | Oracle ID: 14c3ff84-1e82-4606-a433-869fc52cc382
// IMPLEMENTED — written by hand from the Oracle text.

use baylee_cards_dsl::prelude::*;
use baylee_core::generated::subtypes;

static ANOTHER_CREATURE: Filter = f!(another CREATURE);

// Another: Syr Konrad's own card, put onto the battlefield from your
// graveyard, was not there to see itself leave (CR 603.10a).
static OTHER_CREATURE_CARD_OF_YOURS: Filter = f!(another owned CREATURE);

static ONE_TO_EACH_OPPONENT: &[Effect] = &[Effect::DealDamage {
    amount: Amount::Fixed(1),
    target: TargetSpec::Player(PlayerRel::EachOpponent),
}];

card!(
    index = index::SYR_KONRAD_THE_GRIM,
    oracle_id = "14c3ff84-1e82-4606-a433-869fc52cc382",
    scryfall_id = "443a4eac-f972-4027-aed4-552d4edc2ce1",
    color_identity = ColorSet::from_slice(&[Color::Black]),
    commander = CommanderRule::Legendary,
    coverage = Coverage::Implemented,
    faces = &[face!(
        name = "Syr Konrad, the Grim",
        mana_cost = mana!("{3}{B}{B}"),
        types = TypeSet::CREATURE,
        supertypes = SupertypeSet::LEGENDARY,
        subtypes = &[subtypes::creature::HUMAN, subtypes::creature::KNIGHT],
        power = Some(5),
        toughness = Some(4),
    ),],
    abilities = &[
        // One sentence with three events: a card never causes two of them at once.
        triggered!(Trigger::Dies(&ANOTHER_CREATURE), ONE_TO_EACH_OPPONENT),
        triggered!(
            Trigger::PutIntoGraveyard {
                origin: Some(ZoneRef::NotBattlefield),
                filter: &Filter::CREATURE
            },
            ONE_TO_EACH_OPPONENT
        ),
        triggered!(
            Trigger::LeavesGraveyard(&OTHER_CREATURE_CARD_OF_YOURS),
            ONE_TO_EACH_OPPONENT
        ),
        activated!(
            cost!("{1}{B}"),
            &[Effect::Mill {
                amount: Amount::Fixed(1),
                target: PlayerRel::EachPlayer
            }]
        ),
    ],
);
