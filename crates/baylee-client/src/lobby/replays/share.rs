//! What a player's own list changes at the gateway: a game archived or
//! brought back, and shown to everyone or not.

#[allow(clippy::wildcard_imports)] // the replays' own vocabulary
use super::*;

/// Two presses closer together than this are one.
const TWICE: std::time::Duration = std::time::Duration::from_millis(600);

/// Archives entry `i`, or brings it back: a local record moves between
/// its folder and the archive here, a hosted game is archived on the
/// gateway (§18.1: its record stays, only this account's list changes).
pub(super) fn archive(state: &mut LobbyState, mailbox: &Mailbox, i: usize, archived: bool) {
    let Some(entry) = state.replays.library.entries().get(i).cloned() else {
        return;
    };
    // Pressed twice: the next game may stand where this one stood by then.
    let again = state.replays.moved.is_some_and(|at| at.elapsed() < TWICE);
    if entry.archived == archived || again {
        return;
    }
    state.replays.moved = Some(web_time::Instant::now());
    let lang = state.lobby.lang();
    match &entry.source {
        EntrySource::Local { file } => {
            if let Err(why) = archive_local(file, archived) {
                state.lobby.say(ReplayPhrase::Failed.fill(lang, &[&why]));
                return;
            }
        }
        EntrySource::Hosted { game, .. } => send_archive(state, mailbox, game, archived),
    }
    state.replays.library.set_archived(&entry.source, archived);
    let note = if archived {
        ReplayPhrase::ArchivedNote
    } else {
        ReplayPhrase::UnarchivedNote
    };
    state.lobby.note_said(note.text(lang));
}

#[cfg(not(target_arch = "wasm32"))]
fn archive_local(file: &str, archived: bool) -> Result<(), String> {
    crate::replay::local::archive(file, archived)
}

#[cfg(target_arch = "wasm32")]
fn archive_local(_file: &str, _archived: bool) -> Result<(), String> {
    Err("no kept records in a browser".to_string())
}

/// The gateway's archive door for a hosted game (§18.1, owner 13.10.2026:
/// archive, not delete): `PUT /replays/{game}/archived {"archived": …}`.
fn send_archive(state: &LobbyState, mailbox: &Mailbox, game: &str, archived: bool) {
    send(
        state,
        mailbox,
        ehttp::Method::PUT,
        &format!("/replays/{game}/archived"),
        &serde_json::json!({ "archived": archived }),
        refusal,
    );
}

/// The viewer's consent for a hosted game (§18.2): `PUT
/// /replays/{game}/share {"shared": …}`. `false` when there is no session
/// to send it with.
pub(super) fn send_share(
    state: &LobbyState,
    mailbox: &Mailbox,
    game: &str,
    shared: bool,
    answer: impl 'static + Send + FnOnce(Taken) -> Option<Reply>,
) -> bool {
    send(
        state,
        mailbox,
        ehttp::Method::PUT,
        &format!("/replays/{game}/share"),
        &serde_json::json!({ "shared": shared }),
        answer,
    )
}

/// What came of a change: taken, or why not.
type Taken = Result<(), NotTaken>;

/// Why a change was not taken, as the player reads it, and whether that is
/// certain: a request nobody answered may have arrived all the same.
pub(crate) struct NotTaken {
    why: String,
    certain: bool,
}

/// A refusal alone is worth a word.
pub(super) fn refusal(taken: Taken) -> Option<Reply> {
    taken.err().map(|not| Reply::ReplayRefused { why: not.why })
}

/// A change of the end sheet's consent on its way to the gateway.
pub(crate) struct ShareAsked {
    pub(super) epoch: u64,
    pub(super) game: String,
    pub(super) shared: bool,
}

/// What came of the end sheet's consent for `game`, asked to be `shared`.
pub(crate) struct ShareAnswer {
    game: String,
    shared: bool,
    taken: Taken,
}

/// Whether the end sheet shows `game` as shared, or the gateway holds it so.
pub(super) fn shares(said: Option<&(String, bool)>, game: &str) -> bool {
    said.filter(|(of, _)| of == game)
        .is_none_or(|(_, shared)| *shared)
}

/// The end sheet's consent was pressed. One change is under way at a time:
/// two could arrive in either order, and the box would show the wrong one.
/// What was pressed meanwhile goes out with the answer ([`share_answered`]).
pub(in crate::lobby) fn share_from_the_end(
    state: &mut LobbyState,
    mailbox: &Mailbox,
    game: String,
) {
    let shared = state.replays.end_shares(&game);
    state.replays.end_share = Some((game, !shared));
    state.replays.end_refused = None;
    state.replays.end_redraw = true;
    if state.replays.end_asking.is_none() {
        ask_share(state, mailbox);
    }
}

