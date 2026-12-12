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
use client_core::lobby::strips::{self, Strip};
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
    /// A toast's cross: the toast it stands on.
    DismissToast(ToastId),
    /// The seated strip's Return, and the Phone header's Return pill.
    Return,
    /// The seated strip's Leave (waiting tables only).
    Leave,
    /// The reconnecting strip's Retry now.
    RetryNow,
    /// The account menu: the `?` overlay.
    Shortcuts,
    /// The account menu: the report form.
    Report,
    /// Switch gateway while staying signed into Central.
    SwitchGateway,
    /// The account menu: sign out.
    SignOut,
    /// The friends button: the friends drawer.
    Friends,
    /// Settings → Privacy's Chat & privacy row: the chat's privacy sheet.
    ChatPrivacy,
    /// The account menu: open permanent Tower badges / collection.
    TowerBadges,
    #[cfg(not(target_arch = "wasm32"))]
    PlayerProfile,
    /// Copy the signed-in player's public handle, including its discriminator.
    CopyHandle,
    /// The account menu: quit / close the client.
    Quit,
}

/// Something a header press asks of a system the press handler cannot
/// reach (the kit's overlay, the report form).
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(crate) enum ShellAsk {
    #[cfg(not(target_arch = "wasm32"))]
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
    /// Dismiss a toast in `Toasts`.
    DismissToast(ToastId),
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
    /// Replays (desktop only).
    Replays,
}

