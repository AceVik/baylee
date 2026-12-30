//! The shell's header and strips over the lobby (the shell design, §2.1,
//! §2.5; WP0b-3): the header on every signed-in screen, the seated strip on
//! every one but the room, the reconnecting strip while the feed is down,
//! and their popovers. What they say is `client_core::lobby::strips`'s;
//! the components are the kit's (`shellkit::header`).
//!
//! On a Phone the seated strip folds into the header as the gold Return
//! pill, in the gateway dot's place, and no strip is drawn (S4-3).

use super::press::Cx;
#[allow(clippy::wildcard_imports)] // the lobby's own vocabulary
use super::*;
use crate::shellkit::controls::{self, Kit, Live, Weight};
use crate::shellkit::header::{self as kit_header, HeaderActions, HeaderLook, Reach};
use crate::shellkit::surfaces::{self, MenuItem};
use crate::shellkit::{Frame as ShellFrame, ShellMetrics, px_fixed, tokens};
use baylee_client_core::padmap::Door;
use client_core::lobby::strips::{self, Strip};
use client_core::updating::Updating;
use std::fmt::Write as _;

#[derive(Component)]
struct OfflineQuit;

/// A header popover that is open.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(crate) enum HeaderMenu {
    /// The gateway pill's: where, which version, how busy.
    Gateway,
    /// The language pill's: flag selector.
    Language,
    /// The bell's: what happened that the player may have missed.
    Bell,
    /// The account pill's: shortcuts, a report, signing out.
    Account,
    /// The card-cache fill indicator's rich progress popover.
    CardFill,
}

/// A press on the header or a strip.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(crate) enum HeaderPress {
    /// Nav pill `n`: Lobby, Decks, Challenges, Replays.
    Nav(u8),
    /// The gateway pill (or its dot).
    Gateway,
    /// The language selector pill.
    Language,
    /// The bell.
    Bell,
    /// The account pill (or its letter).
    Account,
    /// The card-cache fill indicator pill.
    CardFill,
    /// The chat tool.
    Chat,
    /// Click outside an open header popover to close it.
    CloseMenu,
    /// The seated strip's Return, and the Phone header's Return pill.
    Return,
    /// The seated strip's Leave (waiting tables only).
    Leave,
    /// The reconnecting strip's Retry now.
    RetryNow,
    /// Load a browser's page again, which is its update.
    LoadPage,
    /// The account menu: the `?` overlay.
    Shortcuts,
    /// The account menu: the report form.
    Report,
    /// Switch gateway while staying signed into Central.
    SwitchGateway,
    /// Ask for proof before learning whether this account may administer.
    CheckAdministration,
    /// Straight to another saved gateway, by its place in
    /// [`LobbyState::displayed_gateways`].
    ToGateway(usize),
    /// The account menu: sign out.
    SignOut,
    /// The friends button: the friends drawer.
    Friends,
    /// Settings → Privacy's Chat & privacy row: the chat's privacy sheet.
    ChatPrivacy,
    /// The account menu: open permanent Tower badges / collection.
    TowerBadges,
    PlayerProfile,
    /// The account page of the settings.
    YourAccount,
    /// The account menu: quit / close the client.
    Quit,
}

/// Something a header press asks of a system the press handler cannot
/// reach (the kit's overlay, the report form).
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(crate) enum ShellAsk {
    PlayerProfile,
    /// Open the `?` overlay.
    Shortcuts,
    /// Open the report form.
    Report,
    /// Open (or hide) the chat panel.
    Chat,
    /// Open or shut the friends drawer.
    Friends,
    /// The chat's privacy sheet.
    ChatPrivacy,
    /// Quit the client application.
    Quit,
}

/// Marks a header dropdown holder so `place_header_popovers` centers it
/// beneath its [`kit_header::HeaderTrigger`] button and aligns its
/// speech-bubble pointer (`nipple`) directly under the button's center.
#[derive(Component, Clone, Copy, Debug)]
pub(crate) struct HeaderPopover {
    pub(crate) trigger: kit_header::HeaderTrigger,
    pub(crate) nipple: Entity,
}

/// Tracks the currently open header popover for smooth open/switch animation.
#[derive(Resource, Default)]
pub(crate) struct PopoverMotion {
    last_trigger: Option<kit_header::HeaderTrigger>,
    progress: f32,
}

/// Spawns a 14×14 rotated diamond speech-bubble pointer (`Sprechblasen-Nippel`)
/// at the top edge of a dropdown popover.
pub(crate) fn spawn_popover_nipple(commands: &mut Commands) -> Entity {
    commands
        .spawn((
            Node {
                position_type: PositionType::Absolute,
                top: px_fixed(-7.0),
                right: px_fixed(20.0),
                width: px_fixed(14.0),
                height: px_fixed(14.0),
                border: UiRect {
                    left: px_fixed(1.0),
                    top: px_fixed(1.0),
                    right: px_fixed(0.0),
                    bottom: px_fixed(0.0),
                },
                border_radius: BorderRadius::top_left(px_fixed(2.0)),
                ..default()
            },
            // The nub stands on the popover's head: the glass's first tint.
            BackgroundColor(
                crate::shellkit::glass::tints(crate::shellkit::glass::Density::Solid)[0],
            ),
            BorderColor::all(crate::shellkit::glass::rim().top),
            UiTransform {
                rotation: Rot2::radians(std::f32::consts::FRAC_PI_4),
                ..default()
            },
            ZIndex(2),
            Pickable::IGNORE,
        ))
        .id()
}

/// One of the header's nav pills.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(super) enum NavTab {
    /// Lobby (formerly Play).
    Play,
    /// Decks.
    Decks,
    /// Replays: the games of the player's book.
    Replays,
}

impl NavTab {
    /// What it is called.
    pub(super) fn name(self, lang: Lang) -> &'static str {
        match self {
            Self::Play => Phrase::ShellPlay.text(lang),
            Self::Decks => Phrase::ShellDecks.text(lang),
            Self::Replays => baylee_client_core::replay::words::ReplayPhrase::NavReplays.text(lang),
        }
    }
}

/// Activities are entered from the lobby's tiles, never from a separate tab.
pub(super) const NAV: &[NavTab] = &[NavTab::Play, NavTab::Decks, NavTab::Replays];

/// The stable header order is shared by all account modes.
pub(super) fn offered_nav(_state: &LobbyState) -> &'static [NavTab] {
    NAV
}

/// The press of a nav pill in the full desktop order (for tests).
#[cfg(test)]
pub(super) fn nav_press(tab: NavTab) -> Press {
    let at = NAV.iter().position(|t| *t == tab).unwrap_or(0);
    Press::Header(HeaderPress::Nav(u8::try_from(at).unwrap_or(0)))
}

/// The press of a nav pill in `state`'s currently offered header tabs.
pub(super) fn nav_press_for(state: &LobbyState, tab: NavTab) -> Option<Press> {
    let at = offered_nav(state).iter().position(|t| *t == tab)?;
    Some(Press::Header(HeaderPress::Nav(
        u8::try_from(at).unwrap_or(0),
    )))
}

