//! The lobby's half of the gateway conversation: one [`LobbyRequest`]
//! becomes one HTTP call, and its answer becomes one [`LobbyEvent`].
//!
//! Split from the state machine on purpose — the route mapping is what a
//! typo breaks, and here it can be read against `docs/protocol.md` in one
//! screen.

#[allow(clippy::wildcard_imports)] // the lobby's own vocabulary
use super::*;
use client_core::lobby::play::ClockChoice;

mod seat;
pub(super) mod submitted;

// ------------------------------------------------------------------ HTTP

/// Performs a request the state machine asked for, if it asked for one.
///
/// Two performers, one protocol. A gateway answers over a socket and leaves
/// its reply in the mailbox for a later frame; offline answers out of the
/// registry and a file, in this call. The immediate answer is *posted into
/// the mailbox* rather than returned, which is what makes those the same
/// thing to everything above here: no caller has to know which performer it
/// got, and an offline reply goes round exactly the loop a networked one
/// does.
#[allow(clippy::too_many_lines)]
pub(crate) fn dispatch(state: &mut LobbyState, mailbox: &Mailbox, request: Option<LobbyRequest>) {
    let Some(request) = request else {
        return;
    };
    // The offline performer writes the words a player reads, so it needs
    // the language the lobby is speaking. A gateway does not: its rows are
    // account names, which have no language.
    #[cfg(test)]
    if let Some(server) = &mut state.server {
        let event = server(request);
        if let Ok(mut box_) = mailbox.0.lock() {
            box_.push(Reply::Event(event));
        }
        return;
    }
    let lang = state.lobby.lang();
    let pool = matches!(request, LobbyRequest::LoadPool);
    // A language model this client seats in a locked room it opened needs
    // the password (`crate::tableseats`), which the box forgets.
    if let LobbyRequest::CreateGame { password, .. } = &request {
        state.llm.remember_password(password);
    }
    if state.offline.is_some() {
        let is_sync_build = matches!(
            request,
            LobbyRequest::LoadPool | LobbyRequest::LoadDeck { .. }
        );
        let event = state
            .offline
            .as_mut()
            .expect("checked above")
            .perform(request, lang);
        if is_sync_build {
            let next = state.lobby.apply(event);
            dispatch(state, mailbox, next);
        } else if let Ok(mut box_) = mailbox.0.lock() {
            box_.push(if pool {
                Reply::PoolLanguage(lang, event)
            } else {
                Reply::Event(event)
            });
        }
        return;
    }
    let Some(request) = super::central::decks::dispatch(state, mailbox, request) else {
        return;
    };
    let Some(request) = submitted::resolve(state, mailbox, request) else {
        return;
    };
    if state.central_without_gateway() {
        match request {
            LobbyRequest::LoadPool
            | LobbyRequest::LoadPrintings { .. }
            | LobbyRequest::Library(_) => {
                let is_sync_build = matches!(request, LobbyRequest::LoadPool);
                let local = state
                    .local_decks
                    .get_or_insert_with(offline::Offline::catalogue);
                let event = local.perform(request, lang);
                if is_sync_build {
                    let next = state.lobby.apply(event);
                    dispatch(state, mailbox, next);
                } else if let Ok(mut box_) = mailbox.0.lock() {
                    box_.push(if pool {
                        Reply::PoolLanguage(lang, event)
                    } else {
                        Reply::Event(event)
                    });
                }
                return;
            }
            LobbyRequest::ListGames(_) => {
                if let Ok(mut box_) = mailbox.0.lock() {
                    box_.push(Reply::Event(LobbyEvent::Games(
                        client_core::lobby::GameListing::default(),
                    )));
                }
                return;
            }
            LobbyRequest::ListSeats => {
                if let Ok(mut box_) = mailbox.0.lock() {
                    box_.push(Reply::Event(LobbyEvent::Seats(
                        client_core::lobby::resume::Listing::default(),
                    )));
                }
                return;
            }
            LobbyRequest::HostedProfiles => {
                if let Ok(mut box_) = mailbox.0.lock() {
                    box_.push(Reply::Event(LobbyEvent::HostedProfiles(Vec::new())));
                }
                return;
            }
            _ => {}
        }
    }
    if state.central.is_some() {
        match request {
            LobbyRequest::LogIn { username, password } => {
                state.lobby.tell(Phrase::CentralSigningIn, &[]);
                super::central::login(state, mailbox, username, password);
                return;
            }
            // A guest is the gateway's own, with nothing of Central's behind
            // it, so its end goes to the gateway, as its door did.
            LobbyRequest::DeleteAccount { .. } if state.lobby.guest() => {}
            LobbyRequest::DeleteAccount { mut password } => {
                use zeroize::Zeroize as _;
                password.zeroize();
                state.lobby.apply(LobbyEvent::Failed(
                    "Account deletion requires Central verification and is not available yet."
                        .into(),
                ));
                return;
            }
            // The guest door a gateway left open, pressed by the player
            // (`central::guest_here`): the gateway's own route, as ever.
            LobbyRequest::PlayAsGuest { .. } if state.central_guest_door() => {}
            LobbyRequest::Register { .. }
            | LobbyRequest::ChangePassword { .. }
            | LobbyRequest::PlayAsGuest { .. } => {
                state.lobby.apply(LobbyEvent::Failed(
                    "Please use Baylee Central sign-in.".into(),
                ));
                return;
            }
            _ => {}
        }
    }
    // A password goes to Central or nowhere, whatever the form was drawn for
    // (`docs/central-login.md` §"Legacy migration"): no gateway takes one.
    if carries_a_password(&request) {
        state.lobby.apply(LobbyEvent::Failed(
            "Please use Baylee Central sign-in.".into(),
        ));
        return;
    }
    // What rarity, set and format read; asked beside the pool for the same
    // reason as the blocks under it, and answered from a kept copy by version.
    if pool {
        super::poolfacts::ask(state, mailbox);
    }
    let login = crate::social::vault_access::Login::from_request(&state.gateway, &request);
    let token = state.lobby.token();
    // The builder marks the cards this gateway blocked (`GET
    // /cards/blocked`); asked beside the pool, off the one-request chain,
    // and never offline, where nothing is blocked.
    if pool && let Some(token) = token {
        ask_aside::<BlockedBody>(
            &state.gateway,
            "/cards/blocked",
            token,
            state.gateway_epoch,
            mailbox,
            |body| Reply::Event(LobbyEvent::BlockedCards(body.blocked)),
        );
    }
    let recover = submitted::worn::Selection::recover(state, &request);
    let (request, expect) = build(&state.gateway, token, &state.lang, request);
    let expect = recover.map_or(expect, |selection| Expect::Submitted(Box::new(selection)));
    fetch(request, expect, state, mailbox, login);
}

/// The HTTP call one lobby request becomes, and what to make of its answer.
///
/// Separate from [`dispatch`] so the mapping onto the gateway's routes can be
/// tested without a socket: a wrong path or a misspelled field would otherwise
/// only show up as a 404 in somebody's hands.
pub(super) fn build(
    base: &str,
    token: Option<&str>,
    lang: &str,
    request: LobbyRequest,
) -> (ehttp::Request, Expect) {
    build_with_deck(base, token, lang, request, None)
}

