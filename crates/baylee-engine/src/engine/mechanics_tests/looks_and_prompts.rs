//! What a player is shown and told: a single card looked at and put back,
//! and a choice whose cards move only later says where they will go.

use super::*;
use crate::choice::ChoicePrompt;
use baylee_cards_dsl::{
    Amount, ChooseMove, ChooseZone, Duration, Filter, MoveSubject, PeekPickDest, PeekRestDest,
    PlayerRel, TargetSpec, ZoneRef, ZoneSel,
};

const DRIVER: u32 = 99_800;
const BEAR: u32 = 99_801;

const fn enter(subject: MoveSubject) -> Effect {
    Effect::MoveAndModify {
        subject,
        expected_origin: Some(ZoneRef::Hand),
        blink: false,
        owner_control: true,
        tapped: false,
        face: None,
        counters: None,
        modifiers: &[],
        duration: Duration::Indefinitely,
        attach_source: false,
        when_source_leaves: None,
    }
}
const fn choose(chooser: PlayerRel, then: &'static [Effect]) -> Effect {
    Effect::ChooseCard {
        chooser,
        zone: ChooseZone::Hand(chooser),
        filter: &Filter::CREATURE,
        min: 0,
        max: Amount::Fixed(255),
        movement: ChooseMove::None,
        then,
    }
}

const LOOK_AT_ONE: u32 = 0;
const ALL_TOGETHER: u32 = 1;
const AT_ONCE: u32 = 2;
const DESTROY: u32 = 3;
static DRIVE: &[AbilityDef] = &[
    free(
        &[Effect::PeekAndReveal {
            library: PlayerRel::You,
            count: Amount::Fixed(1),
            reveal_all: false,
            reveal_chosen: false,
            filter: &Filter::Any,
            min_pick: 0,
            max_pick: 0,
            picked: PeekPickDest::StayOnTop,
            rest: PeekRestDest::TopAnyOrder,
            if_picked: &[],
        }],
        None,
    ),
    free(
        &[Effect::CaptureAffected {
            first: &[Effect::ForEachPlayer {
                players: PlayerRel::EachPlayer,
                effects: &[choose(PlayerRel::EventPlayer, &[])],
            }],
            then: &[enter(MoveSubject::AllInZone {
                zone: ZoneSel::HandOf(PlayerRel::EachPlayer),
                filter: &Filter::IsRemembered,
            })],
        }],
        None,
    ),
    free(
        &[choose(
            PlayerRel::You,
            &[enter(MoveSubject::Target(TargetSpec::EventObject))],
        )],
        None,
    ),
    free(
        &[choose(
            PlayerRel::You,
            &[Effect::Destroy {
                target: TargetSpec::EventObject,
                no_regen: false,
            }],
        )],
        None,
    ),
];

fn board(ability: u32) -> Bench {
    let cards = vec![
        card(
            DRIVER,
            face("Driver", "{0}", TypeSet::ARTIFACT),
            KeywordSet::EMPTY,
            DRIVE,
        ),
        card(
            BEAR,
            creature_face("Bear", "{2}", 2, 2),
            KeywordSet::EMPTY,
            &[],
        ),
    ];
    let mut engine = bench(
        800,
        cards,
        [
            Seat::with(&[DRIVER]).holding(&[BEAR, BEAR, BEAR]),
            Seat::default().holding(&[BEAR]),
        ],
    );
    to_main(&mut engine, me());
    let driver = the(&engine, ZoneLocation::Battlefield, DRIVER);
    activate(&mut engine, me(), driver, ability);
    walk_until(&mut engine, |e| {
        !matches!(e.pending(), Pending::Priority { .. })
    });
    engine
}

fn asked(engine: &Bench) -> (PlayerId, usize, ChoicePrompt) {
    match engine.pending() {
        Pending::ChooseCards {
            player,
            options,
            prompt,
            ..
        } => (*player, options.len(), *prompt),
        other => panic!("a choice of cards, not {other:?}"),
    }
}

#[test]
fn a_single_card_to_put_back_is_looked_at() {
    let engine = board(LOOK_AT_ONE);
    assert_eq!(asked(&engine), (me(), 1, ChoicePrompt::LookAtLibrary));
}

#[test]
fn a_choice_says_what_the_cards_are_for() {
    let mut engine = board(ALL_TOGETHER);
    for (seat, cards) in [(me(), 3), (them(), 1)] {
        assert_eq!(
            asked(&engine),
            (seat, cards, ChoicePrompt::PutOntoBattlefield)
        );
        engine
            .apply(seat, PlayerAction::ChooseObjects { objects: vec![] })
            .expect("none");
    }
    assert_eq!(
        asked(&board(AT_ONCE)),
        (me(), 3, ChoicePrompt::PutOntoBattlefield)
    );
    assert_eq!(asked(&board(DESTROY)), (me(), 3, ChoicePrompt::Generic));
}
