//! What a click on a lobby control means: [`Press`], and the way from a
//! clicked entity to the control it belongs to.

use super::clicks::{on_to, sign_out, to_the_gateways};
use super::systems::keep_gateways;
pub(super) mod subject;
#[allow(clippy::wildcard_imports)] // the lobby's own vocabulary
use super::*;

/// A component whose click means something.
///
/// One variant per screen, each carrying that screen's own presses, which
/// are defined and handled beside the screen that draws them.
#[derive(Component, Clone, Copy, PartialEq, Eq, Debug)]
#[require(crate::ui_button::Reachable)]
pub(crate) enum Press {
    /// Baylee's local photograph album.
    Memorial(super::memorial::MemorialPress),
    /// The front door.
    Front(FrontPress),
    /// The signed-in hub.
    Hub(HubPress),
    /// The deck library.
    Library(LibraryPress),
    /// A waiting room.
    Room(RoomPress),
    /// The deck builder.
    Build(BuildPress),
    /// The settings screen.
    Settings(SettingsPress),
    /// The end screen.
    End(EndPress),
    /// More than one screen.
    Shared(SharedPress),
    /// The shell's header and strips (WP0b-3).
    Header(super::header::HeaderPress),
    /// The Decks screen (WP3).
    Decks(super::decks::DecksPress),
    /// Shared reusable `DeckPicker` controls (sort, color filter, search clear).
    DeckPicker(super::deck_picker::DeckPickerPress),
    /// The Play screen and its sheets (WP2).
    Play(super::play::PlayPress),
    Draft(super::drafting::Action),
    Lan(super::lan::Act),
    /// The Replays tab.
    Replays(super::replays::ReplaysPress),
    /// Central's global Daily and Weekly tasks.
    Challenges(baylee_client_core::challenges::Action),
    Ranked(super::ranked::Action),
    /// The global Tower authority's gateway-hosted expeditions.
    Echoes(super::echoes::Action),
    /// The assistant over the builder's search and the Create-table form.
    Assist(super::assistant::Action),
}

/// A control more than one screen draws.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(crate) enum SharedPress {
    /// An installed client's device sign-in.
    Quick(super::quick::Act),
    /// Put the caret in this field.
    Focus(Field),
    /// Show a masked field in the clear, or cover it again.
    Reveal(Field),
    /// Put away why a table's list turned a deck away.
    CloseRefusal,
    /// Speak this language from now on.
    PickLang(Lang),
    ConfirmDestructive,
    CancelDestructive,
    /// The sign-in from baylee.app: cancel it, at any stage (also `Esc` and
    /// a tap beside its panel).
    // PLATFORM(browser): a page is never paired (`confirm::draw_pairing`).
    #[cfg_attr(target_arch = "wasm32", expect(dead_code))]
    PairCancel,
    /// The sign-in from baylee.app: yes to the account its question names.
    // PLATFORM(browser): as `PairCancel`.
    #[cfg_attr(target_arch = "wasm32", expect(dead_code))]
    PairSignIn,
    /// Nothing. Carried by the picker's own panel so a tap inside it is
    /// not also a tap on the shade behind it, which would close it.
    PickerNothing,
    /// The front door's text row: the music on or off (this device's).
    ToggleMusic,
    /// Opens a menu from its `⋯` or caret; the open one closes it again.
    OpenMenu(super::menus::ShellMenu),
    /// The scrim behind an open menu: close it.
    CloseMenu,
    /// The page of ban lists, and what opens it.
    Bans(super::bans::BansPress),
}

/// What a press's handler may touch: the resources the `clicks` system
/// holds, lent as they are, so that a handler marks one changed only by
/// writing it (`a_press_that_changes_nothing_marks_nothing`).
pub(super) struct Cx<'a, 'l, 'p, 's, 'c> {
    pub(super) state: &'a mut ResMut<'l, LobbyState>,
    pub(super) prefs: &'a mut ResMut<'p, crate::prefs::Prefs>,
    pub(super) scrolled: &'a mut ResMut<'s, Scrolled>,
    pub(super) mailbox: &'a Mailbox,
    /// Absent in a headless test, which has no settings file to write to.
    pub(super) settings: &'a mut Option<ResMut<'c, crate::settings::ClientSettings>>,
}

