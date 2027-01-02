//! Bevy systems: the mailbox pump, the seat watch, text entry and the
//! pointer.
//!
//! Nothing here decides anything; each system turns an input into a
//! [`LobbyEvent`] and hands it to [`baylee_client_core::lobby`].

use super::press::in_lineage;
#[allow(clippy::wildcard_imports)] // the lobby's own vocabulary
use super::*;

// --------------------------------------------------------------- systems

/// Both the retained header and its details read the totals in place.
/// Only recovery changes which controls the player can use.
fn update_stats(
    state: &mut ResMut<LobbyState>,
    totals: baylee_client_core::lobby::strips::LobbyStats,
) {
    let recovering = state.lobby.unreachable();
    state.bypass_change_detection().lobby.set_stats(totals);
    if recovering {
        state.set_changed();
    }
}

/// Lends the deck builder's pool to the table while a card is being named: it
/// is what the name chooser searches in the client's own language. Asked for
/// then and not before, because most games never name a card. A write only
/// when the pool differs, so a table at rest marks nothing changed.
pub(super) fn lend_the_pool(
    mut state: ResMut<LobbyState>,
    mailbox: Res<Mailbox>,
    duel: Option<ResMut<crate::Duel>>,
    mut lent: Local<(usize, String)>,
) {
    let Some(mut duel) = duel else {
        return;
    };
    lend_the_facts(&mut state, &mailbox, &mut duel);
    name_the_deck(&state, &mut duel);
    lend_the_own_list(&mut state, &mailbox, &mut duel);
    if !duel.naming_a_card() {
        return;
    }
    let pool = state.lobby.builder().pool();
    if pool.is_empty() {
        let request = state.lobby.pool_for_the_table();
        dispatch(&mut state, &mailbox, request);
        return;
    }
    let first = pool.first().map_or("", |card| &card.name);
    if duel.naming.pool.is_none() || lent.0 != pool.len() || lent.1 != first {
        *lent = (pool.len(), first.to_string());
        // Only what the engine knows can be named to it.
        let known = pool.iter().filter(|card| card.plays()).cloned().collect();
        duel.naming.pool = Some(std::sync::Arc::new(known));
    }
}

/// Tells the table which deck this seat plays, for what is remembered for
/// one deck (`baylee_client_core::recall`). Kept once known: the listing may
/// lose the table while the game goes on.
fn name_the_deck(state: &LobbyState, duel: &mut ResMut<crate::Duel>) {
    if duel.view.is_none() {
        return;
    }
    let Some(deck) = state.lobby.played_deck() else {
        return;
    };
    if duel.recall.session.deck.as_ref() != Some(&deck.id) {
        duel.recall.session.deck = Some(deck.id.clone());
    }
    if duel.searches.deck.is_none()
        && let Some(deck) = state.lobby.certain_deck()
    {
        let account = if state.lobby.offline() {
            ""
        } else {
            state.lobby.account_name()
        };
        duel.searches.deck = Some(baylee_client_core::searched::key(account, &deck.id));
    }
}

/// Lends the table the list of the deck this seat plays, where the game runs
/// elsewhere: a game this client hosts has said it with its first frame.
fn lend_the_own_list(
    state: &mut ResMut<LobbyState>,
    mailbox: &Mailbox,
    duel: &mut ResMut<crate::Duel>,
) {
    if duel.view.is_none() || duel.statics.is_none() || !duel.own_deck.is_empty() {
        return;
    }
    let list = state.lobby.own_list();
    if !list.is_empty() {
        duel.own_deck = list.to_vec();
        return;
    }
    // Asked for once: read first, so that a table at rest changes nothing.
    if state.lobby.wants_the_own_list() {
        let request = state.lobby.own_list_for_the_table();
        dispatch(state, mailbox, request);
    }
}

/// Lends the table the gateway's facts about its cards, the way it lends the
/// pool, and asks for them when something at the table wants them and nobody
/// has yet: a player may reach a table without opening the deck builder.
///
/// Read through `Deref` until there is something to do, because this runs on
/// every frame and writing through a `ResMut` tells every reader it changed.
fn lend_the_facts(
    state: &mut ResMut<LobbyState>,
    mailbox: &Mailbox,
    duel: &mut ResMut<crate::Duel>,
) {
    let builder = state.lobby.builder();
    let held = builder.pool_facts();
    let same = match (held, duel.pool_facts.as_ref()) {
        (Some(held), Some(lent)) => std::sync::Arc::ptr_eq(held, lent),
        (None, None) => true,
        _ => false,
    };
    if !same {
        duel.pool_facts = held.cloned();
    }
    let shelf = builder.list_shelf();
    let same = match (shelf, duel.list_shelf.as_ref()) {
        (Some(held), Some(lent)) => std::sync::Arc::ptr_eq(held, lent),
        (None, None) => true,
        _ => false,
    };
    if !same {
        duel.list_shelf = shelf.cloned();
    }
    let askable = state.offline.is_none() && state.lobby.token().is_some();
    if askable && held.is_none() && !builder.pool_facts_asked() && duel.wants_pool_facts() {
        super::poolfacts::ask(state, mailbox);
    }
}

/// A seat can be handed over without a mailbox frame first. Both the
/// mailbox and the end-of-game writer must bind the same account before
/// touching its shelf. Central keeps its binding across gateway changes.
fn follow_session(state: &LobbyState, prefs: &mut crate::prefs::Prefs) {
    match state.lobby.token() {
        Some(token) => prefs.attach(&state.gateway, token),
        None => prefs.detach(),
    }
}