#[allow(clippy::too_many_lines)] // one arm per route, read top to bottom
fn build_with_deck(
    base: &str,
    token: Option<&str>,
    lang: &str,
    request: LobbyRequest,
    submitted: Option<serde_json::Value>,
) -> (ehttp::Request, Expect) {
    // A gateway URL out of a `.env` file very often ends in one.
    let base = base.trim_end_matches('/');
    let (request, expect) = match request {
        // Refused before this ([`carries_a_password`]). Should one ever come
        // this far, what was typed still does not leave.
        LobbyRequest::Register { .. }
        | LobbyRequest::LogIn { .. }
        | LobbyRequest::ChangePassword { .. } => (
            json_post(
                &format!("{base}/auth/central/login"),
                &serde_json::json!({}),
            ),
            Expect::LoggedIn,
        ),
        LobbyRequest::PlayAsGuest { display_name } => (
            json_post(
                &format!("{base}/auth/guest"),
                &serde_json::json!({ "display_name": display_name, "lang": lang }),
            ),
            Expect::Guest,
        ),
        // Signed with the token it ends, which the lobby no longer holds.
        LobbyRequest::LogOut { token } => (
            bearer(
                json_post(&format!("{base}/auth/logout"), &serde_json::json!({})),
                Some(&token),
            ),
            Expect::LoggedOut,
        ),
        // Fire and forget, as a sign-out: the table is already closed here,
        // and a gateway that did not hear it waits out the reconnect window.
        LobbyRequest::Depart { token } => (
            bearer(
                json_post(&format!("{base}/lobby/depart"), &serde_json::json!({})),
                Some(&token),
            ),
            Expect::LoggedOut,
        ),
        LobbyRequest::Library(request) => library_request(base, request),
        LobbyRequest::ListDecks => (ehttp::Request::get(format!("{base}/decks")), Expect::Decks),
        LobbyRequest::ListSeats => (
            ehttp::Request::get(format!("{base}/lobby/seats")),
            Expect::Seats,
        ),
        LobbyRequest::LoadPool => (
            // Signed with the session, as every catalog route is (#270). The
            // lang decides whether names and rules text come back
            // translated, and it is the same one the duel reads card text in.
            ehttp::Request::get(format!(
                "{base}/pool?lang={}",
                Lang::of(lang).catalog_code()
            )),
            Expect::Pool,
        ),
        LobbyRequest::LoadPrintings { card } => (
            // Signed, as the pool is (#270): the printings are the catalog's.
            ehttp::Request::get(format!("{base}/printings?card={card}")),
            Expect::Printings,
        ),
        LobbyRequest::LoadDeck { deck_id } => (
            ehttp::Request::get(format!("{base}/decks/{deck_id}")),
            Expect::DeckLoaded,
        ),
        LobbyRequest::SaveDeck {
            deck_id,
            name,
            cards,
            sideboard,
            commanders,
            format,
        } => {
            let mut body = serde_json::json!({
                "name": name,
                "cards": cards,
                "sideboard": sideboard,
                "commanders": commanders,
            });
            // Absent rather than null: a deck that does not say keeps what
            // it said, and a new one is read off its commanders.
            if let Some(format) = format {
                body["format"] = serde_json::Value::String(format);
            }
            match deck_id {
                // Editing an existing deck overwrites it; without an id this
                // is a new one. Getting that backwards would either lose the
                // original or leave a duplicate behind on every save.
                Some(id) => (
                    json_body(ehttp::Method::PUT, &format!("{base}/decks/{id}"), &body),
                    Expect::DeckSaved,
                ),
                None => (
                    json_post(&format!("{base}/decks"), &body),
                    Expect::DeckSaved,
                ),
            }
        }
        LobbyRequest::ListBanlists => (
            ehttp::Request::get(format!("{base}/banlists")),
            Expect::Banlists,
        ),
        LobbyRequest::LoadBanlist { id, into } => (
            ehttp::Request::get(format!("{base}/banlists/{id}")),
            Expect::Banlist(into),
        ),
        LobbyRequest::CopyBanlist { id, name, format } => (
            json_post(
                &format!("{base}/banlists"),
                &serde_json::json!({"name": name, "format": format, "copy_of": id}),
            ),
            Expect::Banlist(client_core::lobby::ListFor::Editor),
        ),
        LobbyRequest::SaveBanlist {
            id,
            name,
            format,
            entries,
        } => {
            let entries: Vec<_> = entries
                .iter()
                .map(|(oracle_id, status)| {
                    serde_json::json!({"oracle_id": oracle_id, "status": status.word()})
                })
                .collect();
            let body = serde_json::json!({"name": name, "format": format, "entries": entries});
            let expect = Expect::Banlist(client_core::lobby::ListFor::Editor);
            match id {
                Some(id) => (
                    json_body(ehttp::Method::PUT, &format!("{base}/banlists/{id}"), &body),
                    expect,
                ),
                None => (json_post(&format!("{base}/banlists"), &body), expect),
            }
        }
        LobbyRequest::DeleteBanlist { id } => (
            ehttp::Request {
                method: ehttp::Method::DELETE,
                ..ehttp::Request::get(format!("{base}/banlists/{id}"))
            },
            Expect::BanlistDeleted(id),
        ),
        LobbyRequest::ChooseRoomList { game_id, list_id } => (
            json_post(
                &format!("{base}/lobby/games/{game_id}/list"),
                &serde_json::json!({"list_id": list_id}),
            ),
            Expect::Moved,
        ),
        LobbyRequest::ChooseRoomRules { game_id, rules } => (
            json_post(
                &format!("{base}/lobby/games/{game_id}/list"),
                &serde_json::json!({"rules": rules}),
            ),
            Expect::Moved,
        ),
        LobbyRequest::LoadRoomList { game_id, format } => (
            ehttp::Request::get(match format {
                Some(format) => format!("{base}/lobby/games/{game_id}/list?format={format}"),
                None => format!("{base}/lobby/games/{game_id}/list"),
            }),
            Expect::RoomList,
        ),
        LobbyRequest::LoadChairDecks { game_id } => (
            ehttp::Request::get(format!("{base}/lobby/games/{game_id}/decks")),
            Expect::ChairDecks,
        ),
        LobbyRequest::SetChairDecks {
            game_id,
            seat,
            decks,
        } => {
            // A private library's decks come with their rows (`submitted`).
            let decks = submitted.unwrap_or_else(|| {
                decks
                    .iter()
                    .map(|id| serde_json::json!({ "deck_id": id }))
                    .collect()
            });
            (
                json_post(
                    &format!("{base}/lobby/games/{game_id}/chairs/{seat}/decks"),
                    &serde_json::json!({ "decks": decks }),
                ),
                Expect::ChairChoice,
            )
        }
        LobbyRequest::DeleteDeck { deck_id } => (
            ehttp::Request {
                method: ehttp::Method::DELETE,
                ..ehttp::Request::get(format!("{base}/decks/{deck_id}"))
            },
            Expect::DeckDeleted,
        ),
        // A guest sends `{}` and not nothing: the gateway reads a JSON body
        // either way, and refuses an empty one.
        LobbyRequest::DeleteAccount { password } => (
            json_body(
                ehttp::Method::DELETE,
                &format!("{base}/account"),
                &match password {
                    Some(password) => serde_json::json!({ "password": password }),
                    None => serde_json::json!({}),
                },
            ),
            Expect::AccountDeleted,
        ),
        LobbyRequest::ListGames(query) => (
            ehttp::Request::get(format!("{base}/lobby/games?{}", params(&query))),
            Expect::Games,
        ),
        LobbyRequest::CreateGame {
            deck_id,
            mode,
            chairs,
            name,
            password,
            clock,
            ai,
            spectators,
        } => {
            let mut body = serde_json::json!({
                "allow_spectators": spectators,
                "deck_id": deck_id,
                "mode": mode.wire(),
                "seats": chairs,
                "name": name,
                "password": password,
            });
            // Left out unless chosen: a gateway that predates either takes
            // its own default, as it always did.
            match clock {
                Some(ClockChoice::Preset(name)) => body["clock"] = name.into(),
                Some(ClockChoice::Seconds(secs)) => body["decision_timeout_secs"] = secs.into(),
                None => {}
            }
            if let Some(ai) = ai {
                body["ai"] = serde_json::Value::String(ai);
            }
            (
                play_post(&format!("{base}/lobby/games"), body, submitted),
                Expect::Seat,
            )
        }
        LobbyRequest::JoinGame {
            game_id,
            deck_id,
            seat,
            password,
            invite,
        } => (
            play_post(
                &format!("{base}/lobby/games/{game_id}/join"),
                join_body(&deck_id, seat, &password, invite.as_deref()),
                submitted,
            ),
            Expect::Seat,
        ),
        // A ticket for a chair already held, answered exactly as a join is —
        // which is the whole reason nothing downstream had to learn about it.
        LobbyRequest::TakeSeat { game_id } => (
            json_post(
                &format!("{base}/lobby/games/{game_id}/seat"),
                &serde_json::json!({}),
            ),
            Expect::Seat,
        ),
        LobbyRequest::ConfigureRoom { game_id, update } => (
            json_post(
                &format!("{base}/lobby/games/{game_id}/configure"),
                &serde_json::to_value(update).expect("room update serializes"),
            ),
            Expect::Moved,
        ),
        LobbyRequest::McpOffer {
            game_id,
            seat,
            command,
        } => (
            json_post(
                &format!("{base}/lobby/games/{game_id}/chairs/{seat}/mcp-offer"),
                &serde_json::json!(command),
            ),
            Expect::Moved,
        ),
        LobbyRequest::Seating { game_id, command } => (
            json_post(
                &format!("{base}/lobby/games/{game_id}/seating"),
                &serde_json::json!(command),
            ),
            Expect::Moved,
        ),
        LobbyRequest::RenameTeam { game_id, command } => (
            json_post(
                &format!("{base}/lobby/games/{game_id}/team-name"),
                &serde_json::json!(command),
            ),
            Expect::Moved,
        ),
        LobbyRequest::SetSeat {
            game_id,
            seat,
            kind,
            ai,
            deck_id,
            team,
        } => (
            play_post(
                &format!("{base}/lobby/games/{game_id}/seats/{seat}"),
                serde_json::json!({
                    "kind": kind.map(|k| match k {
                        SeatKind::Human => "human",
                        SeatKind::Ai => "ai",
                    }),
                    "ai": ai,
                    "deck_id": deck_id,
                    "team": team,
                }),
                submitted,
            ),
            // The answer says what the whole lobby looks like; this client
            // is reading one page of it, so what it takes from the reply is
            // that something moved.
            Expect::Moved,
        ),
        // All three answer the same way, and for the same reason.
        LobbyRequest::SetReady { game_id, ready } => (
            json_post(
                &format!("{base}/lobby/games/{game_id}/ready"),
                &serde_json::json!({ "ready": ready }),
            ),
            Expect::Moved,
        ),
        LobbyRequest::StartGame { game_id } => (
            json_post(
                &format!("{base}/lobby/games/{game_id}/start"),
                &serde_json::json!({}),
            ),
            Expect::Moved,
        ),
        LobbyRequest::HandOver { game_id, seat } => (
            json_post(
                &format!("{base}/lobby/games/{game_id}/host"),
                &serde_json::json!({ "seat": seat }),
            ),
            Expect::Moved,
        ),
        LobbyRequest::RemovePlayer {
            game_id,
            seat,
            player,
        } => (
            json_post(
                &format!("{base}/lobby/games/{game_id}/remove"),
                &serde_json::json!({ "seat": seat, "player": player }),
            ),
            Expect::Moved,
        ),
        LobbyRequest::LeaveGame { game_id } => (
            json_post(
                &format!("{base}/lobby/games/{game_id}/leave"),
                &serde_json::json!({}),
            ),
            Expect::Left,
        ),
        // A ticket, exactly as a join answers — which is why pressing play
        // again needs nothing downstream of it that a join did not already
        // need.
        LobbyRequest::Rematch { game_id } => (
            json_post(
                &format!("{base}/lobby/games/{game_id}/rematch"),
                &serde_json::json!({}),
            ),
            Expect::Seat,
        ),
        LobbyRequest::HostedProfiles => (
            ehttp::Request::get(format!("{base}/lobby/llm-profiles")),
            Expect::HostedProfiles,
        ),
        // `202` with the chair's state; the listing that follows says it.
        LobbyRequest::OrderHosted {
            game_id,
            seat,
            profile,
        } => (
            json_post(
                &format!("{base}/lobby/games/{game_id}/chairs/{seat}/hosted"),
                &serde_json::json!({ "profile": profile }),
            ),
            Expect::Moved,
        ),
        LobbyRequest::CancelHosted { game_id, seat } => (
            ehttp::Request {
                method: ehttp::Method::DELETE,
                ..ehttp::Request::get(format!("{base}/lobby/games/{game_id}/chairs/{seat}/hosted"))
            },
            Expect::Moved,
        ),
    };
    (bearer(request, token), expect)
}

