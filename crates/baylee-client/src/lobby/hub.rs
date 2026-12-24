//! The signed-in hub: Play and Decks, side by side or stacked.

use super::clicks::sign_out;
use super::press::Cx;
#[allow(clippy::wildcard_imports)] // the lobby's own vocabulary
use super::*;
use crate::shellkit::tokens;

/// The signed-in screen: decks and tables, side by side or stacked.
#[allow(clippy::too_many_lines, clippy::too_many_arguments)] // the screen's inputs, passed down in order
pub(super) fn table(
    commands: &mut Commands,
    root: Entity,
    state: &LobbyState,
    fonts: &UiFonts,
    metrics: Metrics,
    scrolled_to: &Scrolled,
    kit: crate::shellkit::controls::Kit,
    prefs: &baylee_client_core::prefs::Preferences,
    retained_header: Option<&crate::shellkit::retain::Kept>,
    ranked_desk: Option<&crate::shellkit::retain::Kept>,
) {
    #[cfg(target_arch = "wasm32")]
    let _ = ranked_desk;
    let lobby = &state.lobby;
    let lang = lobby.lang();
    // The draft divides the window itself: its lists scroll inside it, and a
    // running one has the footer's room for its cards.
    let phone = metrics.frame == Frame::Compact && !state.draft.visible(state);
    let footer = if state.draft.fills(state) {
        0.0
    } else {
        super::memorial::CLOUD_FOOTER
    };

    if phone {
        commands
            .entity(root)
            .entry::<Node>()
            .and_modify(|mut n| n.overflow = Overflow::scroll_y());
        commands.entity(root).insert((
            Scrollable(List::Table),
            ScrollPosition(Vec2::new(0.0, scrolled_to.get(List::Table))),
        ));
    }

    // Keep the memorial's cloud and caption outside every hub panel's hit area.
    let frame = commands
        .spawn((
            Node {
                width: percent(100),
                height: if phone { Val::Auto } else { percent(100) },
                min_height: if phone { percent(100) } else { px(0) },
                flex_shrink: 0.0,
                align_self: AlignSelf::Center,
                flex_direction: FlexDirection::Column,
                padding: UiRect::bottom(px(footer)),
                ..default()
            },
            Pickable::IGNORE,
        ))
        .id();
    commands.entity(root).add_child(frame);
    let root = frame;

    // ---- the shell's header, its strips and popovers (WP0b-3);
    // lobby.status() notices and refusals are rendered in the unified
    // lane of notices (`crate::notices`), which goes by itself and has a cross.
    super::header::draw(commands, root, state, kit, retained_header);

    if let Some(handover) = lobby.awaiting().filter(|_| !state.room_away)
        && let Some(index) = lobby
            .games()
            .iter()
            .position(|g| g.id == handover.game_id && g.state == "waiting")
    {
        super::room::draw(commands, root, state, metrics, kit, scrolled_to, index);
        return;
    }

    // A table being opened, not listed yet. Once listed, the seated strip
    // says where the player sits (M-7), and a second line would repeat it.
    if let Some(handover) = lobby
        .awaiting()
        .filter(|_| super::header::seated(state).is_none())
    {
        let banner = commands
            .spawn((
                Node {
                    width: percent(100),
                    align_items: AlignItems::Center,
                    flex_shrink: 0.0,
                    padding: UiRect::axes(px(metrics.pad), px(metrics.pad * 0.5)),
                    ..default()
                },
                BackgroundColor(tokens::CONTROL),
                BoxShadow::new(
                    Color::srgba(0.0, 0.0, 0.0, 0.34),
                    Val::Px(0.0),
                    Val::Px(2.0),
                    Val::Px(0.0),
                    Val::Px(6.0),
                ),
                Pickable::IGNORE,
            ))
            .id();
        // Written as a phrase and not a `format!`, which is what it was:
        // a hand-typed English sentence renders a German screen half in
        // English, and it does it silently — the compile error that a
        // missing translation is arrives only for text that goes through
        // `Phrase`.
        let words = if lobby.offline() {
            Phrase::TableOpenHouseWaiting.text(lang).to_string()
        } else {
            Phrase::TableOpenWaiting.fill(lang, &[&short_id(&handover.game_id)])
        };
        let line = commands
            .spawn((
                Text::new(words),
                tf(fonts, metrics.small),
                TextColor(palette::ACTIVE),
                Pickable::IGNORE,
            ))
            .id();
        commands.entity(banner).add_child(line);
        commands.entity(root).add_child(banner);
    }

    // A guest is told what a guest is, for as long as it plays as one (#269):
    // the account and its decks go when its session lapses, about thirty
    // days after its last visit (the expiry slides on every request, not
    // only on a game), or at once when it signs out.
    if lobby.guest() && !super::home::painted(state) {
        let banner = commands
            .spawn((
                Node {
                    width: percent(100),
                    align_items: AlignItems::Center,
                    flex_shrink: 0.0,
                    padding: UiRect::axes(px(metrics.pad), px(metrics.pad * 0.5)),
                    ..default()
                },
                BackgroundColor(tokens::CONTROL),
                BoxShadow::new(
                    Color::srgba(0.0, 0.0, 0.0, 0.34),
                    Val::Px(0.0),
                    Val::Px(2.0),
                    Val::Px(0.0),
                    Val::Px(6.0),
                ),
                Pickable::IGNORE,
            ))
            .id();
        let line = commands
            .spawn((
                Text::new(Phrase::GuestNotice.text(lang)),
                tf(fonts, metrics.small),
                TextColor(tokens::MUTED),
                Pickable::IGNORE,
            ))
            .id();
        commands.entity(banner).add_child(line);
        commands.entity(root).add_child(banner);
    }

    // The home draws itself, under this tree (`super::home`).
    if super::home::in_front(state) {
        return;
    }
    // The two screens under the header (WP2, WP3): the header's nav is
    // the way between them.
    match state.hub {
        #[cfg(not(target_arch = "wasm32"))]
        Hub::Ranked => super::ranked::draw(commands, root, metrics, kit, scrolled_to, ranked_desk),
        Hub::Challenges if state.can_enter_challenges() => {
            super::challenges::draw(commands, root, state, metrics, kit, scrolled_to);
        }
        Hub::Play | Hub::Tables | Hub::Gateways | Hub::Challenges => {
            super::play::draw(commands, root, state, metrics, kit, scrolled_to);
        }
        Hub::Decks => super::decks::draw(commands, root, state, prefs, metrics, kit, scrolled_to),
        Hub::Replays => super::replays::draw(commands, root, state, metrics, kit, scrolled_to),
    }
}

