//! Public cards moving into a library, with two distinct printings so
//! either a name, a printing or a handle could give the order away.
use super::*;
use crate::log::GameLog;
use baylee_cards_dsl::{
    Amount, ChooseMove, ChooseZone, DefinedObjects, Effect, Filter, LibraryPlace, PlayerRel,
    RevealUntilFound, RevealUntilRest, TargetSpec, ZoneSel,
};
use baylee_core::{ids::SeatSet, preset::RULES_REVISION};
use baylee_engine::{
    event::{Cause, GameEvent},
    resolve::{self, Flow, Resolution},
    rng::GameRng,
    zone::ZonePosition,
};
use baylee_view::{LogEntry, LogEvent, LogZone, SpectatorView};

const OWNER: PlayerId = PlayerId::new(0);
const OTHER: PlayerId = PlayerId::new(1);

#[derive(Debug, PartialEq)]
struct Public {
    view: PlayerView,
    spectator: SpectatorView,
    logs: [Vec<LogEntry>; 2],
}

fn setup(revision: u16, from: ZoneLocation, op: Effect) -> (Engine<Registry>, Resolution) {
    let mut preset = mixed_print_preset();
    preset.house_rules.rules_revision = revision;
    let mut e = Engine::new(&preset, Registry).unwrap();
    while let Pending::Mulligan { player, .. } = e.pending().clone() {
        e.apply(player, PlayerAction::MulliganKeep).unwrap();
    }
    let state = e.dev_state_mut(OWNER).unwrap();
    let cards = state.zones.list(ZoneLocation::Battlefield).clone();
    assert_eq!(cards.len(), 2);
    if from != ZoneLocation::Battlefield {
        for &card in &cards {
            state
                .move_object(card, from, ZonePosition::Top, Cause::Effect)
                .unwrap();
        }
    }
    let source = if op == Effect::ShuffleSourceAndTargetsIntoOwnersLibraries {
        cards[0]
    } else {
        state.zones.list(ZoneLocation::Hand(OWNER))[0]
    };
    let res = Resolution {
        source,
        on_stack: source,
        controller: OWNER,
        effects: vec![op],
        pc: 0,
        targets: cards.iter().copied().collect(),
        second_targets: cards.iter().copied().collect(),
        x: None,
        chosen_player: Some(OWNER),
        target_players: std::iter::once(OWNER).collect(),
        event_object: None,
        event_mana: None,
        awaiting: None,
        targeted: true,
        mana_ability: false,
        countered_source: None,
        target_lki: None,
        subject: resolve::SubjectContext::default(),
        text: baylee_engine::text_changes::TextChangeMap::IDENTITY,
        retarget_left: None,
        loot: None,
        coin_stake: None,
        draw_watch: None,
        this_way_from: None,
    };
    (e, res)
}

fn trial(revision: u16, from: ZoneLocation, op: Effect, seed: u64) -> (Vec<ObjectId>, Public) {
    let (mut e, mut res) = setup(revision, from, op);
    let public_cards = res.targets.clone();
    let state = e.dev_state_mut(OWNER).unwrap();
    state.rng = GameRng::new(seed);
    let mut log = GameLog::new(state);
    let first = log.len();
    let mut flow = resolve::run(state, &mut res);
    if let Flow::Wait(Pending::ChooseCards {
        options: mut picks, ..
    }) = flow
    {
        log.consume(state);
        assert_eq!(picks.len(), 2);
        if seed != 0 {
            picks.reverse();
        }
        flow = resolve::resume(state, &mut res, &picks);
    }
    if let Flow::Wait(Pending::Arrange {
        cards: mut order, ..
    }) = flow
    {
        assert_eq!(order.len(), 2);
        if seed != 0 {
            order.reverse();
        }
        log.consume(state);
        flow = resolve::resume_arranged(state, &mut res, &[order]);
    }
    assert!(matches!(flow, Flow::Complete));
    let hash = e.snapshot_hash();
    log.consume(e.state());
    let logs = [OTHER, SPECTATOR].map(|p| log.told(p, first, log.len()));
    assert_eq!(
        logs[0]
            .iter()
            .filter(|l| matches!(
                l.event,
                LogEvent::Moved {
                    to: LogZone::Library,
                    ..
                }
            ))
            .count(),
        if op == Effect::Cascade {
            e.state().zones.list(ZoneLocation::Library(OWNER)).len()
        } else {
            2
        }
    );
    let spectator = spectator_view(e.state(), 1, None, SeatSet::new(), SeatSet::new(), &[], &[]);
    let view = seen_by(&e, OTHER);
    assert_eq!(e.snapshot_hash(), hash);
    // A shuffle of the other cards alone would prove nothing.
    let order: Vec<_> = e
        .state()
        .zones
        .list(ZoneLocation::Library(OWNER))
        .iter()
        .copied()
        .filter(|id| public_cards.contains(id))
        .collect();
    assert_eq!(order.len(), 2);
    (
        order,
        Public {
            view,
            spectator,
            logs,
        },
    )
}