/// Which nav pill is the screen shown.
pub(super) fn active(state: &LobbyState) -> Option<usize> {
    if state.settings.is_open() {
        return None;
    }
    let tab = match state.lobby.screen() {
        Screen::Table if state.reads(Chapter::Decks) => NavTab::Decks,
        Screen::Table if state.reads(Chapter::Games) => NavTab::Replays,
        Screen::Table => match state.hub {
            Hub::Play | Hub::Tables | Hub::Ranked | Hub::Gateways | Hub::Challenges => NavTab::Play,
        },
        Screen::SignIn { .. } if state.central_ready() => match state.hub {
            Hub::Play | Hub::Tables | Hub::Ranked | Hub::Gateways | Hub::Challenges => NavTab::Play,
        },
        _ => return None,
    };
    offered_nav(state).iter().position(|t| *t == tab)
}

/// The seated strip the lobby calls for, unless the room itself is shown.
pub(super) fn seated(state: &LobbyState) -> Option<Strip> {
    strips::strip(&state.lobby)
        .filter(|_| state.room_away || !strips::in_the_room(&state.lobby, state.settings.is_open()))
}

/// Whether this screen wears the header: every signed-in screen (including
/// Central signed-in before a gateway is chosen) except the builder, which
/// has its own (its breadcrumb), and the unauthenticated front door.
pub(super) fn wears_header(state: &LobbyState) -> bool {
    let signed_in = state.lobby.token().is_some() || state.lobby.offline() || state.central_ready();
    signed_in
        && (matches!(state.lobby.screen(), Screen::Table)
            || (state.central_ready() && matches!(state.lobby.screen(), Screen::SignIn { .. })))
}

/// The account pill's handle: `GET /me`'s, the guest this session is, Central's
/// profile handle (`Name#Tag`), else none yet. A guest kept for this gateway says
/// nothing about an account signed in here.
pub(crate) fn handle(state: &LobbyState) -> Option<String> {
    if state.lobby.offline() {
        return None;
    }
    let handle = state
        .lobby
        .me()
        .map(|me| me.handle.clone())
        .filter(|h| !h.is_empty())
        .or_else(|| {
            let kept = state.lobby.kept_guest().filter(|_| state.lobby.guest());
            kept.map(|g| g.handle.clone())
        });
    let handle = handle.or_else(|| {
        state
            .central
            .as_ref()
            .and_then(|c| c.profile_handle.clone())
            .filter(|h| !h.is_empty())
    });
    handle
        .or_else(|| {
            let u = state.lobby.field(Field::Username).trim();
            (!u.is_empty()).then(|| u.to_string())
        })
        .or_else(|| Some("\u{2026}".to_string()))
}

/// The public identity, excluding the placeholder drawn while it loads.
pub(crate) fn own_handle(state: &LobbyState) -> Option<&str> {
    if let Some(handle) = state
        .central
        .as_ref()
        .and_then(|c| c.profile_handle.as_deref())
        && !handle.is_empty()
    {
        return Some(handle);
    }
    state
        .lobby
        .me()
        .map(|me| me.handle.as_str())
        .filter(|h| !h.is_empty())
}

/// The bell's scroll, hover and buttons live through updates of the page.
/// The shell keeps this subtree with the bar.
#[derive(Component)]
pub(super) struct BellMenu(pub(super) ShellMetrics, pub(super) Lang);

/// Draws the header, its strips and its transient menus.
pub(super) fn draw(
    commands: &mut Commands,
    root: Entity,
    state: &LobbyState,
    kit: Kit,
    retained: Option<&crate::shellkit::retain::Kept>,
) {
    let seated = seated(state);
    if wears_header(state) {
        if let Some(kept) = retained {
            kept.attach(commands, root);
            sync_retained_nav(commands, active(state), brand_table(state));
        } else if state.covered {
            let beam = super::home::beam::draw(commands, state, kit);
            commands
                .entity(beam)
                .insert(super::home::beam::kept(state, kit));
            memorial_brand(commands, beam, state);
            commands.entity(root).add_child(beam);
        } else {
            bar(commands, root, state, kit, seated.is_some());
        }
    }
    let builder = matches!(state.lobby.screen(), Screen::Build);
    if !state.covered {
        strips(commands, root, state, kit, seated);
    }
    // The builder wears a header of its own (`buildui::header`) with the
    // same tools, bell and account, and their popovers are these.
    if let Some(menu) = state.header_menu.filter(|menu| {
        !matches!(menu, HeaderMenu::CardFill | HeaderMenu::Bell) && (wears_header(state) || builder)
    }) {
        let popover = popover(commands, state, kit, menu, true);
        commands.entity(root).add_child(popover);
    }
}

/// Active `TabOrder` table name for the header's top-left `BrandMark` focus stop.
fn brand_table(state: &LobbyState) -> &'static str {
    if super::home::in_front(state) {
        return super::orders::HOME.name;
    }
    if super::home::in_step(state) {
        return super::orders::STEP.name;
    }
    if super::home::reads_the_book(state) {
        return super::orders::BOOK.name;
    }
    if state.settings_open()
        || matches!(state.lobby.screen(), Screen::SignIn { .. })
        || state.showing_gateway_hub()
    {
        return super::front::keys::table_of(state).name;
    }
    if state.lobby.awaiting().is_some_and(|h| {
        !state.room_away
            && state
                .lobby
                .games()
                .iter()
                .any(|g| g.id == h.game_id && g.state == "waiting")
    }) {
        return super::orders::ROOM.name;
    }
    match state.hub {
        Hub::Ranked => super::ranked::ORDER.name,
        Hub::Challenges if state.echoes.opened => super::echoes::keys::ORDER.name,
        Hub::Challenges if state.can_enter_challenges() => super::orders::CHALLENGES.name,
        Hub::Play | Hub::Tables | Hub::Gateways | Hub::Challenges => super::orders::PLAY.name,
    }
}

/// Updates the active navigation pill inside a retained header in place so
/// switching top tabs (`Play`, `Decks`, `Replays`) never despawns the header.
fn sync_retained_nav(commands: &mut Commands, now: Option<usize>, table: &'static str) {
    commands.queue(move |world: &mut World| {
        let target_stop = crate::shellkit::focus::Stop::new(table, "baylee");
        let mut brands = world
            .query_filtered::<&mut crate::shellkit::focus::Stop, With<kit_header::BrandMark>>();
        for mut stop in brands.iter_mut(world) {
            if *stop != target_stop {
                *stop = target_stop;
            }
        }
        let mut quit = world.query_filtered::<&mut crate::shellkit::focus::Stop, With<OfflineQuit>>();
        for mut stop in quit.iter_mut(world) {
            stop.set_if_neq(crate::shellkit::focus::Stop::new(table, "quit"));
        }
        let donate_stop = crate::shellkit::focus::Stop::new(table, "donate");
        let mut support = world.query_filtered::<&mut crate::shellkit::focus::Stop, With<super::front::donate::NavSupport>>();
        for mut stop in support.iter_mut(world) {
            if stop.table != super::front::keys::GATEWAY.name && *stop != donate_stop {
                *stop = donate_stop;
            }
        }
        let mut faces = world.query::<(
            &controls::NavPillFace,
            &mut BackgroundColor,
            &mut BorderColor,
            &mut crate::ambience::Feel,
        )>();
        for (pill, mut bg, mut border, mut feel) in faces.iter_mut(world) {
            let on = now == Some(pill.0);
            let target_bg = if on { tokens::SELECTED } else { Color::NONE };
            let target_border = if on {
                tokens::ACCENT.with_alpha(0.42)
            } else {
                Color::NONE
            };
            if bg.0 != target_bg {
                bg.0 = target_bg;
            }
            if *border != BorderColor::all(target_border) {
                *border = BorderColor::all(target_border);
            }
            *feel = if on {
                crate::ambience::Feel {
                    lift: 0.0,
                    ..crate::ambience::Feel::new(tokens::SELECTED)
                }
            } else {
                crate::ambience::Feel::tinting_to(Color::NONE, tokens::HOVER)
            };
        }
        let mut icons = world.query::<(&controls::NavPillIcon, &mut TextColor)>();
        for (pill, mut color) in icons.iter_mut(world) {
            let target = if now == Some(pill.0) {
                tokens::ACCENT
            } else {
                tokens::MUTED
            };
            if color.0 != target {
                color.0 = target;
            }
        }
        let mut words = world.query::<(&controls::NavPillWords, &mut TextColor)>();
        for (pill, mut color) in words.iter_mut(world) {
            let target = if now == Some(pill.0) {
                tokens::INK
            } else {
                tokens::MUTED
            };
            if color.0 != target {
                color.0 = target;
            }
        }
    });
}