/// Drains the mailbox, advances the lobby, and takes the seat it is granted.
#[allow(clippy::too_many_lines, clippy::too_many_arguments)] // request outcomes and seat handover share the mailbox
pub(super) fn poll(
    mut commands: Commands,
    mut state: ResMut<LobbyState>,
    destination: Option<Res<State<super::destination::Destination>>>,
    mailbox: Res<Mailbox>,
    mut prefs: ResMut<crate::prefs::Prefs>,
    mut opens: MessageWriter<DuelCommand>,
    // Absent in a headless test, which has no duel to tell.
    mut formats: Option<MessageWriter<baylee_client_table::OpeningFormat>>,
    // Absent in a headless test, which has no settings file to write to.
    mut settings: Option<ResMut<crate::settings::ClientSettings>>,
) {
    if state.deck_import.stale(&state) {
        state.deck_import.reset();
    }
    if !state.late_mail.is_empty() {
        let late = &mut state.bypass_change_detection().late_mail;
        late.retain(|own| !own.hand_on(&mailbox));
    }
    for pass in 0..8 {
        let replies = {
            let Ok(mut box_) = mailbox.0.lock() else {
                return;
            };
            // A seat waiting for its host is taken up on the next frame even
            // with nothing in the mailbox: a watch the chat started (a friend's
            // Watch, beta.8) arrives with no reply behind it, and the feed that
            // would have brought one hangs up once a seat is held.
            let seat_waiting =
                matches!(state.lobby.screen(), Screen::Seated(_)) && !state.connected;
            if box_.is_empty() {
                if pass == 0 && seat_waiting {
                    Vec::new()
                } else if pass == 0 {
                    return;
                } else {
                    break;
                }
            } else {
                std::mem::take(&mut *box_)
            }
        };
        for reply in replies {
            let reply = match reply {
                Reply::LibrarySession(session, reply) => {
                    if !state
                        .central_handle()
                        .is_some_and(|h| h.is_active() && h.same_session(&session))
                    {
                        continue;
                    }
                    *reply
                }
                Reply::Remote(epoch, reply) if epoch == state.gateway_epoch => *reply,
                Reply::Remote(_, _) => continue,
                reply => reply,
            };
            if let Reply::Event(LobbyEvent::Printings {
                card,
                printings,
                from_catalog: false,
            }) = &reply
            {
                let oracle = state
                    .lobby
                    .builder()
                    .pool()
                    .iter()
                    .find(|c| c.index == *card)
                    .map(|c| c.oracle_id.as_str());
                if let Some(oracle) = oracle.filter(|id| widens(id)) {
                    super::print_catalog::fetch(
                        *card,
                        oracle,
                        printings.clone(),
                        state.gateway_epoch,
                        &mailbox,
                    );
                    // The gateway's one printing is shown at once, the row's own
                    // beside it, and the window says it is looking for more: a
                    // window that waited on Scryfall showed a spinner for as long
                    // as Scryfall took, which behind a rate limit was minutes.
                    let card = *card;
                    if let Reply::Event(event) = reply {
                        if let LobbyEvent::DeckSaved {
                            deck_id: Some(ref new_id),
                        } = event
                        {
                            let old_key =
                                state.lobby.builder().editing().unwrap_or("new").to_owned();
                            if old_key != *new_id {
                                if !prefs.all().deck_card_favourites_for(&old_key).is_empty() {
                                    prefs.edit().migrate_deck_card_favourites(&old_key, new_id);
                                }
                                if !prefs.all().variants_for_deck(&old_key).is_empty() {
                                    prefs.edit().migrate_deck_variants(&old_key, new_id);
                                }
                            }
                        }
                        let next = state.lobby.apply(event);
                        dispatch(&mut state, &mailbox, next);
                    }
                    state.lobby.builder_mut().widen_printings(card);
                    continue;
                }
            }
            let reply = match reply {
                Reply::SubmittedLook(selection, reply) => {
                    if !selection.admit(&mut state, &reply) {
                        continue;
                    }
                    *reply
                }
                Reply::PrintingCatalog(event) => Reply::Event(event),
                Reply::PoolLanguage(lang, event) if lang == state.lobby.lang() => {
                    Reply::Event(event)
                }
                Reply::PoolLanguage(_, _) => continue,
                other => other,
            };
            match reply {
                Reply::Central(result) => {
                    super::central::receive(&mut state, &mut prefs, &mailbox, result);
                }
                #[cfg(not(target_arch = "wasm32"))]
                Reply::Pairing(id, news) => {
                    super::central::pairing::receive(&mut state, &mut prefs, &mailbox, id, news);
                }
                Reply::Remote(_, _) | Reply::PrintingCatalog(_) | Reply::PoolLanguage(_, _) => {}
                Reply::LibrarySession(_, _) => {}
                Reply::PlayDeck(prepared) => prepared.send(&mut state, &mailbox),
                // PLATFORM(browser): lent decks come with the account code.
                Reply::PlayDecks(prepared) => prepared.send(&mut state, &mailbox),
                Reply::SubmittedLook(_, _) => {}
                Reply::DeckImport(update) => {
                    super::decks::migration::receive(&mut state, &mailbox, update);
                }
                Reply::VaultLogin(login) => state.vault_login = Some(login),
                Reply::Event(mut event) => {
                    // A Central account's decks are kept there and not on the
                    // gateway, whatever that gateway's age.
                    if let LobbyEvent::Pool { keeps_waiting, .. } = &mut event {
                        *keeps_waiting |= state.has_central_account();
                    }
                    if matches!(
                        event,
                        LobbyEvent::ChallengeSeated { .. }
                            | LobbyEvent::TowerSeated { .. }
                            | LobbyEvent::Seated(_)
                    ) {
                        super::challenges::seated(&mut state, &event);
                        super::echoes::native::seated(&mut state, &event);
                    }
                    if matches!(event, LobbyEvent::BearerRenewed { .. }) {
                        let _ = state.bypass_change_detection().lobby.apply(event);
                        continue;
                    }
                    if let LobbyEvent::Games(listing) = &event {
                        let agents_same = listing.agents_available == state.lobby.games_can_start();
                        if !state.lobby.busy()
                            && !state.lobby.unreachable()
                            && state.lobby.awaiting().is_none()
                            && agents_same
                            && listing.games == state.lobby.games()
                            && listing.total == state.lobby.total()
                            && listing.offset == state.lobby.offset()
                        {
                            if let Some(stats) = listing.stats {
                                update_stats(&mut state, stats);
                            }
                            continue;
                        }
                        // Entering a gateway from Central can leave Hub::Gateways
                        // selected while the Play screen (and its indexed rows)
                        // is visible. Keep the same predicate as the screen.
                        let shows_tables = matches!(state.lobby.screen(), Screen::Table)
                            && !state.settings_open()
                            && state.showing_play();
                        if !shows_tables
                            && state.header_menu != Some(super::header::HeaderMenu::Gateway)
                            && !state.lobby.busy()
                            && !state.lobby.unreachable()
                            && state.lobby.awaiting().is_none()
                        {
                            let was_screen = state.lobby.screen().clone();
                            let was_strip = super::header::seated(&state);
                            let was_waiting =
                                baylee_client_core::lobby::strips::my_waiting_table(&state.lobby)
                                    .cloned();
                            let next = state.bypass_change_detection().lobby.apply(event);
                            if next.is_some()
                                || state.lobby.screen() != &was_screen
                                || super::header::seated(&state) != was_strip
                                || baylee_client_core::lobby::strips::my_waiting_table(&state.lobby)
                                    != was_waiting.as_ref()
                            {
                                state.set_changed();
                                dispatch(&mut state, &mailbox, next);
                            }
                            continue;
                        }
                    }

                    // A sign-in that worked is the one moment this client knows
                    // a name is a real one, so it is the only moment worth
                    // writing it down. Read off the field rather than out of the
                    // request: after the sign-in the field holds the username the
                    // gateway answered, which is the name to offer next time even
                    // when an address was typed (#269).
                    if matches!(
                        event,
                        LobbyEvent::LoggedIn { .. }
                            | LobbyEvent::GuestIn(_)
                            | LobbyEvent::Failed(_)
                    ) {
                        // Only an admission's own refusal goes back to the
                        // list. Any other, in a live session (a table, a
                        // deck), is about that table or deck.
                        let refused = matches!(event, LobbyEvent::Failed(_))
                            && state.central_admitting()
                            && state.lobby.token().is_none();
                        if let Some(central) = &mut state.central {
                            central.admitting = false;
                        }
                        if refused {
                            state.friend_visit = None;
                            super::central::turned_away(&mut state);
                        }
                    }
                    let worked = matches!(event, LobbyEvent::LoggedIn { .. });
                    // A new guest is kept for this gateway, the only way back to
                    // it (#269), and is a use of the gateway like a sign-in.
                    let guest_in = match &event {
                        LobbyEvent::GuestIn(kept) => Some(kept.clone()),
                        _ => None,
                    };
                    if let LobbyEvent::DeckSaved {
                        deck_id: Some(ref new_id),
                    } = event
                    {
                        let old_key = state.lobby.builder().editing().unwrap_or("new").to_owned();
                        if old_key != *new_id {
                            if !prefs.all().deck_card_favourites_for(&old_key).is_empty() {
                                prefs.edit().migrate_deck_card_favourites(&old_key, new_id);
                            }
                            if !prefs.all().variants_for_deck(&old_key).is_empty() {
                                prefs.edit().migrate_deck_variants(&old_key, new_id);
                            }
                        }
                    }
                    let deleted = matches!(event, LobbyEvent::AccountDeleted);
                    let guest_deleted = deleted && state.lobby.guest();
                    let teams = room::teams::answer(&event);
                    let said = room::assist::said(&event);
                    let next = state.lobby.apply(event);
                    room::assist::heard(&mut state, said);
                    if state.lobby.awaiting().is_none() {
                        #[cfg(not(any(
                            target_arch = "wasm32",
                            target_os = "android",
                            target_os = "ios"
                        )))]
                        {
                            state.room_mcp_sheet = None;
                        }
                        state.place_picker = None;
                        state.room_detail = None;
                        state.room_target = None;
                        state.teams_edit = false;
                        state.team_batch = None;
                    }
                    if deleted {
                        state.gateway_epoch = state.gateway_epoch.wrapping_add(1);
                    }
                    if guest_deleted {
                        forget_the_guest(&mut state, &mut settings);
                        if state.central_ready() {
                            super::central::back_from_a_session(&mut state);
                        }
                    }
                    if let Some(kept) = guest_in {
                        let gateway = state.gateway.clone();
                        state.uses.record(&gateway);
                        state.guests.insert(gateway, kept);
                        if let Some(settings) = settings.as_mut() {
                            keep_gateways(&state, settings);
                        }
                    }
                    if worked {
                        // The use is counted before anything is written, so
                        // that the name and the use go out in one save.
                        let gateway = state.gateway.clone();
                        state.uses.record(&gateway);
                        if let Some(settings) = settings.as_mut() {
                            settings.last_username = state.lobby.field(Field::Username).to_string();
                            keep_gateways(&state, settings);
                        }
                    }
                    dispatch(&mut state, &mailbox, next);
                    // The Create-table sheet's rules, once its room is open.
                    let setup = state.lobby.take_pending_setup();
                    dispatch(&mut state, &mailbox, setup);
                    if let Some(answer) = teams {
                        room::teams::answered(&mut state, &mailbox, answer);
                    }
                }
                Reply::Replays(page) => super::replays::online_page(&mut state, &page),
                Reply::ReplaysArchived(page) => super::replays::archived_page(&mut state, &page),
                Reply::ReplaysUnread { archived } => {
                    super::replays::unread(&mut state, archived);
                }
                Reply::ReplayRefused { why } => super::replays::refused(&mut state, why),
                Reply::ReplayShare(answer) => {
                    super::replays::share_answered(&mut state, &mailbox, answer);
                }
                Reply::AutoSaved { deck_id, archived } => {
                    super::decksave::save_landed(
                        &mut state, &mut prefs, &mailbox, deck_id, archived,
                    );
                }
                Reply::AutoSaveFailed { why } => {
                    super::decksave::save_failed(&mut state, &mailbox, why);
                }
                Reply::PrivateDeckReserved(save, id) => {
                    super::central::decks::create::reserved(&mut state, &mailbox, &save, id);
                }
                Reply::Clocks(clocks) => {
                    if state.lobby.clocks() != clocks {
                        state.lobby.set_clocks(clocks);
                    }
                }
                Reply::Registration {
                    registration,
                    art_cache,
                    submitted_decks,
                    guests,
                    central,
                    guests_only,
                    #[cfg(target_arch = "wasm32")]
                    web_sign_in,
                } => {
                    state.submitted_decks_epoch = submitted_decks.then_some(state.gateway_epoch);
                    state.auth_config(registration, art_cache, guests, central);
                    state.lobby.set_guests_only(guests_only);
                    #[cfg(target_arch = "wasm32")]
                    {
                        super::websign::told(&mut state, central, web_sign_in);
                        super::websign::settle(&mut state, &mailbox);
                    }
                }
                Reply::BearerLost => {
                    super::central::refresh_gateway(&state, &mailbox);
                    #[cfg(target_arch = "wasm32")]
                    super::websign::resume(&state, &mailbox, super::websign::Why::Lost);
                }
                #[cfg(target_arch = "wasm32")]
                Reply::CentralDoor(why) => super::central::at_the_door(&mut state, &mailbox, why),
                #[cfg(target_arch = "wasm32")]
                Reply::WebElsewhere => state.web.elsewhere = true,
                #[cfg(target_arch = "wasm32")]
                Reply::WebSignedOut(done) => super::websign::signed_out(&mut state, done),
                // A bearer lives a minute or two, so a `401` may say no more
                // than that one lapsed: a later token decides whether the
                // session stands (`docs/central-login.md` §"Sessions").
                Reply::Expired if state.central_ready() && state.lobby.central_bound() => {
                    super::central::refresh_gateway(&state, &mailbox);
                }
                #[cfg(target_arch = "wasm32")]
                Reply::Expired if state.lobby.central_bound() => {
                    super::websign::resume(&state, &mailbox, super::websign::Why::Lost);
                }
                reply @ (Reply::Expired | Reply::ClosedSaying(_)) => {
                    state.gateway_epoch = state.gateway_epoch.wrapping_add(1);
                    // A guest the gateway no longer knows is gone for good, and
                    // so is this device's way back to it.
                    let guest = state.lobby.guest();
                    state.lobby.session_ended();
                    if guest {
                        forget_the_guest(&mut state, &mut settings);
                    }
                    // Signed in at Central the list is what stands now
                    // (`front::Panel::of`), and the keys go with it.
                    if state.central_ready() {
                        super::central::back_to_list(&mut state);
                    }
                    if let Reply::ClosedSaying(said) = reply {
                        state.lobby.apply(LobbyEvent::Failed(said));
                    }
                }
                // Written only when they change: the pill reads them, and a
                // write is a rebuild (§10 #1).
                Reply::Me(me) => {
                    if state.lobby.me() != Some(&me) {
                        state.lobby.set_me(me);
                    }
                }
                Reply::Stats(generation, stats) => {
                    if generation == state.lobby.stats_generation() {
                        update_stats(&mut state, stats);
                    }
                }
                Reply::Terms(reply) => {
                    super::front::terms::receive(
                        reply,
                        &mut state,
                        &mut prefs,
                        &mailbox,
                        &mut settings,
                    );
                }
                Reply::Gateway { url, probe, millis } => {
                    // Marks the state changed only where a bar comes or goes.
                    if state.bypass_change_detection().picker.timed(&url, millis) {
                        state.set_changed();
                    }
                    if state.adding.as_ref() != Some(&url) && state.probes.get(&url) == Some(&probe)
                    {
                        continue;
                    }
                    if state.gateway_answered(url, probe)
                        && let Some(settings) = settings.as_mut()
                    {
                        keep_gateways(&state, settings);
                    }
                    state.follow_hosts();
                }
            }
        }
        if matches!(state.lobby.screen(), Screen::Seated(_)) {
            break;
        }
    }
    // Keys and standing orders belong to the account, so signing in is what
    // fetches them and signing out is what stops writing them back. Both are
    // idempotent, which is why this can simply follow the token every frame
    // the mailbox delivers something.
    follow_session(&state, prefs.bypass_change_detection());
    // The realm owns the handoff throughout a visit. Leave any pending
    // ordinary lobby invitation for the shell to handle on return.
    if super::destination::away(destination) {
        return;
    }
    let Screen::Seated(handover) = state.lobby.screen().clone() else {
        if state.friend_ticket.is_some() {
            state.friend_ticket = None;
        }
        return;
    };
    if state.connected {
        return;
    }
    // An offline seat has no socket to dial and no ticket a gateway would
    // honour: the game is a preset the start button already built and
    // validated, and the host for it runs here. Everything after this point
    // — the duel, its views, its questions — is the same code either way,
    // which is the whole reason `DuelHost` exists.
    if let Some(seat) = (state.offline.as_mut())
        .and_then(|offline| offline.lan.as_mut())
        .and_then(super::lan::party::Party::sit_down)
    {
        state.connected = true;
        commands.insert_resource(baylee_client_table::lan::host(seat));
        if let Some(formats) = formats.as_mut() {
            formats.write(baylee_client_table::OpeningFormat(None));
        }
        opens.write(DuelCommand::Open);
        return;
    }
    if handover.local {
        let keyboard = u8::try_from(handover.seat).unwrap_or_default();
        #[cfg(not(any(target_arch = "wasm32", target_os = "android", target_os = "ios")))]
        let mcp = state
            .offline
            .as_ref()
            .filter(|o| o.mcp_seats().next().is_some())
            .and_then(|o| o.mcp())
            .cloned();
        let mut format = None;
        let host = state
            .offline
            .as_mut()
            .and_then(super::offline::Offline::take_started)
            .and_then(|preset| {
                // The one place an offline duel becomes a host, and therefore
                // the only place a hand-dealt board can be spliced in.
                #[allow(unused_mut)]
                let mut preset = preset;
                #[cfg(all(feature = "dev-control", not(target_arch = "wasm32")))]
                crate::host::deal_the_dev_board(&mut preset);
                format = Some(preset.format as u8);
                // The seat names are drawn for the rest of the game, so they
                // are written in the player's language here and never again:
                // `GameStatic` is sent once, and a gateway's table names its
                // chairs after accounts, which have no language at all.
                let lang = settings
                    .as_ref()
                    .map_or(Lang::En, |s| baylee_client_core::Lang::of(&s.lang));
                #[allow(unused_mut)] // only desktop builds can pair a companion
                let mut names = super::offline::names_at(&preset, lang, usize::from(keyboard));
                #[cfg(not(any(target_arch = "wasm32", target_os = "android", target_os = "ios")))]
                if let Some(table) = mcp.as_ref() {
                    for (seat, name) in names.iter_mut().enumerate() {
                        if let Some(profile) = table.profile(seat as u8) {
                            *name = profile.display(name);
                        }
                    }
                }
                let refs: Vec<&str> = names.iter().map(String::as_str).collect();
                #[cfg(not(any(target_arch = "wasm32", target_os = "android", target_os = "ios")))]
                if let Some(table) = mcp {
                    return crate::host::process::ProcessHost::with_mcp(
                        &preset,
                        PlayerId::new(keyboard),
                        &refs,
                        table,
                    )
                    .ok()
                    .map(|host| crate::InstalledHost(Box::new(host)));
                }
                crate::host::install(&preset, PlayerId::new(keyboard), &refs)
            });
        if let Some(host) = host {
            state.connected = true;
            commands.insert_resource(host);
            if let Some(formats) = formats.as_mut() {
                formats.write(baylee_client_table::OpeningFormat(format));
            }
            opens.write(DuelCommand::Open);
        } else {
            if let Some(offline) = state.offline.as_mut() {
                offline.close_table();
            }
            state
                .lobby
                .unseat_because(Phrase::NoOfflineDuel, &[] as &[&str]);
        }
        return;
    }
    let watch = handover.watching();
    // The format the table's listing names, for the Mana AI; a spectator
    // pays for nobody, and an unlisted or unknown format stays `None`.
    let format = if watch {
        baylee_client_table::OpeningFormat(None)
    } else {
        baylee_client_table::OpeningFormat::of_key(
            state
                .lobby
                .games()
                .iter()
                .find(|g| g.id == handover.game_id)
                .and_then(|g| g.rules.format.as_deref()),
        )
    };
    let ticket = SeatTicket {
        gateway: state.gateway.clone(),
        game_id: handover.game_id,
        // A hint only; the table's opening payload says which chair this is.
        seat: PlayerId::new(u8::try_from(handover.seat).unwrap_or(0)),
        watch,
        seat_token: handover.seat_token,
    };
    // A game an administrator follows unseen buys its own tickets.
    let followed = state
        .unseen
        .as_ref()
        .filter(|followed| watch && followed.game == ticket.game_id)
        .map(|followed| (followed.tickets.clone(), followed.withheld));
    // Official challenge and Tower seats carry their own purpose-bound grant.
    let event_seat = if followed.is_some() {
        super::advent_table::HomeSeat::follow(&mut commands, &ticket, state.gateway_epoch);
        None
    } else {
        (state.challenges.playing.is_none() && state.echoes.playing.is_none())
            .then(|| super::advent_table::HomeSeat::from_ticket(&ticket, state.gateway_epoch))
            .flatten()
    };
    let host = match followed {
        Some((tickets, withheld)) => Ok(NetworkHost::followed(ticket, tickets, withheld)),
        None if watch
            && state
                .friend_visit
                .as_ref()
                .is_some_and(|f| f.game == ticket.game_id) =>
        {
            let Some(named) = friend_ticket(&mut state, &ticket) else {
                return;
            };
            match (named, &state.friend_visit) {
                (Some(first), Some(friend)) => {
                    Ok(NetworkHost::friend(ticket, friend.player.clone(), first))
                }
                _ => NetworkHost::connect(ticket),
            }
        }
        None => NetworkHost::connect(ticket),
    };
    match host {
        Ok(host) => {
            if let Some(seat) = event_seat {
                commands.insert_resource(seat);
            }
            state.connected = true;
            commands.insert_resource(InstalledHost(Box::new(host)));
            if let Some(formats) = formats.as_mut() {
                formats.write(format);
            }
            opens.write(DuelCommand::Open);
        }
        Err(reason) => state
            .lobby
            .unseat_because(Phrase::CouldNotReachTable, &[&reason]),
    }
}

