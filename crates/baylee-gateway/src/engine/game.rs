//! Existing ordinary engine attachment and routing.
use super::{
    Envelope, Incoming, LobbyState, Shared, Stranger, Uuid, WebSocket, as_current_view, auth,
    end_game, execution, hello_of, mpsc, next_envelope, outbox_of, refusal, run_job_socket, send,
    send_queued, stop_engine, tower, v1, watchers_of,
};
use crate::routes::watch::hidden::{Hidden, for_the_table};

#[allow(clippy::too_many_lines)] // the attach, in the order it happens
pub(super) async fn run_engine_socket(state: Shared, mut socket: WebSocket, stranger: Stranger) {
    let hello = hello_of(&mut socket).await;
    drop(stranger);
    let Some(v1::envelope::Msg::EngineHello(hello)) = hello else {
        return;
    };
    if let Some(authority) = state.tower.clone()
        && let Some(game) = authority.game(&hello.game_id)
    {
        tower::run(&state, socket, &hello, authority, game).await;
        return;
    }
    if hello.game_id.starts_with(crate::replays::JOB_PREFIX) {
        run_job_socket(&state, socket, &hello).await;
        return;
    }
    let game_id = hello.game_id.clone();
    if game_id.starts_with(crate::ranked::replicate::JOB_PREFIX) {
        super::replica::run(&state, socket, &hello).await;
        return;
    }
    // A game restored after a restart goes on from its stored record, read
    // here, outside the lobby's lock, and only for the engine its token names.
    let resume = match resume_record(&state, &game_id, &hello.token).await {
        Ok(resume) => resume,
        Err(why) => {
            tracing::error!(game_id, why, "a restored game cannot be resumed");
            let _ = send(&mut socket, &refusal(why)).await;
            end_game(&state, &game_id);
            return;
        }
    };
    // Where the record goes on: the next piece, and the bytes already stored.
    let resumed_at = resume
        .as_ref()
        .map(|(record, pieces)| (*pieces, record.len()));
    let (resume_record, resume_pieces) = resume.unwrap_or_default();
    let (tx, mut rx) = mpsc::unbounded_channel();
    let setup = {
        let names = crate::seat_names(&state, &game_id).await;
        let guests = crate::seat_guests(&state, &game_id).await;
        let mut lobby = state.lobby.lock();
        // The id is a stranger's until it names a game, so it is not logged.
        let Some(game) = lobby.games.get_mut(&game_id) else {
            tracing::warn!("engine attached to a game that is not here");
            return;
        };
        // The token is the whole authorization on this socket: it was issued
        // for this game and handed to one agent. A second engine for the same
        // game is refused rather than allowed to take over — the game's state
        // lives in the process that already has it.
        let authorized = game
            .engine_token_hash
            .as_ref()
            .is_some_and(|h| auth::ct_eq(h, &auth::token_hash(&hello.token)));
        if !authorized
            || game.state != LobbyState::Playing
            || game.engine.is_some()
            || game.ranked.is_some_and(|binding| binding.replica.is_some())
        {
            tracing::warn!(game_id, "engine attach refused");
            return;
        }
        // The engine this game was given cannot play it, and the agent
        // would start the same binary again, so the game ends here with the
        // reason said and logged, rather than waiting on an engine that
        // never comes (#271). After the token, so only the engine this game
        // ordered can end it. Held to the table's protocol, not this
        // gateway's: a game an older build began goes on on that build.
        let resuming = !resume_record.is_empty();
        if let Some(why) =
            baylee_protocol::table_refusal("This engine", hello.protocol_version, game.protocol())
        {
            tracing::error!(game_id, why, "engine refused");
            Err(why)
        } else if !execution::matches(game.execution.as_ref(), &hello) {
            Err("engine does not match the reserved execution identity".to_owned())
        } else if !plays_modes(game, hello.link) {
            Err("this engine cannot play table modes".to_owned())
        } else if resuming
            && hello.link
                < if game.ranked.is_some() {
                    baylee_protocol::RESUMING_RANKED_LINK
                } else {
                    baylee_protocol::RESUMING_LINK
                }
        {
            // It would read past the record and start the game anew.
            Err("this engine cannot pick a game up from its record".to_owned())
        } else if game
            .challenge_executor
            .as_ref()
            .is_some_and(|required| hello.build != *required)
        {
            Err("challenge engine build does not match its certificate".to_owned())
        } else {
            // A resumed game's engine is sent the preset it wrote itself.
            let kept_preset = game.resume_preset.take().filter(|_| resuming);
            let Some(preset) = game.preset.as_ref() else {
                return;
            };
            let written = kept_preset.map_or_else(
                || serde_json::to_vec(preset),
                |kept| Ok(kept.get().as_bytes().to_vec()),
            );
            let Ok(preset_json) = written else {
                return;
            };
            for retired in game.seats.iter().filter_map(crate::chair::retired_mcp) {
                crate::routes::to_engine(&tx, retired);
            }
            game.engine = Some(tx);
            game.engine_link = hello.link;
            game.engine_pid = Some(hello.pid).filter(|pid| *pid != 0 && game.engine_local);
            // From here it is an ordinary running game: a link that closes
            // ends it, as before.
            game.kept = crate::lobby::Kept::Whole;
            let ai_seats = game.ranked.map_or(0, |ranked| ranked.ai_seats);
            let seats = game
                .seats
                .iter()
                .enumerate()
                .map(|(i, s)| {
                    let ai = i < 8 && ai_seats & (1 << i) != 0;
                    let id = |a: &str| Uuid::parse_str(a).ok();
                    let spec = preset.seats.get(i);
                    (
                        baylee_db::records::Seat {
                            account: s.account_id.as_deref().and_then(id),
                            delegated_by: s.delegate.as_ref().and_then(|d| id(&d.by)),
                        },
                        baylee_db::records::SeatFacts {
                            seated: if s.delegate.is_some() || ai {
                                baylee_db::records::Seated::Model
                            } else if s.kind == crate::lobby::SeatKind::Ai {
                                baylee_db::records::Seated::House
                            } else {
                                baylee_db::records::Seated::Person
                            },
                            colours: spec.map(crate::replays::deck_colours),
                            commander: spec
                                .and_then(|spec| spec.commanders.first())
                                .map(|entry| entry.card.get()),
                        },
                    )
                })
                .collect::<Vec<_>>();
            // An engine that says its build is of this release or later,
            // and writes `seen` into the record
            // (`docs/protocol/replays.md` §"Replays").
            let opening = baylee_db::records::Opening {
                build: Some(hello.build.clone()).filter(|b| !b.is_empty()),
                checked: !hello.build.is_empty(),
                allow_spectators: Some(game.allow_spectators),
                kind: Some(crate::admin::TableKind::of(game).key()),
                format: game.format_played(),
                public: crate::replays::public_table(game, preset),
            };
            Ok((
                (opening, seats),
                Envelope {
                    msg: Some(v1::envelope::Msg::GameSetup(v1::GameSetup {
                        game_id: game_id.clone(),
                        preset_json,
                        seat_names: names,
                        seat_guests: guests,
                        seat_accounts: game.seat_accounts(),
                        execution: game
                            .execution
                            .as_ref()
                            .expect("reserved identity")
                            .to_metadata(),
                        resume_record,
                        resume_pieces,
                    })),
                },
            ))
        }
    };
    let ((mut opening, seats), setup) = match setup {
        Ok(setup) => setup,
        Err(why) => {
            let _ = send(&mut socket, &refusal(&why)).await;
            end_game(&state, &game_id);
            return;
        }
    };
    if send(&mut socket, &setup).await.is_err() {
        end_game(&state, &game_id);
        return;
    }
    // A draft's decks are of no format, and its matches look like any table.
    if state.drafts.holds(&game_id) {
        opening.kind = Some(crate::admin::TableKind::Draft.key());
        opening.public = None;
        opening.format = None;
    }
    // Only now: a seat socket that sees this waits no longer, and everything
    // it then says has somewhere to go.
    //
    // `send_replace`, never `send`: a `watch::Sender` with no receivers left
    // refuses `send` *and keeps the old value*, and this channel routinely
    // has none — the engine can attach before the player who ordered it has
    // finished dialling their own seat. That socket then subscribes to a
    // channel still reading `false` and waits out the full timeout for an
    // engine that arrived before it did.
    {
        let lobby = state.lobby.lock();
        if let Some(game) = lobby.games.get(&game_id) {
            game.ready.send_replace(true);
        }
    }
    if resumed_at.is_some() {
        state.lobby_moved();
    }
    tracing::info!(game_id, "engine attached");
    // Kept from its first stored piece: a game with none has nothing to
    // resume from after a restart (`keep`).
    let (first_stored, stored) = tokio::sync::oneshot::channel();
    {
        let state = state.clone();
        let game_id = game_id.clone();
        tokio::spawn(async move {
            if stored.await.is_ok() {
                state.keeper.touch(&game_id);
            }
        });
    }
    let mut record =
        crate::record::Sink::open(state.db.clone(), &game_id, opening, seats, first_stored);
    if let Some((pieces, bytes)) = resumed_at {
        record.go_on_from(pieces, bytes);
    }
    pump_engine(&state, &game_id, &mut socket, &mut rx, &mut record).await;
    // The socket is the game's lifeline: its state lives in that process and
    // nowhere else, so a link that closes before `GameEnded` is a game that
    // cannot be continued. Marking it over is the honest answer.
    let finished = {
        let mut lobby = state.lobby.lock();
        match lobby.games.get_mut(&game_id) {
            Some(game) => {
                let was_playing = game.state == LobbyState::Playing;
                game.finish(auth::now_secs());
                was_playing
            }
            None => false,
        }
    };
    if finished {
        tracing::warn!(game_id, "engine link lost; game closed");
        state.agents.lock().gone(&game_id, super::Gone::Link);
        state.keeper.touch(&game_id);
    }
    state.lobby_moved();
    stop_engine(&state, &game_id);
}