fn private(from: ZoneLocation, op: Effect) {
    for revision in 0..=RULES_REVISION {
        let (one, seen) = trial(revision, from, op, 0);
        // A random order need not change on the first new seed.
        let (_, other) = (1..32)
            .map(|seed| trial(revision, from, op, seed))
            .find(|(order, _)| *order != one)
            .expect("two distinct orders");
        assert_eq!(seen, other, "revision {revision}");
    }
}

#[test]
fn targeted_permanents_on_top_or_bottom() {
    private(ZoneLocation::Battlefield, Effect::PutTargetOnTopOfLibrary);
    private(
        ZoneLocation::Battlefield,
        Effect::PutTargetOnBottomOfLibrary,
    );
}

#[test]
fn all_permanents_on_top_or_bottom() {
    for top in [true, false] {
        private(
            ZoneLocation::Battlefield,
            Effect::PutAllInLibrary {
                filter: &Filter::Any,
                top,
            },
        );
    }
}

#[test]
fn ordered_graveyard_targets() {
    private(
        ZoneLocation::Graveyard(OWNER),
        Effect::TargetedGraveyardToTop,
    );
}

#[test]
fn defined_cards_in_any_order() {
    private(
        ZoneLocation::Graveyard(OWNER),
        Effect::PutOnTopInAnyOrder {
            cards: DefinedObjects::AllInZone {
                zone: ZoneSel::GraveyardYou,
                filter: &Filter::Any,
            },
        },
    );
}

#[test]
fn random_graveyard_on_bottom() {
    private(
        ZoneLocation::Graveyard(OWNER),
        Effect::GraveyardToLibraryBottom {
            player: PlayerRel::You,
        },
    );
}

#[test]
fn targets_shuffled_in() {
    for op in [
        Effect::ShuffleTargetsIntoOwnersLibraries,
        Effect::ShuffleSourceAndTargetsIntoOwnersLibraries,
        Effect::ShuffleTargetsIntoYourLibrary,
        Effect::PutInLibrary {
            card: TargetSpec::Object(&Filter::Any),
            departed: false,
            place: LibraryPlace::Shuffled,
        },
    ] {
        private(ZoneLocation::Battlefield, op);
    }
}

#[test]
fn graveyard_shuffled_in() {
    for op in [
        Effect::ShuffleGraveyardIntoLibrary,
        Effect::ShuffleGraveyardMatchingIntoLibrary {
            who: PlayerRel::You,
            filter: &Filter::Any,
        },
        Effect::ShuffleIntoLibrary {
            who: PlayerRel::You,
            hand: false,
            graveyard: true,
        },
    ] {
        private(ZoneLocation::Graveyard(OWNER), op);
    }
}

#[test]
fn cascade_with_no_castable_hit() {
    private(ZoneLocation::Library(OWNER), Effect::Cascade);
}

#[test]
fn graveyard_cards_moved_in_the_order_of_the_picks() {
    for movement in [ChooseMove::TopOfLibrary, ChooseMove::BottomOfLibrary] {
        for reveal_chosen in [false, true] {
            private(
                ZoneLocation::Graveyard(OWNER),
                Effect::ChooseCardEx {
                    chooser: PlayerRel::You,
                    zone: ChooseZone::Graveyard(PlayerRel::You),
                    filter: &Filter::Any,
                    min: 2,
                    max: Amount::Fixed(2),
                    reveal_chosen,
                    movement,
                    not_chosen_movement: ChooseMove::None,
                    then: &[],
                    for_unchosen: &[],
                },
            );
        }
    }
}