/// Wait in the lobby until the named visit has a ticket. In particular a
/// finished game is final and should never put up the reconnect banner.
/// `Some(None)` is an older gateway or friend, watched as any public game.
#[allow(clippy::option_option)] // not yet answered, answered without a ticket
fn friend_ticket(state: &mut LobbyState, ticket: &SeatTicket) -> Option<Option<String>> {
    use baylee_client_core::{
        social::ChatPhrase,
        wsticket::{Socket, TicketAnswer},
    };
    let friend = state.friend_visit.as_ref()?;
    let pending = state.friend_ticket.get_or_insert_with(|| {
        crate::net::request_ticket(
            &ticket.gateway,
            &ticket.seat_token,
            Socket::FriendWatch {
                game_id: &ticket.game_id,
                tag: &friend.player.tag,
            },
        )
    });
    let answer = pending.take()?;
    state.friend_ticket = None;
    let reason = match answer {
        TicketAnswer::Ticket(first) => return Some(Some(first)),
        TicketAnswer::TwoHosts => ChatPhrase::FriendWatchTwoHosts,
        TicketAnswer::Unsupported if friend.player.ranked => ChatPhrase::FriendWatchOlder,
        TicketAnswer::Unsupported => {
            if let Some(friend) = &mut state.friend_visit {
                friend.named = false;
            }
            return Some(None);
        }
        TicketAnswer::Gone => ChatPhrase::FriendGameEnded,
        _ => ChatPhrase::FriendWatchUnavailable,
    };
    state.friend_visit = None;
    state.lobby.unseat(reason.text(state.lobby.lang()));
    None
}

