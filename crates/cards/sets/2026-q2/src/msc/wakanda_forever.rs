//! Wakanda Forever! — {4}{G}{G} — Sorcery
//! Oracle: Reveal the top six cards of your library. You may put a permanent card from among them onto the battlefield with an indestructible counter on it. You may put a permanent card from among them into your hand. Put the rest into your graveyard.
//! Set: MSC #71 — Marvel Super Heroes Commander | Scryfall ID: 8b893d46-25f0-4c6a-b9a3-ff25277be918 | Oracle ID: b8add484-8ed1-4a1c-aff9-dec65d60e4b1
// IMPLEMENTED — written by hand from the Oracle text.

use baylee_cards_dsl::prelude::*;

static PERMANENT_CARD: Filter = Filter::HasType(
    TypeSet::ARTIFACT
        .union(TypeSet::BATTLE)
        .union(TypeSet::CREATURE)
        .union(TypeSet::ENCHANTMENT)
        .union(TypeSet::LAND)
        .union(TypeSet::PLANESWALKER),
);

card!(
    index = index::WAKANDA_FOREVER,
    oracle_id = "b8add484-8ed1-4a1c-aff9-dec65d60e4b1",
    scryfall_id = "8b893d46-25f0-4c6a-b9a3-ff25277be918",
    color_identity = ColorSet::from_slice(&[Color::Green]),
    coverage = Coverage::Implemented,
    faces = &[face!(
        name = "Wakanda Forever!",
        mana_cost = mana!("{4}{G}{G}"),
        types = TypeSet::SORCERY,
    ),],
    abilities = &[spell!(&[Effect::CaptureAffected {
        first: &[Effect::RevealTop {
            player: PlayerRel::You,
            count: Amount::Fixed(6),
            filter: &Filter::Any,
            if_matches: &[],
            otherwise: &[]
        }],
        then: &[
            Effect::ChooseCardEx {
                chooser: PlayerRel::You,
                zone: ChooseZone::Remembered,
                filter: &PERMANENT_CARD,
                min: 0,
                max: Amount::Fixed(1),
                reveal_chosen: false,
                movement: ChooseMove::None,
                not_chosen_movement: ChooseMove::None,
                then: &[Effect::MoveAndModify {
                    subject: MoveSubject::Target(TargetSpec::EventObject),
                    expected_origin: Some(ZoneRef::Library),
                    blink: false,
                    owner_control: false,
                    tapped: false,
                    face: None,
                    counters: Some((CounterKind::Indestructible, Amount::Fixed(1))),
                    modifiers: &[],
                    duration: Duration::Indefinitely,
                    attach_source: false,
                    when_source_leaves: None
                }],
                for_unchosen: &[]
            },
            Effect::ChooseCardEx {
                chooser: PlayerRel::You,
                zone: ChooseZone::Remembered,
                filter: &PERMANENT_CARD,
                min: 0,
                max: Amount::Fixed(1),
                reveal_chosen: false,
                movement: ChooseMove::Hand,
                not_chosen_movement: ChooseMove::None,
                then: &[],
                for_unchosen: &[]
            },
            Effect::ChooseCardEx {
                chooser: PlayerRel::You,
                zone: ChooseZone::Remembered,
                filter: &Filter::Any,
                min: 0,
                max: Amount::Fixed(0),
                reveal_chosen: false,
                movement: ChooseMove::None,
                not_chosen_movement: ChooseMove::Graveyard,
                then: &[],
                for_unchosen: &[]
            },
        ]
    }]),],
);
