//! What a card says of the cards it turned over or looked at: suspended in
//! exile (CR 702.62b), one of two things done (CR 608.2d), counted by mana
//! value, cast "from among them", returned after they paid a cost.
use super::synthetic::walk_past;
use super::*;
use crate::object::Rider;
use crate::zone::{Zone, ZonePosition};
use baylee_cards_dsl::{
    Amount, ChooseMove, ChooseZone, CounterKind, DelayedStep, DelayedTriggerWhen, Duration,
    ExilePermission, Filter, MoveSubject, PeekPickDest, PeekRestDest, PlayCostMode, PlayCount,
    PlaySource, PlayWindow, PlayerRel, RevealUntilFound, RevealUntilRest, TargetReq, TargetSpec,
    TriggerRemember, ZoneRef, ZoneSel, spell,
};

const DELAYER: u32 = 8640;
const SPY: u32 = 8641;
const DREAMER: u32 = 8642;
const CUBE: u32 = 8643;
const GUARDIAN: u32 = 8644;
const PILOT: u32 = 8645;
const SCOUT: u32 = 8646;
const CHEAP: u32 = 8647;
const DEAR: u32 = 8648;
const FIELD: u32 = 8649;
const BEAST: u32 = 8650;
const SONG: u32 = 8651;
const RIBBON: u32 = 8652;

static NONLAND: Filter = Filter::Not(&Filter::LAND);
static ROOMS: Filter = Filter::And(&[
    Filter::LAND,
    Filter::OwnedBy(PlayerRel::EventPlayer),
    Filter::InZone(ZoneRef::Exile),
]);

const fn exile_until(library: PlayerRel, then: &'static [Effect]) -> Effect {
    Effect::RevealUntilThen {
        library,
        filter: &NONLAND,
        count: Amount::Fixed(1),
        max_revealed: None,
        exile_while_revealing: true,
        found: RevealUntilFound::Exile,
        rest: RevealUntilRest::Exile,
        then,
    }
}

/// "Exile cards from the top of your library until you exile a nonland card.
/// Put two time counters on that card. If it doesn't have suspend, it gains
/// suspend."
static DELAY: &[Effect] = &[exile_until(
    PlayerRel::You,
    &[Effect::SuspendCard {
        target: TargetSpec::EventObject,
        counters: Amount::Fixed(2),
    }],
)];

/// "That player exiles cards … until they exile a nonland card. You may put
/// a +1/+1 counter on this creature. If you don't, you may cast the exiled
/// nonland card until end of turn."
static SPYING: &[Effect] = &[Effect::CaptureAffected {
    first: &[exile_until(PlayerRel::Opponent, &[])],
    then: &[Effect::MayDoElse {
        then: &[Effect::AddCounterSource {
            kind: CounterKind::P1P1,
            amount: Amount::Fixed(1),
        }],
        otherwise: &[Effect::GrantRememberedExilePermission {
            filter: &NONLAND,
            permission: ExilePermission::cast(PlayWindow::ThisTurn),
        }],
    }],
}];

/// "Each opponent exiles cards from the top of their library until they have
/// exiled cards with total mana value 5 or greater this way."
static DREAMING: &[Effect] = &[Effect::ForEachPlayer {
    players: PlayerRel::EachOpponent,
    effects: &[Effect::ExileUntilManaValue {
        library: PlayerRel::EventPlayer,
        at_least: 5,
    }],
}];

const fn among(filter: &'static Filter, min: u8, max: u32, movement: ChooseMove) -> Effect {
    Effect::ChooseCardEx {
        chooser: PlayerRel::You,
        zone: ChooseZone::Remembered,
        filter,
        min,
        max: Amount::Fixed(max),
        reveal_chosen: false,
        movement,
        not_chosen_movement: ChooseMove::None,
        then: &[],
        for_unchosen: &[],
    }
}