/// Stable header identity, independent of page requests, open popovers, and
/// the currently active navigation tab.
#[derive(Component)]
pub(crate) struct RetainedHeader(pub String);

/// Only visible header facts invalidate it; page requests, menus, and active
/// tab switches do not.
pub(super) fn identity(state: &LobbyState, kit: Kit) -> String {
    let lobby = &state.lobby;
    // The counters patch in place, even when a background listing bypasses
    // the lobby's change detection. Only the name and reach alter the bar.
    let gateway = activity::name(state);
    format!(
        "{:?}|{:?}|{}|{}|{:?}|{}|{:?}|{}|{}|{}|{}|{:?}|{}|{}|{}|{}|{}|{}",
        super::home::beam::upward(state).map(|(back, name, _)| (back, name)),
        state
            .covered
            .then(|| super::home::beam::waits(state).map(|(words, _)| words)),
        lobby.offline(),
        state.central_without_gateway(),
        activity::reach(state),
        gateway,
        handle(state),
        seated(state).is_some(),
        state.can_enter_challenges(),
        state.can_use_contacts(),
        state.chat_header == Some(true),
        kit.m.frame,
        kit.m.scale,
        kit.m.text,
        kit.m.header,
        kit.m.hit,
        kit.lang().code(),
        state.showing_gateway_hub()
    )
}

/// Discards a header when the next screen no longer wears one.
fn discard_detached(
    mut commands: Commands,
    headers: Query<Entity, (With<RetainedHeader>, Without<ChildOf>)>,
) {
    for entity in &headers {
        commands.entity(entity).try_despawn();
    }
}

/// The header bar itself, and the quick settings' menu when it is open.
#[allow(clippy::too_many_lines)]
fn bar(commands: &mut Commands, root: Entity, state: &LobbyState, kit: Kit, seated: bool) {
    let lang = state.lobby.lang();
    {
        let reach = activity::reach(state);
        let gateway = activity::name(state);
        let handle = handle(state);
        let mut bar_tools = Vec::new();
        if matches!(kit.m.frame, ShellFrame::Wide | ShellFrame::Vast) {
            bar_tools.push(header_lang_pill(commands, state, kit));
        }
        bar_tools.extend(tools(commands, state, kit));
        let support = (!state.showing_gateway_hub() && super::front::donate::available(state))
            .then(|| {
                super::front::donate::nav_button(commands, state, kit, brand_table(state), false)
            });
        let nav_labels = offered_nav(state)
            .iter()
            .map(|tab| tab.name(lang))
            .collect::<Vec<_>>();
        let look = HeaderLook {
            brand: Phrase::AppName.text(lang),
            // The short form (§2.1); the full one is in the gateway popover.
            build: baylee_build::VERSION,
            nav: &nav_labels,
            active: active(state),
            reach,
            gateway: &gateway,
            counts: state.lobby.stats().copied(),
            unread: state.bell.unread() + state.social_unread,
            handle: handle.as_deref(),
            return_pill: seated.then(|| return_words(state).text(lang)),
            tools: &bar_tools,
        };
        let gateway_press = if state.central_without_gateway() {
            Press::Hub(HubPress::Tab(Hub::Gateways))
        } else {
            Press::Header(HeaderPress::Gateway)
        };
        let bar = kit_header::header_with_before_account(
            commands,
            kit,
            &look,
            HeaderActions {
                nav: |i| Press::Header(HeaderPress::Nav(u8::try_from(i).unwrap_or(0))),
                gateway: gateway_press,
                bell: (
                    Press::Header(HeaderPress::Bell),
                    hint::HoverHint(Phrase::HeaderNotifications.text(lang).to_string()),
                ),
                account: Press::Header(HeaderPress::Account),
                back: Press::Header(HeaderPress::Return),
            },
            support,
        );
        if crate::settingsui::builds().desktop {
            let fill_mark = super::card_fill::mark(commands, kit);
            commands
                .entity(bar)
                .insert_children(2 + nav_labels.len(), &[fill_mark]);
        }
        memorial_brand(commands, bar, state);
        commands
            .entity(bar)
            .insert((RetainedHeader(identity(state, kit)), LobbyScreen));
        commands.entity(root).add_child(bar);
    }
}

/// Clicking the top-left Baylee brand logo opens the Memorial album.
fn memorial_brand(commands: &mut Commands, bar: Entity, state: &LobbyState) {
    let memorial_hint = Phrase::MemorialInvitation
        .text(state.lobby.lang())
        .to_string();
    let table = brand_table(state);
    commands.queue(move |world: &mut World| {
        let brand = world.get::<Children>(bar).and_then(|c| {
            c.iter()
                .find(|e| world.get::<kit_header::BrandMark>(*e).is_some())
        });
        if let Some(brand) = brand
            && let Ok(mut ent) = world.get_entity_mut(brand)
        {
            ent.insert((
                crate::shellkit::role::Role::Button,
                crate::shellkit::focus::Stop::new(table, "baylee"),
                Press::Memorial(crate::lobby::memorial::MemorialPress::Open),
                hint::HoverHint(memorial_hint),
            ));
        }
    });
}

/// Compact flag-and-code language pill in the Lobby header bar.
fn header_lang_pill(commands: &mut Commands, state: &LobbyState, kit: Kit) -> Entity {
    let lang = state.lobby.lang();
    let face = commands
        .spawn((
            crate::shellkit::role::Role::Button,
            Node {
                min_height: kit.m.px(32.0),
                padding: UiRect::axes(kit.m.px(9.0), kit.m.px(4.0)),
                column_gap: kit.m.px(6.0),
                align_items: AlignItems::Center,
                justify_content: JustifyContent::Center,
                border: UiRect::all(px_fixed(1.0)),
                border_radius: BorderRadius::all(px_fixed(tokens::RADIUS_PILL)),
                ..default()
            },
            BackgroundColor(tokens::CONTROL.with_alpha(0.65)),
            BorderColor::all(tokens::BORDER),
            surfaces::elevation_control(),
            UiTransform::default(),
            crate::ambience::Feel::tinting_to(tokens::CONTROL.with_alpha(0.65), tokens::HOVER),
            crate::ambience::FeelBorder {
                rest: tokens::BORDER,
                hot: tokens::ACCENT.with_alpha(0.65),
                press: tokens::ACCENT,
            },
            crate::ambience::FeelShadow,
        ))
        .id();
    let code = crate::lobby::languages::badge(commands, kit, lang);
    let caret = commands
        .spawn((
            Text::new("\u{f078}"),
            crate::hud::icon_tf(kit.fonts, kit.m.small * 0.72),
            TextColor(tokens::MUTED),
            Pickable::IGNORE,
        ))
        .id();
    commands.entity(face).add_children(&[code, caret]);
    crate::shellkit::controls::hit(
        commands,
        kit,
        face,
        (
            Press::Header(HeaderPress::Language),
            kit_header::HeaderTrigger::Language,
            hint::HoverHint(Phrase::Language.text(lang).to_string()),
        ),
    )
}

