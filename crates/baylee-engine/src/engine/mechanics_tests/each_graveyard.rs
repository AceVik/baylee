//! "For each opponent, put a creature card from that player's graveyard that
//! was put there from their library this turn onto the battlefield under your
//! control": one choice in each graveyard, then one move.

use super::*;
use crate::zone::Zone;
use baylee_cards_dsl::{
    Amount, ChooseMove, ChooseZone, Duration, Filter, MoveSubject, PlayerRel, RepeatDomain,
    ZoneRef, ZoneSel,
};

const DRIVER: u32 = 99_785;

const MILLED: &Filter = &Filter::EnteredCurrentZoneThisTurn(Some(ZoneRef::Library));

const MILL: u32 = 0;
const RAISE: u32 = 1;
static DRIVE: &[AbilityDef] = &[
    free(
        &[Effect::Mill {
            amount: Amount::Fixed(2),
            target: PlayerRel::EachOpponent,
        }],
        None,
    ),
    free(
        &[Effect::CaptureAffected {
            first: &[Effect::RepeatEach {
                domain: RepeatDomain::EachOpponent,
                effects: &[Effect::ChooseCard {
                    chooser: PlayerRel::You,
                    zone: ChooseZone::Graveyard(PlayerRel::EventPlayer),
                    filter: MILLED,
                    min: 1,
                    max: Amount::Fixed(1),
                    movement: ChooseMove::None,
                    then: &[],
                }],
            }],
            then: &[Effect::MoveAndModify {
                subject: MoveSubject::AllInZone {
                    zone: ZoneSel::GraveyardOpponents,
                    filter: &Filter::IsRemembered,
                },
                expected_origin: Some(ZoneRef::Graveyard),
                blink: false,
                owner_control: false,
                tapped: false,
                face: None,
                counters: None,
                modifiers: &[],
                duration: Duration::Indefinitely,
                attach_source: false,
                when_source_leaves: None,
            }],
        }],
        None,
    ),
];

/// Each opponent's two cards are one question, and nothing moves before both
/// are answered.
#[test]
fn one_card_comes_out_of_every_opponents_graveyard() {
    let mut engine = bench_now(
        821,
        vec![card(
            DRIVER,
            face("Driver", "{0}", TypeSet::ARTIFACT),
            KeywordSet::EMPTY,
            DRIVE,
        )],
        [Seat::with(&[DRIVER]), Seat::default(), Seat::default()],
    );
    to_main(&mut engine, me());
    let driver = the(&engine, ZoneLocation::Battlefield, DRIVER);
    activate(&mut engine, me(), driver, MILL);
    settle(&mut engine, me());
    let yards: Vec<Vec<ObjectId>> = [1, 2]
        .map(|seat| {
            let yard = ZoneLocation::Graveyard(PlayerId::new(seat));
            engine.state().zones.list(yard).clone()
        })
        .to_vec();
    activate(&mut engine, me(), driver, RAISE);
    walk_until(&mut engine, |e| {
        matches!(e.pending(), Pending::ChooseCards { .. })
    });
    let mut chosen = Vec::new();
    for yard in &yards {
        let Pending::ChooseCards {
            player,
            options,
            min,
            max,
            ..
        } = engine.pending().clone()
        else {
            panic!("a card is chosen in every graveyard")
        };
        assert_eq!(player, me());
        assert_eq!((min, max), (1, 1));
        let sorted = |cards: &[ObjectId]| {
            let mut cards = cards.to_vec();
            cards.sort_unstable();
            cards
        };
        assert_eq!(sorted(&options), sorted(yard));
        assert!(chosen.iter().all(
            |&card| engine.state().object(card).map(|card| card.zone) == Some(Zone::Graveyard)
        ));
        chosen.push(yard[0]);
        engine
            .apply(
                me(),
                PlayerAction::ChooseObjects {
                    objects: vec![yard[0]],
                },
            )
            .expect("the card is chosen");
    }
    for card in chosen {
        let card = engine.state().object(card).expect("the card is there");
        assert_eq!((card.zone, card.controller), (Zone::Battlefield, me()));
    }
    for (seat, yard) in [1, 2].into_iter().zip(yards) {
        assert_eq!(
            engine
                .state()
                .zones
                .list(ZoneLocation::Graveyard(PlayerId::new(seat))),
            &vec![yard[1]]
        );
    }
}