/// "Look at the top three cards of your library. You may cast a spell from
/// among them with mana value less than or equal to the number of artifacts
/// you control without paying its mana cost. Put the rest on the bottom of
/// your library in a random order."
static CUBING: &[Effect] = &[Effect::CaptureAffected {
    first: &[Effect::PeekAndReveal {
        library: PlayerRel::You,
        count: Amount::Fixed(3),
        reveal_all: false,
        reveal_chosen: false,
        filter: &Filter::Any,
        min_pick: 0,
        max_pick: 0,
        picked: PeekPickDest::StayOnTop,
        rest: PeekRestDest::StayInOrder,
        if_picked: &[],
    }],
    then: &[
        Effect::Play {
            source: PlaySource::Remembered,
            filter: &NONLAND,
            controller: PlayerRel::You,
            count: PlayCount::One,
            cost: PlayCostMode::WithoutPayingIfManaValueWithin(&Amount::CountOf {
                filter: &Filter::ARTIFACT,
                zone: ZoneSel::Battlefield,
            }),
            cast_only: true,
            copy: false,
            exile_instead_of_graveyard: false,
            optional: true,
        },
        Effect::ChooseCardEx {
            chooser: PlayerRel::You,
            zone: ChooseZone::Remembered,
            filter: &Filter::InZone(ZoneRef::Library),
            min: 0,
            max: Amount::Fixed(0),
            reveal_chosen: false,
            movement: ChooseMove::None,
            not_chosen_movement: ChooseMove::BottomOfLibraryRandom,
            then: &[],
            for_unchosen: &[],
        },
    ],
}];

/// "Return that card to the battlefield under its owner's control at the
/// beginning of the next end step."
static RETURNING: &[Effect] = &[Effect::RegisterDelayedTrigger {
    when: DelayedTriggerWhen::AtStep {
        step: DelayedStep::EndStep,
        whose: None,
        this_turn_only: false,
        recurring: false,
    },
    condition: None,
    targets: None,
    remember: TriggerRemember::SacrificedObject,
    effects: &[Effect::MoveAndModify {
        subject: MoveSubject::Target(TargetSpec::EventObject),
        expected_origin: None,
        blink: false,
        owner_control: true,
        tapped: false,
        face: None,
        counters: None,
        modifiers: &[],
        duration: Duration::Indefinitely,
        attach_source: false,
        when_source_leaves: None,
    }],
}];

/// "Each opponent exiles the top two cards of their library. For each
/// opponent, choose a land card that player owns exiled this way. You may
/// play the chosen cards for as long as they remain exiled."
static PILOTING: &[Effect] = &[Effect::CaptureAffected {
    first: &[Effect::ForEachPlayer {
        players: PlayerRel::EachOpponent,
        effects: &[Effect::ExileTop {
            who: PlayerRel::EventPlayer,
            count: Amount::Fixed(2),
        }],
    }],
    then: &[Effect::ForEachPlayer {
        players: PlayerRel::EachOpponent,
        effects: &[Effect::CaptureAffected {
            first: &[among(&ROOMS, 1, 1, ChooseMove::None)],
            then: &[Effect::GrantRememberedExilePermission {
                filter: &Filter::Any,
                permission: ExilePermission::play(PlayWindow::WhileExiled),
            }],
        }],
    }],
}];

/// "Reveal cards from the top of your library until you reveal two creature
/// cards. Put those onto the battlefield and the rest on the bottom of your
/// library in a random order. Sacrifice them at the beginning of your next
/// end step."
static SCOUTING: &[Effect] = &[Effect::RevealUntilThen {
    library: PlayerRel::You,
    filter: &Filter::CREATURE,
    count: Amount::Fixed(2),
    max_revealed: None,
    exile_while_revealing: false,
    found: RevealUntilFound::Battlefield {
        tapped: false,
        under_your_control: true,
    },
    rest: RevealUntilRest::BottomRandom,
    then: &[Effect::RepeatEachObject {
        zone: ZoneSel::Battlefield,
        filter: &Filter::Any,
        only_found: true,
        then: &[Effect::RegisterDelayedTrigger {
            when: DelayedTriggerWhen::AtStep {
                step: DelayedStep::EndStep,
                whose: Some(PlayerRel::You),
                this_turn_only: false,
                recurring: false,
            },
            condition: None,
            targets: None,
            remember: TriggerRemember::EventObject,
            effects: &[Effect::IfEventObjectMatches {
                filter: &Filter::ControlledByYou,
                then: &[Effect::SacrificeEvent],
            }],
        }],
    }],
}];