/// The stored record of `game_id` and how many pieces it has, when it is a
/// game restored after a restart and `token` is its engine's; `None` for
/// any other game or engine, which the attach then judges as it always did.
///
/// # Errors
///
/// When the record cannot be read whole: such a game cannot go on, and ends.
async fn resume_record(
    state: &Shared,
    game_id: &str,
    token: &str,
) -> Result<Option<(Vec<u8>, u32)>, &'static str> {
    let restored = state.lobby.lock().games.get(game_id).is_some_and(|game| {
        game.restored()
            && game.engine.is_none()
            && game
                .engine_token_hash
                .as_ref()
                .is_some_and(|h| auth::ct_eq(h, &auth::token_hash(token)))
    });
    if !restored {
        return Ok(None);
    }
    match baylee_db::records::stored_pieces(&state.db, game_id).await {
        Ok(Some((record, pieces))) if pieces > 0 => Ok(Some((record, pieces))),
        Ok(_) => Err("the stored record is not there"),
        Err(e) => {
            tracing::error!(game_id, "reading the stored record: {e}");
            Err("the stored record could not be read")
        }
    }
}

/// How long what an engine sent before its link broke is still read.
const LAST_WORDS: std::time::Duration = std::time::Duration::from_secs(10);

/// One game's routing: seat frames both ways, until the game ends.
async fn pump_engine(
    state: &Shared,
    game_id: &str,
    socket: &mut WebSocket,
    rx: &mut mpsc::UnboundedReceiver<Envelope>,
    record: &mut crate::record::Sink,
) {
    // Each seat's channel (and the public spectator channel), looked up under
    // the lobby lock once and kept: a frame the engine sends then takes no
    // lock at all on its way out.
    let mut outboxes = Vec::new();
    let mut watchers = None;
    let traffic = crate::metrics::traffic_of(state, game_id);
    let mut deaf_until: Option<tokio::time::Instant> = None;
    loop {
        tokio::select! {
            outbound = rx.recv() => {
                let Some(outbound) = outbound else { return };
                // An engine hangs up after its last frames, and the game's
                // result is one of them: what it sent is still read.
                if deaf_until.is_none() && send_queued(socket, &outbound, rx).await.is_err() {
                    deaf_until = Some(tokio::time::Instant::now() + LAST_WORDS);
                }
            }
            () = tokio::time::sleep_until(deaf_until.unwrap_or_else(tokio::time::Instant::now)),
                if deaf_until.is_some() => return,
            frame = socket.recv() => {
                match next_envelope(frame) {
                    Incoming::Msg(v1::envelope::Msg::SeatFrame(seat_frame)) => {
                        let Some(outbox) = outbox_of(state, game_id, &mut outboxes, seat_frame.seat) else {
                            continue;
                        };
                        let Some(envelope) = for_the_table(game_id, seat_frame.envelope) else {
                            continue;
                        };
                        traffic.seat_told(seat_frame.seat as usize, &envelope);
                        // No receivers is fine: a seat with no live socket
                        // is a seat nobody is waiting at.
                        let _ = outbox.send(as_current_view(envelope));
                    }
                    // The public table, to every spectator at once
                    // (`docs/protocol/watching.md` §"Spectators
                    // (protocol 26)").
                    Incoming::Msg(v1::envelope::Msg::SpectatorFrame(frame)) => {
                        let Some(envelope) = for_the_table(game_id, frame.envelope) else {
                            continue;
                        };
                        traffic.watchers_told(&envelope);
                        if let Some(watchers) = watchers_of(state, game_id, &mut watchers) {
                            let bytes = as_current_view(envelope);
                            // What brings one of the unseen up to the stream
                            // is nothing a spectator lacks.
                            if !frame.unseen {
                                let _ = watchers.spectators.send(bytes.clone());
                            }
                            let _ = watchers.unseen.send(bytes);
                        }
                    }
                    // Hidden cards, for administrators who asked for them and
                    // for no other socket (`routes/watch/hidden.rs`). Not in
                    // the game's traffic: nobody at it was told anything.
                    Incoming::Msg(v1::envelope::Msg::AdministratorFrame(frame)) => {
                        if let Some(hidden) = Hidden::of(frame.envelope)
                            && let Some(watchers) = watchers_of(state, game_id, &mut watchers)
                        {
                            let _ = watchers.hidden.send(hidden);
                        }
                    }
                    Incoming::Msg(v1::envelope::Msg::GameProgress(progress)) => {
                        traffic.progress(progress);
                    }
                    // Never forwarded: the record is omniscient (#315).
                    Incoming::Msg(v1::envelope::Msg::GameRecordChunk(piece)) => {
                        let was_cut = record.cut();
                        if piece.last
                            && let Some(game) = state.lobby.lock().games.get_mut(game_id)
                        {
                            game.ending.recorded = true;
                        }
                        record.take(piece);
                        // No longer the whole game, so not one a restart
                        // could resume (`keep`).
                        if record.cut() && !was_cut {
                            if let Some(game) = state.lobby.lock().games.get_mut(game_id) {
                                game.kept = crate::lobby::Kept::Cut;
                            }
                            state.keeper.touch(game_id);
                        }
                    }
                    // A report's ask answered (#323): the piece it asked for
                    // came before this on the socket and is already handed
                    // to the writer, so the report is told once that is
                    // stored. This game's own asks only, whatever the frame
                    // says it is about. Never forwarded either.
                    Incoming::Msg(v1::envelope::Msg::RecordFlushed(ack)) => {
                        if let Some(done) = state.record_flushes.answered(game_id, ack.nonce) {
                            record.flushed(done);
                        }
                    }
                    Incoming::Msg(v1::envelope::Msg::SeatParticipationEnded(ended)) => {
                        // This socket proved the engine capability for this game.
                        // Never consume this evidence from a player-facing socket.
                        let changed = {
                            let mut lobby = state.lobby.lock();
                            lobby.games.get_mut(game_id).is_some_and(|game| {
                                game.end_participation(&ended.seats)
                            })
                        };
                        if changed {
                            state.lobby_moved();
                        }
                    }
                    Incoming::Msg(v1::envelope::Msg::GameEnded(ended)) => {
                        if ended.game_id != game_id { continue; }
                        engine_ended(state, game_id, record, &ended);
                        return;
                    }
                    Incoming::Msg(_) | Incoming::Ignored => {}
                    Incoming::Closed => return,
                }
            }
        }
    }
}

