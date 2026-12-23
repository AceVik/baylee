//! Jace, Architect of Thought — {2}{U}{U} — Legendary Planeswalker — Jace
//! Oracle: +1: Until your next turn, whenever a creature an opponent controls attacks, it gets -1/-0 until end of turn.
//! Oracle: −2: Reveal the top three cards of your library. An opponent separates those cards into two piles. Put one pile into your hand and the other on the bottom of your library in any order.
//! Oracle: −8: For each player, search that player's library for a nonland card and exile it, then that player shuffles. You may cast those cards without paying their mana costs.
//! Set: CMM #851 — Commander Masters | Scryfall ID: 7051cdfa-509e-4d84-bbae-f77556c861e4 | Oracle ID: 2274c7ae-5a40-4fd4-a4ac-6f56b23034e4
// IMPLEMENTED — written by hand from the Oracle text.

use baylee_cards_dsl::prelude::*;
use baylee_core::generated::subtypes;

static CARDS_EXILED_THIS_WAY: Filter = Filter::And(&[Filter::NONLAND, Filter::IsRemembered]);

card!(
    index = index::JACE_ARCHITECT_OF_THOUGHT,
    oracle_id = "2274c7ae-5a40-4fd4-a4ac-6f56b23034e4",
    scryfall_id = "7051cdfa-509e-4d84-bbae-f77556c861e4",
    color_identity = ColorSet::from_slice(&[Color::Blue]),
    coverage = Coverage::Implemented,
    faces = &[face!(
        name = "Jace, Architect of Thought",
        mana_cost = mana!("{2}{U}{U}"),
        types = TypeSet::PLANESWALKER,
        supertypes = SupertypeSet::LEGENDARY,
        subtypes = &[subtypes::planeswalker::JACE],
        loyalty = Some(4),
    ),],
    abilities = &[
        loyalty!(
            1,
            &[Effect::RegisterDelayedTrigger {
                when: DelayedTriggerWhen::OnTrigger {
                    trigger: &Trigger::Attacks(&Filter::OPPONENT_CREATURE),
                    watch: TriggerRemember::None,
                    duration: DelayedDuration::UntilYourNextTurn
                },
                condition: None,
                targets: None,
                remember: TriggerRemember::None,
                effects: &[Effect::PumpEventObject {
                    power: Amount::NegXFixed(1),
                    toughness: Amount::Fixed(0),
                    keywords: KeywordSet::EMPTY,
                    duration: Duration::UntilEndOfTurn
                }]
            }]
        ),
        loyalty!(
            -2,
            &[Effect::RevealUntilThen {
                library: PlayerRel::You,
                filter: &Filter::Any,
                count: Amount::Fixed(3),
                max_revealed: Some(Amount::Fixed(3)),
                exile_while_revealing: false,
                found: RevealUntilFound::StayInLibrary,
                rest: RevealUntilRest::StayInLibrary,
                then: &[Effect::SeparateIntoTwoPiles {
                    separator: PlayerRel::Opponent,
                    pile_chooser: PlayerRel::You,
                    zone: ZoneSel::LibraryYou,
                    filter: &Filter::Any,
                    only_found: true,
                    chosen_pile: &[Effect::ChooseCardEx {
                        chooser: PlayerRel::You,
                        zone: ChooseZone::Found,
                        filter: &Filter::Any,
                        min: 0,
                        max: Amount::Fixed(0),
                        reveal_chosen: false,
                        movement: ChooseMove::None,
                        not_chosen_movement: ChooseMove::Hand,
                        then: &[],
                        for_unchosen: &[]
                    }],
                    unchosen_pile: &[Effect::ChooseCardEx {
                        chooser: PlayerRel::You,
                        zone: ChooseZone::Found,
                        filter: &Filter::Any,
                        min: 0,
                        max: Amount::Fixed(0),
                        reveal_chosen: false,
                        movement: ChooseMove::None,
                        not_chosen_movement: ChooseMove::BottomOfLibraryChosenOrder,
                        then: &[],
                        for_unchosen: &[]
                    }]
                }]
            }]
        ),
        loyalty!(
            -8,
            &[Effect::CaptureAffected {
                first: &[Effect::ForEachPlayer {
                    players: PlayerRel::EachPlayer,
                    effects: &[Effect::SearchLibraryOf {
                        library: PlayerRel::EventPlayer,
                        owner_searches: false,
                        filter: &Filter::NONLAND,
                        mana_value: None,
                        finds: &[Find::EXILE],
                        optional: false
                    }]
                }],
                then: &[Effect::Play {
                    source: PlaySource::Zone {
                        zone: ZoneRef::Exile,
                        owner: PlayerRel::EachPlayer
                    },
                    filter: &CARDS_EXILED_THIS_WAY,
                    controller: PlayerRel::You,
                    count: PlayCount::All,
                    cost: PlayCostMode::WithoutPayingManaCost,
                    cast_only: true,
                    copy: false,
                    exile_instead_of_graveyard: false,
                    optional: true
                }]
            }]
        ),
    ],
);