const fn found(
    filter: &'static Filter,
    max: u32,
    movement: ChooseMove,
    rest: ChooseMove,
) -> Effect {
    Effect::ChooseCardEx {
        chooser: PlayerRel::You,
        zone: ChooseZone::Found,
        filter,
        min: 0,
        max: Amount::Fixed(max),
        reveal_chosen: false,
        movement,
        not_chosen_movement: rest,
        then: &[],
        for_unchosen: &[],
    }
}

/// "Reveal cards from the top of your library until you reveal an enchantment
/// card. You may put that card onto the battlefield. If you don't, put it
/// into your hand. Put the rest on the bottom of your library in a random
/// order."
static SINGING: &[Effect] = &[Effect::RevealUntilThen {
    library: PlayerRel::You,
    filter: &Filter::ENCHANTMENT,
    count: Amount::Fixed(1),
    max_revealed: None,
    exile_while_revealing: false,
    found: RevealUntilFound::StayInLibrary,
    rest: RevealUntilRest::BottomRandom,
    then: &[
        found(
            &Filter::Any,
            1,
            ChooseMove::Battlefield { tapped: false },
            ChooseMove::Hand,
        ),
        found(
            &Filter::InZone(ZoneRef::Library),
            0,
            ChooseMove::None,
            ChooseMove::Hand,
        ),
    ],
}];

static SONG_ABILITIES: &[AbilityDef] = &[free(SINGING, None)];
static RIBBON_ABILITIES: &[AbilityDef] = &[spell!(
    &[Effect::AttachSelf {
        target: TargetSpec::Object(&Filter::CREATURE),
    }],
    targets = Some(TargetReq::one(TargetSpec::Object(&Filter::CREATURE)))
)];
static DELAYER_ABILITIES: &[AbilityDef] = &[free(DELAY, None)];
static SPY_ABILITIES: &[AbilityDef] = &[free(SPYING, None)];
static DREAMER_ABILITIES: &[AbilityDef] = &[free(DREAMING, None)];
static CUBE_ABILITIES: &[AbilityDef] = &[free(CUBING, None)];
static PILOT_ABILITIES: &[AbilityDef] = &[free(PILOTING, None)];
static SCOUT_ABILITIES: &[AbilityDef] = &[free(SCOUTING, None)];
static GUARDIAN_ABILITIES: &[AbilityDef] = &[paid(
    Cost {
        parts: &[CostPart::Sacrifice(&Filter::CREATURE)],
        ..Cost::FREE
    },
    RETURNING,
    None,
)];

fn cards() -> Vec<&'static CardDef> {
    let make = |index, name, cost, types, abilities| {
        card(index, face(name, cost, types), KeywordSet::EMPTY, abilities)
    };
    vec![
        make(
            DELAYER,
            "Clock",
            "{0}",
            TypeSet::ARTIFACT,
            DELAYER_ABILITIES,
        ),
        make(SPY, "Spy", "{0}", TypeSet::ARTIFACT, SPY_ABILITIES),
        make(
            DREAMER,
            "Dreamer",
            "{0}",
            TypeSet::ARTIFACT,
            DREAMER_ABILITIES,
        ),
        make(CUBE, "Cube", "{0}", TypeSet::ARTIFACT, CUBE_ABILITIES),
        make(
            GUARDIAN,
            "Gate",
            "{0}",
            TypeSet::ARTIFACT,
            GUARDIAN_ABILITIES,
        ),
        make(PILOT, "Pilot", "{0}", TypeSet::ARTIFACT, PILOT_ABILITIES),
        make(SONG, "Song", "{0}", TypeSet::ARTIFACT, SONG_ABILITIES),
        card(
            RIBBON,
            FaceDef {
                subtypes: &[baylee_core::generated::subtypes::enchantment::AURA],
                ..face("Ribbon", "{1}", TypeSet::ENCHANTMENT)
            },
            KeywordSet::EMPTY,
            RIBBON_ABILITIES,
        ),
        make(SCOUT, "Scout", "{0}", TypeSet::ARTIFACT, SCOUT_ABILITIES),
        make(CHEAP, "Cheap relic", "{1}", TypeSet::ARTIFACT, &[]),
        make(DEAR, "Dear relic", "{4}", TypeSet::ARTIFACT, &[]),
        card(
            BEAST,
            creature_face("Beast", "{2}", 2, 2),
            KeywordSet::EMPTY,
            &[],
        ),
        super::super::synthetic::land(FIELD, "Field", &[]),
    ]
}

