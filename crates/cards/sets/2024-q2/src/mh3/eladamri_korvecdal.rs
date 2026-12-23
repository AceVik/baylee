//! Eladamri, Korvecdal — {1}{G}{G} — Legendary Creature — Elf Warrior
//! Oracle: You may look at the top card of your library any time.
//! Oracle: You may cast creature spells from the top of your library.
//! Oracle: {G}, {T}, Tap two untapped creatures you control: Reveal a card from your hand or the top card of your library. If you reveal a creature card this way, put it onto the battlefield. Activate only during your turn.
//! Set: MH3 #149 — Modern Horizons 3 | Scryfall ID: dfdabdda-bd46-4ea2-8b37-5d7f6cec6aff | Oracle ID: 9aff3d55-e25d-4f06-a783-c3aa9eb9fd50
// IMPLEMENTED — written by hand from the Oracle text.

use baylee_cards_dsl::prelude::*;
use baylee_core::generated::subtypes;

const ONTO_THE_BATTLEFIELD: Effect = Effect::MoveAndModify {
    subject: MoveSubject::Target(TargetSpec::EventObject),
    expected_origin: None,
    blink: false,
    owner_control: false,
    tapped: false,
    face: None,
    counters: None,
    modifiers: &[],
    duration: Duration::Indefinitely,
    attach_source: false,
    when_source_leaves: None,
};
const FROM_THE_HAND: Effect = Effect::RevealFromHand {
    who: PlayerRel::You,
    filter: &Filter::Any,
    min: 1,
    max: Amount::Fixed(1),
    if_revealed: &[Effect::IfEventObjectMatches {
        filter: &Filter::CREATURE,
        then: &[ONTO_THE_BATTLEFIELD],
    }],
};
const FROM_THE_TOP: Effect = Effect::RevealTop {
    player: PlayerRel::You,
    count: Amount::Fixed(1),
    filter: &Filter::CREATURE,
    if_matches: &[ONTO_THE_BATTLEFIELD],
    otherwise: &[],
};

card!(
    index = index::ELADAMRI_KORVECDAL,
    oracle_id = "9aff3d55-e25d-4f06-a783-c3aa9eb9fd50",
    scryfall_id = "dfdabdda-bd46-4ea2-8b37-5d7f6cec6aff",
    color_identity = ColorSet::from_slice(&[Color::Green]),
    commander = CommanderRule::Legendary,
    coverage = Coverage::Implemented,
    faces = &[face!(
        name = "Eladamri, Korvecdal",
        mana_cost = mana!("{1}{G}{G}"),
        types = TypeSet::CREATURE,
        supertypes = SupertypeSet::LEGENDARY,
        subtypes = &[subtypes::creature::ELF, subtypes::creature::WARRIOR],
        power = Some(3),
        toughness = Some(3),
    ),],
    abilities = &[
        static_ability!(Filter::Any, Modifier::LookAtLibraryTop),
        static_ability!(
            Filter::And(&[Filter::CREATURE, Filter::NONLAND]),
            Modifier::MayCastWithAltCost {
                who: PlayerRel::You,
                zones: AltCastZones::TopOfLibrary,
                grant_zone_permission: true,
                allow_lands: false,
                with_flash: false,
                max_mana_value: None,
                once_per_turn: false,
                price: AltCastPrice::Normal
            }
        ),
        activated!(
            cost!(
                "{G}",
                TapSelf,
                TapOther(&Filter::YOUR_CREATURE),
                TapOther(&Filter::YOUR_CREATURE)
            ),
            // What can't be done can't be chosen: with an empty hand it is the top
            // card, with an empty library a card from the hand.
            &[Effect::IfCondition {
                condition: Condition::HandSizeAtMost(0),
                then: &[FROM_THE_TOP],
                otherwise: &[Effect::IfCondition {
                    condition: Condition::AmountAtLeast(Amount::LibrarySize(PlayerRel::You), 1),
                    then: &[Effect::ChooseOne {
                        choices: &[FROM_THE_HAND, FROM_THE_TOP]
                    }],
                    otherwise: &[FROM_THE_HAND]
                }]
            }],
            condition = Some(Condition::YourTurn)
        ),
    ],
);