/// With a Central snapshot the gateway gets only its play fields. Its private
/// Central id is never a gateway-local deck reference.
fn play_post(
    url: &str,
    mut body: serde_json::Value,
    submitted: Option<serde_json::Value>,
) -> ehttp::Request {
    if let Some(deck) = submitted {
        let object = body
            .as_object_mut()
            .expect("lobby play requests are objects");
        object.remove("deck_id");
        object.insert("submitted_deck".into(), deck);
    }
    json_post(url, &body)
}

/// A JSON `POST`. Built by hand rather than through `ehttp`'s `json` feature,
/// which would pull serde into a crate that already has it.
///
/// The headers are replaced, not added to: `ehttp`'s `insert` appends, and
/// `Request::post` has already set a `text/plain` content type that axum's
/// `Json` extractor refuses.
pub(super) fn json_post(url: &str, body: &serde_json::Value) -> ehttp::Request {
    json_body(ehttp::Method::POST, url, body)
}

/// A JSON request with any method. `ehttp` only builds `GET` and `POST`, and
/// updating a deck is a `PUT`.
pub(super) fn json_body(
    method: ehttp::Method,
    url: &str,
    body: &serde_json::Value,
) -> ehttp::Request {
    let mut request = ehttp::Request::post(url, serde_json::to_vec(body).unwrap_or_default());
    request.method = method;
    request.headers = ehttp::Headers::new(&[
        ("Accept", "application/json"),
        ("Content-Type", "application/json"),
    ]);
    if url.contains("/lobby/games") {
        request.headers.insert(
            baylee_protocol::GAME_TYPES_HEADER,
            baylee_protocol::GAME_TYPES,
        );
    }
    request
}