/// Puts this card of the owner's hand on top of their library.
fn on_top(e: &mut Bench, owner: PlayerId, card: ObjectId) {
    e.state
        .move_object(
            card,
            ZoneLocation::Library(owner),
            ZonePosition::Top,
            crate::event::Cause::Effect,
        )
        .unwrap();
}

fn in_hand(e: &Bench, owner: PlayerId, index: u32) -> Vec<ObjectId> {
    objects(e, ZoneLocation::Hand(owner), index)
}

fn zone(e: &Bench, card: ObjectId) -> Zone {
    e.state().object(card).unwrap().zone
}

fn time(e: &Bench, card: ObjectId) -> u16 {
    e.state()
        .object(card)
        .unwrap()
        .counters
        .get(CounterKind::Time)
}

fn may_play(e: &Bench, card: ObjectId) -> bool {
    e.state()
        .play_permissions
        .iter()
        .any(|p| p.card == card && p.player == me())
}

/// Only the nonland card is suspended, the land above it stays in exile, and
/// its owner's upkeeps take the counters off until it is cast for nothing.
#[test]
fn a_card_exiled_with_time_counters_gains_suspend() {
    let mut e = bench_now(
        8640,
        cards(),
        [
            Seat::with(&[DELAYER]).holding(&[DEAR, FIELD]),
            Seat::default(),
        ],
    );
    to_main(&mut e, me());
    let dear = in_hand(&e, me(), DEAR)[0];
    let field = in_hand(&e, me(), FIELD)[0];
    on_top(&mut e, me(), dear);
    on_top(&mut e, me(), field);
    let clock = the(&e, ZoneLocation::Battlefield, DELAYER);
    activate(&mut e, me(), clock, 0);
    settle(&mut e, me());
    assert_eq!(
        (zone(&e, dear), zone(&e, field)),
        (Zone::Exile, Zone::Exile)
    );
    let suspended = |e: &Bench, card| {
        e.state()
            .object(card)
            .unwrap()
            .riders
            .contains(&Rider::Suspend)
    };
    assert!(suspended(&e, dear) && !suspended(&e, field));
    assert_eq!((time(&e, dear), time(&e, field)), (2, 0));
    to_main(&mut e, them());
    assert_eq!(time(&e, dear), 2, "not in another player's upkeep");
    to_main(&mut e, me());
    assert_eq!(time(&e, dear), 1);
    to_main(&mut e, them());
    // The last counter comes off: it is cast, or offered, without mana.
    for _ in 0..400 {
        if zone(&e, dear) != Zone::Exile {
            break;
        }
        let pending = e.pending().clone();
        if let Pending::YesNo { player, .. } = pending {
            e.apply(player, PlayerAction::YesNo(true)).unwrap();
        } else {
            assert!(walk_past(&mut e, &pending), "{pending:?}");
        }
    }
    assert!(
        matches!(zone(&e, dear), Zone::Stack | Zone::Battlefield),
        "{:?}",
        zone(&e, dear)
    );
}