/// The settings and social tools shared by the lobby and builder.
pub(crate) fn tools(commands: &mut Commands, state: &LobbyState, kit: Kit) -> Vec<Entity> {
    let lang = state.lobby.lang();
    let gear_face = commands
        .spawn((
            crate::shellkit::role::Role::Button,
            Node {
                min_width: kit.m.px(32.0),
                min_height: kit.m.px(32.0),
                padding: UiRect::axes(kit.m.px(6.0), kit.m.px(4.0)),
                align_items: AlignItems::Center,
                justify_content: JustifyContent::Center,
                border_radius: BorderRadius::all(px_fixed(tokens::RADIUS_PILL)),
                ..default()
            },
            BackgroundColor(Color::NONE),
            UiTransform::default(),
            crate::ambience::Feel::rising_to(Color::NONE, tokens::HOVER),
            Pickable::IGNORE,
        ))
        .id();
    let gear_glyph = commands
        .spawn((
            Text::new("\u{f013}"),
            crate::hud::icon_tf(kit.fonts, kit.m.text),
            TextColor(tokens::INK),
            Pickable::IGNORE,
        ))
        .id();
    commands.entity(gear_face).add_child(gear_glyph);
    let gear = crate::shellkit::controls::hit(
        commands,
        kit,
        gear_face,
        (
            Press::Settings(SettingsPress::OpenSettings),
            kit_header::HeaderTrigger::Gear,
            hint::HoverHint(Phrase::Settings.text(lang).to_string()),
        ),
    );
    crate::shellkit::prompt::below(commands, kit, gear, Door::Menu.into());
    let mut tools = vec![gear];
    if let Some(test) = crate::testversion::badge(commands, kit, lang) {
        tools.insert(0, test);
    }
    if cfg!(not(target_arch = "wasm32")) && state.lobby.offline() {
        let quit = super::front::door::header_icon_btn(
            commands,
            kit,
            '\u{f011}',
            false,
            Phrase::ShellQuit.text(lang),
            (
                Press::Header(HeaderPress::Quit),
                crate::shellkit::focus::Stop::new(brand_table(state), "quit"),
                OfflineQuit,
            ),
        );
        tools.push(quit);
    }
    if crate::settingsui::builds().desktop && matches!(state.lobby.screen(), Screen::Build) {
        tools.insert(0, super::card_fill::mark(commands, kit));
    }
    if state.can_use_contacts() && state.chat_header == Some(true) {
        let chat = chat_tool(
            commands,
            kit,
            crate::hud::glyph::CHAT,
            None,
            crate::social::HeaderCount::Chat,
            Press::Header(HeaderPress::Chat),
        );
        commands
            .entity(chat)
            .insert(hint::HoverHint(Phrase::ShellChat.text(lang).to_string()));
        tools.push(chat);
        let friends = chat_tool(
            commands,
            kit,
            crate::hud::glyph::FRIENDS,
            None,
            crate::social::HeaderCount::Friends,
            Press::Header(HeaderPress::Friends),
        );
        commands.entity(friends).insert(hint::HoverHint(
            Phrase::HeaderContacts.text(lang).to_string(),
        ));
        tools.push(friends);
    }
    tools
}

/// A social tool button in the header: its glyph, and for `HeaderCount::Chat`
/// a notification-bell-style badge dot (`1`..`99+`), or for `Friends` the
/// online count beside the icon.
fn chat_tool(
    commands: &mut Commands,
    kit: crate::shellkit::controls::Kit,
    glyph: char,
    word: Option<&str>,
    count: crate::social::HeaderCount,
    action: Press,
) -> Entity {
    let is_chat_badge = count == crate::social::HeaderCount::Chat;
    let face = commands
        .spawn((
            crate::shellkit::role::Role::Button,
            Node {
                min_height: kit.m.px(32.0),
                padding: UiRect::axes(kit.m.px(8.0), kit.m.px(4.0)),
                flex_direction: FlexDirection::Row,
                align_items: AlignItems::Center,
                column_gap: kit.m.px(6.0),
                border_radius: BorderRadius::all(px_fixed(tokens::RADIUS_PILL)),
                ..default()
            },
            BackgroundColor(Color::NONE),
            UiTransform::default(),
            crate::ambience::Feel::rising_to(Color::NONE, tokens::HOVER),
            Pickable::IGNORE,
        ))
        .id();
    let glyph = commands
        .spawn((
            Text::new(glyph.to_string()),
            crate::hud::icon_tf(kit.fonts, kit.m.text),
            TextColor(tokens::INK),
            Pickable::IGNORE,
        ))
        .id();
    // The glyph stands in a box of its own, which the chat's badge hangs
    // from (`badge`).
    let icon = commands
        .spawn((
            Node {
                position_type: PositionType::Relative,
                ..default()
            },
            Pickable::IGNORE,
        ))
        .add_child(glyph)
        .id();
    commands.entity(face).add_child(icon);
    if let Some(word) = word {
        let label = commands
            .spawn((
                Text::new(word.to_string()),
                crate::hud::tf(kit.fonts, kit.m.text),
                TextColor(tokens::INK),
                Pickable::IGNORE,
            ))
            .id();
        commands.entity(face).add_child(label);
    }
    let initial = crate::social::header_count(count);
    if is_chat_badge {
        badge(commands, kit, icon, count, initial);
    } else {
        let n = commands
            .spawn((
                count,
                Node {
                    display: crate::social::HeaderCount::display(&initial),
                    ..default()
                },
                Text::new(initial),
                crate::hud::tf_bold(kit.fonts, kit.m.small),
                TextColor(tokens::MUTED),
                Pickable::IGNORE,
            ))
            .id();
        commands.entity(face).add_child(n);
    }
    crate::shellkit::controls::hit(commands, kit, face, action)
}

/// The chat's count: a bell's badge on the icon's shoulder, standing out of
/// the row. In the row with no gap and a negative margin it lay over the
/// word's last letter ("Cha①", 29.10.2026).
pub(super) fn badge(
    commands: &mut Commands,
    kit: crate::shellkit::controls::Kit,
    icon: Entity,
    count: impl Bundle,
    initial: String,
) {
    let badge = commands
        .spawn((
            crate::shellkit::role::Role::Count,
            Node {
                position_type: PositionType::Absolute,
                top: px_fixed(-9.0),
                left: Val::Percent(66.0),
                min_width: px_fixed(18.0),
                min_height: px_fixed(18.0),
                padding: UiRect::axes(px_fixed(5.0), px_fixed(0.0)),
                border: UiRect::all(px_fixed(1.0)),
                align_items: AlignItems::Center,
                justify_content: JustifyContent::Center,
                border_radius: BorderRadius::all(px_fixed(tokens::RADIUS_PILL)),
                ..default()
            },
            BackgroundColor(tokens::GOLD),
            BorderColor::all(tokens::OPAQUE.with_alpha(0.92)),
            UiTransform::default(),
            BoxShadow(vec![ShadowStyle {
                color: Color::srgba(0.0, 0.0, 0.0, 0.42),
                x_offset: px_fixed(0.0),
                y_offset: px_fixed(1.5),
                spread_radius: px_fixed(0.0),
                blur_radius: px_fixed(4.0),
            }]),
            if initial.is_empty() {
                Visibility::Hidden
            } else {
                Visibility::Inherited
            },
            Pickable::IGNORE,
        ))
        .id();
    let n = commands
        .spawn((
            count,
            Text::new(initial),
            crate::hud::tf_bold(kit.fonts, kit.m.small),
            TextColor(tokens::OPAQUE),
            Pickable::IGNORE,
        ))
        .id();
    commands.entity(badge).add_child(n);
    commands.entity(icon).add_child(badge);
}