/// Signs a request with the account token, when there is one.
pub(super) fn bearer(mut request: ehttp::Request, token: Option<&str>) -> ehttp::Request {
    if let Some(token) = token {
        request
            .headers
            .insert("Authorization", format!("Bearer {token}"));
    }
    request
}

/// Interprets an unsuccessful response in the context of the original request.
pub(super) fn refused_reply(
    response: &ehttp::Response,
    expect: &Expect,
    signed: bool,
    lang: Lang,
) -> Reply {
    // Only a signed 401 ends a session. The sign-in form may simply have
    // submitted the wrong password.
    if signed && response.status == 401 {
        return Reply::Expired;
    }
    if let Some(event) = client_core::lobby::account_refusal(response.status, &response.bytes) {
        return Reply::Event(event);
    }
    match response.status {
        502 | 504 => Reply::Event(LobbyEvent::GatewayLost),
        // The table went while its chair was asked for.
        404 if matches!(expect, Expect::Seat) && !response.bytes.is_empty() => {
            Reply::Event(LobbyEvent::TableGone)
        }
        // A gateway older than hosted seats (beta.7) offers no profiles.
        404 if matches!(expect, Expect::HostedProfiles) => {
            Reply::Event(LobbyEvent::HostedProfiles(Vec::new()))
        }
        // A route the gateway does not have answers with no body; everything
        // it refuses itself says why.
        404 if matches!(expect, Expect::ChairChoice) && response.bytes.is_empty() => Reply::Event(
            LobbyEvent::ChairDecks(client_core::lobby::Reading::Unsupported),
        ),
        // Asked quietly, so refused quietly.
        status if matches!(expect, Expect::ChairDecks) => Reply::Event(LobbyEvent::ChairDecks(
            if status == 404 && response.bytes.is_empty() {
                client_core::lobby::Reading::Unsupported
            } else {
                client_core::lobby::Reading::Unread
            },
        )),
        _ => Reply::Event(deck_refusal(response).map_or_else(
            || LobbyEvent::Failed(gateway_error(lang, response)),
            LobbyEvent::DeckRefused,
        )),
    }
}

/// Sends a request and posts its outcome to the mailbox.
fn fetch(
    request: ehttp::Request,
    expect: Expect,
    state: &LobbyState,
    mailbox: &Mailbox,
    mut login: Option<crate::social::vault_access::Login>,
) {
    let lang = state.lobby.lang();
    let signed = state.lobby.token().is_some();
    let epoch = state.gateway_epoch;
    let generation = state.lobby.stats_generation();
    let box_ = Arc::clone(&mailbox.0);
    let (expect, submitted) = match expect {
        Expect::Submitted(selection) => (selection.expects(), Some(selection)),
        ordinary => (ordinary, None),
    };
    let library = matches!(expect, Expect::Library(_));
    let pool = matches!(expect, Expect::Pool);
    // A request that names no gateway cannot have lost one.
    let addressed = request.url.contains("://");
    // A sign-out's answer changes nothing here: the session is already
    // forgotten, and a gateway that did not hear it lets it lapse — a guest
    // with it, at the gateway's next sweep. Said to the player it would be a
    // refusal on a form that has just been left.
    if matches!(expect, Expect::LoggedOut) {
        crate::transport::fetch(request, |_| {});
        return;
    }
    let signs_in = matches!(expect, Expect::LoggedIn | Expect::Guest);
    let seats = matches!(expect, Expect::Seats);
    let receive = move |result: ehttp::Result<ehttp::Response>| {
        // A sign-in's `terms_stale` (WG-1) is read before its event, so the
        // terms sheet knows whether to ask by the time the session lands.
        let stale = match &result {
            Ok(response) if response.ok && signs_in => {
                super::front::terms::stale_of(&response.bytes)
            }
            _ => None,
        };
        let reply = match result {
            Ok(response) if response.ok => Reply::Event(decode(lang, expect, &response)),
            Ok(response) => refused_reply(&response, &expect, signed, lang),
            Err(err) if addressed => {
                debug!(err, "the gateway did not answer");
                Reply::Event(LobbyEvent::GatewayLost)
            }
            Err(err) => Reply::Event(LobbyEvent::Failed(
                Phrase::GatewayNoAnswer.fill(lang, &[&err]),
            )),
        };
        let mut reply = match reply {
            Reply::Event(event @ LobbyEvent::Pool { .. }) if pool => {
                Reply::PoolLanguage(lang, event)
            }
            Reply::Event(LobbyEvent::Failed(error)) if library => Reply::Event(
                LobbyEvent::Library(client_core::lobby::library::Reply::Failed(error)),
            ),
            // The library waits for its own answer; it gets the plain words.
            Reply::Event(LobbyEvent::GatewayLost) if library => Reply::Event(LobbyEvent::Library(
                client_core::lobby::library::Reply::Failed(
                    Phrase::GatewayUnreachable.text(lang).to_string(),
                ),
            )),
            other => other,
        };
        if let Ok(mut box_) = box_.lock() {
            // HTTP can complete after a newer push. The page must still
            // resolve the player's request, but its totals use the same
            // freshness check as a stand-alone /lobby/stats answer.
            if let Reply::Event(LobbyEvent::Games(listing)) = &mut reply
                && let Some(stats) = listing.stats.take()
            {
                box_.push(Reply::Remote(
                    epoch,
                    Box::new(Reply::Stats(generation, stats)),
                ));
            }
            if let Some(stale) = stale {
                box_.push(Reply::Remote(
                    epoch,
                    Box::new(Reply::Terms(super::front::terms::TermsReply::Stale(stale))),
                ));
            }
            if let Reply::Event(LobbyEvent::LoggedIn { token, .. }) = &reply
                && let Some(mut login) = login.take()
            {
                login.accept(token);
                box_.push(Reply::Remote(epoch, Box::new(Reply::VaultLogin(login))));
            }
            let reply = match submitted {
                Some(selection) => Reply::SubmittedLook(selection, Box::new(reply)),
                None => reply,
            };
            box_.push(Reply::Remote(epoch, Box::new(reply)));
        }
    };
    if seats {
        crate::transport::fetch_limited(request, client_core::lobby::resume::MAX_BYTES, receive);
    } else {
        crate::transport::fetch(request, receive);
    }
}