/// Yes puts the counter and gives no permission; no gives it for the nonland
/// card alone; a source that has left offers nothing, so "you don't".
#[test]
fn if_you_dont_happens_on_a_no_and_when_nothing_could_be_done() {
    for (answer, gone) in [(true, false), (false, false), (true, true)] {
        let mut e = bench_now(
            8641,
            cards(),
            [Seat::with(&[SPY]), Seat::default().holding(&[CHEAP, FIELD])],
        );
        to_main(&mut e, me());
        let cheap = in_hand(&e, them(), CHEAP)[0];
        let field = in_hand(&e, them(), FIELD)[0];
        on_top(&mut e, them(), cheap);
        on_top(&mut e, them(), field);
        let spy = the(&e, ZoneLocation::Battlefield, SPY);
        activate(&mut e, me(), spy, 0);
        if gone {
            e.state
                .move_object(
                    spy,
                    ZoneLocation::Graveyard(me()),
                    ZonePosition::Top,
                    crate::event::Cause::Effect,
                )
                .unwrap();
        } else {
            walk_until(&mut e, |e| matches!(e.pending(), Pending::YesNo { .. }));
            e.apply(me(), PlayerAction::YesNo(answer)).unwrap();
        }
        settle(&mut e, me());
        assert_eq!(
            (zone(&e, cheap), zone(&e, field)),
            (Zone::Exile, Zone::Exile)
        );
        let took = answer && !gone;
        assert_eq!(may_play(&e, cheap), !took);
        assert!(!may_play(&e, field));
        if !gone {
            let counters = e
                .state()
                .object(spy)
                .unwrap()
                .counters
                .get(CounterKind::P1P1);
            assert_eq!(counters, u16::from(took));
        }
    }
}

/// The card that reaches the total is the last one; lands count nothing, and
/// a library that runs out ends it.
#[test]
fn cards_are_exiled_until_their_mana_values_reach_the_total() {
    let third = PlayerId::new(2);
    let mut e = bench_now(
        8642,
        cards(),
        [
            Seat::with(&[DREAMER]),
            Seat::default().holding(&[CHEAP, DEAR, FIELD, CHEAP]),
            Seat::default(),
        ],
    );
    to_main(&mut e, me());
    // From the top: 1, a land, 4, and one card that must stay.
    let cheap = in_hand(&e, them(), CHEAP);
    let dear = in_hand(&e, them(), DEAR)[0];
    let field = in_hand(&e, them(), FIELD)[0];
    for card in [cheap[0], dear, field, cheap[1]] {
        on_top(&mut e, them(), card);
    }
    let dreamer = the(&e, ZoneLocation::Battlefield, DREAMER);
    activate(&mut e, me(), dreamer, 0);
    settle(&mut e, me());
    for card in [cheap[1], field, dear] {
        assert_eq!(zone(&e, card), Zone::Exile);
    }
    assert_eq!(zone(&e, cheap[0]), Zone::Library);
    assert!(
        e.state()
            .zones
            .list(ZoneLocation::Library(third))
            .is_empty()
    );
    assert!(!e.state().zones.list(ZoneLocation::Library(me())).is_empty());
}