/// How often a table of ours that is open is checked for an opponent.
const WATCH_SECS: f32 = 2.0;

/// Re-reads the table list while we are holding a seat nobody can use yet
/// **and** nothing is pushing the list.
///
/// The lobby feed covers this now: an open table turns `"playing"` the moment
/// somebody joins it, and that is a lobby change like any other. What is left
/// here is the fallback for a gateway too old to have `/lobby/ws`, or a socket
/// that could not be opened — the wait is for another person, so ending it
/// two seconds late is far better than not ending it.
pub(super) fn watch(
    time: Res<Time>,
    mut since: Local<f32>,
    mut state: ResMut<LobbyState>,
    feed: Res<super::feed::Feed>,
    mailbox: Res<Mailbox>,
) {
    // Local edits, including MCP events, already refresh the room on change.
    // A timer here disabled the action buttons for a few frames every 2s.
    if state.offline.is_some()
        || state.gateway.is_empty()
        || feed.live()
        || state.lobby.awaiting().is_none()
    {
        *since = 0.0;
        return;
    }
    *since += time.delta_secs();
    if *since < WATCH_SECS {
        return;
    }
    *since = 0.0;
    let request = state.lobby.refresh();
    dispatch(&mut state, &mailbox, request);
}

/// Whether the platform's text input edits the builder's fields: over them,
/// the page of ban lists has the only one.
fn builder_types(state: &LobbyState) -> bool {
    !state.lobby.bans_open()
        && (matches!(state.lobby.screen(), Screen::Build)
            || state.lobby.builder().picker().is_some())
}

