//! `Screen::Replay`: finds the tape, installs its host and opens the table.

#[allow(clippy::wildcard_imports)] // the tab's own vocabulary
use super::*;
use baylee_client_core::replay::Perspectives;

/// What each seat of a kept record is called: as the live table called it
/// (`offline::seat_names`, from the record's own preset).
fn record_names(record: &[u8], lang: Lang) -> Vec<String> {
    crate::replay::local::preset(record)
        .map_or_default(|preset| crate::lobby::offline::seat_names(&preset, lang))
}

/// The tape `source` names, what may be seen of it and what its place is
/// called; else the name of what does not open. `kept` is the kept record it
/// names, when it names one.
fn find_source(
    state: &LobbyState,
    source: &ReplayRef,
    kept: Option<Vec<u8>>,
) -> Result<(crate::replay::ReplaySource, Perspectives, String), String> {
    let lang = state.lobby.lang();
    let gateway_name = state
        .gateway_name()
        .unwrap_or_else(|| state.gateway.clone());
    match source {
        ReplayRef::Visitor { .. } | ReplayRef::Chat { .. } => state
            .replays
            .public_tape
            .clone()
            .map(|gzip| {
                (
                    crate::replay::ReplaySource::Tape { gzip },
                    Perspectives {
                        seat: false,
                        public: true,
                        all_hands: false,
                    },
                    gateway_name,
                )
            })
            .ok_or_else(String::new),
        ReplayRef::Record(file) => kept
            .map(|bytes| {
                let names = record_names(&bytes, lang);
                (
                    crate::replay::ReplaySource::Record {
                        bytes: Arc::new(bytes),
                        names,
                        file: file.clone(),
                        by_hand: false,
                    },
                    Perspectives::LOCAL,
                    ReplayPhrase::ThisComputer.text(lang).to_string(),
                )
            })
            .ok_or_else(|| file.clone()),
        ReplayRef::Memory => state
            .replays
            .memory
            .clone()
            .map(|memory| {
                (
                    crate::replay::ReplaySource::Record {
                        bytes: memory.bytes,
                        names: memory.names,
                        file: memory.file,
                        by_hand: false,
                    },
                    Perspectives::LOCAL,
                    ReplayPhrase::ThisComputer.text(lang).to_string(),
                )
            })
            .ok_or_else(String::new),
        ReplayRef::Hosted { game } => state
            .lobby
            .token()
            .map(|_| {
                (
                    crate::replay::ReplaySource::Hosted(crate::replay::HostedAccess {
                        gateway: state.gateway.clone(),
                        name: gateway_name.clone(),
                        token: state.bearer.clone(),
                        session: state.lobby.session_serial(),
                        game: game.clone(),
                    }),
                    // From an end sheet there is no entry yet: what any
                    // hosted game offers (§18.3), masked by the gateway.
                    state.replays.watching.as_ref().map_or(
                        Perspectives {
                            seat: true,
                            public: true,
                            all_hands: true,
                        },
                        |e| e.can,
                    ),
                    gateway_name.clone(),
                )
            })
            .ok_or_else(|| game.clone()),
        ReplayRef::Path(path) => crate::replay::local::open_file(path)
            .map(|(source, offers)| (source, offers, path.display().to_string()))
            .map_err(|_| path.display().to_string()),
    }
}

/// On `Screen::Replay`: installs the replay's host and opens the table.
pub(in crate::lobby) fn open_replay(
    mut commands: Commands,
    mut state: ResMut<LobbyState>,
    mut opens: MessageWriter<DuelCommand>,
) {
    let Screen::Replay(handover) = state.lobby.screen().clone() else {
        return;
    };
    if state.connected {
        return;
    }
    let mut kept = None;
    if let ReplayRef::Record(file) = &handover.source {
        let std::task::Poll::Ready(record) = super::local::record(&mut state, file) else {
            return;
        };
        kept = record;
    }
    let lang = state.lobby.lang();
    let entry = state.replays.watching.clone();
    let reference = state.replays.reference_start.take();
    match find_source(&state, &handover.source, kept) {
        Ok((source, offers, place)) => {
            let origin = crate::replay::Origin {
                place,
                started: entry.as_ref().map(|e| e.started).filter(|s| *s > 0),
                // The viewer's seat: the entry's, else (from an end sheet)
                // the seat the replay opens on.
                viewer: entry.as_ref().map_or(handover.perspective.seat(), |e| {
                    baylee_core::ids::PlayerId::new(e.seat)
                }),
                unshared: entry.as_ref().map_or_default(unshared_seats),
                ai_seats: handover
                    .ai_seats
                    .iter()
                    .map(|&seat| baylee_core::ids::PlayerId::new(seat))
                    .collect(),
            };
            let mut host = crate::replay::ReplayHost::new(
                source,
                handover.perspective,
                handover.verify,
                offers,
                origin,
            );
            match (&handover.source, reference) {
                (ReplayRef::Chat { turn: Some(turn) }, _) => host.from_turn(*turn),
                (ReplayRef::Hosted { game }, Some((id, turn))) if game == &id => {
                    host.from_turn(turn);
                }
                _ => {}
            }
            state.connected = true;
            commands.insert_resource(host.into_installed());
            opens.write(DuelCommand::Open);
        }
        Err(what) => {
            state.lobby.leave_replay();
            state.read_book(Chapter::Games);
            let why = ReplayPhrase::Failed.fill(lang, &[&what]);
            state.lobby.say(why);
        }
    }
}

/// The seats of an entry whose players did not share their hands
/// (REPLAY-DESIGN §18): a hosted game's people who did not say yes; a
/// house seat is always shared, and a local record holds every hand.
fn unshared_seats(entry: &Entry) -> Vec<baylee_core::ids::PlayerId> {
    if entry.is_local() {
        return Vec::new();
    }
    entry
        .players
        .iter()
        .filter(|p| !p.you && p.house.is_none() && !p.shared)
        .map(|p| baylee_core::ids::PlayerId::new(p.seat))
        .collect()
}

#[test]
fn a_visitors_tape_offers_no_seat_or_shared_hands() {
    let mut state = LobbyState::default();
    let source = ReplayRef::Visitor {
        handle: "Juniper#1234".into(),
        leaf: 7,
    };
    let chat = ReplayRef::Chat { turn: Some(7) };
    assert!(find_source(&state, &source, Some(vec![1])).is_err());
    assert!(find_source(&state, &chat, Some(vec![1])).is_err());
    state.replays.public_tape = Some(Arc::new(vec![2]));
    for reference in [source, chat] {
        let (found, offers, _) = find_source(&state, &reference, Some(vec![1])).unwrap();
        assert!(matches!(found, crate::replay::ReplaySource::Tape { gzip } if *gzip == [2]));
        assert!(offers.public && !offers.seat && !offers.all_hands);
    }
}