/// A house AI's difficulty, in the player's own language.
///
/// The name itself stays the gateway's word — it is what `RoomPress::SeatAi`
/// sends and what `SeatSpec` stores; only the label is translated. The
/// lookup is [`baylee_client_core::i18n::ai_name`] rather than a `match`
/// here, because the *table* needs the same answer this list gives and did
/// not have it: a chair arranged here as "Solide" sat down called
/// `steady 1`.
///
/// An unknown spelling keeps this list's own long-standing answer — the
/// middle difficulty — because a row in a lobby always draws something and
/// the caller above already defaults a missing value to `"steady"`.
pub(super) fn ai_name(lang: Lang, name: &str) -> &'static str {
    baylee_client_core::i18n::ai_name(lang, name).unwrap_or_else(|| Phrase::AiSteady.text(lang))
}

/// The head of an opaque game id — enough to tell two tables apart, and short
/// enough to fit on a phone.
fn short_id(id: &str) -> String {
    id.chars().take(8).collect()
}

/// A control of the signed-in hub that is neither Play's nor Decks' own:
/// which of the two shows, signing out, re-reading, the pager.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(crate) enum HubPress {
    /// Enter the available Adventure realm at the current gateway.
    #[cfg(not(any(target_arch = "wasm32", target_os = "android", target_os = "ios")))]
    Adventure,
    /// Ask the launched gateway for its world status again, without entering.
    #[cfg(not(any(target_arch = "wasm32", target_os = "android", target_os = "ios")))]
    RetryAdventure,
    /// Show one of the hub's two screens.
    Tab(Hub),
    /// The opened guest book, and what a line of it asks for.
    Book(super::home::BookPress),
    /// Forget the account.
    SignOut,
    /// Re-read decks and tables (F5, the shell's Refresh).
    Refresh,
    /// Step one page through the table list. `true` is forwards.
    Page(bool),
}