/// Hands the sign-in form to the platform's own text input, where there is one.
///
/// Android, iOS and the browser focus a real platform input,
/// which is what raises a phone's keyboard and what makes autofill, paste and
/// an IME work at all; the value comes back whole rather than as keystrokes.
/// The keyboard is *not* raised on arrival — only when a field is tapped —
/// because a form that covers half the screen before anyone asked for it is
/// the thing every mobile web app gets wrong.
#[allow(clippy::too_many_lines, clippy::too_many_arguments)] // Platform input routing across lobby and editor fields.
pub(super) fn softkeys(
    mut keys: ResMut<SoftKeyboard>,
    input: Res<crate::shellkit::InputClass>,
    mut state: ResMut<LobbyState>,
    mut prefs: ResMut<crate::prefs::Prefs>,
    mut scrolled: ResMut<Scrolled>,
    mailbox: Res<Mailbox>,
    mut epoch: Local<u64>,
    mut build_epoch: Local<u64>,
    // The keyboard's own key sent the form, which asks for its other field now
    // or has emptied this one: the player types on without a tap.
    mut led_on: Local<bool>,
    #[cfg(any(target_os = "android", target_os = "ios"))] mut owner: Local<Option<Press>>,
    #[cfg(any(target_os = "android", target_os = "ios"))] touches: Res<Touches>,
    #[cfg(any(target_os = "android", target_os = "ios"))] mouse: Res<ButtonInput<MouseButton>>,
    entrance: Res<super::entrance::Entrance>,
    journey: Option<Res<crate::arrival::Journey>>,
) {
    if state.quick().is_some_and(|view| view.proof_open) {
        return;
    }
    // A row of the filter reads keys, on every platform.
    if matches!(state.lobby.screen(), Screen::Build) || state.lobby.builder().picker().is_some() {
        let panel = state.lobby.builder().panel();
        if let Some(row) = panel.and_then(|panel| panel.typing()) {
            let kind = baylee_client_core::lobby::FieldKind::Name;
            keys.serve(crate::softkeys::Place::BuilderRow, kind, row.field());
        }
    }
    if !SoftKeyboard::owns_typing() {
        return;
    }
    let mut keys = keys.by(crate::softkeys::Owner::Lobby);
    // Focus also moves on arrival, on rebuild and when the navigation
    // ring follows the caret. Never create an IME session for those moves,
    // or feed the previous editor's text into a different field.
    #[cfg(any(target_os = "android", target_os = "ios"))]
    let activated = {
        let request = state.bypass_change_detection().ime_request.take();
        let target = if builder_types(&state) {
            Press::Build(BuildPress::FocusBuild(state.lobby.builder().focus()))
        } else {
            Press::Shared(SharedPress::Focus(state.lobby.focus()))
        };
        let tapped = std::mem::take(&mut *led_on) || request == Some(target);
        if tapped {
            *owner = Some(target);
        } else if owner.is_some()
            && (touches.iter().next().is_some()
                || touches.any_just_released()
                || mouse.pressed(MouseButton::Left)
                || mouse.just_released(MouseButton::Left))
        {
            // The ring moves on touch-down, but a field activates on
            // release. Keep the connection alive without accepting edits
            // into a different field during that interval.
            return;
        } else if *owner != Some(target) {
            keys.close();
            *owner = None;
        }
        tapped
    };
    if journey.as_ref().is_some_and(|j| j.active())
        || entrance.active()
        || state.lobby.history_open()
        || state.confirmation.is_some()
    {
        keys.close();
        drop(keys.drain());
        return;
    }
    // A field that stood over the form is gone: the form's has the input again.
    let returned = keys.returned();
    // The builder counts its own placements, so it gets its own tally: one
    // shared counter would open the keyboard on the way between the screens.
    if builder_types(&state) {
        let builder = state.lobby.builder();
        // The export dialog has no field, and the import dialog only its
        // review's two: the phone keyboard stays down while one stands over
        // the builder, unless the caret is in one of those.
        if builder.picker().is_some_and(|p| !p.set_open())
            || (builder.transfer().is_some() && !builder.import_typing())
        {
            keys.close();
            drop(keys.drain());
            *build_epoch = builder.focus_epoch();
            return;
        }
        #[cfg(not(any(target_os = "android", target_os = "ios")))]
        let activated = *build_epoch != builder.focus_epoch();
        if activated || returned {
            *build_epoch = builder.focus_epoch();
            keys.open(builder.focus().kind(), builder.focused_text());
            return;
        }
        let came = keys.drain();
        let typed = !came.is_empty();
        for key in came {
            match key {
                SoftKey::Text {
                    value,
                    cursor,
                    anchor,
                } => {
                    let field = state.lobby.builder().focus();
                    let changed = state.lobby.builder().focused_text() != value;
                    state
                        .lobby
                        .builder_mut()
                        .edit_buffer(field, |buf| buf.set(&value, cursor, anchor));
                    if changed && field == BuildField::Search {
                        scrolled.set(List::Pool, 0.0);
                    } else if changed && field == BuildField::ImportSearch {
                        scrolled.set(List::ImportFound, 0.0);
                    } else if changed && field == BuildField::ReplaceSearch {
                        scrolled.set(List::Replace, 0.0);
                    }
                }
                SoftKey::Caret { cursor, anchor } => {
                    let field = state.lobby.builder().focus();
                    state
                        .lobby
                        .builder_mut()
                        .edit_buffer(field, |buf| buf.place(cursor, anchor));
                }
                SoftKey::Submit => {
                    if state.build.board.active
                        && state.build.board.tray
                        && state.lobby.builder().focus() == BuildField::Search
                        && let Some(&slot) = state.lobby.builder().results().first()
                    {
                        super::editing::add_pool_card(
                            &mut state,
                            &mailbox,
                            slot,
                            baylee_client_core::deckbuilder::Zone::Main,
                        );
                        continue;
                    }
                    if state.lobby.builder().focus() == BuildField::DeckSearch {
                        crate::buildui::board::act(&mut state, crate::buildui::board::Action::Next);
                        continue;
                    }
                    if state.lobby.builder().focus() == BuildField::PickerSet {
                        state.lobby.builder_mut().picker_choose_set();
                    }
                    keys.close();
                }
                SoftKey::Dismiss => {
                    state.lobby.builder_mut().picker_close_sets();
                    keys.put_away();
                }
            }
        }
        keys.follow(state.lobby.builder().focused_text(), typed);
        return;
    }
    *build_epoch = state.lobby.builder().focus_epoch();
    // The table screen has two fields of its own — the search box and the
    // room password — so it types like the form does. Everything else has
    // none, and holding a keyboard open over it covers half a phone.
    // The page of ban lists brings its search along, over any screen.
    if !matches!(state.lobby.screen(), Screen::SignIn { .. } | Screen::Table)
        && !state.lobby.bans_open()
    {
        keys.close();
        *epoch = state.lobby.focus_epoch();
        return;
    }
    // A tap on a field is what opens it — including a tap on the field the
    // caret is already in, which is why this counts placements rather than
    // watching which field is focused.
    #[cfg(not(any(target_os = "android", target_os = "ios")))]
    let activated = *epoch != state.lobby.focus_epoch();
    if activated || returned {
        *epoch = state.lobby.focus_epoch();
        if state.lobby.typing_here() {
            let field = state.lobby.focus();
            #[cfg(any(target_os = "android", target_os = "ios"))]
            if matches!(field, Field::TableLife | Field::TableTime) {
                keys.open_number(state.lobby.field(field), field == Field::TableTime);
                return;
            }
            keys.open(state.lobby.field_kind(field), state.lobby.field(field));
        } else {
            keys.close();
        }
        return;
    }
    if !state.lobby.typing_here() {
        // The ring went on to a control, and the keys go with it.
        keys.close();
        keys.drain();
        return;
    }
    let came = keys.drain();
    let typed = !came.is_empty();
    for key in came {
        match key {
            // The element's caret comes with it: the browser is the authority
            // on where the next character goes, and this client draws that
            // caret rather than letting the invisible input draw it.
            SoftKey::Text {
                value,
                cursor,
                anchor,
            } => {
                let field = state.lobby.focus();
                state.lobby.set_field_at(field, &value, cursor, anchor);
            }
            SoftKey::Caret { cursor, anchor } => {
                let field = state.lobby.focus();
                state.lobby.set_caret(field, cursor, anchor);
            }
            SoftKey::Submit => {
                if let Field::RoomBoard(seat) = state.lobby.focus() {
                    // Done on the touch keyboard uncovers the results. Only
                    // the explicit + controls put a permanent onto the board.
                    if *input == crate::shellkit::InputClass::Pointer
                        && let Some(slot) = state.lobby.room_matches(seat).first().copied()
                    {
                        state.lobby.room_add_card(seat, slot);
                    }
                    keys.close();
                    continue;
                }
                let placed = state.lobby.focus_epoch();
                submit(&mut state, &mut prefs, &mailbox);
                *led_on = state.lobby.focus_epoch() != placed;
            }
            // Escape is "put the keyboard away", never "send the form": a
            // password field that signed you in on the key you pressed to
            // back out of it would be the worst possible reading.
            SoftKey::Dismiss => keys.put_away(),
        }
    }
    keys.follow(state.lobby.field(state.lobby.focus()), typed);
}