fn engine_ended(
    state: &Shared,
    game_id: &str,
    record: &mut crate::record::Sink,
    ended: &v1::GameEnded,
) {
    tracing::info!(game_id, winners = ?ended.winners, reason = ended.reason, "game over");
    let (ranked, party, valid_ending, closing) = {
        let mut lobby = state.lobby.lock();
        let Some(game) = lobby.games.get_mut(game_id) else {
            return;
        };
        let valid_ending = crate::world::duel::ending(
            game,
            &ended.winners,
            &ended.final_life,
            &ended.eliminated,
            record.complete(),
        )
        .unwrap_or(true);
        if game.lab.is_some() {
            state
                .lab
                .ended(game_id, &ended.winners, ended.turn, &ended.reason);
        }
        let party = game.world.as_ref().map(crate::world::duel::Binding::party);
        let closing = game.ending.ordered.take();
        (game.ranked.is_some(), party, valid_ending, closing)
    };
    state.drafts.ended(&state.lobby, game_id, &ended.winners);
    let valid_duel = record.complete() && matches!(ended.winners.as_slice(), [] | [0 | 1]);
    record.ended(crate::record::Ending {
        timing_partial: false,
        timings: crate::metrics::traffic_of(state, game_id).timings(),
        // The frozen party size identifies the first team's prefix even
        // when there are more or fewer opposing seats.
        world: party.filter(|_| valid_ending).map(|party| {
            baylee_db::world_encounter::PartyEnding {
                final_life: ended.final_life[..party].to_vec(),
                eliminated: ended.eliminated[..party].to_vec(),
            }
        }),
        winners: ended
            .winners
            .iter()
            .filter_map(|&w| u8::try_from(w).ok())
            .collect(),
        turn: Some(ended.turn).filter(|&t| t != 0 && (!ranked || valid_duel) && valid_ending),
        reason: ended.reason.clone(),
    });
    if let Some(result) = crate::challenges::completion(state, game_id, ended)
        && let Some(stored) = record.challenge(result)
    {
        crate::record::finalizing(state, game_id, stored);
    }
    if ranked || party.is_some() {
        let (done, stored) = tokio::sync::oneshot::channel();
        record.flushed(done);
        crate::record::finalizing(state, game_id, stored);
    }
    end_game(state, game_id);
    if let Some(closing) = closing {
        let _ = closing.send(ended.reason == baylee_protocol::CLOSED_BY_ADMIN);
    }
}
fn plays_modes(game: &crate::lobby::LobbyGame, link: u32) -> bool {
    if link < baylee_protocol::ARCHENEMY_LINK
        && [
            game.setup.game_type.as_ref(),
            game.preset
                .as_ref()
                .and_then(|p| p.house_rules.game_type.as_ref()),
        ]
        .into_iter()
        .flatten()
        .any(|kind| matches!(kind, baylee_core::preset::SpecialGameType::Archenemy(_)))
    {
        return false;
    }
    link >= baylee_protocol::TABLE_MODES_LINK
        || (game.setup.modes.is_none()
            && game
                .preset
                .as_ref()
                .is_none_or(|p| p.house_rules.modes.is_none()))
}

