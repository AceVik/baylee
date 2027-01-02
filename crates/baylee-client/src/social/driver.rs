//! Frame-loop orchestration for the chat host.

#[allow(clippy::wildcard_imports)] // the host's own vocabulary
use super::*;

/// The session the lobby is signed in to, if any.
fn wanted_session(lobby: &LobbyState) -> Option<Session> {
    #[cfg(feature = "dev-control")]
    if lobby.seeded_social {
        return Some(seeded_session());
    }
    if !lobby.can_use_contacts() {
        return None;
    }
    if lobby.central_ready() {
        if lobby.central_terms_pending() {
            return None;
        }
        let raw_handle = {
            lobby
                .central
                .as_ref()
                .and_then(|c| c.profile_handle.clone())
                .filter(|h| !h.trim().is_empty())
        }
        // A gateway's projection is never authority for a Central identity.
        .unwrap_or_else(|| "Player#0000".to_string());
        let (handle, tag) = if let Some(tag) = social::tag_of(&raw_handle) {
            (raw_handle.clone(), tag.to_string())
        } else {
            (format!("{raw_handle}#0000"), "0000".to_string())
        };
        let gateway = if lobby.gateway.trim().is_empty() {
            baylee_client_core::lobby::gateway_list::pinned().to_string()
        } else {
            lobby.gateway.trim_end_matches('/').to_string()
        };
        let token = match lobby.lobby.token() {
            Some(tok)
                if !lobby.lobby.offline()
                    && !lobby.lobby.guest()
                    && !lobby.gateway.trim().is_empty() =>
            {
                tok.to_string()
            }
            _ => String::new(),
        };
        return Some(Session {
            gateway,
            token,
            handle,
            tag,
            guest: false,
        });
    }
    let me = lobby.lobby.me()?;
    if me.guest {
        return None;
    }
    let tag = social::tag_of(&me.handle)?.to_string();
    if let Some(token) = lobby.lobby.token() {
        return Some(Session {
            gateway: lobby.gateway.trim_end_matches('/').to_string(),
            token: token.to_string(),
            handle: me.handle.clone(),
            tag,
            guest: false,
        });
    }
    None
}