/// A touch keyboard's action key in a field of the lobby: what Enter does.
pub(super) fn submit(
    state: &mut LobbyState,
    prefs: &mut ResMut<crate::prefs::Prefs>,
    mailbox: &Mailbox,
) {
    if super::gateway::on_show(state) && !state.lobby.gateway_chosen() {
        super::keyboard::submit_gateway(state, prefs, mailbox);
        return;
    }
    let request = if matches!(state.lobby.screen(), Screen::Table) {
        // "Done" on the table screen means the search that was just typed;
        // there is no form here to send.
        state.lobby.search_again()
    } else {
        state.lobby.submit()
    };
    dispatch(state, mailbox, request);
}

/// Where card art comes from for the lobby as it stands, and the session the
/// gateway's mirror is shown: the mirror while signed in to a gateway that
/// has one, else Scryfall.
pub(super) fn art_source(state: &LobbyState) -> (Option<String>, Option<&str>) {
    let token = state.lobby.token();
    let mirror = (token.is_some() && state.art_cache)
        .then(|| client_core::images::gateway_art_base(&state.gateway));
    (mirror, token)
}

/// The gateway card text is asked of, and the session it is asked with:
/// the one signed in to, else none (#270).
pub(super) fn text_source(state: &LobbyState) -> Option<crate::cardtext::SignedIn> {
    state.lobby.token().map(|token| crate::cardtext::SignedIn {
        base: state.gateway.clone(),
        token: token.to_string(),
    })
}

/// Keeps the gateway card text is asked of with the lobby's session (#270).
///
/// `/catalog/text` serves only a session, as the art mirror does, so a
/// client that is not signed in to its gateway, offline play among them,
/// takes text from Scryfall and shows the gateway nothing. It reads the
/// lobby as [`art_follows_the_session`] does, so the two cannot disagree.
pub(super) fn text_follows_the_session(
    state: Res<LobbyState>,
    mut text: ResMut<crate::cardtext::TextGateway>,
) {
    if state.is_changed() {
        text.set_if_neq(crate::cardtext::TextGateway(text_source(&state)));
    }
}

/// Keeps the art base and the mirror's session with the lobby's (#273).
///
/// The mirror serves only a session, so a client that is not signed in to its
/// gateway, offline play among them, takes art from Scryfall and shows the
/// mirror nothing. The one place either is set, so the two cannot disagree.
pub(super) fn art_follows_the_session(
    state: Res<LobbyState>,
    mut applied: Local<Option<(Option<String>, Option<String>)>>,
) {
    if !state.is_changed() {
        return;
    }
    let (mirror, token) = art_source(&state);
    let now = (mirror, token.map(str::to_string));
    if applied.as_ref() == Some(&now) {
        return;
    }
    match &now.0 {
        Some(mirror) => client_core::images::use_art_base(mirror.clone()),
        None => client_core::images::reset_art_base(),
    }
    #[cfg(not(target_arch = "wasm32"))]
    crate::artreader::use_session(now.1.as_deref());
    *applied = Some(now);
}

/// Writes the saved gateways, their uses and the guests kept at them back
/// to the settings file.
/// Writes this device's gateways, their uses and its guests to the settings
/// file. The device's list, also while Central is signed in and the list on
/// screen is the account's: that one lives in the account's document, and
/// written here it would stay on the device after signing out.
pub(super) fn keep_gateways(state: &LobbyState, settings: &mut crate::settings::ClientSettings) {
    // What is only laid out for a look is nobody's.
    #[cfg(feature = "dev-control")]
    if state.picker.staged {
        return;
    }
    settings.gateways = state.device_gateways().to_vec();
    settings.gateway_uses.clone_from(&state.uses);
    settings.default_gateway.clone_from(&state.picker.default);
    settings.guests.clone_from(&state.guests);
    settings.save();
}

/// A guest gone for good takes this device's way back to it along (#269):
/// signed out, deleted, or no longer known to its gateway.
pub(super) fn forget_the_guest(
    state: &mut LobbyState,
    settings: &mut Option<ResMut<crate::settings::ClientSettings>>,
) {
    let gateway = state.gateway.clone();
    state.guests.remove(&gateway);
    if let Some(settings) = settings.as_mut() {
        keep_gateways(state, settings);
    }
}

/// Leaves a finished game and comes back here.
pub(super) fn leave_clicks(
    mut pointer: MessageReader<PointerClick>,
    presses: Query<&Press>,
    parents: Query<&ChildOf>,
    mut state: ResMut<LobbyState>,
    mut closes: crate::arrival::return_trip::Exit,
    (host, duel): (Option<Res<InstalledHost>>, Option<Res<crate::Duel>>),
    mailbox: Res<Mailbox>,
) {
    for click in pointer.read() {
        if let Some(way) = in_lineage(click.entity, &presses, &parents) {
            let table = (host.as_deref(), duel.as_deref());
            take_the_way_out(*way, &mut state, &mut closes, table, &mailbox);
        }
    }
}

/// The way off the end screen for somebody with no pointer.
///
/// `DuelSet::Input` stops at `DuelPhase::Playing`, so on the end screen every
/// key did nothing at all and a keyboard-only player had no way back to the
/// lobby — the one screen in the client with no exit. It lives here and not in
/// `input.rs` for the reason [`crate::hud::finish`] gives about the sheet
/// itself: the verdict is the duel's to say and the way out is the shell's,
/// and a `DuelPlugin` embedded in something with no lobby behind it has
/// nowhere to go.
///
/// It reads the buttons that are **actually drawn** rather than a list of its
/// own, so a key can never take a way out the sheet does not offer.
/// `Confirm` and `Primary` — Space and Enter by default — press the lead
/// answer, which is what the brass button on the sheet is; `Cancel` always
/// leaves, because the way out is the thing nobody may be stuck without.
#[allow(clippy::too_many_arguments)] // a Bevy system: the keys, the sheet and where each way goes
pub(super) fn leave_keys(
    keys: Res<ButtonInput<KeyCode>>,
    search: Option<Res<crate::hud::log_search::LogSearch>>,
    assistant: Option<Res<crate::log_assistant::dialog::Held>>,
    prefs: Res<crate::prefs::Prefs>,
    exits: Query<(&Press, Has<super::end_screen::LeadExit>), With<super::DuelExit>>,
    mut state: ResMut<LobbyState>,
    mut closes: crate::arrival::return_trip::Exit,
    outside: Option<Res<crate::outside::OuterKeys>>,
    pad: Option<Res<crate::pad::PadAsks>>,
    (host, duel): (Option<Res<InstalledHost>>, Option<Res<crate::Duel>>),
    mailbox: Res<Mailbox>,
) {
    use baylee_client_core::prefs::Action;
    if search.is_some_and(|s| s.holds_finish_keys()) || assistant.is_some_and(|held| held.0) {
        return;
    }
    // The report form opens over the end screen too (F8, the corner
    // button), and the chat stays open over it: while one of them has the
    // keys, `Esc` is its own, `Enter` breaks or sends a line and Space is a
    // space, and none of them is an answer to this sheet.
    if outside.is_some_and(|o| o.hold_the_table() || o.account) {
        return;
    }
    let fired = crate::keys::Fired::of(&keys, prefs.keymap()).with_pad(pad.as_deref());
    if fired.quiet() {
        return;
    }
    let leave = exits
        .iter()
        .any(|(press, _)| *press == Press::End(EndPress::Leave));
    let Some(lead) = exits
        .iter()
        .find_map(|(press, lead)| lead.then_some(*press))
    else {
        return;
    };
    let way = if fired.has(Action::Cancel) && leave {
        Press::End(EndPress::Leave)
    } else if fired.has(Action::Confirm) || fired.has(Action::Primary) {
        lead
    } else {
        return;
    };
    let table = (host.as_deref(), duel.as_deref());
    take_the_way_out(way, &mut state, &mut closes, table, &mailbox);
}

