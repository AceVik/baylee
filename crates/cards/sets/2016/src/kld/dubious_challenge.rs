//! Dubious Challenge — {3}{G} — Sorcery
//! Oracle: Look at the top ten cards of your library, exile up to two creature cards from among them, then shuffle. Target opponent may choose one of the exiled cards and put it onto the battlefield under their control. Put the rest onto the battlefield under your control.
//! Set: KLD #152 — Kaladesh | Scryfall ID: 92965a78-277d-4a27-8174-fc2564bd1ee3 | Oracle ID: f73bf7c5-e43d-4684-8588-2fb400f2ca31
// IMPLEMENTED — written by hand from the Oracle text.

use baylee_cards_dsl::prelude::*;

card!(
    index = index::DUBIOUS_CHALLENGE,
    oracle_id = "f73bf7c5-e43d-4684-8588-2fb400f2ca31",
    scryfall_id = "92965a78-277d-4a27-8174-fc2564bd1ee3",
    color_identity = ColorSet::from_slice(&[Color::Green]),
    coverage = Coverage::Implemented,
    faces = &[face!(
        name = "Dubious Challenge",
        mana_cost = mana!("{3}{G}"),
        types = TypeSet::SORCERY,
    ),],
    abilities = &[spell!(
        &[Effect::CaptureAffected {
            first: &[Effect::PeekAndReveal {
                library: PlayerRel::You,
                count: Amount::Fixed(10),
                reveal_all: false,
                reveal_chosen: false,
                filter: &Filter::CREATURE,
                min_pick: 0,
                max_pick: 2,
                picked: PeekPickDest::Exile,
                rest: PeekRestDest::StayInOrder,
                if_picked: &[]
            }],
            then: &[
                Effect::ShuffleLibrary {
                    who: PlayerRel::You
                },
                Effect::ChooseCardEx {
                    chooser: PlayerRel::Chosen,
                    zone: ChooseZone::Remembered,
                    filter: &Filter::Any,
                    min: 0,
                    max: Amount::Fixed(1),
                    reveal_chosen: false,
                    movement: ChooseMove::None,
                    not_chosen_movement: ChooseMove::None,
                    then: &[Effect::AsPlayer {
                        who: PlayerRel::Chosen,
                        effects: &[Effect::MoveAndModify {
                            subject: MoveSubject::Target(TargetSpec::EventObject),
                            expected_origin: Some(ZoneRef::Exile),
                            blink: false,
                            owner_control: false,
                            tapped: false,
                            face: None,
                            counters: None,
                            modifiers: &[],
                            duration: Duration::Indefinitely,
                            attach_source: false,
                            when_source_leaves: None
                        }]
                    }],
                    for_unchosen: &[]
                },
                Effect::MoveAndModify {
                    subject: MoveSubject::AllInZone {
                        zone: ZoneSel::ExileAll,
                        filter: &Filter::IsRemembered
                    },
                    expected_origin: Some(ZoneRef::Exile),
                    blink: false,
                    owner_control: false,
                    tapped: false,
                    face: None,
                    counters: None,
                    modifiers: &[],
                    duration: Duration::Indefinitely,
                    attach_source: false,
                    when_source_leaves: None
                }
            ]
        }],
        targets = Some(TargetReq::one(TargetSpec::AnyOpponent))
    ),],
);