/// What the way back is called: a chair kept for the next game is taken by
/// playing again.
pub(super) fn return_words(state: &LobbyState) -> Phrase {
    if strips::plays_again(&state.lobby) {
        Phrase::PlayAgain
    } else {
        Phrase::ShellReturn
    }
}

/// The strips under the header: seated (not on a Phone, where the header's
/// Return pill stands for it), update required, reconnecting.
fn strips(
    commands: &mut Commands,
    root: Entity,
    state: &LobbyState,
    kit: Kit,
    seated: Option<Strip>,
) {
    let lang = state.lobby.lang();
    let phone = kit.m.frame == ShellFrame::Phone;
    if let Some(strip) = seated.filter(|_| !phone) {
        let back = controls::button_compact(
            commands,
            kit,
            Some('\u{f053}'),
            return_words(state).text(lang),
            Weight::Gold,
            Live::Yes,
            Press::Header(HeaderPress::Return),
        );
        let mut actions = vec![back];
        if strip.can_leave() {
            actions.push(controls::button_compact(
                commands,
                kit,
                Some(crate::hud::glyph::CLOSE),
                Phrase::ShellLeave.text(lang),
                Weight::Danger,
                Live::Yes,
                Press::Header(HeaderPress::Leave),
            ));
        }
        let bar = kit_header::strip(commands, kit, &strip.sentence(lang), &actions);
        commands.entity(root).add_child(bar);
    }
    super::drafting::strip(commands, root, state, kit);
    let page = state.updating == Updating::Page;
    let newer = state.version_behind().map(|b| b.strip(state.updating));
    // A page that is older than its gateway plays on, and is offered the new
    // one between games.
    if let Some(words) = newer
        .or(page.then(|| state.updating.strip()))
        .filter(|_| matches!(state.lobby.screen(), Screen::Table))
    {
        let reload = page.then(|| {
            controls::button_compact(
                commands,
                kit,
                None,
                Phrase::PageReload.text(lang),
                Weight::Gold,
                Live::Yes,
                Press::Header(HeaderPress::LoadPage),
            )
        });
        let bar = kit_header::strip(commands, kit, words.text(lang), reload.as_slice());
        commands.entity(root).add_child(bar);
    }
}

pub(super) mod activity;

/// What the player's own menu offers.
fn account_items(state: &LobbyState, lang: Lang) -> Vec<MenuItem<'static, Press>> {
    let mut items = Vec::new();
    if state.central_ready() {
        items.push(MenuItem {
            glyph: None,
            text: Phrase::RankedPlayerProfile.text(lang),
            keys: None,
            destructive: false,
            action: Press::Header(HeaderPress::PlayerProfile),
        });
    }
    if state.tower_live() {
        items.push(MenuItem {
            glyph: None,
            text: Phrase::EchoesCollection.text(lang),
            keys: None,
            destructive: false,
            action: Press::Header(HeaderPress::TowerBadges),
        });
    }
    if state.settings_offered(baylee_client_core::settings_map::Section::Account) {
        items.push(MenuItem {
            glyph: None,
            text: Phrase::ShellYourAccount.text(lang),
            keys: None,
            destructive: false,
            action: Press::Header(HeaderPress::YourAccount),
        });
    }
    if super::lan::offered(state) {
        items.push(MenuItem {
            glyph: None,
            text: Phrase::LanTitle.text(lang),
            keys: None,
            destructive: false,
            action: Press::Lan(super::lan::Act::Show),
        });
    }
    items.extend([
        MenuItem {
            glyph: None,
            text: Phrase::ShellKeyOverlay.text(lang),
            keys: Some("?"),
            destructive: false,
            action: Press::Header(HeaderPress::Shortcuts),
        },
        MenuItem {
            glyph: None,
            text: Phrase::ShellReportProblem.text(lang),
            keys: Some("F8"),
            destructive: false,
            action: Press::Header(HeaderPress::Report),
        },
        MenuItem {
            glyph: None,
            text: Phrase::FrontAbout.text(lang),
            keys: None,
            destructive: false,
            action: Press::Front(FrontPress::About(true)),
        },
    ]);
    // The beam has no place for it; the gateway's half of the menu already
    // has the way to another gateway there, and the beam a way out.
    if state.covered && super::front::donate::available(state) {
        items.push(MenuItem {
            glyph: None,
            text: Phrase::DonateNav.text(lang),
            keys: None,
            destructive: false,
            action: Press::Front(FrontPress::Donate),
        });
    }
    if state.central_ready() && !state.central_without_gateway() && !state.covered {
        items.push(MenuItem {
            glyph: None,
            text: Phrase::ShellSwitchGateway.text(lang),
            keys: None,
            destructive: false,
            action: Press::Header(HeaderPress::SwitchGateway),
        });
    }
    if state.central_ready() || state.can_play_online() {
        items.push(MenuItem {
            glyph: None,
            text: Phrase::ShellSignOut.text(lang),
            keys: None,
            destructive: true,
            action: Press::Header(HeaderPress::SignOut),
        });
    }
    if cfg!(not(target_arch = "wasm32")) && !state.covered {
        items.push(MenuItem {
            glyph: None,
            text: Phrase::ShellQuit.text(lang),
            keys: None,
            destructive: true,
            action: Press::Header(HeaderPress::Quit),
        });
    }
    items
}