/// Turns a successful response into the event the lobby is waiting for.
#[allow(clippy::too_many_lines)] // one arm per answer, read top to bottom
pub(super) fn decode(lang: Lang, expect: Expect, response: &ehttp::Response) -> LobbyEvent {
    /// `POST /auth/login`.
    #[derive(serde::Deserialize)]
    struct TokenBody {
        token: String,
        /// Absent from a gateway older than usernames (#269).
        #[serde(default)]
        username: Option<String>,
    }

    /// `POST /auth/guest` (#269).
    #[derive(serde::Deserialize)]
    struct GuestBody {
        token: String,
        handle: String,
    }

    /// `POST /decks`. An edit answers `204` and parses to nothing.
    #[derive(serde::Deserialize)]
    struct SavedDeck {
        deck_id: String,
    }

    /// `GET /printings`.
    #[derive(serde::Deserialize)]
    struct PrintingsBody {
        card: u32,
        printings: Vec<baylee_client_core::deckbuilder::Printing>,
        #[serde(default)]
        from_catalog: bool,
    }

    /// `GET /decks/{id}`.
    #[derive(serde::Deserialize)]
    struct StoredDeck {
        id: String,
        name: String,
        cards: Vec<String>,
        #[serde(default)]
        sideboard: Vec<String>,
        #[serde(default)]
        commanders: Vec<String>,
        #[serde(default)]
        format: String,
    }

    let body = response.text().unwrap_or_default();
    match expect {
        // Nothing to read: the account exists, and signing in is next.
        Expect::Guest => serde_json::from_str::<GuestBody>(body).map_or_else(
            |_| unreadable(lang, Phrase::TheSignIn),
            |b| {
                LobbyEvent::GuestIn(client_core::lobby::KeptGuest {
                    token: b.token,
                    handle: b.handle,
                })
            },
        ),
        // Never posted (see `fetch`); an answer read anyway is the `204` it is.
        Expect::LoggedOut => LobbyEvent::LoggedOut,
        // An edit answers `204` with no body and needs no id: the builder
        // already holds the one it is editing.
        Expect::Library(request) => decode_library(request, body, lang),
        Expect::DeckSaved => LobbyEvent::DeckSaved {
            deck_id: serde_json::from_str::<SavedDeck>(body)
                .ok()
                .map(|d| d.deck_id),
        },
        Expect::Banlists => {
            #[derive(serde::Deserialize)]
            struct Lists {
                lists: Vec<baylee_cardtext::ListRow>,
            }
            serde_json::from_str::<Lists>(body).map_or_else(
                |_| unreadable(lang, Phrase::TheDeckList),
                |b| LobbyEvent::Banlists(b.lists),
            )
        }
        Expect::Banlist(into) => serde_json::from_str(body).map_or_else(
            |_| unreadable(lang, Phrase::TheDeckList),
            |list| LobbyEvent::Banlist(list, into),
        ),
        Expect::RoomList => serde_json::from_str(body).map_or_else(
            |_| unreadable(lang, Phrase::TheDeckList),
            |list| LobbyEvent::RoomList(Some(list)),
        ),
        Expect::ChairDecks => LobbyEvent::ChairDecks(serde_json::from_str(body).map_or(
            client_core::lobby::Reading::Unread,
            client_core::lobby::Reading::Table,
        )),
        Expect::BanlistDeleted(id) => LobbyEvent::BanlistDeleted(id),
        Expect::DeckDeleted => LobbyEvent::DeckDeleted,
        Expect::AccountDeleted => LobbyEvent::AccountDeleted,
        Expect::Pool => decode_pool(lang, body),
        Expect::Printings => serde_json::from_str::<PrintingsBody>(body).map_or_else(
            |_| unreadable(lang, Phrase::ThePrintings),
            |b| LobbyEvent::Printings {
                card: b.card,
                printings: b.printings,
                from_catalog: b.from_catalog,
            },
        ),
        Expect::DeckLoaded => serde_json::from_str::<StoredDeck>(body).map_or_else(
            |_| unreadable(lang, Phrase::TheDeck),
            |d| LobbyEvent::DeckLoaded {
                id: d.id,
                name: d.name,
                cards: d.cards,
                sideboard: d.sideboard,
                commanders: d.commanders,
                format: d.format,
            },
        ),
        Expect::LoggedIn => serde_json::from_str::<TokenBody>(body).map_or_else(
            |_| unreadable(lang, Phrase::TheSignIn),
            |b| LobbyEvent::LoggedIn {
                token: b.token,
                username: b.username,
            },
        ),
        Expect::Decks => serde_json::from_str(body)
            .map_or_else(|_| unreadable(lang, Phrase::TheDeckList), LobbyEvent::Decks),
        Expect::Games => serde_json::from_str(body)
            .map_or_else(|_| unreadable(lang, Phrase::TheGameList), LobbyEvent::Games),
        Expect::Seats => client_core::lobby::resume::Listing::parse(body)
            .map_or_else(|| unreadable(lang, Phrase::TheGameList), LobbyEvent::Seats),
        // The body is the whole lobby, which is not what is being read.
        Expect::Moved | Expect::ChairChoice => LobbyEvent::Moved,
        Expect::Submitted(selection) => decode(lang, selection.expects(), response),
        Expect::Seat => seat::decode(body).unwrap_or_else(|| unreadable(lang, Phrase::TheSeat)),
        // Nothing comes back, so the lobby re-reads the list to find out what
        // the table looks like without us.
        Expect::Left => LobbyEvent::Left,
        Expect::HostedProfiles => decode_hosted(lang, body),
    }
}

/// `GET /cards/blocked`: `{"blocked": [...]}`.
#[derive(serde::Deserialize)]
struct BlockedBody {
    blocked: Vec<client_core::lobby::BlockedCard>,
}

/// `GET /pool`.
fn decode_pool(lang: Lang, body: &str) -> LobbyEvent {
    #[derive(serde::Deserialize)]
    struct PoolBody {
        cards: Vec<baylee_client_core::PoolCard>,
        #[serde(default)]
        has_text: bool,
        /// Said from 0.6.1 on: the answer holds every real card, and a deck
        /// with any of them can be saved.
        #[serde(default)]
        keeps_unplayable: bool,
    }
    serde_json::from_str::<PoolBody>(body).map_or_else(
        |_| unreadable(lang, Phrase::ThePool),
        |mut b| {
            if !b.keeps_unplayable {
                add_waiting(&mut b.cards);
            }
            LobbyEvent::Pool {
                cards: b.cards,
                has_text: b.has_text,
                keeps_waiting: b.keeps_unplayable,
            }
        },
    )
}

/// Adds the cards an older gateway leaves out of its pool, as ones no game
/// there takes: a deck that names them keeps them, and its player can see
/// what to replace, instead of being told that the cards do not exist.
fn add_waiting(cards: &mut Vec<baylee_client_core::PoolCard>) {
    use baylee_client_core::deckbuilder::Coverage;

    if cards.is_empty() {
        return;
    }
    let served: std::collections::HashSet<u32> = cards.iter().map(|card| card.index).collect();
    cards.extend(
        baylee_cards::pool::every_row()
            .iter()
            .filter(|card| !served.contains(&card.index))
            .map(|card| baylee_client_core::PoolCard {
                coverage: Coverage::Unimplemented,
                note: None,
                ..baylee_client_core::PoolCard::from_registry(card)
            }),
    );
}

/// `GET /lobby/llm-profiles`: `{"profiles": [...]}`.
fn decode_hosted(lang: Lang, body: &str) -> LobbyEvent {
    #[derive(serde::Deserialize)]
    struct HostedBody {
        profiles: Vec<client_core::lobby::hosted::HostedProfile>,
    }
    serde_json::from_str::<HostedBody>(body).map_or_else(
        |_| unreadable(lang, Phrase::TheGameList),
        |b| LobbyEvent::HostedProfiles(b.profiles),
    )
}

/// A table query as a query string, ready to append to a URL.
///
/// Shared with the push socket, which asks for the same page over a different
/// transport — the search a player typed has to reach both or the socket
/// starts answering a different question than the button did.
pub(super) fn params(query: &GameQuery) -> String {
    format!(
        "q={}&offset={}&limit={}",
        escape(&query.q),
        query.offset,
        query.limit
    )
}