/// The limit is counted as the choice is made, the look is nobody else's,
/// and the card cast leaves the others for the bottom.
#[test]
fn a_spell_is_cast_from_among_the_cards_looked_at() {
    let mut e = bench_now(
        8643,
        cards(),
        [
            Seat::with(&[CUBE]).holding(&[CHEAP, DEAR, FIELD]),
            Seat::default(),
        ],
    );
    to_main(&mut e, me());
    let cheap = in_hand(&e, me(), CHEAP)[0];
    let dear = in_hand(&e, me(), DEAR)[0];
    let field = in_hand(&e, me(), FIELD)[0];
    for card in [field, dear, cheap] {
        on_top(&mut e, me(), card);
    }
    let revealed = |e: &Bench| {
        e.journal()
            .entries()
            .iter()
            .filter(|entry| matches!(entry.event, crate::event::GameEvent::Revealed { .. }))
            .count()
    };
    let before = revealed(&e);
    let cube = the(&e, ZoneLocation::Battlefield, CUBE);
    activate(&mut e, me(), cube, 0);
    walk_until(&mut e, |e| {
        matches!(e.pending(), Pending::ChooseCards { .. })
    });
    let Pending::ChooseCards {
        player,
        options,
        max,
        ..
    } = e.pending().clone()
    else {
        unreachable!()
    };
    assert_eq!((player, max), (me(), 0), "a look, and nothing to choose");
    assert_eq!(options, [cheap, dear, field]);
    e.apply(me(), PlayerAction::ChooseObjects { objects: vec![] })
        .unwrap();
    let Pending::ChooseCards { options, .. } = e.pending().clone() else {
        panic!("{:?}", e.pending())
    };
    assert_eq!(options, [cheap], "one artifact allows mana value 1");
    e.apply(
        me(),
        PlayerAction::ChooseObjects {
            objects: vec![cheap],
        },
    )
    .unwrap();
    settle(&mut e, me());
    assert_eq!(zone(&e, cheap), Zone::Battlefield);
    let library = e.state().zones.list(ZoneLocation::Library(me()));
    let mut bottom = library[..2].to_vec();
    bottom.sort_unstable();
    let mut rest = vec![dear, field];
    rest.sort_unstable();
    assert_eq!(bottom, rest);
    assert_eq!(revealed(&e), before, "only its controller looked");
}

/// The card comes back under its owner's control at the next end step,
/// whoever controlled it, and not once it has left the graveyard.
#[test]
fn the_creature_sacrificed_as_the_cost_returns_to_its_owner() {
    for taken in [false, true] {
        let mut e = bench_now(
            8644,
            cards(),
            [Seat::with(&[GUARDIAN, BEAST]), Seat::with(&[BEAST])],
        );
        to_main(&mut e, me());
        let beast = e
            .state()
            .zones
            .list(ZoneLocation::Battlefield)
            .iter()
            .copied()
            .find(|&id| e.state().object(id).unwrap().owner == them())
            .unwrap();
        e.state.object_mut(beast).unwrap().set_controller(me());
        let gate = the(&e, ZoneLocation::Battlefield, GUARDIAN);
        activate(&mut e, me(), gate, 0);
        if matches!(e.pending(), Pending::ChooseCards { .. }) {
            e.apply(
                me(),
                PlayerAction::ChooseObjects {
                    objects: vec![beast],
                },
            )
            .unwrap();
        }
        settle(&mut e, me());
        assert_eq!(zone(&e, beast), Zone::Graveyard);
        if taken {
            e.state
                .move_object(
                    beast,
                    ZoneLocation::Hand(them()),
                    ZonePosition::Top,
                    crate::event::Cause::Effect,
                )
                .unwrap();
        }
        to_main(&mut e, them());
        if taken {
            assert_eq!(zone(&e, beast), Zone::Hand);
        } else {
            assert_eq!(zone(&e, beast), Zone::Battlefield);
            assert_eq!(e.state().object(beast).unwrap().controller, them());
        }
    }
}

/// One land for each opponent, of that player's cards alone, and only the
/// chosen ones may be played.
#[test]
fn a_land_is_chosen_for_each_opponent_among_the_cards_they_exiled() {
    let third = PlayerId::new(2);
    let mut e = bench_now(
        8645,
        cards(),
        [
            Seat::with(&[PILOT]),
            Seat::default().holding(&[FIELD, CHEAP]),
            Seat::default().holding(&[CHEAP, DEAR]),
        ],
    );
    to_main(&mut e, me());
    let field = in_hand(&e, them(), FIELD)[0];
    for index in [FIELD, CHEAP] {
        let card = in_hand(&e, them(), index)[0];
        on_top(&mut e, them(), card);
    }
    for index in [CHEAP, DEAR] {
        let card = in_hand(&e, third, index)[0];
        on_top(&mut e, third, card);
    }
    let pilot = the(&e, ZoneLocation::Battlefield, PILOT);
    activate(&mut e, me(), pilot, 0);
    walk_until(&mut e, |e| {
        matches!(e.pending(), Pending::ChooseCards { .. }) || may_play(e, field)
    });
    if let Pending::ChooseCards { options, min, .. } = e.pending().clone() {
        assert_eq!((options.as_slice(), min), (&[field][..], 1));
        e.apply(
            me(),
            PlayerAction::ChooseObjects {
                objects: vec![field],
            },
        )
        .unwrap();
    }
    settle(&mut e, me());
    let exiled: Vec<ObjectId> = [them(), third]
        .into_iter()
        .flat_map(|seat| e.state().zones.list(ZoneLocation::Exile(seat)).clone())
        .collect();
    assert_eq!(exiled.len(), 4);
    for card in exiled {
        assert_eq!(may_play(&e, card), card == field);
    }
}