/// Takes one of the end screen's exits, whatever asked for it.
///
/// Both buttons close the table; the difference is what is waiting on the
/// other side of it. A rematch is *recorded* rather than sent, because
/// [`came_back`] tears the seat down on the way out and would clear a request
/// already in flight — see `Lobby::want_rematch`.
fn take_the_way_out(
    way: Press,
    state: &mut LobbyState,
    closes: &mut crate::arrival::return_trip::Exit,
    (host, duel): (Option<&InstalledHost>, Option<&crate::Duel>),
    mailbox: &Mailbox,
) {
    if closes.blocked() {
        return;
    }
    match way {
        Press::End(EndPress::Leave) => super::drafting::back(state),
        Press::End(EndPress::Share) => {
            if let Screen::Seated(handover) = state.lobby.screen().clone() {
                super::replays::share_from_the_end(state, mailbox, handover.game_id);
            }
            return;
        }
        Press::End(end @ (EndPress::Replay | EndPress::WatchAgain | EndPress::WatchFrom)) => {
            let ai_seats = duel.map_or_default(crate::Duel::ai_accounts);
            super::replays::from_the_end(end, state, host, &ai_seats);
        }
        Press::End(EndPress::WatchFriendNext) => {
            let Some(friend) = state.friend_visit.as_mut().filter(|f| f.next.is_some()) else {
                return;
            };
            friend.continue_visit = true;
        }
        Press::End(EndPress::PlayAgain) => {
            let played = match state.lobby.screen() {
                Screen::Seated(handover) => Some(handover.game_id.clone()),
                _ => None,
            };
            if let Some(game_id) = played {
                state.lobby.want_rematch(game_id);
            }
        }
        _ => return,
    }
    closes.close(matches!(way, Press::End(EndPress::Leave)));
}

#[derive(bevy::ecs::system::SystemParam)]
pub(super) struct AfterWatching<'w> {
    chat: Option<ResMut<'w, crate::social::ChatUi>>,
    scrolled: Option<ResMut<'w, Scrolled>>,
    settings: Option<ResMut<'w, crate::settings::ClientSettings>>,
}

impl AfterWatching<'_> {
    /// True if the next game or a gateway change replaces the lobby refresh.
    fn leave(
        &mut self,
        state: &mut LobbyState,
        prefs: Option<&mut ResMut<crate::prefs::Prefs>>,
        mailbox: &Mailbox,
    ) -> bool {
        let Some(mut visit) = state.friend_visit.take() else {
            return false;
        };
        if visit.continue_visit
            && let Some(game) = visit.next.take()
            && state.lobby.watch_table(&game)
        {
            visit.game = game;
            visit.continue_visit = false;
            state.friend_visit = Some(visit);
            return true;
        }
        let switching = if let Some(url) = visit.return_gateway(state)
            && let Some(prefs) = prefs
            && let Some(scrolled) = self.scrolled.as_deref_mut()
        {
            super::clicks::switch_gateway(
                state,
                prefs,
                scrolled,
                mailbox,
                &mut self.settings,
                Some(url),
            );
            true
        } else {
            false
        };
        visit.restore(state, self.chat.as_deref_mut());
        switching
    }
}

/// The lobby is on screen again: forget the seat and re-read the tables.
pub(super) fn came_back(
    mut commands: Commands,
    mut state: ResMut<LobbyState>,
    mailbox: Res<Mailbox>,
    duel: Option<Res<crate::Duel>>,
    mut prefs: Option<ResMut<crate::prefs::Prefs>>,
    mut page: Option<ResMut<super::ranked_profile::Page>>,
    mut watching: AfterWatching,
) {
    // Drops the socket (or the in-process engine) with it: a stale host would
    // keep a dead table's messages queued behind the next game's.
    commands.remove_resource::<InstalledHost>();
    state.connected = false;
    // A replay left: another replay asked for from its end sheet (Watch
    // again, Watch from…), else back to the Replays tab, read again.
    if let Screen::Replay(replay) = state.lobby.screen() {
        if matches!(
            &replay.source,
            baylee_client_core::lobby::ReplayRef::Chat { .. }
        ) {
            state.lobby.leave_replay();
            state.replays.public_tape = None;
            state.replays.next = None;
            return;
        }
        let visitor = if let baylee_client_core::lobby::ReplayRef::Visitor { handle, leaf } =
            &replay.source
        {
            Some((handle.clone(), *leaf))
        } else {
            None
        };
        state.lobby.leave_replay();
        if let Some((handle, leaf)) = visitor {
            state.replays.public_tape = None;
            state.replays.next = None;
            if let Some(page) = page.as_mut() {
                page.resume(&handle, leaf);
            }
            return;
        }
        if let Some(next) = state.replays.next.take() {
            state.lobby.watch_replay(next);
        } else {
            state.read_book(Chapter::Games);
            state.replays.forget_visit();
        }
        return;
    }
    if !matches!(state.lobby.screen(), Screen::Seated(_)) {
        return;
    }
    // The verdict rather than the bare fact of an ending (#155). The duel
    // still has it: `Duel::default()` is written on `DuelCommand::Open` and
    // not on `Close`, so the `Pending::GameOver` that drew the end screen is
    // still in place while this runs, and stays until the next game opens.
    //
    // `Option<Res<_>>` and not `Res<_>`, which is the difference between a
    // fallback and a silently dead system: every test in `tests::end_screen`
    // installs `LobbyPlugin` without `DuelPlugin` and so has no `Duel` at
    // all, and Bevy answers a missing plain `Res` by skipping the system with
    // a warning. That would not fail those tests — it would hollow them out,
    // since what they assert on is what this function does. An embedder with
    // its own duel is the same case in production.
    // A player who left the table from its menu (report 33) says so before
    // the seat is forgotten, while the session that sat there is still
    // the lobby's.
    let tower_duel = super::echoes::current(&state);
    let departed = duel.as_deref().is_some_and(|duel| duel.departing);
    let watched = matches!(state.lobby.screen(), Screen::Seated(h) if h.watching());
    // Stepping away from an active Tower duel pauses the seat so the player can
    // return to the table from the merchant view; never send POST /lobby/depart,
    // which is for abandoning casual rooms/challenges. A spectator has no chair
    // here, and saying so would give up the one they hold at another table.
    if departed && !tower_duel && !watched {
        let departing = state.lobby.depart();
        dispatch(&mut state, &mailbox, departing);
    }
    match ended_as(duel.as_deref()).filter(|_| !watched) {
        _ if watched => state.lobby.stand_up(Phrase::StoppedWatching, &[]),
        None if tower_duel => state.lobby.stand_up(Phrase::LeftTowerTable, &[]),
        None if departed => state.lobby.stand_up(Phrase::LeftTheTable, &[]),
        Some((result, seat, team, own)) => {
            // Play's Recent games (this session), before the seat goes.
            super::play::remember(&mut state, duel.as_deref(), result, seat, team);
            if let Some(duel) = duel.as_deref()
                && !tower_duel
                && !duel.watching
                && let Some(view) = duel.view.as_ref().filter(|v| v.seat == seat)
            {
                let won = client_core::interaction::outcome(&result, seat, team).won();
                state.lobby.remember_plays(&duel.log, view, won);
            }
            if let Some(prefs) = prefs.as_mut()
                && let Some(deck) = state.lobby.played_deck().cloned()
            {
                let won = client_core::interaction::outcome(&result, seat, team)
                    .won()
                    .unwrap_or(false);
                follow_session(&state, prefs);
                prefs.record_deck_game(&deck.id, won);
            }
            state
                .lobby
                .stand_up_after(&result, seat, team, own.as_ref());
        }
        None => state.lobby.stand_up(Phrase::GameEnded, &[]),
    }
    // The host that has just been dropped *was* the offline table, so this is
    // where it stops existing. Before the refresh below rather than after, so
    // the listing that comes back is the one without it — a row still saying
    // "playing" is a table the lobby would try to reclaim a chair at.
    if let Some(offline) = state.offline.as_mut() {
        offline.close_table();
    }
    // The order matters: unseating first is what lets the request survive,
    // and what stops `poll` re-dialling the game that just ended before the
    // new ticket arrives. A player who pressed *play again* is not shown the
    // table list on the way — the answer puts them straight back in a seat.
    if watched && watching.leave(&mut state, prefs.as_mut(), &mailbox) {
        return;
    }
    let request = state.lobby.take_rematch().or_else(|| state.lobby.refresh());
    dispatch(&mut state, &mailbox, request);
    // Watch replay, from the end sheet: the game's replay opens now that
    // its table is down.
    if let Some(next) = state.replays.next.take() {
        state.read_book(Chapter::Games);
        state.replays.forget_visit();
        state.lobby.watch_replay(next);
    }
}