/// Percent-encodes one query-string value.
///
/// Small on purpose: a table search is a person's typing, so the set that has
/// to survive is "anything at all", and the set that must not pass through is
/// everything with a meaning in a URL.
pub(super) fn escape(value: &str) -> String {
    let mut out = String::with_capacity(value.len());
    for byte in value.as_bytes() {
        match byte {
            b'A'..=b'Z' | b'a'..=b'z' | b'0'..=b'9' | b'-' | b'_' | b'.' | b'~' => {
                out.push(char::from(*byte));
            }
            _ => {
                const HEX: &[u8; 16] = b"0123456789ABCDEF";
                out.push('%');
                out.push(char::from(HEX[usize::from(byte >> 4)]));
                out.push(char::from(HEX[usize::from(byte & 0x0f)]));
            }
        }
    }
    out
}

/// The message for a body that arrived but made no sense.
fn unreadable(lang: Lang, what: Phrase) -> LobbyEvent {
    LobbyEvent::Failed(Phrase::Unreadable.fill(lang, &[what.text(lang)]))
}

/// Why a table's list turned a deck away, where this refusal says.
pub(super) fn deck_refusal(response: &ehttp::Response) -> Option<baylee_cardtext::DeckRefusal> {
    #[derive(serde::Deserialize)]
    struct Body {
        refused: Option<baylee_cardtext::DeckRefusal>,
    }
    serde_json::from_slice::<Body>(&response.bytes)
        .ok()
        .and_then(|body| body.refused)
}

/// A refusal with a stable reason in this client's words
/// (`docs/protocol/connecting.md` §"Refusals"), else the gateway's own
/// `{"error":…}`, or the bare status if it sent none.
/// Whether `request` holds something a player typed as a password.
const fn carries_a_password(request: &LobbyRequest) -> bool {
    matches!(
        request,
        LobbyRequest::Register { .. }
            | LobbyRequest::LogIn { .. }
            | LobbyRequest::ChangePassword { .. }
    )
}

/// Why no game takes a deck with these cards, by this client's own names for
/// them.
pub(super) fn cannot_be_played(
    lang: Lang,
    cards: impl IntoIterator<Item = baylee_core::ids::CardIndex>,
) -> String {
    Phrase::DeckNotReadyWhy.fill(lang, &[&named_cards(cards)])
}

/// The first of these cards by name, and a sign that there are more.
pub(super) fn named_cards(cards: impl IntoIterator<Item = baylee_core::ids::CardIndex>) -> String {
    /// How many of them are named.
    const NAMED: usize = 8;
    let mut names = cards
        .into_iter()
        .filter_map(|card| Some(baylee_cards::known(card)?.name()));
    let mut said: Vec<&str> = names.by_ref().take(NAMED).collect();
    if names.next().is_some() {
        said.push("\u{2026}");
    }
    said.join(", ")
}

pub(super) fn gateway_error(lang: Lang, response: &ehttp::Response) -> String {
    /// Every refusal the gateway sends has this shape.
    #[derive(serde::Deserialize)]
    struct Body {
        error: String,
        /// The cards a deck was turned away for. Said by this client's own
        /// names for them, so that no word of it is the gateway's.
        #[serde(default)]
        unplayable: Vec<Unplayable>,
    }
    #[derive(serde::Deserialize)]
    struct Unplayable {
        index: u32,
    }

    if let Some(refusal) = baylee_protocol::refusal::Refusal::read(&response.bytes) {
        return client_core::refusal::say(&refusal, lang);
    }
    response
        .text()
        .and_then(|body| serde_json::from_str::<Body>(body).ok())
        .map_or_else(
            || Phrase::GatewayAnswered.fill(lang, &[&response.status.to_string()]),
            |b| match b.error.as_str() {
                _ if !b.unplayable.is_empty() => cannot_be_played(
                    lang,
                    b.unplayable
                        .iter()
                        .map(|card| baylee_core::ids::CardIndex::new(card.index)),
                ),
                "invalid display name" => Phrase::AccountNameHint.text(lang).to_string(),
                "weak password" | "invalid password" => {
                    Phrase::AccountPasswordInvalid.text(lang).to_string()
                }
                // Anything else is the gateway's own sentence, and it reads
                // as the gateway's: this is the field a hostile one would use
                // to write in this client's voice.
                _ => client_core::refusal::say_sentence(&b.error, lang),
            },
        )
}

/// Asks once, at startup, whether this gateway takes sign-ups — and whether it
/// mirrors card art.
pub(super) fn ask_about_registration(state: Res<LobbyState>, mailbox: Res<Mailbox>) {
    if state.gateway_selected {
        probe_registration(&state, &mailbox);
    }
}

/// `GET /auth/config`.
#[derive(serde::Deserialize)]
#[expect(
    clippy::struct_excessive_bools,
    reason = "the answer's shape: each bool is a switch the gateway sets"
)]
struct AuthConfig {
    registration_enabled: bool,
    /// `open` or `off`. Absent from a gateway from before the word, which
    /// [`Registration::read`] answers from the flag above, as it answers a
    /// word it does not know (an older gateway's `invite` among them).
    #[serde(default)]
    registration: Option<String>,
    /// Whether `GET /art/…` serves card images.
    ///
    /// Defaulted rather than required: a gateway built before the mirror
    /// existed answers without the field, and the right reading of a
    /// missing answer is "no mirror", which is exactly what the client
    /// already did.
    #[serde(default)]
    art_cache: bool,
    #[serde(default)]
    submitted_decks: bool,
    /// Whether it takes guests (#269). Defaulted to no: a gateway from before
    /// guests has no route to offer.
    #[serde(default)]
    guests_enabled: bool,
    /// Whether it takes Baylee Central sign-ins. Defaulted to no: a gateway
    /// from before the field signs people in with its own routes.
    #[serde(default)]
    central: bool,
    /// Whether a page it serves may bring an account of Central's
    /// (`websign`). Defaulted to no: a gateway from before has no way in.
    #[cfg(target_arch = "wasm32")]
    #[serde(default)]
    web_sign_in: bool,
}

/// The clocks `GET /auth/config` lists, for the Create-table sheet. Read
/// apart from [`AuthConfig`], so a gateway that sends none — or one this
/// client cannot read — changes nothing about who may sign in.
#[derive(serde::Deserialize)]
struct ClockList {
    #[serde(default)]
    clocks: Vec<client_core::lobby::play::ClockPreset>,
}

/// The clocks in a `GET /auth/config` body; empty when it names none.
pub(super) fn auth_clocks(body: &str) -> Vec<client_core::lobby::play::ClockPreset> {
    serde_json::from_str::<ClockList>(body).map_or_else(|_| Vec::new(), |list| list.clocks)
}

pub(super) fn probe_registration(state: &LobbyState, mailbox: &Mailbox) {
    let box_ = Arc::clone(&mailbox.0);
    let gateway = state.gateway.clone();
    let epoch = state.gateway_epoch;
    let url = format!("{gateway}/auth/config");
    let pending = Arc::clone(&state.auth_probes);
    pending.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
    crate::transport::fetch(
        ehttp::Request::get(&url).with_timeout(Some(PROBE_TIMEOUT)),
        move |result| {
            pending.fetch_sub(1, std::sync::atomic::Ordering::Relaxed);
            let body = match &result {
                Ok(response) if response.ok => response.text(),
                // A gateway that is not up yet says nothing about registration.
                // Leaving the offer standing is the recoverable failure.
                _ => None,
            };
            let Some(body) = body else {
                return;
            };
            let clocks = auth_clocks(body);
            let Some(reply) = auth_config(body) else {
                return;
            };
            if let Ok(mut box_) = box_.lock() {
                box_.push(Reply::Remote(epoch, Box::new(reply)));
                if !clocks.is_empty() {
                    box_.push(Reply::Remote(epoch, Box::new(Reply::Clocks(clocks))));
                }
            }
        },
    );
}