/// An open header popover, centered under its trigger button with a
/// speech-bubble pointer (`Sprechblasen-Nippel`) and full-screen click-catcher.
#[allow(clippy::too_many_lines)]
pub(super) fn popover(
    commands: &mut Commands,
    state: &LobbyState,
    kit: Kit,
    menu: HeaderMenu,
    interactive: bool,
) -> Entity {
    let lang = state.lobby.lang();
    let trigger = match menu {
        HeaderMenu::Gateway => kit_header::HeaderTrigger::Gateway,
        HeaderMenu::Language => kit_header::HeaderTrigger::Language,
        HeaderMenu::Bell => kit_header::HeaderTrigger::Bell,
        HeaderMenu::Account => kit_header::HeaderTrigger::Account,
        HeaderMenu::CardFill => kit_header::HeaderTrigger::CardFill,
    };
    let surface = match menu {
        // Offline there is no account to sign out of and no gateway to
        // describe: the pill's menu is the way back to the gateways.
        HeaderMenu::Gateway if state.lobby.offline() => surfaces::menu(
            commands,
            kit,
            [MenuItem {
                glyph: None,
                text: Phrase::ShellSwitchGateway.text(lang),
                keys: None,
                destructive: false,
                action: if state.central_ready() {
                    Press::Header(HeaderPress::SwitchGateway)
                } else {
                    Press::Header(HeaderPress::SignOut)
                },
            }],
        ),
        HeaderMenu::Gateway if state.central_without_gateway() => surfaces::menu(
            commands,
            kit,
            [MenuItem {
                glyph: None,
                text: Phrase::ChooseGateway.text(lang),
                keys: None,
                destructive: false,
                action: Press::Header(HeaderPress::Nav(0)),
            }],
        ),
        HeaderMenu::Gateway => activity::popover(commands, state, kit),
        HeaderMenu::Language => super::languages::header(commands, state, kit),
        HeaderMenu::CardFill => {
            let body = super::card_fill::popover(commands, lang, kit, interactive);
            let card = commands
                .spawn((
                    crate::shellkit::role::Role::Opaque,
                    Node {
                        width: kit.m.px(if interactive { 468.0 } else { 404.0 }),
                        max_width: percent(100),
                        flex_direction: FlexDirection::Column,
                        padding: UiRect::all(kit.m.px(14.0)),
                        border: UiRect::all(px_fixed(1.0)),
                        border_radius: BorderRadius::all(px_fixed(tokens::RADIUS_PANEL)),
                        ..default()
                    },
                    BackgroundColor(Color::NONE),
                    crate::shellkit::glass::ground(crate::shellkit::glass::Density::Solid),
                    crate::shellkit::glass::rim(),
                    surfaces::popover_shadow(),
                    GlobalZIndex(tokens::z::POPOVER),
                    Press::Shared(SharedPress::PickerNothing),
                ))
                .id();
            commands.entity(card).add_child(body);
            card
        }
        HeaderMenu::Bell => bell::popover(commands, state, kit),
        HeaderMenu::Account => surfaces::menu(commands, kit, account_items(state, lang)),
    };
    // On the beam one menu holds both: where the player is, and who.
    let surface = if state.covered && menu == HeaderMenu::Gateway {
        let own = surfaces::menu(commands, kit, account_items(state, lang));
        commands
            .spawn((
                Node {
                    flex_direction: FlexDirection::Column,
                    align_items: AlignItems::Stretch,
                    row_gap: kit.m.px(6.0),
                    ..default()
                },
                Pickable::IGNORE,
            ))
            .add_children(&[surface, own])
            .id()
    } else {
        surface
    };
    let root = commands
        .spawn((
            Node {
                position_type: PositionType::Absolute,
                left: px_fixed(0.0),
                right: px_fixed(0.0),
                top: px_fixed(0.0),
                bottom: px_fixed(0.0),
                ..default()
            },
            Pickable::IGNORE,
        ))
        .id();
    if interactive {
        let veil = commands
            .spawn((
                Node {
                    position_type: PositionType::Absolute,
                    left: px_fixed(-4000.0),
                    right: px_fixed(-4000.0),
                    top: px_fixed(-4000.0),
                    bottom: px_fixed(-4000.0),
                    ..default()
                },
                BackgroundColor(Color::NONE),
                GlobalZIndex(tokens::z::POPOVER - 2),
                Press::Header(HeaderPress::CloseMenu),
            ))
            .id();
        commands.entity(root).add_child(veil);
    } else {
        commands
            .entity(surface)
            .insert_recursive::<Children>(Pickable::IGNORE);
    }
    let nipple = spawn_popover_nipple(commands);
    commands.entity(surface).insert_children(0, &[nipple]);
    let holder = commands
        .spawn((
            HeaderPopover { trigger, nipple },
            Node {
                position_type: PositionType::Absolute,
                top: px_fixed(kit.m.header + 8.0),
                right: px_fixed(kit.m.body),
                max_width: percent(100),
                ..default()
            },
            UiTransform::default(),
            Visibility::Hidden,
            GlobalZIndex(tokens::z::POPOVER),
            Pickable::IGNORE,
        ))
        .id();
    commands.entity(holder).add_child(surface);
    commands.entity(root).add_child(holder);
    root
}

mod placement;
pub(super) use placement::place_header_popovers;

/// The kit's measures for the lobby's window, at the device's text step and
/// input class.
pub(super) fn kit_metrics(
    width: f32,
    height: f32,
    step: crate::shellkit::TextSize,
    input: crate::shellkit::InputClass,
) -> ShellMetrics {
    ShellMetrics::of(
        crate::shellkit::Viewport {
            width,
            height,
            platform: crate::shellkit::Platform::current(),
            input,
        },
        step,
    )
}

mod actions;
mod bell;
pub(crate) use bell::Notice;

impl LobbyState {
    /// The chosen gateway's own name, as `GET /info` gave it.
    pub(super) fn gateway_name(&self) -> Option<String> {
        match self.probes.get(&self.gateway) {
            Some(Probe::Known(info)) => info.name.clone().filter(|n| !n.trim().is_empty()),
            _ => None,
        }
    }

    /// The gateway in words, for Settings › Network & Gateway: its name
    /// (or address), the address, its version with the verdict.
    pub(crate) fn gateway_facts(&self, lang: Lang) -> String {
        let words = super::gateway::words_of(
            &crate::shellkit::look::TAVERN,
            &self.gateway,
            self.probes.get(&self.gateway),
            lang,
        );
        let verdict = match self.probes.get(&self.gateway) {
            None => Phrase::SettingsConnectionUnchecked.text(lang).to_string(),
            Some(Probe::Asking) => Phrase::SettingsConnectionChecking.text(lang).to_string(),
            Some(_) => words.warning.map_or_else(
                || Phrase::FrontCompatible.text(lang).to_string(),
                |w| w.explain(lang),
            ),
        };
        let mut said = words.title.clone();
        if let Some(address) = &words.address {
            said.push_str(" \u{b7} ");
            said.push_str(address);
        }
        let _ = write!(
            said,
            " \u{b7} {} \u{b7} {verdict} \u{b7} {} {}",
            words.version_in_full,
            Phrase::ShellThisClient.text(lang),
            baylee_build::short()
        );
        said
    }

    /// The connection's state as text, to copy into a report (Settings ›
    /// Network & Gateway's diagnostics): the gateway, its reach, the feed,
    /// the session's kind. No token, no account id.
    pub(crate) fn diagnostics(&self) -> String {
        let reach = match self.probes.get(&self.gateway) {
            Some(Probe::Known(info)) => format!("answering, {}", info.version),
            Some(Probe::Older) => "answering, older than /info".to_string(),
            Some(Probe::Silent) => "not answering".to_string(),
            Some(Probe::Asking) => "checking".to_string(),
            None => "not checked".to_string(),
        };
        format!(
            "gateway {} ({reach}); feed {}; session {}; client {}",
            if self.gateway.is_empty() {
                "none"
            } else {
                &self.gateway
            },
            if self.feed_down {
                "down"
            } else if self.can_play_online() {
                "up"
            } else {
                "not connected"
            },
            if self.lobby.offline() {
                "offline"
            } else if self.lobby.guest() {
                "guest"
            } else if self.lobby.token().is_some() {
                "gateway account"
            } else if self.central_ready() {
                "Central account"
            } else {
                "none"
            },
            baylee_build::short()
        )
    }

    /// Whether the house decks' page stands over the hub.
    pub(super) fn library_open(&self) -> bool {
        // A deck's history: the house list is the Decks screen's data (WP3),
        // not a screen of its own.
        matches!(
            self.lobby.library().page,
            Some(client_core::lobby::library::Page::History(_))
        )
    }

    /// Which side is behind while the chosen gateway refuses this client's
    /// games: the gateway was upgraded under a running client (§2.5), or this
    /// client was updated before the gateway was.
    pub(super) fn version_behind(&self) -> Option<client_core::lobby::gateway_info::Behind> {
        self.lobby.token()?;
        self.probes
            .get(&self.gateway)?
            .warning(baylee_protocol::PROTOCOL_VERSION, baylee_view::VIEW_VERSION)?
            .behind()
    }
}

