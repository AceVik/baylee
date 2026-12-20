use super::*;
use baylee_engine::event::Cause;
use baylee_engine::object::{Rider, Status};
use baylee_engine::zone::{Zone, ZonePosition};
use baylee_view::{LogEvent, LogObject};

#[test]
fn hidden_exile_views_and_logs_require_explicit_permission_even_for_the_owner() {
    let (owner, other) = (PlayerId::new(0), PlayerId::new(1));
    for seen in [
        SeatSet::new(),
        [owner].into_iter().collect(),
        [other].into_iter().collect(),
    ] {
        let mut state = GameState::from_preset(&mixed_print_preset(), &Registry).unwrap();
        let mut log = crate::log::GameLog::new(&state);
        let from = log.len();
        let card = *state
            .zones
            .list(ZoneLocation::Library(owner))
            .last()
            .unwrap();
        let name = state
            .names
            .get(state.object(card).unwrap().base.name)
            .to_string();
        state
            .move_object(
                card,
                ZoneLocation::Exile(owner),
                ZonePosition::Top,
                Cause::Effect,
            )
            .unwrap();
        let blank = state.bare_base(baylee_core::ids::NameRef::new(0));
        let object = state.object_mut(card).unwrap();
        object.original_base = Some(std::sync::Arc::clone(&object.base));
        object.base = blank;
        object.cache.clear();
        object.status.insert(Status::FACE_DOWN);
        object.riders.push(Rider::ExileVisibility {
            seen,
            follow_source: false,
        });
        state.refresh_characteristics();
        log.consume(&state);
        for viewer in [owner, other] {
            let shown = player_view(&state, viewer, 0, None, &SeatContext::default(), &[]);
            let object = shown.exile.iter().flatten().find(|o| o.id == card).unwrap();
            assert_eq!(object.card.is_some(), seen.contains(viewer));
            assert_eq!(
                object.name,
                if seen.contains(viewer) {
                    &name
                } else {
                    "Face-down"
                }
            );
            assert!(object.rules.is_none());
            assert!(object.types.is_empty());
            let lines = log.told(viewer, from, log.len());
            assert!(lines.iter().all(|entry| match &entry.event {
                LogEvent::Moved {
                    object: LogObject::Known { .. },
                    ..
                } => seen.contains(viewer),
                LogEvent::Moved {
                    object: LogObject::FaceDown { .. },
                    ..
                } => !seen.contains(viewer),
                _ => false,
            }));
            assert!(!lines.is_empty());
        }
        // Controlling a player grants that player's inspection rights, even if
        // neither they nor their controller owns the exiled card (CR 724.4).
        let ctx = SeatContext {
            controlled_players: [other].into_iter().collect(),
            ..SeatContext::default()
        };
        let controlled = player_view(&state, owner, 0, None, &ctx, &[]);
        let object = controlled
            .exile
            .iter()
            .flatten()
            .find(|o| o.id == card)
            .unwrap();
        assert_eq!(object.card.is_some(), !seen.is_empty());
        assert_eq!(state.object(card).unwrap().zone, Zone::Exile);
    }
}

#[test]
fn linked_exile_lists_only_face_up_exiled_cards_while_source_is_face_up() {
    let mut state = GameState::from_preset(&mixed_print_preset(), &Registry).unwrap();
    let owner = PlayerId::new(0);
    let lib = state.zones.list(ZoneLocation::Library(owner)).clone();
    let (source, exiled) = (lib[0], lib[1]);
    state
        .move_object(
            source,
            ZoneLocation::Battlefield,
            ZonePosition::Top,
            Cause::Effect,
        )
        .unwrap();
    state.object_mut(source).unwrap().kind = baylee_engine::object::ObjectKind::Permanent;
    state
        .move_object(
            exiled,
            ZoneLocation::Exile(owner),
            ZonePosition::Top,
            Cause::Effect,
        )
        .unwrap();
    let ver = u16::try_from(state.object(source).unwrap().version).unwrap();
    state
        .object_mut(exiled)
        .unwrap()
        .riders
        .push(Rider::ExiledWith {
            host: source,
            version: ver,
        });
    state.refresh_characteristics();

    let shown = player_view(
        &state,
        PlayerId::new(1),
        0,
        None,
        &SeatContext::default(),
        &[],
    );
    assert_eq!(shown.object(source).unwrap().linked_exile, vec![exiled]);

    state
        .object_mut(exiled)
        .unwrap()
        .status
        .insert(Status::FACE_DOWN);
    let hidden_card = player_view(
        &state,
        PlayerId::new(1),
        0,
        None,
        &SeatContext::default(),
        &[],
    );
    assert!(
        hidden_card.object(source).unwrap().linked_exile.is_empty(),
        "CR 406.3: face-down exiled cards are omitted from linked_exile"
    );

    state
        .object_mut(exiled)
        .unwrap()
        .status
        .remove(Status::FACE_DOWN);
    state
        .object_mut(source)
        .unwrap()
        .status
        .insert(Status::FACE_DOWN);
    let hidden_source = player_view(
        &state,
        PlayerId::new(1),
        0,
        None,
        &SeatContext::default(),
        &[],
    );
    assert!(
        hidden_source
            .object(source)
            .unwrap()
            .linked_exile
            .is_empty(),
        "CR 708.2: face-down permanent hides its linked exile"
    );
}

const WANTED: &str = "Hill Giant";