/// Activities are entered from the lobby's tiles, never from a separate tab.
pub(super) const NAV: &[NavTab] = if super::replays::SHOWN {
    &[NavTab::Play, NavTab::Decks, NavTab::Replays]
} else {
    &[NavTab::Play, NavTab::Decks]
};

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
fn active(state: &LobbyState) -> Option<usize> {
    if state.settings.is_open() {
        return None;
    }
    let tab = match state.lobby.screen() {
        Screen::Table => match state.hub {
            #[cfg(not(target_arch = "wasm32"))]
            Hub::Ranked => NavTab::Play,
            Hub::Decks => NavTab::Decks,
            Hub::Replays => NavTab::Replays,
            Hub::Play | Hub::Tables | Hub::Gateways | Hub::Challenges => NavTab::Play,
        },
        Screen::SignIn { .. } if state.central_ready() => match state.hub {
            #[cfg(not(target_arch = "wasm32"))]
            Hub::Ranked => NavTab::Play,
            Hub::Decks => NavTab::Decks,
            Hub::Replays => NavTab::Replays,
            Hub::Play | Hub::Tables | Hub::Gateways | Hub::Challenges => NavTab::Play,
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
    #[cfg(not(target_arch = "wasm32"))]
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
fn copyable_handle(state: &LobbyState) -> Option<&str> {
    #[cfg(not(target_arch = "wasm32"))]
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
        } else {
            bar(commands, root, state, kit, seated.is_some());
        }
    }
    let builder = matches!(state.lobby.screen(), Screen::Build);
    strips(commands, root, state, kit, seated);
    // The builder wears a header of its own (`buildui::header`) with the
    // same tools, bell and account, and their popovers are these.
    if let Some(menu) = state
        .header_menu
        .filter(|menu| *menu != HeaderMenu::CardFill && (wears_header(state) || builder))
    {
        let popover = popover(commands, state, kit, menu, true);
        commands.entity(root).add_child(popover);
    }
}

/// Active `TabOrder` table name for the header's top-left `BrandMark` focus stop.
fn brand_table(state: &LobbyState) -> &'static str {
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
        #[cfg(not(target_arch = "wasm32"))]
        Hub::Ranked => super::ranked::ORDER.name,
        Hub::Challenges if state.echoes.opened => super::echoes::keys::ORDER.name,
        Hub::Challenges if state.can_enter_challenges() => super::orders::CHALLENGES.name,
        Hub::Decks => super::orders::DECKS.name,
        Hub::Play | Hub::Tables | Hub::Gateways | Hub::Challenges | Hub::Replays => {
            super::orders::PLAY.name
        }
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
    let gateway = Phrase::ChallengeConnection.text(lobby.lang());
    let counts = "";
    format!(
        "{}|{}|{}|{}|{}|{:?}|{}|{}|{}|{}|{}|{}|{:?}|{}|{}|{}|{}|{}|{}",
        lobby.offline(),
        state.central_without_gateway(),
        state.feed_down,
        gateway,
        counts,
        handle(state),
        seated(state).is_some(),
        state.bell.unread(),
        state.social_unread,
        state.can_enter_challenges(),
        state.can_use_contacts(),
        state.chat_header == Some(true),
        kit.m.frame,
        kit.m.scale,
        kit.m.text,
        kit.m.header,
        kit.m.hit,
        kit.german,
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
        let reach = if state.lobby.offline() || state.central_without_gateway() {
            Reach::Offline
        } else if state.feed_down {
            Reach::Down
        } else {
            Reach::Up
        };
        let gateway = Phrase::ChallengeConnection.text(lang);
        let counts = "";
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
            .map(|tab| match tab {
                NavTab::Play => Phrase::ShellPlay.text(lang),
                NavTab::Decks => Phrase::ShellDecks.text(lang),
                NavTab::Replays => {
                    baylee_client_core::replay::words::ReplayPhrase::NavReplays.text(lang)
                }
            })
            .collect::<Vec<_>>();
        let look = HeaderLook {
            brand: Phrase::AppName.text(lang),
            // The short form (§2.1); the full one is in the gateway popover.
            build: baylee_build::VERSION,
            nav: &nav_labels,
            active: active(state),
            reach,
            gateway,
            counts,
            unread: state.bell.unread() + state.social_unread,
            handle: handle.as_deref(),
            return_pill: seated.then(|| Phrase::ShellReturn.text(lang)),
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
        let memorial_hint = Phrase::MemorialInvitation.text(lang).to_string();
        let table = brand_table(state);
        // Clicking the top-left Baylee brand logo opens the Memorial album.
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
        commands
            .entity(bar)
            .insert((RetainedHeader(identity(state, kit)), LobbyScreen));
        commands.entity(root).add_child(bar);
    }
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
    let code = commands
        .spawn((
            Text::new(lang.code().to_ascii_uppercase()),
            crate::hud::tf_bold(kit.fonts, kit.m.small),
            TextColor(tokens::INK),
            TextLayout::no_wrap(),
            Pickable::IGNORE,
        ))
        .id();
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
    let mut tools = vec![gear];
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
fn badge(
    commands: &mut Commands,
    kit: crate::shellkit::controls::Kit,
    icon: Entity,
    count: crate::social::HeaderCount,
    initial: String,
) {
    let badge = commands
        .spawn((
            crate::shellkit::role::Role::Count,
            Node {
                position_type: PositionType::Absolute,
                top: px_fixed(-7.0),
                left: Val::Percent(70.0),
                min_width: px_fixed(16.0),
                min_height: px_fixed(16.0),
                padding: UiRect::axes(px_fixed(4.0), px_fixed(0.0)),
                align_items: AlignItems::Center,
                justify_content: JustifyContent::Center,
                border_radius: BorderRadius::all(px_fixed(tokens::RADIUS_PILL)),
                ..default()
            },
            BackgroundColor(tokens::GOLD),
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
            crate::hud::tf_bold(kit.fonts, kit.m.small * 0.85),
            TextColor(tokens::OPAQUE),
            Pickable::IGNORE,
        ))
        .id();
    commands.entity(badge).add_child(n);
    commands.entity(icon).add_child(badge);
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
            Phrase::ShellReturn.text(lang),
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
    if let Some(behind) = state
        .version_behind()
        .filter(|_| matches!(state.lobby.screen(), Screen::Table))
    {
        let bar = kit_header::strip(commands, kit, behind.strip().text(lang), &[]);
        commands.entity(root).add_child(bar);
    }
}

/// Builds the rich Gateway statistics & server info popover card.
#[allow(clippy::too_many_lines)] // one popover: status badge, 5-cell breakdown grid, address & version rows
fn gateway_popover(commands: &mut Commands, state: &LobbyState, kit: Kit) -> Entity {
    let lang = state.lobby.lang();
    let name = state
        .gateway_name()
        .unwrap_or_else(|| Phrase::ChallengeConnection.text(lang).to_string());
    let bd = strips::gateway_breakdown(state.lobby.stats(), &state.lobby);
    let card = commands
        .spawn((
            crate::shellkit::role::Role::Opaque,
            Node {
                width: kit.m.px(300.0),
                flex_direction: FlexDirection::Column,
                padding: UiRect::all(px_fixed(kit.m.pad)),
                row_gap: kit.m.px(10.0),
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
    let title = commands
        .spawn((
            Text::new(name),
            crate::hud::tf_bold(kit.fonts, kit.m.text),
            TextColor(tokens::INK),
            Pickable::IGNORE,
        ))
        .id();
    let addr = commands
        .spawn((
            Text::new(state.gateway.clone()),
            crate::hud::tf(kit.fonts, kit.m.small),
            TextColor(tokens::MUTED),
            Pickable::IGNORE,
        ))
        .id();
    let grid = commands
        .spawn((
            Node {
                width: Val::Percent(100.0),
                flex_wrap: FlexWrap::Wrap,
                column_gap: kit.m.px(8.0),
                row_gap: kit.m.px(8.0),
                ..default()
            },
            Pickable::IGNORE,
        ))
        .id();
    let items = [
        (
            Phrase::GatewayOnlinePlayers.text(lang),
            bd.online.to_string(),
            tokens::ACCENT,
        ),
        (
            Phrase::GatewayInLobby.text(lang),
            bd.in_lobby.to_string(),
            tokens::INK,
        ),
        (
            Phrase::GatewayInGames.text(lang),
            bd.playing.to_string(),
            tokens::GOLD,
        ),
        (
            Phrase::GatewayWaitingTables.text(lang),
            bd.tables_waiting.to_string(),
            tokens::INK,
        ),
        (
            Phrase::GatewayRunningGames.text(lang),
            bd.games_running.to_string(),
            tokens::INK,
        ),
    ];
    for (label_text, val_text, val_color) in items {
        let cell = commands
            .spawn((
                Node {
                    min_width: kit.m.px(82.0),
                    flex_grow: 1.0,
                    flex_direction: FlexDirection::Column,
                    padding: UiRect::axes(kit.m.px(8.0), kit.m.px(6.0)),
                    row_gap: kit.m.px(2.0),
                    border: UiRect::all(px_fixed(1.0)),
                    border_radius: BorderRadius::all(px_fixed(tokens::RADIUS_CONTROL)),
                    ..default()
                },
                BackgroundColor(tokens::CONTROL.with_alpha(0.75)),
                BorderColor::all(tokens::BORDER),
                surfaces::elevation_subcard(),
                Pickable::IGNORE,
            ))
            .id();
        let val = commands
            .spawn((
                Text::new(val_text),
                crate::hud::tf_bold(kit.fonts, kit.m.text),
                TextColor(val_color),
                Pickable::IGNORE,
            ))
            .id();
        let cap = commands
            .spawn((
                Text::new(label_text),
                crate::hud::tf(kit.fonts, kit.m.small * 0.9),
                TextColor(tokens::MUTED),
                Pickable::IGNORE,
            ))
            .id();
        commands.entity(cell).add_children(&[val, cap]);
        commands.entity(grid).add_child(cell);
    }
    let client_line = format!(
        "{} {}",
        Phrase::ShellThisClient.text(lang),
        baylee_build::short()
    );
    let client = commands
        .spawn((
            Text::new(client_line),
            crate::hud::tf(kit.fonts, kit.m.small),
            TextColor(tokens::MUTED),
            Pickable::IGNORE,
        ))
        .id();
    commands
        .entity(card)
        .add_children(&[title, addr, grid, client]);
    if state.central_ready() {
        let switch = controls::button_compact(
            commands,
            kit,
            Some('\u{f0ec}'),
            Phrase::ShellSwitchGateway.text(lang),
            Weight::Secondary,
            Live::Yes,
            Press::Header(HeaderPress::SwitchGateway),
        );
        commands.entity(card).add_child(switch);
    }
    card
}

/// Builds the language popover card for the Lobby header.
#[allow(clippy::too_many_lines)]
fn language_popover(commands: &mut Commands, state: &LobbyState, kit: Kit) -> Entity {
    let lang = state.lobby.lang();
    let card = commands
        .spawn((
            crate::shellkit::role::Role::Opaque,
            Node {
                min_width: kit.m.px(if Lang::ALL.len() > 6 { 400.0 } else { 196.0 }),
                flex_direction: FlexDirection::Column,
                row_gap: kit.m.px(4.0),
                padding: UiRect::all(kit.m.px(8.0)),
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
    let head = commands
        .spawn((
            Node {
                width: Val::Percent(100.0),
                padding: UiRect::axes(kit.m.px(8.0), kit.m.px(4.0)),
                column_gap: kit.m.px(6.0),
                align_items: AlignItems::Center,
                ..default()
            },
            Pickable::IGNORE,
        ))
        .id();
    let head_icon = commands
        .spawn((
            Text::new("\u{f0ac}"),
            crate::hud::icon_tf(kit.fonts, kit.m.small * 0.82),
            TextColor(tokens::ACCENT),
            Pickable::IGNORE,
        ))
        .id();
    let head_title = commands
        .spawn((
            Text::new(Phrase::Language.text(lang)),
            crate::hud::tf_bold(kit.fonts, kit.m.small * 0.88),
            TextColor(tokens::MUTED),
            Pickable::IGNORE,
        ))
        .id();
    commands.entity(head).add_children(&[head_icon, head_title]);
    commands.entity(card).add_child(head);
    let columns = if Lang::ALL.len() > 6 { 2 } else { 1 };
    for row in Lang::ALL.chunks(columns) {
        let line = commands
            .spawn((
                Node {
                    width: Val::Percent(100.0),
                    column_gap: kit.m.px(4.0),
                    ..default()
                },
                Pickable::IGNORE,
            ))
            .id();
        for &offered in row {
            let on = offered == lang;
            let row_bg = if on {
                tokens::SELECTED
            } else {
                Color::srgba(1.0, 1.0, 1.0, 0.02)
            };
            let row_border = if on {
                tokens::ACCENT.with_alpha(0.45)
            } else {
                Color::NONE
            };
            let face = commands
                .spawn((
                    crate::shellkit::role::Role::MenuItem,
                    Node {
                        width: Val::Percent(100.0),
                        min_height: px_fixed(kit.m.control * 0.82),
                        padding: UiRect::axes(kit.m.px(10.0), px_fixed(0.0)),
                        column_gap: kit.m.px(8.0),
                        align_items: AlignItems::Center,
                        justify_content: JustifyContent::FlexStart,
                        border: UiRect::all(px_fixed(1.0)),
                        border_radius: BorderRadius::all(px_fixed(tokens::RADIUS_CONTROL)),
                        ..default()
                    },
                    BackgroundColor(row_bg),
                    BorderColor::all(row_border),
                    crate::ambience::Feel::tinting_to(row_bg, tokens::HOVER),
                    crate::ambience::FeelBorder {
                        rest: row_border,
                        hot: tokens::ACCENT.with_alpha(0.60),
                        press: tokens::ACCENT,
                    },
                ))
                .id();
            let words = commands
                .spawn((
                    Text::new(offered.name()),
                    if on {
                        crate::hud::tf_bold(kit.fonts, kit.m.small)
                    } else {
                        crate::hud::tf(kit.fonts, kit.m.small)
                    },
                    TextColor(if on { tokens::INK } else { tokens::MUTED }),
                    Node {
                        flex_grow: 1.0,
                        ..default()
                    },
                    Pickable::IGNORE,
                ))
                .id();
            let code = commands
                .spawn((
                    Text::new(offered.code().to_ascii_uppercase()),
                    crate::hud::tf(kit.fonts, kit.m.small * 0.78),
                    TextColor(tokens::MUTED.with_alpha(0.75)),
                    Pickable::IGNORE,
                ))
                .id();
            commands.entity(face).add_children(&[words, code]);
            if on {
                let check = commands
                    .spawn((
                        Text::new("\u{f00c}"),
                        crate::hud::icon_tf(kit.fonts, kit.m.small * 0.82),
                        TextColor(tokens::ACCENT),
                        Pickable::IGNORE,
                    ))
                    .id();
                commands.entity(face).add_child(check);
            }
            let item = controls::hit(
                commands,
                kit,
                face,
                Press::Shared(SharedPress::PickLang(offered)),
            );
            commands
                .entity(item)
                .entry::<Node>()
                .and_modify(|mut node| {
                    node.width = Val::Auto;
                    node.flex_grow = 1.0;
                    node.flex_basis = Val::Percent(0.0);
                });
            commands.entity(line).add_child(item);
        }
        commands.entity(card).add_child(line);
    }
    card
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
                text: Phrase::ChooseGateway.text(lang),
                keys: None,
                destructive: false,
                action: Press::Header(HeaderPress::Nav(0)),
            }],
        ),
        HeaderMenu::Gateway => gateway_popover(commands, state, kit),
        HeaderMenu::Language => language_popover(commands, state, kit),
        HeaderMenu::CardFill => {
            let body = super::card_fill::popover(commands, lang, kit, interactive);
            let card = commands
                .spawn((
                    crate::shellkit::role::Role::Opaque,
                    Node {
                        width: px_fixed(if kit.m.frame == ShellFrame::Phone {
                            282.0
                        } else {
                            522.0
                        }),
                        max_width: percent(100),
                        flex_direction: FlexDirection::Column,
                        padding: UiRect::all(px_fixed(kit.m.pad)),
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
        HeaderMenu::Account => {
            let mut items = Vec::new();
            #[cfg(not(target_arch = "wasm32"))]
            if state.central_ready() {
                items.push(MenuItem {
                    text: Phrase::RankedPlayerProfile.text(lang),
                    keys: None,
                    destructive: false,
                    action: Press::Header(HeaderPress::PlayerProfile),
                });
            }
            if state.tower_live() {
                items.push(MenuItem {
                    text: Phrase::EchoesCollection.text(lang),
                    keys: None,
                    destructive: false,
                    action: Press::Header(HeaderPress::TowerBadges),
                });
            }
            if copyable_handle(state).is_some() {
                items.push(MenuItem {
                    text: Phrase::ShellCopyHandle.text(lang),
                    keys: None,
                    destructive: false,
                    action: Press::Header(HeaderPress::CopyHandle),
                });
            }
            items.extend([
                MenuItem {
                    text: Phrase::ShellKeyOverlay.text(lang),
                    keys: Some("?"),
                    destructive: false,
                    action: Press::Header(HeaderPress::Shortcuts),
                },
                MenuItem {
                    text: Phrase::ShellReportProblem.text(lang),
                    keys: Some("F8"),
                    destructive: false,
                    action: Press::Header(HeaderPress::Report),
                },
                MenuItem {
                    text: Phrase::FrontAbout.text(lang),
                    keys: None,
                    destructive: false,
                    action: Press::Front(FrontPress::About(true)),
                },
            ]);
            if state.central_ready() && !state.central_without_gateway() {
                items.push(MenuItem {
                    text: Phrase::ShellSwitchGateway.text(lang),
                    keys: None,
                    destructive: false,
                    action: Press::Header(HeaderPress::SwitchGateway),
                });
            }
            if state.central_ready() || state.can_play_online() {
                items.push(MenuItem {
                    text: Phrase::ShellSignOut.text(lang),
                    keys: None,
                    destructive: true,
                    action: Press::Header(HeaderPress::SignOut),
                });
            }
            if cfg!(not(target_arch = "wasm32")) {
                items.push(MenuItem {
                    text: Phrase::ShellQuit.text(lang),
                    keys: None,
                    destructive: true,
                    action: Press::Header(HeaderPress::Quit),
                });
            }
            surfaces::menu(commands, kit, items)
        }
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

/// Centers any open [`HeaderPopover`] beneath its trigger button in the header,
/// aligns the speech-bubble pointer (`PopoverNipple`) directly under the
/// button's horizontal center, and eases its open animation.
#[allow(clippy::type_complexity)]
pub(super) fn place_header_popovers(
    time: Res<Time>,
    prefs: Option<Res<crate::prefs::Prefs>>,
    mut motion: ResMut<PopoverMotion>,
    (windows, ui): (Query<&Window>, Option<Res<UiScale>>),
    triggers: Query<
        (
            &kit_header::HeaderTrigger,
            &ComputedNode,
            &UiGlobalTransform,
        ),
        Without<HeaderPopover>,
    >,
    mut popovers: Query<(
        &HeaderPopover,
        &ComputedNode,
        &mut Node,
        &mut UiTransform,
        &mut Visibility,
    )>,
    mut nipples: Query<&mut Node, Without<HeaderPopover>>,
) {
    if popovers.is_empty() {
        motion.last_trigger = None;
        motion.progress = 0.0;
        return;
    }
    let still = prefs.is_some_and(|p| p.all().reduce_motion);
    let win_width = windows.iter().next().map_or(1280.0, |w| {
        crate::hud::scale::desktop_dimensions(w, ui.as_deref()).0
    });
    for (pop, computed, mut node, mut transform, mut shown) in &mut popovers {
        if motion.last_trigger != Some(pop.trigger) {
            motion.last_trigger = Some(pop.trigger);
            motion.progress = if still { 1.0 } else { 0.0 };
        }
        if motion.progress < 1.0 {
            let step = if still {
                1.0
            } else {
                1.0 - (-22.0 * time.delta_secs()).exp()
            };
            motion.progress = (motion.progress + (1.0 - motion.progress) * step).min(1.0);
            if (1.0 - motion.progress) < 0.005 {
                motion.progress = 1.0;
            }
        }
        let t = motion.progress;
        let scale = Vec2::splat(0.985 + 0.015 * t);
        let y_offset = (1.0 - t) * -6.0;
        if transform.scale != scale || transform.translation != Val2::px(0.0, y_offset) {
            transform.scale = scale;
            transform.translation = Val2::px(0.0, y_offset);
        }

        let Some((_, trig_node, trig_global)) =
            triggers.iter().find(|(trig, ..)| **trig == pop.trigger)
        else {
            continue;
        };
        let trig_scale = trig_node.inverse_scale_factor;
        let trig_size = trig_node.size() * trig_scale;
        if trig_size.x <= 0.0 {
            continue;
        }
        let trig_center = trig_global.translation * trig_scale;
        let anchor_x = trig_center.x;
        let anchor_bottom = trig_center.y + trig_size.y * 0.5;
        let measured_width = computed.size().x * computed.inverse_scale_factor;
        if measured_width <= 0.0 {
            continue;
        }
        let pop_width = measured_width;
        let margin = 12.0;
        let max_left = (win_width - pop_width - margin).max(margin);
        let left = (anchor_x - pop_width * 0.5).clamp(margin, max_left);
        let top = anchor_bottom + 8.0;
        let nipple_left = (anchor_x - left - 7.0).clamp(16.0, (pop_width - 30.0).max(16.0));
        let mut nip_changed = false;
        if let Ok(mut nip) = nipples.get_mut(pop.nipple)
            && (nip.left != px_fixed(nipple_left) || nip.right != Val::Auto)
        {
            nip.left = px_fixed(nipple_left);
            nip.right = Val::Auto;
            nip_changed = true;
        }
        if node.left != px_fixed(left)
            || node.right != Val::Auto
            || node.top != px_fixed(top)
            || nip_changed
        {
            node.left = px_fixed(left);
            node.right = Val::Auto;
            node.top = px_fixed(top);
            // Layout must consume this position before any pixels are shown.
            continue;
        }
        if *shown != Visibility::Inherited {
            *shown = Visibility::Inherited;
        }
    }
}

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
        let words = super::gateway::row_words(&self.gateway, self.probes.get(&self.gateway), lang);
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

/// How often the gateway pill's counts are asked again.
const STATS_EVERY: f32 = 20.0;
/// How often a signed-in client asks its gateway's `/info` again, to notice
/// an upgrade under it.
const INFO_EVERY: f32 = 300.0;

/// What [`follow_the_account`] has asked, and when it asks next.
#[derive(Default)]
pub(super) struct Asked {
    me_for: Option<u64>,
    stats_in: f32,
    info_in: f32,
}

/// Asks `GET /me` once a session, and only falls back to polling
/// `GET /lobby/stats` and `/info` while `/lobby/ws` (`feed.live()`) is not
/// connected (while connected, `/lobby/ws` pushes `stats` and `agents_available`
/// on every change).
pub(super) fn follow_the_account(
    time: Res<Time>,
    state: Res<LobbyState>,
    mailbox: Res<Mailbox>,
    feed: Option<Res<super::feed::Feed>>,
    mut asked: Local<Asked>,
) {
    let token = match state.lobby.token() {
        Some(token) if !state.lobby.offline() && !state.gateway.is_empty() => token.to_string(),
        _ => {
            *asked = Asked::default();
            return;
        }
    };
    let session = state.lobby.session_serial();
    if asked.me_for != Some(session) {
        // A new session: who it is, at once; `/lobby/ws` pushes the counts on
        // connect, so the fallback timers wait unless the feed is down.
        if state.lobby.me().is_none() {
            http::ask_aside(
                &state.gateway,
                "/me",
                &token,
                state.gateway_epoch,
                &mailbox,
                Reply::Me,
            );
        }
        *asked = Asked {
            me_for: Some(session),
            stats_in: STATS_EVERY,
            info_in: INFO_EVERY,
        };
    }
    if !matches!(state.lobby.screen(), Screen::Table) {
        return;
    }
    if feed.as_ref().is_some_and(|f| f.live()) {
        asked.stats_in = STATS_EVERY;
        asked.info_in = INFO_EVERY;
        return;
    }
    asked.stats_in -= time.delta_secs();
    if asked.stats_in <= 0.0 {
        asked.stats_in = STATS_EVERY;
        http::ask_aside(
            &state.gateway,
            "/lobby/stats",
            &token,
            state.gateway_epoch,
            &mailbox,
            Reply::Stats,
        );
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
            #[cfg(not(target_arch = "wasm32"))]
            Reply::BearerLost => super::central::refresh_gateway(&state, &mailbox),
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
    #[cfg(not(target_arch = "wasm32"))]
    state.bearer.set(state.lobby.token().unwrap_or_default());
    if due && let Some(token) = state.lobby.token() {
        http::renew_bearer(&state.gateway, token, state.gateway_epoch, &mailbox);
    }
    // A gateway token lasts about an hour: a later one well before that, so a
    // session outlives it while the client runs.
    *refresh_in -= time.delta_secs();
    if *refresh_in <= 0.0 {
        *refresh_in = REFRESH_EVERY;
        #[cfg(not(target_arch = "wasm32"))]
        if state.central_ready() && state.lobby.token().is_some() {
            super::central::refresh_gateway(&state, &mailbox);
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

/// Rings the bell for what changed at the player's waiting table between
/// two listings.
pub(super) fn ring_the_bell(
    mut state: ResMut<LobbyState>,
    mut was: Local<Option<client_core::lobby::GameSummary>>,
) {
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

/// What kind of item stands in `ToastLane`.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum ToastKind {
    /// A lobby status or error notice (`lobby.status()`).
    Status(Tone),
    /// A table notification from the bell.
    Bell,
    /// An undoable action toast.
    Undo,
}

/// Which toast a cross takes away: the Undo, or one of [`Toasts`] by the
/// number it was given when it came. Never by where it stands in the lane: a
/// status arrives at the front, so a place read when the cross was drawn can
/// name its neighbour by the time the press is carried out.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(crate) enum ToastId {
    /// The Decks screen's Undo (`LobbyState::undo`).
    Undo,
    /// A status or bell toast.
    Shown(u64),
}

/// The toasts on show: each one's number, kind, sentence, and the seconds it
/// has left.
#[derive(Resource, Default)]
pub(super) struct Toasts {
    shown: Vec<(u64, ToastKind, String, f32)>,
    next: u64,
    rung: u64,
    last_status: String,
    last_modal_foot: Option<f32>,
    drawn: Vec<(ToastId, ToastKind, String)>,
    animated: Vec<ToastId>,
}

/// Smooth arrival motion for newly spawned toast cards (`0.0..=1.0`).
#[derive(Component)]
pub(super) struct ToastCardMotion(f32);

impl Toasts {
    /// Gives a toast its number and stands it at `at`.
    fn stand(&mut self, at: usize, kind: ToastKind, said: String) {
        self.next += 1;
        self.shown.insert(
            at.min(self.shown.len()),
            (self.next, kind, said, TOAST_SECS),
        );
    }
}

/// How long a toast stays (15 s), and how many show at once (≤ 4).
const TOAST_SECS: f32 = 15.0;
const TOASTS_AT_ONCE: usize = 4;

/// Animates newly spawned toast cards smoothly into place.
fn animate_toasts(
    mut commands: Commands,
    time: Res<Time>,
    mut cards: Query<(Entity, &mut ToastCardMotion, &mut UiTransform)>,
) {
    let dt = time.delta_secs().min(0.05);
    for (entity, mut motion, mut transform) in &mut cards {
        motion.0 = (motion.0 + dt / 0.15).min(1.0);
        let ease = 1.0 - (1.0 - motion.0).powi(3);
        transform.translation = Val2::px((1.0 - ease) * 18.0, (1.0 - ease) * 6.0);
        transform.scale = Vec2::splat(0.95 + 0.05 * ease);
        if motion.0 >= 1.0 {
            transform.translation = Val2::ZERO;
            transform.scale = Vec2::ONE;
            commands.entity(entity).try_remove::<ToastCardMotion>();
        }
    }
}

/// The unified toast lane in the bottom-right corner (under the header on a
/// phone), above the update card when one stands there
/// ([`LaneRest::place`]): lobby status/error notices and
/// the bell's newest items for 15 seconds each, dismissible via `×`, narrow
/// (290 px) with word-wrapping, gradient background, and `Sheen` animation.
#[allow(clippy::too_many_arguments, clippy::too_many_lines)] // a Bevy system; one lane, read in order
pub(super) fn toast_lane(
    mut commands: Commands,
    time: Res<Time>,
    state: Res<LobbyState>,
    mut toasts: ResMut<Toasts>,
    fonts: Option<Res<UiFonts>>,
    (windows, ui, cards): (Query<&Window>, Option<Res<UiScale>>, UpdateCards),
    modals: ModalStateQuery,
    input: Res<crate::shellkit::InputClass>,
    settings: Option<Res<crate::settings::ClientSettings>>,
    lanes: Query<Entity, With<ToastLane>>,
) {
    let toasts = &mut *toasts;
    let lang = state.lobby.lang();
    let (modal_up, measured_foot) = modal_state(&modals);
    toasts.last_modal_foot = if modal_up {
        measured_foot.or(toasts.last_modal_foot)
    } else {
        None
    };
    let on_shell = matches!(state.lobby.screen(), Screen::Table | Screen::Build)
        || (state.showing_gateway_hub() && state.lobby.tone() == Tone::Refusal);
    let current_status = if on_shell { state.lobby.status() } else { "" };
    if current_status.is_empty() {
        toasts.last_status.clear();
        toasts
            .shown
            .retain(|(_, kind, _, _)| !matches!(kind, ToastKind::Status(_)));
    } else if current_status != toasts.last_status {
        toasts.last_status = current_status.to_string();
        // A line that is no news (signed in, playing offline, a table being
        // arranged) stands where it is said and leaves the lane as it was.
        if !state.lobby.status_quiet() {
            toasts
                .shown
                .retain(|(_, kind, _, _)| !matches!(kind, ToastKind::Status(_)));
            let said = baylee_client_core::i18n::sentence_case(&toasts.last_status).into_owned();
            toasts.stand(0, ToastKind::Status(state.lobby.tone()), said);
        }
    }
    if state.bell.rung() > toasts.rung {
        let new = usize::try_from(state.bell.rung() - toasts.rung).unwrap_or(usize::MAX);
        for item in state.bell.latest(new.min(TOASTS_AT_ONCE)) {
            toasts.stand(usize::MAX, ToastKind::Bell, item.sentence(lang));
        }
        toasts.rung = state.bell.rung();
    }
    let dt = time.delta_secs();
    for (_, kind, _, left) in &mut toasts.shown {
        // While a modal scrim holds the screen, non-refusal notices wait
        // behind it without ageing so they neither cover the modal's Accept
        // button nor expire unseen before the modal is answered.
        if !modal_up || matches!(kind, ToastKind::Status(Tone::Refusal)) {
            *left -= dt;
        }
    }
    toasts.shown.retain(|(_, _, _, left)| *left > 0.0);
    while toasts.shown.len() > TOASTS_AT_ONCE {
        toasts.shown.remove(0);
    }
    // The Undo the Decks screen offers (S-10) stands first, with its action.
    let undo = (!modal_up)
        .then_some(state.undo)
        .flatten()
        .map(|u| match u.kind {
            super::decks::UndoKind::Delete => Phrase::ShellDeckDeleted.text(lang).to_string(),
            super::decks::UndoKind::Restore => Phrase::HistoryRestored.text(lang).to_string(),
        });
    let now: Vec<(ToastId, ToastKind, String)> = undo
        .iter()
        .map(|t| (ToastId::Undo, ToastKind::Undo, t.clone()))
        .chain(
            toasts
                .shown
                .iter()
                .filter(|(_, k, _, _)| !modal_up || matches!(k, ToastKind::Status(Tone::Refusal)))
                .map(|(n, k, t, _)| (ToastId::Shown(*n), *k, t.clone())),
        )
        .collect();
    if now == toasts.drawn && (now.is_empty() || !lanes.is_empty()) {
        return;
    }
    let Some(fonts) = fonts else {
        return;
    };
    for lane in &lanes {
        commands.entity(lane).try_despawn();
    }
    toasts.drawn.clone_from(&now);
    toasts
        .animated
        .retain(|id| now.iter().any(|(cur, _, _)| cur == id));
    if now.is_empty() {
        return;
    }
    let (width, height) = windows.iter().next().map_or((1280.0, 800.0), |w| {
        crate::hud::scale::desktop_dimensions(w, ui.as_deref())
    });
    let step = settings
        .as_deref()
        .map_or_else(Default::default, |s| s.text_size);
    let kit = Kit {
        fonts: &fonts,
        m: kit_metrics(width, height, step, *input),
        german: lang == Lang::De,
    };
    let phone = kit.m.frame == Frame::Phone;
    let rest = LaneRest {
        edge: kit.m.body,
        gap: kit.m.gap,
    };
    // A phone's lane hangs under the header, clear of the card's corner.
    let (right, bottom) = if phone {
        (px_fixed(rest.edge), Val::Auto)
    } else {
        rest.place_above(update_card_corner(&cards), toasts.last_modal_foot)
    };
    let lane = commands
        .spawn((
            ToastLane,
            Node {
                position_type: PositionType::Absolute,
                left: Val::Auto,
                right,
                top: if phone {
                    px_fixed(kit.m.header + kit.m.gap)
                } else {
                    Val::Auto
                },
                bottom,
                width: kit.m.px(290.0),
                flex_direction: FlexDirection::Column,
                row_gap: px_fixed(kit.m.gap),
                ..default()
            },
            Visibility::Inherited,
            GlobalZIndex(tokens::z::TOAST),
            Pickable::IGNORE,
        ))
        .id();
    if !phone {
        commands
            .entity(lane)
            .insert((rest, crate::social::drawer::LaneBase { right, bottom }));
    }
    for (id, kind, text) in &now {
        let action = (*id == ToastId::Undo).then(|| {
            controls::button_compact(
                &mut commands,
                kit,
                None,
                Phrase::ShellUndo.text(lang),
                Weight::Ghost,
                Live::Yes,
                Press::Decks(super::decks::DecksPress::Undo),
            )
        });
        let (icon, accent, title) = match kind {
            ToastKind::Status(Tone::Refusal) => (
                '\u{f071}',
                tokens::DANGER,
                Phrase::ToastTitleAlert.text(lang),
            ),
            ToastKind::Status(_) | ToastKind::Undo => (
                '\u{f05a}',
                tokens::ACCENT,
                Phrase::ToastTitleInfo.text(lang),
            ),
            ToastKind::Bell => ('\u{f0f3}', tokens::GOLD, Phrase::ToastTitleTable.text(lang)),
        };
        let toast = surfaces::toast_card(
            &mut commands,
            kit,
            icon,
            accent,
            title,
            text,
            Press::Header(HeaderPress::DismissToast(*id)),
            action,
        );
        if !toasts.animated.contains(id) {
            toasts.animated.push(*id);
            commands.entity(toast).insert((
                ToastCardMotion(0.0),
                UiTransform {
                    translation: Val2::px(18.0, 6.0),
                    scale: Vec2::splat(0.95),
                    ..default()
                },
            ));
        }
        commands.entity(lane).add_child(toast);
    }
}

/// The toast lane's root.
#[derive(Component)]
pub(crate) struct ToastLane;

/// Where a desktop lane rests in the bottom-right corner with nothing under
/// it: `edge` from the window's right, clear of the bottom-right `About` pill
/// (one `gap` above it), its toasts `gap` apart.
#[derive(Component, Clone, Copy, PartialEq, Debug)]
pub(super) struct LaneRest {
    pub(super) edge: f32,
    pub(super) gap: f32,
}

impl LaneRest {
    /// The lane's `right` and `bottom` clear of the footer pill and an update
    /// card alone.
    #[cfg_attr(not(test), allow(dead_code))]
    pub(super) fn place(self, card: Option<(f32, f32)>) -> (Val, Val) {
        self.place_above(card, None)
    }

    /// The lane's `right` and `bottom`. The bottom-right `About` pill sits at
    /// `FOOTER_BOTTOM` with height `FOOTER_PILL_H`, the update card holds the
    /// same corner (`update::card`), and a modal dialog's footer (`ModalFoot`,
    /// such as the terms sheet's Accept button) spans the lower band: the lane
    /// rests one gap above whichever of them stands highest.
    pub(super) fn place_above(
        self,
        card: Option<(f32, f32)>,
        modal_foot: Option<f32>,
    ) -> (Val, Val) {
        let footer_clear =
            super::front::door::FOOTER_BOTTOM + super::front::door::FOOTER_PILL_H + self.gap;
        let (right, mut bottom) = match card {
            Some((right, top)) => (right, (top + self.gap).max(footer_clear)),
            None => (self.edge, self.edge.max(footer_clear)),
        };
        if let Some(foot_top) = modal_foot {
            bottom = bottom.max(foot_top + self.gap);
        }
        (px_fixed(right), px_fixed(bottom))
    }
}

/// Active modal scrims and feet, disjoint from `ToastLane` and `UpdateToast`.
type ModalStateQuery<'w, 's> = (
    Query<'w, 's, (Entity, Option<&'static ComputedNode>), With<surfaces::ModalScrim>>,
    Query<
        'w,
        's,
        (Entity, &'static ComputedNode, &'static UiGlobalTransform),
        With<surfaces::ModalFoot>,
    >,
    Query<'w, 's, &'static ChildOf>,
    Query<'w, 's, &'static Visibility, Without<ToastLane>>,
    Query<'w, 's, &'static Node, (Without<ToastLane>, Without<crate::update::UpdateToast>)>,
);

fn ancestor_visible(
    mut cur: Entity,
    parents: &Query<&ChildOf>,
    vis: &Query<&Visibility, Without<ToastLane>>,
    nodes: &Query<&Node, (Without<ToastLane>, Without<crate::update::UpdateToast>)>,
) -> bool {
    loop {
        if matches!(vis.get(cur), Ok(Visibility::Hidden)) {
            return false;
        }
        if nodes.get(cur).is_ok_and(|n| n.display == Display::None) {
            return false;
        }
        let Ok(parent) = parents.get(cur) else {
            return true;
        };
        cur = parent.parent();
    }
}

/// Whether a visible [`surfaces::ModalScrim`] stands, and if its modal foot has
/// been laid out, how far that foot's top edge stands above the viewport's
/// bottom (in UI units).
fn modal_state(
    (scrims, feet, parents, vis, nodes): &ModalStateQuery<'_, '_>,
) -> (bool, Option<f32>) {
    let modal_up = scrims
        .iter()
        .any(|(scrim, _)| ancestor_visible(scrim, parents, vis, nodes));
    if !modal_up {
        return (false, None);
    }
    let mut foot_top: Option<f32> = None;
    for (foot, foot_cn, foot_gt) in feet {
        if foot_cn.size().y <= 0.0 || !ancestor_visible(foot, parents, vis, nodes) {
            continue;
        }
        let mut cur = parents.get(foot).ok().map(ChildOf::parent);
        let scrim_cn = loop {
            let Some(e) = cur else {
                break None;
            };
            if let Ok((_, Some(cn))) = scrims.get(e)
                && ancestor_visible(e, parents, vis, nodes)
            {
                break Some(cn);
            }
            cur = parents.get(e).ok().map(ChildOf::parent);
        };
        let Some(scrim_cn) = scrim_cn.filter(|cn| cn.size().y > 0.0) else {
            continue;
        };
        let inv = foot_cn.inverse_scale_factor();
        let top_y = (foot_gt.translation.y - foot_cn.size().y * 0.5) * inv;
        let viewport_h = scrim_cn.size().y * scrim_cn.inverse_scale_factor();
        let above_bottom = (viewport_h - top_y).max(0.0);
        foot_top = Some(foot_top.map_or(above_bottom, |prev| prev.max(above_bottom)));
    }
    (true, foot_top)
}

/// The update card as the lane reads it.
type UpdateCards<'w, 's> =
    Query<'w, 's, (&'static ComputedNode, &'static Node), With<crate::update::UpdateToast>>;

/// The lobby's update card: how far its right edge is from the window's and
/// its top from the window's bottom, in UI units. `None` at a table, where
/// the card stands top centre, and while it has not been laid out.
fn update_card_corner(cards: &UpdateCards<'_, '_>) -> Option<(f32, f32)> {
    cards.iter().find_map(|(drawn, node)| {
        let (Val::Px(right), Val::Px(bottom)) = (node.right, node.bottom) else {
            return None;
        };
        let height = drawn.size().y * drawn.inverse_scale_factor();
        (height > 0.0).then_some((right, bottom + height))
    })
}

/// The lanes that stand on the update card or above a modal's foot, told apart
/// from the card, which is a `Node` as they are.
type StandingLanes<'w, 's> = Query<
    'w,
    's,
    (
        &'static LaneRest,
        &'static mut Node,
        &'static mut Visibility,
        Option<&'static mut crate::social::drawer::LaneBase>,
    ),
    (With<ToastLane>, Without<crate::update::UpdateToast>),
>;

/// Keeps a standing lane clear of the update card and any active modal footer
/// as either comes, grows and goes. Compares before it writes.
pub(super) fn stand_over_the_update_card(
    cards: UpdateCards,
    modals: ModalStateQuery,
    mut toasts: ResMut<Toasts>,
    mut lanes: StandingLanes,
) {
    let (modal_up, measured_foot) = modal_state(&modals);
    let next_foot = if modal_up {
        measured_foot.or(toasts.last_modal_foot)
    } else {
        None
    };
    if toasts.last_modal_foot != next_foot {
        toasts.bypass_change_detection().last_modal_foot = next_foot;
    }
    if lanes.is_empty() {
        return;
    }
    let card = update_card_corner(&cards);
    for (rest, mut node, mut vis, base) in &mut lanes {
        let (right, bottom) = rest.place_above(card, next_foot);
        let moved = match base {
            Some(mut base) => {
                if base.right != right || base.bottom != bottom {
                    base.right = right;
                    base.bottom = bottom;
                    true
                } else {
                    false
                }
            }
            None => node.right != right || node.bottom != bottom,
        };
        if moved {
            node.right = right;
            node.bottom = bottom;
            if measured_foot.is_some() {
                vis.set_if_neq(Visibility::Hidden);
            }
        } else if !modal_up || measured_foot.is_some() || next_foot.is_none() {
            vis.set_if_neq(Visibility::Inherited);
        }
    }
}

/// Takes the lobby's toasts away as a table opens (owner, 22.10.2026: "they
/// don't go away, and their X doesn't close them").
///
/// The lane is a root of its own, not part of the lobby's screen, so the
/// lobby's teardown leaves it standing; and [`toast_lane`], which ages it,
/// and [`carry_out`], which answers its cross, both run only while the lobby
/// does. A toast that stood when the table opened stayed over the whole game,
/// as old as it was and with a cross that answered nothing. What it said is
/// the lobby's news, stale by the time the player is back, so it does not
/// come back either: the last status stays remembered, and only a new one is
/// news again.
fn put_the_toasts_away(
    mut commands: Commands,
    mut toasts: ResMut<Toasts>,
    lanes: Query<Entity, With<ToastLane>>,
) {
    for lane in &lanes {
        commands.entity(lane).try_despawn();
    }
    toasts.shown.clear();
    toasts.drawn.clear();
    toasts.last_modal_foot = None;
}

type HeaderSocial<'w> = (
    Option<ResMut<'w, crate::social::ChatUi>>,
    Option<ResMut<'w, crate::social::SocialHost>>,
);

/// Carries out what header presses asked of systems they cannot reach: the
/// `?` overlay (through the shell keymap's own message), the report form,
/// and toast dismissal.
pub(super) fn carry_out(
    mut state: ResMut<LobbyState>,
    mut toasts: ResMut<Toasts>,
    mut fired: MessageWriter<crate::shellkit::keys::ShellFired>,
    mut exit: MessageWriter<bevy::app::AppExit>,
    desk: Option<ResMut<crate::report::ReportDesk>>,
    social: HeaderSocial,
    #[cfg(not(target_arch = "wasm32"))] mut profile: Option<ResMut<super::ranked_profile::Page>>,
) {
    if state.shell_asks.is_empty() {
        return;
    }
    let mut desk = desk;
    let (mut chat, mut host) = social;
    let asks = std::mem::take(&mut state.bypass_change_detection().shell_asks);
    for ask in asks {
        match ask {
            #[cfg(not(target_arch = "wasm32"))]
            ShellAsk::PlayerProfile => {
                if let Some(page) = profile.as_deref_mut() {
                    page.open_own(&state);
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
            ShellAsk::DismissToast(ToastId::Shown(gone)) => {
                toasts.shown.retain(|(n, _, _, _)| *n != gone);
            }
            ShellAsk::DismissToast(ToastId::Undo) => state.undo = None,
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

/// The header's systems: its side questions, the bell, the toasts, what its
/// presses ask of others, and the feed's reconnecting flag.
pub(super) fn install(app: &mut App) {
    app.init_resource::<Toasts>()
        .init_resource::<PopoverMotion>()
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
                    follow_the_account,
                    ring_the_bell,
                    toast_lane.after(ring_the_bell).after(super::shell::ui),
                    stand_over_the_update_card.after(toast_lane),
                    animate_toasts.after(toast_lane),
                    super::front::faces::animate_status_banners,
                    super::feed::follow_the_feed.after(super::feed::feed),
                )
                    .run_if(in_state(DuelPhase::Closed)),
                // Over a table too: the settings' Report a problem and Chat
                // privacy rows ask through it (`table_settings`); the header's
                // other asks have no control drawn there.
                carry_out.run_if(super::table_settings::lobby_or_over_table),
            ),
        )
        .add_systems(OnExit(DuelPhase::Closed), put_the_toasts_away)
        .add_systems(
            PostUpdate,
            (
                discard_detached,
                place_header_popovers,
                stand_over_the_update_card.before(bevy::ui::UiSystems::PostLayout),
            )
                .after(bevy::ui::UiSystems::Layout)
                .run_if(in_state(DuelPhase::Closed)),
        );
}