#[test]
fn archenemy_needs_a_capable_engine_even_without_modes() {
    let mut game = crate::lobby::LobbyGame::blank("table".into(), 1);
    game.setup.game_type = Some(baylee_core::preset::SpecialGameType::Archenemy(
        baylee_core::preset::ArchenemySettings::default(),
    ));
    assert!(!plays_modes(&game, baylee_protocol::ARCHENEMY_LINK - 1));
    assert!(plays_modes(&game, baylee_protocol::ENGINE_LINK));
}

#[test]
fn an_engine_below_link_five_gets_no_table_with_modes() {
    let mut game = crate::lobby::LobbyGame::blank("table".into(), 1);
    let old = baylee_protocol::TABLE_MODES_LINK - 1;
    assert!(plays_modes(&game, old));
    game.setup.modes.five_lands = true;
    assert!(!plays_modes(&game, old));
    assert!(plays_modes(&game, baylee_protocol::ENGINE_LINK));
    let deck = baylee_cards::decks::from_lines("woods", &["40 Forest".into()], &[], &[]).unwrap();
    let mut preset = baylee_cards::decks::preset_for(1, &deck, &deck);
    game.setup.modes = baylee_core::preset::TableModes::supported();
    game.setup.modes.five_lands = false;
    baylee_cards::decks::apply_room_setup(&mut preset, &game.setup).unwrap();
    game.preset = Some(preset);
    game.setup.modes = baylee_core::preset::TableModes::default();
    assert!(!plays_modes(&game, old));
    assert!(plays_modes(&game, baylee_protocol::ENGINE_LINK));
}