/// Drives the machine: the session, the gateway's answers, the socket, the
/// clock, the debounced state file.
#[allow(clippy::too_many_arguments, clippy::too_many_lines)] // a Bevy system: each input in turn
pub(super) fn drive(
    time: Res<Time<Real>>,
    mut lobby: ResMut<LobbyState>,
    mut prefs: Option<ResMut<crate::prefs::Prefs>>,
    mut host: ResMut<SocialHost>,
    keys: Res<ButtonInput<KeyCode>>,
    mouse: Option<Res<ButtonInput<MouseButton>>>,
    windows: Query<&Window>,
    phase: Option<Res<State<crate::DuelPhase>>>,
    ranked: Option<Res<crate::lobby::ranked::native::RankedSocket>>,
) {
    let host = &mut *host;
    super::friend_table::arrive(&mut lobby);
    let wanted = wanted_session(&lobby);
    if host.session != wanted
        && (!lobby.central_ready() || !host.rebind_central_gateway(wanted.as_ref()))
    {
        if host.session.is_some() {
            host.end();
        }
        host.session = wanted;
    }
    if let Some(prefs) = prefs.as_deref() {
        host.sync_prefs(&prefs.all().chat);
    }
    // Vault credentials are an invisible one-shot handoff. Mutating only that
    // field must not flag visible lobby state and rebuild its UI every frame.
    vault_access::discard_stale_login(lobby.bypass_change_detection());
    let Some(session) = host.session.clone() else {
        return;
    };
    if host.info == InfoState::Unknown {
        if session.token.is_empty() {
            let social = Some((baylee_protocol::social::SOCIAL_VERSION, 30));
            host.info = InfoState::Known(social);
            if host.machine.is_none() {
                let mut chat = prefs.as_deref().map_or_default(|p| p.all().chat.clone());
                if session.guest {
                    chat.notice_seen = true;
                }
                host.start(30, chat);
            }
        } else {
            host.info = InfoState::Asking;
            transport::ask_info(&host.mailbox, &session.gateway);
        }
    }
    let dt = time.delta_secs();
    let now = now_ms();
    let mut news = Vec::new();
    for arrived in host.mailbox.drain() {
        match arrived {
            Arrived::Info(social) => {
                host.info = InfoState::Known(social);
                if let Some((version, keep)) = social
                    && version == baylee_protocol::social::SOCIAL_VERSION
                {
                    if host.machine.is_none() {
                        let chat = prefs.as_deref().map_or_default(|p| p.all().chat.clone());
                        host.start(keep, chat);
                    } else if let Some(machine) = host.machine.as_mut() {
                        host.keep_days = keep;
                        machine.set_keep_days(keep);
                    }
                }
            }
            Arrived::Http { tag, status, body } => {
                if central::gateway_http(host, &tag, status, &body) {
                    continue;
                }
                if let Some(machine) = host.machine.as_mut() {
                    let effects = machine.on_http(tag, status, &body, now, &mut OsEntropy);
                    host.carry_out(effects);
                }
            }
            Arrived::Clock(offset) => {
                // Baylee Central's own clock counts where it keeps the
                // account; no game gateway sets the time of what goes there.
                if host.on_central() {
                    continue;
                }
                if let Some(machine) = host.machine.as_mut() {
                    machine.set_gateway_clock(offset);
                }
            }
            Arrived::Ticket(status, body) => {
                host.socket.ticket(
                    status,
                    &body,
                    &session.gateway,
                    &session.token,
                    &host.mailbox,
                    &mut news,
                );
            }
        }
    }
    vault_access::follow(host, lobby.bypass_change_detection());
    if let Some(prefs) = prefs.as_mut().filter(|p| p.from_central()) {
        central::sharing::sync(host, prefs);
    }
    if host.machine.is_none() {
        return;
    }
    if !session.token.is_empty() {
        host.socket.pump(
            dt,
            &session.gateway,
            &session.token,
            &host.mailbox,
            &mut news,
        );
    }
    central::tick(host, now);
    if let Some(profile) = central::refreshed_profile(host, || {
        lobby
            .central_handle()
            .map(|account| account.library_epoch())
    }) {
        // The chat vault is scoped to the tag. Close it and let the next
        // frame restore the new scope through the normal account path.
        let previous = lobby
            .central
            .as_mut()
            .and_then(|central| central.profile_handle.replace(profile.clone()));
        if lobby
            .lobby
            .me()
            .is_some_and(|me| !me.guest && previous.as_ref() == Some(&me.handle))
        {
            lobby.lobby.set_me(baylee_client_core::lobby::strips::Me {
                handle: profile,
                guest: false,
            });
        }
        host.end();
        return;
    }
    for item in news {
        if central::gateway_news(host, &item) {
            continue;
        }
        let Some(machine) = host.machine.as_mut() else {
            break;
        };
        let effects = match item {
            LinkNews::Up => machine.on_link(SocialLink::Up, now),
            LinkNews::Down => machine.on_link(SocialLink::Down, now),
            LinkNews::Refused | LinkNews::Unauthorized => machine.on_link(SocialLink::Refused, now),
            LinkNews::Frame(text) => {
                if let Ok(frame) = serde_json::from_str::<baylee_protocol::social::Down>(&text) {
                    machine.on_frame(frame, now, &mut OsEntropy)
                } else {
                    debug!("the social socket sent something unreadable");
                    Vec::new()
                }
            }
        };
        host.carry_out(effects);
    }
    // Input resets the idle clock (auto-away after ten minutes, §6).
    if keys.get_just_pressed().next().is_some()
        || mouse.is_some_and(|m| m.get_just_pressed().next().is_some())
    {
        host.idle = 0.0;
    } else {
        host.idle += dt;
    }
    if let Some(machine) = host.machine.as_mut() {
        for step in machine.steps() {
            if step.quiet() {
                debug!("chat: {step}");
            } else {
                info!("chat: {step}");
            }
        }
    }
    host.since_tick += dt;
    if phase
        .as_deref()
        .is_some_and(|phase| *phase.get() == crate::DuelPhase::Finished)
    {
        super::friend_table::rematch(&mut lobby, host, now);
    }
    if host.since_tick >= TICK_SECS {
        host.since_tick = 0.0;
        let idle_ms = std::time::Duration::from_secs_f32(host.idle.max(0.0))
            .as_millis()
            .try_into()
            .unwrap_or(u64::MAX);
        let focused = super::window::window_focused(&windows);
        let finished = phase
            .as_deref()
            .is_some_and(|phase| *phase.get() == crate::DuelPhase::Finished);
        let screen = lobby.lobby.screen();
        let duel = ranked
            .as_deref()
            .filter(|s| !s.protected)
            .map(|s| uuid::Uuid::from_bytes(s.game_id).to_string());
        let confirmed = central::following::playing(host, screen, duel.as_deref(), finished, now);
        let shared = if ranked.is_some()
            || (matches!(screen, baylee_client_core::lobby::Screen::Seated(_))
                && !central::following::older_gateway(host))
        {
            confirmed
        } else {
            social::doing::shared_table(screen, finished, &lobby.lobby, &session.gateway)
        };
        if let Some(machine) = host.machine.as_mut() {
            use baylee_client_core::social::doing;
            machine.set_focus(focused);
            let activity = if ranked.is_some() {
                (!finished).then_some(social::presence::Activity::Playing)
            } else {
                doing::doing(
                    screen,
                    finished,
                    baylee_client_core::lobby::strips::my_waiting_table(&lobby.lobby).is_some(),
                )
            };
            machine.set_doing(activity, shared);
            let effects = machine.tick(now, idle_ms);
            host.carry_out(effects);
        }
    }
    if let Some(machine) = host.machine.as_mut()
        && machine.wants_entropy()
    {
        let effects = machine.flush(now, &mut OsEntropy);
        host.carry_out(effects);
    }
    if let Some((left, _)) = host.save.as_mut() {
        *left -= dt;
        if *left <= 0.0 {
            host.flush_save();
        }
    }
    if let Some(upto) = host.vault.ready_ack()
        && let Ok(text) = serde_json::to_string(&baylee_protocol::social::Up::Ack { upto })
        && host.socket.send(text)
    {
        host.vault.sent_ack(upto);
    }
}