fn bottom(movement: ChooseMove) -> Effect {
    Effect::ChooseCardEx {
        chooser: PlayerRel::You,
        zone: ChooseZone::Exile(PlayerRel::You),
        filter: &Filter::Any,
        min: 0,
        max: Amount::Fixed(0),
        reveal_chosen: false,
        movement: ChooseMove::None,
        not_chosen_movement: movement,
        then: &[],
        for_unchosen: &[],
    }
}

#[test]
fn ordered_remainder_in_exile() {
    private(
        ZoneLocation::Exile(OWNER),
        bottom(ChooseMove::BottomOfLibraryChosenOrder),
    );
}

#[test]
fn random_remainder_in_exile() {
    private(
        ZoneLocation::Exile(OWNER),
        bottom(ChooseMove::BottomOfLibraryRandom),
    );
}

#[test]
fn exiled_while_revealing_until_a_match() {
    for rest in [
        RevealUntilRest::BottomChosenOrder,
        RevealUntilRest::BottomRandom,
        RevealUntilRest::ShuffleIntoLibrary,
    ] {
        private(
            ZoneLocation::Library(OWNER),
            Effect::RevealUntilThen {
                library: PlayerRel::You,
                filter: &Filter::CREATURE,
                count: Amount::Fixed(1),
                max_revealed: Some(Amount::Fixed(2)),
                exile_while_revealing: true,
                found: RevealUntilFound::Exile,
                rest,
                then: &[],
            },
        );
    }
}

fn put(state: &mut GameState, id: ObjectId, to: ZoneLocation) {
    state
        .move_object(id, to, ZonePosition::Top, Cause::Effect)
        .unwrap();
}

/// What happens to a third card, and where it is before that.
type Beside = (ZoneLocation, fn(&mut GameState, ObjectId));

/// What the others read when the three things happen in `order`: two cards go
/// on top of the library, and `beside` happens to a third.
fn told_in(order: [usize; 3], (from, beside): Beside) -> [Vec<LogEntry>; 2] {
    let (mut e, _) = setup(
        RULES_REVISION,
        ZoneLocation::Battlefield,
        Effect::PutTargetOnTopOfLibrary,
    );
    let state = e.dev_state_mut(OWNER).unwrap();
    let cards = state.zones.list(ZoneLocation::Battlefield).clone();
    let third = state.zones.list(ZoneLocation::Hand(OWNER))[0];
    put(state, third, from);
    let mut log = GameLog::new(state);
    let first = log.len();
    for step in order {
        match cards.get(step) {
            Some(&card) => put(state, card, ZoneLocation::Library(OWNER)),
            None => beside(state, third),
        }
    }
    log.consume(state);
    [OTHER, SPECTATOR].map(|p| log.told(p, first, log.len()))
}

/// A move of another card between two of them, or behind them, does not tell
/// which of the two lies above the other.
#[test]
fn another_move_among_them_gives_no_order_away() {
    let grave = ZoneLocation::Graveyard(OWNER);
    let hand = ZoneLocation::Hand(OWNER);
    let cases: [Beside; 6] = [
        // A commander goes home, a card is exiled instead.
        (grave, |state, id| {
            put(state, id, ZoneLocation::Command(OWNER));
        }),
        (grave, |state, id| {
            put(state, id, ZoneLocation::Exile(OWNER));
        }),
        // What a host held comes back.
        (ZoneLocation::Exile(OWNER), |state, id| {
            put(state, id, ZoneLocation::Battlefield);
        }),
        (ZoneLocation::Exile(OWNER), |state, id| {
            put(state, id, ZoneLocation::Graveyard(OWNER));
        }),
        (ZoneLocation::Exile(OWNER), |state, id| {
            put(state, id, ZoneLocation::Hand(OWNER));
        }),
        (hand, |state, id| {
            put(state, id, ZoneLocation::Exile(OWNER));
            state.journal.record(GameEvent::Revealed {
                player: OWNER,
                cards: vec![id],
            });
        }),
    ];
    for (case, beside) in cases.into_iter().enumerate() {
        let told = told_in([0, 2, 1], beside);
        assert!(told[0].len() >= 3, "{case}: {:?}", told[0]);
        for order in [[1, 2, 0], [0, 1, 2], [1, 0, 2]] {
            assert_eq!(told_in(order, beside), told, "{case}: {order:?}");
        }
    }
}