impl SharedPress {
    /// What a click on this control does.
    #[allow(clippy::too_many_lines)] // one arm per press
    pub(super) fn handle(self, cx: Cx<'_, '_, '_, '_, '_>) {
        if let Self::Bans(press) = self {
            press.handle(cx);
            return;
        }
        let Cx {
            state,
            prefs,
            scrolled,
            mailbox,
            settings,
        } = cx;
        match self {
            SharedPress::Quick(action) => super::quick::press(state, action),
            SharedPress::ToggleMusic => {
                if let Some(settings) = settings.as_mut() {
                    settings.music.toggle();
                    settings.save();
                }
                // The text row says which; the lobby is drawn from its state.
                state.set_changed();
            }
            SharedPress::PickLang(lang) if lang == state.lobby.lang() => {
                if state.front_menu {
                    state.front_menu = false;
                }
            }
            SharedPress::PickLang(lang) => {
                state.front_menu = false;
                state.lobby.set_lang(lang);
                // One setting, two readers: the interface draws itself in
                // this language and the catalog is asked for card text in
                // it. Remembered at once, because the settings screen has
                // no way out but a click and a language that reverted on
                // the next launch would read as a button that did nothing.
                state.lang = lang.code().to_string();
                if state.lobby.builder().loaded() {
                    dispatch(state, mailbox, Some(LobbyRequest::LoadPool));
                }
                if let Some(settings) = settings.as_mut() {
                    settings.lang = lang.code().to_string();
                    settings.save();
                }
            }
            SharedPress::Focus(field) => {
                state.lobby.focus_on(field);
                #[cfg(any(target_os = "android", target_os = "ios"))]
                {
                    state.ime_request = Some(Press::Shared(self));
                }
            }
            SharedPress::Reveal(field) => state.lobby.toggle_reveal(field),
            // An empty part of the artwork dialog dismisses its set
            // autocomplete.
            SharedPress::PickerNothing => state.lobby.builder_mut().picker_close_sets(),
            SharedPress::CloseRefusal => state.lobby.close_refusal(),
            SharedPress::ConfirmDestructive
                if matches!(
                    state.confirmation,
                    Some(confirm::Destructive::WatchFriend(_))
                ) =>
            {
                if let Some(confirm::Destructive::WatchFriend(visit)) = state.confirmation.take()
                    && visit.still_shared(state)
                {
                    let url = visit.gateway.clone();
                    // A directory entry can be selected without adding it
                    // to the account's saved gateways.
                    let temporary = !state.gateways.contains(&url);
                    if temporary {
                        state.gateways.push(url.clone());
                    }
                    super::clicks::switch_gateway(
                        state,
                        prefs,
                        scrolled,
                        mailbox,
                        settings,
                        Some(url),
                    );
                    if temporary {
                        state.gateways.pop();
                    }
                    state.friend_visit = Some(*visit);
                } else {
                    crate::social::friend_table::ended(state);
                }
            }
            // A link's friend invite, said yes to: taken up at Central, the
            // question standing until Central answers.
            SharedPress::ConfirmDestructive
                if matches!(
                    state.confirmation,
                    Some(confirm::Destructive::FriendInvite(_))
                ) =>
            {
                super::invites::link::take(state);
            }
            // A link's gateway, said yes to: asked about itself as a typed
            // address is, and saved only when a gateway answers.
            SharedPress::ConfirmDestructive
                if matches!(
                    state.confirmation,
                    Some(confirm::Destructive::AddGateway(_))
                ) =>
            {
                if let Some(confirm::Destructive::AddGateway(url)) = state.confirmation.take()
                    && let Some(url) = state.ask_gateway(url)
                {
                    http::probe_gateway(url, mailbox);
                }
            }
            SharedPress::ConfirmDestructive
                if matches!(
                    state.confirmation,
                    Some(
                        confirm::Destructive::SignOutGuest { .. }
                            | confirm::Destructive::SignOut { .. }
                    )
                ) =>
            {
                if let Some(confirm::Destructive::SignOutGuest {
                    to_gateways: true,
                    then,
                }) = state.confirmation.take()
                {
                    to_the_gateways(state, prefs, scrolled, mailbox, settings);
                    on_to(state, prefs, mailbox, then);
                } else {
                    sign_out(state, prefs, scrolled, mailbox, settings);
                }
            }
            SharedPress::ConfirmDestructive
                if matches!(
                    state.confirmation,
                    Some(confirm::Destructive::ResetSettingsSection(_))
                ) =>
            {
                if let Some(confirm::Destructive::ResetSettingsSection(section)) =
                    state.confirmation.take()
                {
                    crate::settingsui::reset_section(section, prefs, settings.as_deref_mut());
                }
            }
            SharedPress::ConfirmDestructive => {
                let forgetting = matches!(
                    state.confirmation,
                    Some(confirm::Destructive::ForgetGateway(_))
                );
                let request = confirm::accept(state);
                if forgetting && let Some(settings) = settings.as_mut() {
                    keep_gateways(state, settings);
                }
                dispatch(state, mailbox, request);
            }
            SharedPress::CancelDestructive => state.confirmation = None,
            #[cfg(not(target_arch = "wasm32"))]
            SharedPress::PairCancel => super::central::pairing::cancel(state),
            #[cfg(not(target_arch = "wasm32"))]
            SharedPress::PairSignIn => super::central::pairing::confirm(state),
            // An installed client's alone: a page signs in at the website itself.
            #[cfg(target_arch = "wasm32")]
            SharedPress::PairCancel | SharedPress::PairSignIn => {}
            SharedPress::OpenMenu(menu) => {
                state.menu = if state.menu == Some(menu) {
                    None
                } else {
                    // A select's menu is read from its top, wherever the
                    // last one was left.
                    scrolled.set(super::List::Menu, 0.0);
                    Some(menu)
                };
            }
            SharedPress::CloseMenu => {
                if state.menu.is_some() {
                    state.menu = None;
                }
            }
            SharedPress::Bans(_) => {}
        }
    }
}