impl HubPress {
    /// What a click on this control does.
    pub(super) fn handle(self, cx: Cx<'_, '_, '_, '_, '_>) {
        let Cx {
            state,
            prefs,
            scrolled,
            mailbox,
            settings,
        } = cx;
        match self {
            #[cfg(not(any(target_arch = "wasm32", target_os = "android", target_os = "ios")))]
            HubPress::Adventure => {
                state.adventure.requested = state.can_adventure() && !state.settings_open();
            }
            #[cfg(not(any(target_arch = "wasm32", target_os = "android", target_os = "ios")))]
            HubPress::RetryAdventure => {
                state.adventure.retry = state.can_retry_local_world() && !state.settings_open();
            }
            HubPress::Tab(hub) => {
                let hub =
                    if matches!(hub, Hub::Play | Hub::Tables) && state.central_without_gateway() {
                        Hub::Gateways
                    } else if hub == Hub::Challenges && !state.can_enter_challenges() {
                        Hub::Play
                    } else {
                        hub
                    };
                if state.hub != hub {
                    state.planes = None;
                    state.hub = hub;
                    scrolled.set(List::Table, 0.0);
                    if hub != Hub::Gateways {
                        state.ensure_central_lobby(mailbox);
                    }
                    // The gateway picker is back, and the caret comes with
                    // it, out of a box the tab just left took with it.
                    if state.showing_gateway_hub()
                        && !matches!(state.lobby.focus(), Field::Gateway | Field::GatewaySearch)
                    {
                        state.lobby.focus_on(Field::Gateway);
                    }
                    // The list is read again on every visit: a game just
                    // played, a record deleted elsewhere.
                    if hub == Hub::Replays {
                        state.replays.forget_visit();
                    }
                    // So are the decks: one saved elsewhere (another
                    // client, the API) shows without signing in again. The
                    // refresh keeps the list standing while it is re-read.
                    if hub == Hub::Decks {
                        let request = state.lobby.refresh();
                        dispatch(state, mailbox, request);
                    }
                }
            }
            HubPress::Book(press) => super::home::on_the_book(press, state),
            // A guest is asked first: signed out, it is gone (#269).
            HubPress::SignOut if state.lobby.guest() => {
                state.confirmation =
                    Some(confirm::Destructive::SignOutGuest { to_gateways: false });
            }
            HubPress::SignOut => {
                sign_out(state, prefs, scrolled, mailbox, settings);
            }
            HubPress::Refresh => {
                #[cfg(not(target_arch = "wasm32"))]
                if state.hub == Hub::Ranked {
                    super::ranked::refresh(state.bypass_change_detection());
                    return;
                }
                #[cfg(not(target_arch = "wasm32"))]
                if state.hub == Hub::Challenges {
                    if !state.can_enter_challenges() {
                        return;
                    }
                    if state.echoes.opened {
                        super::echoes::native::ask(state, super::echoes::Action::Refresh);
                        return;
                    }
                    super::challenges::ask(state, baylee_client_core::challenges::Action::Refresh);
                    return;
                }
                if state.hub == Hub::Play
                    && !state.can_play_online()
                    && !state.can_enter_challenges()
                {
                    return;
                }
                let request = state.lobby.refresh();
                dispatch(state, mailbox, request);
            }
            HubPress::Page(forwards) => {
                let request = state.lobby.page(forwards);
                dispatch(state, mailbox, request);
            }
        }
    }
}
