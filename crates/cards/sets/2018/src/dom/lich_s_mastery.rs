//! Lich's Mastery — {3}{B}{B}{B} — Legendary Enchantment
//! Oracle: Hexproof
//! Oracle: You can't lose the game.
//! Oracle: Whenever you gain life, draw that many cards.
//! Oracle: Whenever you lose life, for each 1 life you lost, exile a permanent you control or a card from your hand or graveyard.
//! Oracle: When Lich's Mastery leaves the battlefield, you lose the game.
//! Set: DOM #98 — Dominaria | Scryfall ID: 77f4c9cb-f364-4556-8673-4b19d52a2cff | Oracle ID: 785c306c-471c-4699-8ab2-43c253d569cf
// IMPLEMENTED — written by hand from the Oracle text.

use baylee_cards_dsl::prelude::*;

/// What life lost takes away: "a permanent you control or a card from your
/// hand or graveyard". Only a permanent has a controller to ask about.
static LOST: Filter = Filter::Or(&[
    Filter::Not(&Filter::InZone(ZoneRef::Battlefield)),
    Filter::ControlledByYou,
]);

card!(
    index = index::LICH_S_MASTERY,
    oracle_id = "785c306c-471c-4699-8ab2-43c253d569cf",
    scryfall_id = "77f4c9cb-f364-4556-8673-4b19d52a2cff",
    color_identity = ColorSet::from_slice(&[Color::Black]),
    coverage = Coverage::Implemented,
    keywords = KeywordSet::HEXPROOF,
    faces = &[face!(
        name = "Lich's Mastery",
        mana_cost = mana!("{3}{B}{B}{B}"),
        types = TypeSet::ENCHANTMENT,
        supertypes = SupertypeSet::LEGENDARY,
    ),],
    abilities = &[
        static_ability!(Filter::Any, Modifier::NamedPlayersCantLose(PlayerRel::You)),
        triggered!(
            Trigger::GainsLife(PlayerRel::You),
            &[Effect::DrawCards {
                amount: Amount::EventAmount
            }]
        ),
        // As many as the life lost, or everything there is: the least and the most
        // are the same number.
        triggered!(
            Trigger::LosesLife(PlayerRel::You),
            &[Effect::ChooseCardEx {
                chooser: PlayerRel::You,
                zone: ChooseZone::AnyOf(&[
                    ChooseZone::Battlefield,
                    ChooseZone::Hand(PlayerRel::You),
                    ChooseZone::Graveyard(PlayerRel::You)
                ]),
                filter: &LOST,
                min: u8::MAX,
                max: Amount::EventAmount,
                reveal_chosen: false,
                movement: ChooseMove::Exile,
                not_chosen_movement: ChooseMove::None,
                then: &[],
                for_unchosen: &[]
            }]
        ),
        triggered!(
            Trigger::LeavesBattlefield(&Filter::This),
            &[Effect::LoseGame]
        ),
    ],
);