/// Give the websocket and the initial HTTP listing first chance at the
/// totals. A lost socket gets the same short grace while it reconnects.
const STATS_GRACE: f32 = 2.0;
/// Stand-alone reads only when neither transport is delivering totals.
/// Space retries by the HTTP deadline so a stalled read cannot pile up.
const STATS_EVERY: f32 = http::PROBE_TIMEOUT.as_secs_f32();
/// How often a signed-in client asks its gateway's `/info` again, to notice
/// an upgrade under it.
const INFO_EVERY: f32 = 300.0;

/// What [`follow_the_account`] has asked, and when it asks next.
#[derive(Default)]
pub(super) struct Asked {
    me_for: Option<(u64, u64)>,
    stats_in: f32,
    last_stats: Option<u64>,
    info_in: f32,
}

impl Asked {
    fn stats_due(&mut self, elapsed: f32, live: bool, generation: Option<u64>) -> bool {
        let fresh = generation.is_some() && self.last_stats != generation;
        self.last_stats = generation;
        if live && generation.is_some() {
            self.stats_in = STATS_GRACE;
            return false;
        }
        if fresh {
            self.stats_in = STATS_EVERY;
            return false;
        }
        self.stats_in -= elapsed;
        if self.stats_in > 0. {
            return false;
        }
        self.stats_in = STATS_EVERY;
        true
    }
}

#[test]
fn gateway_stats_fallback_defers_to_both_live_and_requested_listings() {
    let mut asked = Asked {
        stats_in: STATS_GRACE,
        ..Default::default()
    };
    assert!(!asked.stats_due(1., false, None));
    assert!(asked.stats_due(1., false, None));
    assert!(!asked.stats_due(STATS_EVERY - 1., false, None));
    // A page from the waiting-room HTTP poll also carries fresh totals.
    assert!(!asked.stats_due(2., false, Some(1)));
    assert!(!asked.stats_due(STATS_EVERY - 1., false, Some(1)));
    assert!(asked.stats_due(1., false, Some(1)));
    // A healthy socket supersedes all standalone polling.
    assert!(!asked.stats_due(3600., true, Some(2)));
    assert!(!asked.stats_due(3600., true, Some(2)));
    assert!(asked.stats_due(STATS_GRACE, false, None));
}

/// Asks `GET /me` once a session, and only falls back to polling
/// `GET /lobby/stats` and `/info` while `/lobby/ws` (`feed.live()`) is not
/// connected (while connected, `/lobby/ws` pushes `stats` and `agents_available`
/// on every change).
pub(super) fn follow_the_account(
    time: Res<Time<Real>>,
    state: Res<LobbyState>,
    mailbox: Res<Mailbox>,
    feed: Option<Res<super::feed::Feed>>,
    mut asked: Local<Asked>,
) {
    let token = match state.lobby.token() {
        Some(token) if !state.lobby.offline() && !state.gateway.is_empty() => token,
        _ => {
            *asked = Asked::default();
            return;
        }
    };
    let session = (state.gateway_epoch, state.lobby.session_serial());
    if asked.me_for != Some(session) {
        // A new session: who it is, at once; `/lobby/ws` pushes the counts on
        // connect, so the fallback timers wait unless the feed is down.
        if state.lobby.me().is_none() {
            http::ask_aside(
                &state.gateway,
                "/me",
                token,
                state.gateway_epoch,
                &mailbox,
                Reply::Me,
            );
        }
        // What tables it opens is in `/info`; a gateway chosen from the list
        // has said it, one a saved session leads to has not.
        if !matches!(state.probes.get(&state.gateway), Some(Probe::Known(_))) {
            http::probe_gateway(state.gateway.clone(), &mailbox);
        }
        *asked = Asked {
            me_for: Some(session),
            stats_in: STATS_GRACE,
            last_stats: None,
            info_in: INFO_EVERY,
        };
    }
    if !matches!(state.lobby.screen(), Screen::Table | Screen::Build) || state.terms.up() {
        return;
    }
    let live = feed
        .as_ref()
        .is_some_and(|f| f.epoch == state.gateway_epoch && f.live());
    let generation = state.lobby.stats_generation();
    let observed = state.lobby.stats().map(|_| generation);
    if asked.stats_due(time.delta_secs(), live, observed) {
        http::ask_aside(
            &state.gateway,
            "/lobby/stats",
            token,
            state.gateway_epoch,
            &mailbox,
            move |stats| Reply::Stats(generation, stats),
        );
    }
    if live {
        asked.info_in = INFO_EVERY;
        return;
    }
    asked.info_in -= time.delta_secs();
    if asked.info_in <= 0.0 {
        asked.info_in = INFO_EVERY;
        http::probe_gateway(state.gateway.clone(), &mailbox);
    }
}

/// What a bearer's renewal answered, on the frames `poll` stands still: `poll` is
/// the lobby's, and a table holds a session too. Left in the mailbox, the answer
/// is never read and no further renewal is asked for, so the bearer runs out
/// under a game.
fn bearer_news_at_a_table(mut state: ResMut<LobbyState>, mailbox: Res<Mailbox>) {
    let news: Vec<Reply> = {
        let Ok(mut messages) = mailbox.0.lock() else {
            return;
        };
        messages
            .extract_if(.., |reply| {
                matches!(reply, Reply::Remote(_, inner) if matches!(
                    **inner,
                    Reply::BearerLost | Reply::Event(LobbyEvent::BearerRenewed { .. })
                ))
            })
            .collect()
    };
    for reply in news {
        let Reply::Remote(epoch, reply) = reply else {
            continue;
        };
        if epoch != state.gateway_epoch {
            continue;
        }
        match *reply {
            Reply::Event(event) => {
                state.lobby.apply(event);
            }
            Reply::BearerLost => {
                super::central::refresh_gateway(&state, &mailbox);
                #[cfg(target_arch = "wasm32")]
                super::websign::resume(&state, &mailbox, super::websign::Why::Lost);
            }
            _ => {}
        }
    }
}

/// Keeps a Central session's bearer alive, at a table as much as in the lobby,
/// and keeps the cell a replay reads it from current. The clock is written past
/// change detection: a bearer counting down changes nothing a screen draws. It
/// is the real clock: the game's takes at most a quarter of a second from a
/// frame, and a client that stalled would count a lapsed bearer as alive.
pub(super) fn keep_the_bearer(
    time: Res<Time<Real>>,
    mut state: ResMut<LobbyState>,
    mailbox: Res<Mailbox>,
    mut refresh_in: Local<f32>,
) {
    let due = state
        .bypass_change_detection()
        .lobby
        .bearer_due(time.delta_secs());
    state.bearer.set(state.lobby.token().unwrap_or_default());
    if due && let Some(token) = state.lobby.token() {
        http::renew_bearer(&state.gateway, token, state.gateway_epoch, &mailbox);
    }
    // A gateway token lasts about an hour: a later one well before that, so a
    // session outlives it while the client runs.
    *refresh_in -= time.delta_secs();
    if *refresh_in <= 0.0 {
        *refresh_in = REFRESH_EVERY;
        if state.central_ready() && state.lobby.token().is_some() {
            super::central::refresh_gateway(&state, &mailbox);
        }
        #[cfg(target_arch = "wasm32")]
        if state.lobby.central_bound() && state.lobby.token().is_some() {
            super::websign::resume(&state, &mailbox, super::websign::Why::Refresh);
        }
    }
}