/// What a `GET /auth/config` body says about who is let in, or `None` for a
/// body that is not one.
pub(super) fn auth_config(body: &str) -> Option<Reply> {
    let body = serde_json::from_str::<AuthConfig>(body).ok()?;
    Some(Reply::Registration {
        registration: Registration::read(body.registration_enabled, body.registration.as_deref()),
        art_cache: body.art_cache,
        submitted_decks: body.submitted_decks,
        guests: body.guests_enabled,
        central: body.central,
        // No gateway has a password of its own: past the cutover an account
        // comes through Central or not at all. This must not rest on anything
        // else a gateway says, or a hostile one could ask for the password.
        // The page of a gateway has no form for an account either: its player
        // signs in on baylee.app (`websign::door`).
        guests_only: !body.central || !super::central::here(),
        #[cfg(target_arch = "wasm32")]
        web_sign_in: body.web_sign_in,
    })
}

/// Asks every saved address about itself, once, at startup.
pub(super) fn ask_about_saved_gateways(mut state: ResMut<LobbyState>, mailbox: Res<Mailbox>) {
    for url in state.unasked_gateways() {
        probe_gateway(url, &mailbox);
    }
}

/// How long asking an address about itself may take.
///
/// Shorter than a lobby request's thirty seconds, because saving waits on
/// it with the button held down, and a gateway that has not said what it is
/// in ten seconds is not one to play on.
pub(super) const PROBE_TIMEOUT: std::time::Duration = std::time::Duration::from_secs(10);

/// Asks an address what it is (`GET /info`), and leaves the answer in the
/// mailbox under the address.
///
/// A 404 is asked once more, of `GET /auth/config`: every gateway from
/// before `/info` answers that route, and a server that answers neither is
/// not a gateway. Without the second question a mistyped *path* on a real
/// web server would be saved as an old gateway.
///
/// How long the first answer took is what the bars on its card show: nothing
/// is asked for them.
pub(super) fn probe_gateway(url: String, mailbox: &Mailbox) {
    let box_ = Arc::clone(&mailbox.0);
    let (info, older) = probe_requests(&url);
    let asked = bevy::platform::time::Instant::now();
    crate::transport::fetch(info, move |answer| {
        let millis = u32::try_from(asked.elapsed().as_millis()).ok();
        if let Some(probe) = read_info(&answer) {
            post_probe(&box_, url.clone(), probe.clone(), millis);
            if let Probe::Known(known) = probe
                && known.games_running.is_none()
            {
                let health_url = format!("{}/health", url.trim_end_matches('/'));
                let req = ehttp::Request::get(health_url).with_timeout(Some(PROBE_TIMEOUT));
                crate::transport::fetch(req, move |h_ans| {
                    if let Ok(resp) = h_ans
                        && let Some(enriched) = known.with_health(&resp.bytes)
                    {
                        post_probe(&box_, url, Probe::Known(enriched), millis);
                    }
                });
            }
            return;
        }
        crate::transport::fetch(older, move |answer| {
            post_probe(&box_, url, read_older(&answer), millis);
        });
    });
}

/// The two questions [`probe_gateway`] may ask: `GET /info`, then
/// `GET /auth/config` when that route is missing.
///
/// Built here and not inline, so a test can read the paths. A typo in the
/// first one would not fail anything a player sees at once: every real
/// gateway would answer the second, and the whole list would quietly turn
/// "version unknown".
pub(super) fn probe_requests(url: &str) -> (ehttp::Request, ehttp::Request) {
    let url = url.trim_end_matches('/');
    (
        ehttp::Request::get(format!("{url}/info")).with_timeout(Some(PROBE_TIMEOUT)),
        ehttp::Request::get(format!("{url}/auth/config")).with_timeout(Some(PROBE_TIMEOUT)),
    )
}

fn post_probe(mailbox: &Mutex<Vec<Reply>>, url: String, probe: Probe, millis: Option<u32>) {
    if let Ok(mut mailbox) = mailbox.lock() {
        mailbox.push(Reply::Gateway { url, probe, millis });
    }
}

/// What an answer to `GET /info` says, or `None` when the route is missing
/// and `GET /auth/config` has to be asked instead.
pub(super) fn read_info(answer: &Result<ehttp::Response, String>) -> Option<Probe> {
    match answer {
        Ok(response) if response.ok => Some(
            client_core::lobby::gateway_info::GatewayInfo::read(&response.bytes)
                .map_or(Probe::Silent, Probe::Known),
        ),
        Ok(response) if response.status == 404 => None,
        _ => Some(Probe::Silent),
    }
}

/// What an answer to `GET /auth/config` says about an address with no
/// `GET /info`.
pub(super) fn read_older(answer: &Result<ehttp::Response, String>) -> Probe {
    match answer {
        Ok(response)
            if response.ok && serde_json::from_slice::<AuthConfig>(&response.bytes).is_ok() =>
        {
            Probe::Older
        }
        _ => Probe::Silent,
    }
}

/// `POST /lobby/games/{id}/join`'s body: the invite only when there is
/// one, so a join without it is byte for byte what it was.
fn join_body(
    deck_id: &str,
    seat: Option<u32>,
    password: &str,
    invite: Option<&str>,
) -> serde_json::Value {
    let mut body = serde_json::json!({
        "deck_id": deck_id,
        "seat": seat,
        "password": password,
    });
    if let Some(invite) = invite {
        body["invite"] = serde_json::Value::String(invite.to_string());
    }
    body
}

fn library_request(
    base: &str,
    request: client_core::lobby::library::Request,
) -> (ehttp::Request, Expect) {
    use client_core::lobby::library::Request;
    let http = match &request {
        Request::House => ehttp::Request::get(format!("{base}/decks/shared")),
        Request::History(id) => ehttp::Request::get(format!("{base}/decks/{id}/history")),
        Request::Version(id, version) => {
            ehttp::Request::get(format!("{base}/decks/{id}/versions/{version}"))
        }
        Request::Copy(id) => json_post(&format!("{base}/decks/{id}/copy"), &serde_json::json!({})),
        Request::Restore(id, version) => json_post(
            &format!("{base}/decks/{id}/versions/{version}/revert"),
            &serde_json::json!({}),
        ),
    };
    (http, Expect::Library(request))
}