/// Asks the gateway for what the end sheet shows, where it holds another
/// choice.
fn ask_share(state: &mut LobbyState, mailbox: &Mailbox) {
    let Some((game, shared)) = state.replays.end_share.clone() else {
        return;
    };
    let held = shares(state.replays.end_held.as_ref(), &game);
    if shared == held {
        return;
    }
    let asked = game.clone();
    if send_share(state, mailbox, &game, shared, move |taken| {
        Some(Reply::ReplayShare(ShareAnswer {
            game: asked,
            shared,
            taken,
        }))
    }) {
        state.replays.end_asking = Some(ShareAsked {
            epoch: state.gateway_epoch,
            game,
            shared,
        });
    } else {
        // No session to send it with.
        let why = Phrase::ReplayChangeUnconfirmed.text(state.lobby.lang());
        state.replays.end_share = Some((game.clone(), held));
        state.replays.end_refused = Some((game, why.to_string()));
        state.replays.end_redraw = true;
    }
}

/// The gateway answered the end sheet's consent, or nobody did. The box goes
/// back to what the gateway holds, with the reason beside it: left as pressed,
/// it said "not shared" over a hand the others could go on seeing. Where that
/// is not known it says "shared", which another press can change.
pub(in crate::lobby) fn share_answered(
    state: &mut LobbyState,
    mailbox: &Mailbox,
    answer: ShareAnswer,
) {
    let ShareAnswer {
        game,
        shared,
        taken,
    } = answer;
    state.replays.end_asking = None;
    state.replays.end_redraw = true;
    let held = match &taken {
        Ok(()) => shared,
        Err(not) => shares(state.replays.end_held.as_ref(), &game) || (shared && !not.certain),
    };
    state.replays.end_held = Some((game.clone(), held));
    if let Err(not) = taken {
        // Pressed again since: that choice still stands, and goes out below
        // where the gateway holds another.
        if state.replays.end_share == Some((game.clone(), shared)) {
            state.replays.end_refused = Some((game.clone(), not.why.clone()));
            state.replays.end_share = Some((game, held));
        }
        refused(state, not.why);
    }
    ask_share(state, mailbox);
}

/// Hears what came of the end sheet's consent while a table is open. Every
/// other answer waits for the lobby (`systems::poll`).
pub(in crate::lobby) fn hear_share(mut state: ResMut<LobbyState>, mailbox: Res<Mailbox>) {
    let heard: Vec<Reply> = {
        let Ok(mut box_) = mailbox.0.lock() else {
            return;
        };
        box_.extract_if(
            ..,
            |reply| matches!(reply, Reply::Remote(_, of) if matches!(**of, Reply::ReplayShare(_))),
        )
        .collect()
    };
    for reply in heard {
        if let Reply::Remote(epoch, of) = reply
            && epoch == state.gateway_epoch
            && let Reply::ReplayShare(answer) = *of
        {
            share_answered(&mut state, &mailbox, answer);
        }
    }
    // Asked of a gateway or a session that is gone: its answer is not heard.
    let epoch = state.gateway_epoch;
    if state
        .replays
        .end_asking
        .as_ref()
        .is_some_and(|asked| asked.epoch != epoch)
        && let Some(ShareAsked { game, shared, .. }) = state.replays.end_asking.take()
    {
        let why = Phrase::ReplayChangeUnconfirmed.text(state.lobby.lang());
        let taken = Err(NotTaken {
            why: why.to_string(),
            certain: false,
        });
        let answer = ShareAnswer {
            game,
            shared,
            taken,
        };
        share_answered(&mut state, &mailbox, answer);
    }
}

/// Sends a change to the gateway with the session, off the lobby's chain;
/// `reply` says what the lobby is told of the answer. `false` when there is no
/// session to send it with.
fn send(
    state: &LobbyState,
    mailbox: &Mailbox,
    method: ehttp::Method,
    path: &str,
    body: &serde_json::Value,
    reply: impl 'static + Send + FnOnce(Taken) -> Option<Reply>,
) -> bool {
    let Some(token) = state.lobby.token() else {
        return false;
    };
    let url = format!("{}{path}", state.gateway.trim_end_matches('/'));
    let mut request = ehttp::Request::post(url, serde_json::to_vec(body).unwrap_or_default());
    request.method = method;
    request.headers = ehttp::Headers::new(&[
        ("Accept", "application/json"),
        ("Content-Type", "application/json"),
    ]);
    request
        .headers
        .insert("Authorization", format!("Bearer {token}"));
    let box_ = Arc::clone(&mailbox.0);
    let epoch = state.gateway_epoch;
    let lang = state.lobby.lang();
    crate::transport::fetch(request, move |answer| {
        let taken = match answer {
            Ok(response) if response.ok => Ok(()),
            Ok(response) => Err(NotTaken {
                why: super::http::gateway_error(lang, &response),
                // A 5xx may be a proxy's, for an answer it lost.
                certain: response.status < 500,
            }),
            Err(_) => Err(NotTaken {
                why: Phrase::ReplayChangeUnconfirmed.text(lang).to_string(),
                certain: false,
            }),
        };
        if let Some(reply) = reply(taken)
            && let Ok(mut box_) = box_.lock()
        {
            box_.push(Reply::Remote(epoch, Box::new(reply)));
        }
    });
    true
}