/// How often a Central session asks for a later gateway token, in seconds.
const REFRESH_EVERY: f32 = 600.0;

/// Renews the bearer at once when the table refuses this seat's ticket
/// (`401`, `DuelHost::ticket_refusals`). A gateway that restarted under a
/// game holds the game and its chairs again, but not the sessions, and a
/// chair bound to a Central session opens only once its session is back
/// (`docs/proposals/games-survive-restarts.md`): the renewal finds the
/// session gone and signs in again with a later gateway token
/// (`central::refresh_gateway`), so the seat's next dial is let in, rather
/// than one at the renewal's own time, a minute or two on. A refusal that
/// is the chair's own (taken back on another device) costs a renewal per
/// dial, which the reconnect schedule spaces. A local or guest session is in
/// the gateway's database and comes back by itself; its chair is bound to no
/// session, so nothing is renewed for it.
pub(super) fn renew_when_a_seat_is_refused(
    host: Option<Res<crate::InstalledHost>>,
    mut state: ResMut<LobbyState>,
    mut seen: Local<u32>,
) {
    let refused = host.map_or(0, |host| host.0.ticket_refusals());
    if refused > *seen && state.lobby.token().is_some() && state.lobby.central_bound() {
        state.bypass_change_detection().lobby.renew_the_bearer_now();
    }
    *seen = refused;
}

/// What there is to say about another version: ready, waiting to be fetched
/// by hand, failed, or just installed. A download under way is no news.
pub(super) fn version_news(
    update: Option<&crate::update::UpdateNotice>,
) -> Option<&crate::update::Shown> {
    use crate::update::Shown;
    use client_core::settings_map::Section;
    update
        .and_then(|notice| notice.shown.as_ref())
        .filter(|shown| !matches!(shown, Shown::Fetching { .. }))
        // On a phone the lobby's card is the one place for it.
        .filter(|_| Section::Updates.offered(crate::settingsui::builds()))
}

/// The bell's line about it.
fn tell_the_update(state: &mut ResMut<LobbyState>, update: Option<&crate::update::UpdateNotice>) {
    let lang = state.lobby.lang();
    let line = version_news(update).and(update).and_then(|notice| {
        notice.headline(lang).map(|text| Notice {
            glyph: crate::hud::glyph::DOWNLOAD,
            text,
            detail: None,
            about: client_core::notices::About::Update,
            at: None,
            sender: None,
        })
    });
    if state.update_notice != line {
        state.update_notice = line;
    }
}

/// Rings the bell for what changed at the player's waiting table between
/// two listings.
pub(super) fn ring_the_bell(
    mut state: ResMut<LobbyState>,
    update: Option<Res<crate::update::UpdateNotice>>,
    mut was: Local<Option<client_core::lobby::GameSummary>>,
) {
    tell_the_update(&mut state, update.as_deref());
    if !state.is_changed() {
        return;
    }
    let now = strips::my_waiting_table(&state.lobby).cloned();
    let news = match (was.as_ref(), now.as_ref()) {
        (Some(before), Some(after)) => strips::table_news(before, after),
        _ => Vec::new(),
    };
    *was = now;
    let at = i64::try_from(super::parts::now_secs()).unwrap_or(0);
    for item in news {
        state.bell.ring(item, at);
    }
}

type HeaderSocial<'w> = (
    Option<ResMut<'w, crate::social::ChatUi>>,
    Option<ResMut<'w, crate::social::SocialHost>>,
);

/// Carries out what header presses asked of systems they cannot reach: the
/// `?` overlay (through the shell keymap's own message) and the report form.
pub(super) fn carry_out(
    mut state: ResMut<LobbyState>,
    mut fired: MessageWriter<crate::shellkit::keys::ShellFired>,
    mut exit: MessageWriter<bevy::app::AppExit>,
    desk: Option<ResMut<crate::report::ReportDesk>>,
    social: HeaderSocial,
    mut profile: Option<ResMut<super::ranked_profile::Page>>,
) {
    if state.shell_asks.is_empty() {
        return;
    }
    let mut desk = desk;
    let (mut chat, mut host) = social;
    let asks = std::mem::take(&mut state.bypass_change_detection().shell_asks);
    for ask in asks {
        match ask {
            ShellAsk::PlayerProfile => {
                if let Some(page) = profile.as_deref_mut() {
                    super::ranked_profile::open_own(page, &mut state);
                }
            }
            ShellAsk::Shortcuts => {
                fired.write(crate::shellkit::keys::ShellFired(
                    baylee_client_core::shellkeys::ShellAction::Overlay,
                ));
            }
            ShellAsk::Report => {
                if let Some(desk) = desk.as_mut() {
                    desk.asked = true;
                }
            }
            ShellAsk::Quit => {
                exit.write(bevy::app::AppExit::Success);
            }
            ShellAsk::Chat | ShellAsk::Friends | ShellAsk::ChatPrivacy => {
                if state.can_use_contacts()
                    && let (Some(ui), Some(host)) = (chat.as_deref_mut(), host.as_deref_mut())
                {
                    if host.active() {
                        crate::social::header_ask(host, ui, ask);
                    } else if state.central_ready() {
                        match ask {
                            ShellAsk::Friends => ui.drawer = !ui.drawer,
                            ShellAsk::Chat => {
                                if ui.open && !ui.minimised {
                                    ui.open = false;
                                    ui.typing = false;
                                } else {
                                    ui.open = true;
                                    ui.minimised = false;
                                    ui.typing = true;
                                    ui.field = crate::social::Field::Composer;
                                }
                            }
                            _ => {}
                        }
                    } else {
                        ui.vault_open = true;
                    }
                }
            }
        }
    }
}

/// The header's systems: its side questions, the bell, what its
/// presses ask of others, and the feed's reconnecting flag.
pub(super) fn install(app: &mut App) {
    crate::notices::install(app);
    app.init_resource::<PopoverMotion>()
        .configure_sets(
            Update,
            (
                crate::notices::LaneSystems::Hears.before(super::shell::ui),
                crate::notices::LaneSystems::Shows
                    .after(ring_the_bell)
                    .after(super::shell::ui),
            ),
        )
        .init_resource::<super::front::faces::StatusBannerMemory>()
        // In every phase: a game is where a session sits longest.
        .add_systems(
            Update,
            (
                bearer_news_at_a_table.run_if(not(in_state(DuelPhase::Closed))),
                keep_the_bearer,
                renew_when_a_seat_is_refused.run_if(not(in_state(DuelPhase::Closed))),
            )
                .chain(),
        )
        .add_systems(
            Update,
            (
                (
                    follow_the_account.after(super::systems::poll),
                    activity::refresh.after(super::shell::ui),
                    bell::refresh.after(super::shell::ui).after(ring_the_bell),
                    ring_the_bell,
                    super::front::faces::animate_status_banners,
                    super::feed::follow_the_feed.after(super::feed::feed),
                )
                    .run_if(in_state(super::destination::LobbyShown)),
                // Over a table too: the settings' Report a problem and Chat
                // privacy rows ask through it (`table_settings`); the header's
                // other asks have no control drawn there.
                carry_out.run_if(super::table_settings::lobby_or_over_table),
            ),
        )
        .add_systems(
            PostUpdate,
            (
                discard_detached,
                place_header_popovers.before(bevy::ui::UiSystems::PostLayout),
            )
                .after(bevy::ui::UiSystems::Layout)
                .run_if(in_state(super::destination::LobbyShown)),
        );
}