pub(super) fn decode_library(
    request: client_core::lobby::library::Request,
    body: &str,
    lang: Lang,
) -> LobbyEvent {
    use client_core::lobby::library::{Reply, Request};
    let parsed = match request {
        Request::House => serde_json::from_str(body).map(Reply::House),
        Request::History(id) => {
            serde_json::from_str(body).map(|history| Reply::History(id, history))
        }
        Request::Version(id, _) => {
            serde_json::from_str(body).map(|snapshot| Reply::Version(id, snapshot))
        }
        Request::Copy(_) => {
            #[derive(serde::Deserialize)]
            struct Copy {
                deck_id: String,
            }
            serde_json::from_str::<Copy>(body).map(|copy| Reply::Copied(copy.deck_id))
        }
        Request::Restore(id, _) => {
            serde_json::from_str::<serde_json::Value>(body).map(|_| Reply::Restored(id))
        }
    };
    LobbyEvent::Library(
        parsed.unwrap_or_else(|_| Reply::Failed(Phrase::LibraryReadFailed.text(lang).to_string())),
    )
}

/// What a side question to the gateway answered: the body, a spent session,
/// or nothing worth saying (an older gateway's `404`, an error).
pub(super) enum Side<T> {
    /// It answered.
    Said(T),
    /// A `401`: the session has ended.
    Expired,
    /// Nothing to say.
    Nothing,
}

/// Reads a side question's answer.
pub(super) fn read_side<T: serde::de::DeserializeOwned>(
    answer: &Result<ehttp::Response, String>,
) -> Side<T> {
    match answer {
        Ok(response) if response.ok => {
            serde_json::from_slice(&response.bytes).map_or(Side::Nothing, Side::Said)
        }
        Ok(response) if response.status == 401 => Side::Expired,
        _ => Side::Nothing,
    }
}

/// Whether a question [`read_side`] had nothing to say to may be asked again:
/// everything but the `404` of a gateway that does not know it, the `429` of
/// one that is asked too much included.
fn went_unanswered(answer: &Result<ehttp::Response, String>) -> bool {
    answer.as_ref().map_or(true, |said| said.status != 404)
}

/// Asks `GET {gateway}{path}` with the session, off the lobby's one-request
/// chain (WP0b-3: `/me`, `/lobby/stats`): nothing waits for it, and an
/// answer for a gateway since left is dropped by its epoch.
/// Whether `token` has a bearer's shape, as an admission's is checked: it is
/// kept and sent back, so what a gateway says here is not taken as it comes.
pub(super) fn is_bearer(token: &str) -> bool {
    token.len() == 64
        && token
            .bytes()
            .all(|byte| byte.is_ascii_digit() || (b'a'..=b'f').contains(&byte))
}

/// How soon a renewal that got no answer is tried again. A bearer wants
/// renewing well before it ends, so a dropped request costs nothing.
const BEARER_RETRY_SECS: u64 = 15;

/// `POST /auth/session/renew`, with no word to Central: the new bearer. A
/// refusal need not be the session's end, since a lost answer or a restarted
/// gateway looks the same, so [`Reply::BearerLost`] tries the gateway token.
pub(super) fn renew_bearer(gateway: &str, token: &str, epoch: u64, mailbox: &Mailbox) {
    #[derive(serde::Deserialize)]
    struct Renewed {
        token: String,
        renew_in: u64,
    }
    let url = format!("{}/auth/session/renew", gateway.trim_end_matches('/'));
    let request = bearer(
        ehttp::Request::post(url, Vec::new()).with_timeout(Some(PROBE_TIMEOUT)),
        Some(token),
    );
    let held = token.to_string();
    let box_ = Arc::clone(&mailbox.0);
    let receive = move |answer: ehttp::Result<ehttp::Response>| {
        let said = match read_side::<Renewed>(&answer) {
            Side::Said(body) if is_bearer(&body.token) => Reply::Event(LobbyEvent::BearerRenewed {
                token: body.token,
                renew_in: body.renew_in,
            }),
            Side::Expired => Reply::BearerLost,
            Side::Said(_) | Side::Nothing => Reply::Event(LobbyEvent::BearerRenewed {
                token: held,
                renew_in: BEARER_RETRY_SECS,
            }),
        };
        if let Ok(mut box_) = box_.lock() {
            box_.push(Reply::Remote(epoch, Box::new(said)));
        }
    };
    // A bearer and a number: far less than the limit every other answer has.
    crate::transport::fetch_limited(request, 1024, receive);
}

pub(super) fn ask_aside<T: serde::de::DeserializeOwned + Send + 'static>(
    gateway: &str,
    path: &str,
    token: &str,
    epoch: u64,
    mailbox: &Mailbox,
    reply: impl FnOnce(T) -> Reply + Send + 'static,
) {
    ask_aside_or(gateway, path, token, epoch, mailbox, reply, None);
}

/// [`ask_aside`] for a question somebody waits on: `missed` is said when no
/// answer came, or none that can be read. An older gateway's `404` stays
/// unsaid, as there.
pub(super) fn ask_aside_or<T: serde::de::DeserializeOwned + Send + 'static>(
    gateway: &str,
    path: &str,
    token: &str,
    epoch: u64,
    mailbox: &Mailbox,
    reply: impl FnOnce(T) -> Reply + Send + 'static,
    missed: Option<Reply>,
) {
    let url = format!("{}{path}", gateway.trim_end_matches('/'));
    let request = bearer(
        ehttp::Request::get(url).with_timeout(Some(PROBE_TIMEOUT)),
        Some(token),
    );
    let box_ = Arc::clone(&mailbox.0);
    crate::transport::fetch(request, move |answer| {
        let failed = went_unanswered(&answer);
        let said = match (read_side::<T>(&answer), missed) {
            (Side::Said(body), _) => reply(body),
            (Side::Expired, _) => Reply::Expired,
            (Side::Nothing, Some(missed)) if failed => missed,
            (Side::Nothing, _) => return,
        };
        if let Ok(mut box_) = box_.lock() {
            box_.push(Reply::Remote(epoch, Box::new(said)));
        }
    });
}

#[cfg(test)]
mod tests {
    use super::{Lang, gateway_error, went_unanswered};

    /// What a table with no other game to give answers to "play again". The
    /// sentences reached the player in English in every language.
    #[test]
    fn a_rematch_that_cannot_be_is_refused_in_the_players_language() {
        for (said, german) in [
            (
                "return to the draft for its next round",
                "Weiter geht es im Draft mit der nächsten Runde.",
            ),
            (
                "join the ranked queue to play again",
                "Ein weiteres Ranglistenspiel beginnt über die Gegnersuche.",
            ),
            (
                "return to Adventure to play again",
                "Kehr in die Welt zurück, um noch einmal zu spielen.",
            ),
        ] {
            let answer = ehttp::Response {
                url: String::new(),
                ok: false,
                status: 409,
                status_text: "Conflict".to_owned(),
                headers: ehttp::Headers::default(),
                bytes: serde_json::json!({ "error": said })
                    .to_string()
                    .into_bytes(),
            };
            assert_eq!(gateway_error(Lang::De, &answer), german);
        }
    }

    /// A page the gateway was too busy for (`429`) counted as one it does not
    /// know: nothing was said, and "older games" stayed grey for the visit.
    #[test]
    fn only_an_unknown_question_is_left_unsaid() {
        let said = |status: u16| {
            went_unanswered(&Ok(ehttp::Response {
                url: String::new(),
                ok: (200..300).contains(&status),
                status,
                status_text: String::new(),
                headers: ehttp::Headers::default(),
                bytes: Vec::new(),
            }))
        };
        assert!(!said(404), "an older gateway");
        for status in [200, 403, 429, 500, 503] {
            assert!(said(status), "{status}");
        }
        assert!(went_unanswered(&Err("timed out".to_owned())));
    }
}