/// How the game ended, for whoever is about to say so.
///
/// All three values or none: a `GameResult` with no roster behind it cannot
/// be worded, because `verdict` needs the seat to know whether "won" means
/// this player. That is the same refusal `hud::finish::spawn_finish` makes
/// for the same reason — a game that never really started says nothing
/// rather than telling a player who never sat down that they lost.
pub(super) fn ended_as(
    duel: Option<&crate::Duel>,
) -> Option<(
    GameResult,
    PlayerId,
    Option<u8>,
    Option<baylee_view::SeatView>,
)> {
    let duel = duel?;
    if duel.closed.is_some() {
        return None;
    }
    let result = *duel.ending()?;
    let statics = duel.statics.as_ref()?;
    let own = duel
        .view
        .as_ref()
        .and_then(|view| view.seat(statics.your_seat))
        .cloned();
    Some((result, statics.your_seat, duel.my_team(), own))
}

/// Raises the loading veil while the lobby is waiting on the network.
///
/// Two waits, and the second is the one that needs saying. A request in
/// flight is usually a blink. Taking a seat is not: the gateway orders an
/// engine and the socket may wait up to thirty seconds for it to attach, and
/// a screen that says nothing for thirty seconds is a screen a player will
/// click again.
pub(super) fn waiting(state: Res<LobbyState>, mut loading: ResMut<crate::loading::Loading>) {
    let lang = state.lobby.lang();
    let want = match state.lobby.screen() {
        Screen::Seated(_) => Some(Phrase::VeilTakingSeat),
        // Re-reading lists already on screen raises no veil (§10 #7): the
        // list keeps standing and is replaced when the answer lands.
        _ if state.lobby.refreshing() => None,
        // Offline the wait is this process building a deck, a room or an
        // engine, and a veil claiming a conversation with a gateway would
        // be naming a machine that was never dialled.
        _ if state.lobby.busy() && state.lobby.offline() => Some(Phrase::VeilWorking),
        _ if state.lobby.busy() && state.central_pending() => Some(Phrase::CentralSigningIn),
        _ if state.central_admitting() => Some(Phrase::GatewayConnecting),
        _ if state.lobby.busy() => Some(Phrase::VeilTalking),
        _ => None,
    }
    .map(|phrase| phrase.text(lang));
    // Written only when it differs: this runs every frame.
    if loading.what() != want {
        match want {
            Some(what) => loading.show(what),
            None => loading.clear(),
        }
    }
}

/// Whether a one-printing answer for this oracle id sends the client to
/// Scryfall for the rest (`print_catalog`). Never in a test: no test reaches
/// the network.
fn widens(oracle: &str) -> bool {
    !cfg!(test) && uuid::Uuid::parse_str(oracle).is_ok()
}

#[cfg(test)]
mod tests {
    use super::*;
    use baylee_client_core::lobby::gateway_info::Probe;
    use baylee_client_core::lobby::strips::LobbyStats;
    use baylee_client_core::lobby::{GameListing, GameSummary};

    #[test]
    fn background_stats_games_and_unchanged_gateway_probes_do_not_churn_echoes_state() {
        let mut app = App::new();
        let mut state = LobbyState::from_settings(crate::settings::ClientSettings::default());
        // Without a Central account Hub::Challenges renders the table
        // browser. Exercise a real hidden feed, as the Tower requires.
        crate::lobby::central::restored_for_test(&mut state, Vec::new());
        state.gateway_selected = true;
        state.gateway = "http://127.0.0.1:1".into();
        state
            .probes
            .insert("http://127.0.0.1:1".into(), Probe::Asking);
        let _ = state.lobby.apply(LobbyEvent::LoggedIn {
            token: "tok".into(),
            username: Some("Vik#0001".into()),
        });
        let _ = state.lobby.apply(LobbyEvent::Decks(Vec::new()));
        let _ = state.lobby.apply(LobbyEvent::Seats(
            baylee_client_core::lobby::resume::Listing::default(),
        ));
        let _ = state.lobby.apply(LobbyEvent::Games(GameListing::default()));
        state.hub = Hub::Challenges;
        state.echoes.opened = true;
        assert!(!state.showing_play());

        app.init_resource::<Mailbox>()
            .init_resource::<crate::prefs::Prefs>()
            .add_message::<DuelCommand>()
            .add_message::<baylee_client_table::OpeningFormat>()
            .insert_resource(state)
            .add_systems(Update, poll);

        app.update();
        let tick = app.world().read_change_tick();
        {
            let epoch = app.world().resource::<LobbyState>().gateway_epoch;
            let generation = app
                .world()
                .resource::<LobbyState>()
                .lobby
                .stats_generation();
            let mailbox = app.world().resource::<Mailbox>().clone();
            let mut box_ = mailbox.0.lock().expect("mailbox");
            box_.push(Reply::Remote(
                epoch,
                Box::new(Reply::Stats(
                    generation,
                    LobbyStats {
                        players_online: 7,
                        tables_waiting: 2,
                        games_running: 3,
                    },
                )),
            ));
            box_.push(Reply::Remote(
                epoch,
                Box::new(Reply::Event(LobbyEvent::Games(GameListing {
                    games: vec![GameSummary {
                        id: "other-room".into(),
                        name: "Someone else".into(),
                        state: "waiting".into(),
                        ..GameSummary::default()
                    }],
                    total: 1,
                    offset: 0,
                    limit: 20,
                    stats: Some(LobbyStats {
                        players_online: 8,
                        tables_waiting: 2,
                        games_running: 4,
                    }),
                    agents_available: true,
                    ..GameListing::default()
                }))),
            ));
            box_.push(Reply::Gateway {
                url: "http://127.0.0.1:1".into(),
                probe: Probe::Asking,
                millis: None,
            });
        }
        app.update();
        assert!(
            !app.world()
                .resource_ref::<LobbyState>()
                .last_changed()
                .is_newer_than(tick, app.world().read_change_tick()),
            "background gateway stats/feed/probe must not mark LobbyState changed while in Echoes"
        );
        let state = app.world().resource::<LobbyState>();
        assert_eq!(state.lobby.games().len(), 1);
        assert_eq!(state.lobby.stats().map(|s| s.players_online), Some(8));
    }
}