/// Seat 0 casts Beseech the Mirror, bargaining a Sol Ring away or not, and
/// finds Hill Giant into face-down exile (CR 406.3). Stops at the offer of
/// the free cast, or once the spell has resolved. Returns the log and where
/// its lines about the spell begin, and the found card.
fn beseech_for_the_giant(
    bargain: bool,
) -> (Engine<Registry>, crate::log::GameLog, usize, ObjectId) {
    let entry = |name: &str| DeckEntry {
        rule_print: None,
        choices: baylee_core::card_metadata::DeckChoices::default(),
        card: baylee_cards::decks::by_name(name).expect("the card is in the pool"),
        print: PrintRef::new(0),
    };
    let me = PlayerId::new(0);
    let mut preset = mixed_print_preset();
    for seat in &mut preset.seats {
        seat.deck = vec![entry("Swamp"); 60];
        seat.starting_hand = Some(vec![]);
        seat.starting_battlefield = vec![];
    }
    preset.seats[0].deck[20] = entry(WANTED);
    preset.seats[0].starting_hand = Some(vec![entry("Beseech the Mirror")]);
    preset.seats[0].starting_battlefield = ["Sol Ring", "Swamp", "Swamp", "Swamp", "Swamp"]
        .map(entry)
        .to_vec();
    let mut engine = Engine::new(&preset, Registry).unwrap();
    let view = settle(&mut engine, None);
    let mut log = crate::log::GameLog::new(engine.state());
    let from = log.len();
    for swamp in view.battlefield.iter().filter(|o| o.name == "Swamp") {
        engine
            .apply(me, PlayerAction::ActivateManaAbility { source: swamp.id })
            .unwrap();
    }
    let ring = view
        .battlefield
        .iter()
        .find(|o| o.name == "Sol Ring")
        .unwrap()
        .id;
    let beseech = view.hand[0].id;
    engine
        .apply(me, PlayerAction::CastSpell { card: beseech })
        .unwrap();
    let mut found = None;
    for _ in 0..20 {
        log.consume(engine.state());
        let (player, action) = match engine.pending().clone() {
            Pending::YesNo { player, .. } => (player, PlayerAction::YesNo(bargain)),
            Pending::ChooseCards { .. } | Pending::Priority { .. } if found.is_some() => break,
            Pending::Priority { player, .. } => (player, PlayerAction::PassPriority),
            Pending::ChooseCards {
                player, options, ..
            } => {
                let is_wanted = |id: &ObjectId| {
                    let name = engine.state().object(*id).unwrap().base.name;
                    engine.state().names.get(name) == WANTED
                };
                let pick = if options.contains(&ring) {
                    ring
                } else {
                    found = options.iter().copied().find(is_wanted);
                    found.expect("the search offers the Giant")
                };
                (
                    player,
                    PlayerAction::ChooseObjects {
                        objects: vec![pick],
                    },
                )
            }
            other => panic!("unexpected {other:?}"),
        };
        engine.apply(player, action).unwrap();
    }
    let found = found.expect("the library was searched");
    (engine, log, from, found)
}

/// Whether `viewer`'s view and log (from line `from`) name the Giant.
fn named_to(
    state: &GameState,
    log: &crate::log::GameLog,
    from: usize,
    viewer: PlayerId,
) -> (bool, bool) {
    let shown = player_view(state, viewer, 0, None, &SeatContext::default(), &[]);
    (
        format!("{shown:?}").contains(WANTED),
        format!("{:?}", log.told(viewer, from, log.len())).contains(WANTED),
    )
}

/// While the free cast is offered the card lies face down: its finder's view
/// and log name it, the opponent's do not, nor once the cast is declined and
/// the card is in the finder's hand.
#[test]
fn a_card_found_face_down_is_named_to_its_finder_alone() {
    let (me, them) = (PlayerId::new(0), PlayerId::new(1));
    let (mut engine, mut log, from, card) = beseech_for_the_giant(true);
    let state = engine.state();
    assert_eq!(state.object(card).unwrap().zone, Zone::Exile);
    assert_eq!(named_to(state, &log, from, me), (true, true));
    assert_eq!(named_to(state, &log, from, them), (false, false));
    let shown = player_view(state, them, 0, None, &SeatContext::default(), &[]);
    let blank = shown.exile.iter().flatten().find(|o| o.id == card).unwrap();
    assert_eq!(blank.name, "Face-down");
    assert!(blank.card.is_none());

    engine
        .apply(me, PlayerAction::ChooseObjects { objects: vec![] })
        .unwrap();
    log.consume(engine.state());
    let state = engine.state();
    assert_eq!(state.object(card).unwrap().zone, Zone::Hand);
    assert_eq!(named_to(state, &log, from, them), (false, false));
}

/// Not bargained, the card goes to exile and on to the hand in one
/// resolution, before the log is told of either move, and is face up again
/// by then: the opponent's log still does not name it.
#[test]
fn a_card_found_face_down_stays_unnamed_on_its_way_to_the_hand() {
    let (engine, log, from, card) = beseech_for_the_giant(false);
    let state = engine.state();
    assert_eq!(state.object(card).unwrap().zone, Zone::Hand);
    assert_eq!(named_to(state, &log, from, PlayerId::new(0)), (true, true));
    assert_eq!(
        named_to(state, &log, from, PlayerId::new(1)),
        (false, false)
    );
}