/// Carries out a press, whatever made it: a click (`clicks`), a key on a
/// focused control (`focusing`), a shell key (`shortcuts`).
pub(super) fn run(press: Press, cx: Cx<'_, '_, '_, '_, '_>) {
    // The chairs form a single edit. Don't start another command in the
    // gap between a seat change and its acknowledgement.
    if cx.state.team_batch.is_some() {
        return;
    }
    let Some(press) = cx.state.as_meant(press) else {
        return;
    };
    // A player who does something else no longer waits for the table.
    if cx.state.returning != super::over::Returning::No && !super::over::leaves_the_way(press) {
        cx.state.returning = super::over::Returning::No;
    }
    match press {
        Press::Memorial(press) => press.handle(cx),
        Press::Front(press) => press.handle(cx),
        Press::Hub(press) => press.handle(cx),
        Press::Library(press) => press.handle(cx),
        Press::Room(press) => press.handle(cx),
        Press::Build(press) => press.handle(cx),
        Press::Settings(press) => press.handle(cx),
        // Game-over actions are handled by `leave_clicks`.
        Press::End(_) => {}
        Press::Shared(press) => press.handle(cx),
        Press::Header(press) => press.handle(cx),
        Press::Decks(press) => press.handle(cx),
        Press::DeckPicker(press) => {
            press.handle(cx.state);
            cx.scrolled.set(List::DeckPicker, 0.0);
        }
        Press::Play(press) => press.handle(cx),
        Press::Draft(action) => action.handle(cx),
        Press::Lan(act) => super::lan::press(act, cx.state, cx.mailbox),
        Press::Replays(press) => press.handle(cx),
        Press::Challenges(action) => super::challenges::press(action, cx),
        Press::Echoes(action) => super::echoes::press(action, cx),
        Press::Assist(action) => super::assistant::press(action, cx),
        Press::Ranked(action) => super::ranked::press(action, cx),
    }
}

/// The entity carrying the nearest [`Press`] at or above `entity`.
pub(super) fn in_lineage_entity(
    entity: Entity,
    presses: &Query<&Press>,
    parents: &Query<&ChildOf>,
) -> Option<Entity> {
    let mut current = Some(entity);
    while let Some(e) = current {
        if presses.contains(e) {
            return Some(e);
        }
        current = parents.get(e).ok().map(ChildOf::parent);
    }
    None
}

/// The nearest [`Press`] at or above an entity, so a click on a button's
/// label counts as a click on the button.
pub(super) fn in_lineage<'a>(
    entity: Entity,
    presses: &'a Query<&Press>,
    parents: &Query<&ChildOf>,
) -> Option<&'a Press> {
    let mut current = Some(entity);
    while let Some(e) = current {
        if let Ok(found) = presses.get(e) {
            return Some(found);
        }
        current = parents.get(e).ok().map(ChildOf::parent);
    }
    None
}