/// Both creatures enter, the cards between them go to the bottom, and at the
/// next end step of the ability's controller those they still control go.
#[test]
fn the_cards_found_are_sacrificed_at_your_next_end_step() {
    let mut e = bench_now(
        8646,
        cards(),
        [
            Seat::with(&[SCOUT]).holding(&[BEAST, BEAST, CHEAP]),
            Seat::default(),
        ],
    );
    to_main(&mut e, me());
    let beasts = in_hand(&e, me(), BEAST);
    let cheap = in_hand(&e, me(), CHEAP)[0];
    for card in [beasts[0], cheap, beasts[1]] {
        on_top(&mut e, me(), card);
    }
    let scout = the(&e, ZoneLocation::Battlefield, SCOUT);
    activate(&mut e, me(), scout, 0);
    settle(&mut e, me());
    for &beast in &beasts {
        assert_eq!(zone(&e, beast), Zone::Battlefield);
    }
    assert_eq!(e.state().zones.list(ZoneLocation::Library(me()))[0], cheap);
    e.state
        .object_mut(beasts[1])
        .unwrap()
        .set_controller(them());
    to_main(&mut e, them());
    assert_eq!(zone(&e, beasts[0]), Zone::Graveyard);
    assert_eq!(
        zone(&e, beasts[1]),
        Zone::Battlefield,
        "nobody can sacrifice what another player controls"
    );
}

/// The Aura goes to the hand when its controller says no, and when it finds
/// nothing to enchant; otherwise it enters attached.
#[test]
fn an_aura_found_enters_attached_or_goes_to_the_hand() {
    for (creature, yes) in [(true, true), (true, false), (false, true)] {
        let field: &[u32] = if creature { &[SONG, BEAST] } else { &[SONG] };
        let mut e = bench_now(
            8651,
            cards(),
            [Seat::with(field).holding(&[RIBBON, CHEAP]), Seat::default()],
        );
        to_main(&mut e, me());
        let ribbon = in_hand(&e, me(), RIBBON)[0];
        let cheap = in_hand(&e, me(), CHEAP)[0];
        on_top(&mut e, me(), ribbon);
        on_top(&mut e, me(), cheap);
        let song = the(&e, ZoneLocation::Battlefield, SONG);
        activate(&mut e, me(), song, 0);
        walk_until(&mut e, |e| {
            matches!(e.pending(), Pending::ChooseCards { .. })
        });
        let objects = if yes { vec![ribbon] } else { Vec::new() };
        e.apply(me(), PlayerAction::ChooseObjects { objects })
            .unwrap();
        if let Pending::ChooseCards { options, .. } = e.pending() {
            let objects = options.clone();
            e.apply(me(), PlayerAction::ChooseObjects { objects })
                .unwrap();
        }
        settle(&mut e, me());
        let enters = creature && yes;
        let expected = if enters {
            Zone::Battlefield
        } else {
            Zone::Hand
        };
        assert_eq!(zone(&e, ribbon), expected, "{creature} {yes}");
        assert_eq!(zone(&e, cheap), Zone::Library);
        if enters {
            let beast = the(&e, ZoneLocation::Battlefield, BEAST);
            let host = e.state().object(ribbon).unwrap().attached_to;
            assert_eq!(host, Some(beast));
        }
    }
}
