use super::{
    ChatPhrase, ChatSurface, ChatUi, Choice, DrawerContextMenu, DrawerMenuAnim, DrawerMenuAt,
    DrawerPress, Feel, Lang, STATUS_MENU, Shown, SocialHost, UiButton, UiFonts, Visit,
    choice_phrase, glyph, icon_tf, palette, place_words, tf, tf_bold, tokens, z, zpx,
};
use crate::social::{call, hint_bundle, rows, window, zoom};
use bevy::prelude::*;
use bevy::ui::RelativeCursorPosition;

/// Renders the floating context menu (`DrawerContextMenu`) when a contact or
/// group in the drawer is right-clicked or its `...` button is pressed.
#[allow(clippy::too_many_arguments, clippy::too_many_lines)]
pub(super) fn sync_context_menu(
    mut commands: Commands,
    host: Res<SocialHost>,
    lobby: Option<Res<crate::lobby::LobbyState>>,
    (ui, calls): (Res<ChatUi>, Option<Res<call::state::Calls>>),
    at: Res<DrawerMenuAt>,
    fonts: Res<UiFonts>,
    settings: Option<Res<crate::settings::ClientSettings>>,
    phase: Option<Res<State<crate::DuelPhase>>>,
    (windows, scale): (Query<&Window>, Option<Res<UiScale>>),
    roots: Query<Entity, With<DrawerContextMenu>>,
    mut drawn: Local<Option<(String, u64)>>,
    zoom: Res<zoom::Zoom>,
) {
    enum MenuEntry {
        Action {
            icon: char,
            label: String,
            press: DrawerPress,
            danger: bool,
        },
        /// It stands in its place and says why it does nothing.
        Off {
            icon: char,
            label: String,
            reason: &'static str,
        },
        Divider,
    }
    let _zoom = zoom::Scope::new(*zoom);
    let Some(target) = ui.drawer_menu.as_ref().filter(|_| ui.drawer) else {
        for root in &roots {
            commands.entity(root).try_despawn();
        }
        *drawn = None;
        return;
    };
    let Some(machine) = host.machine() else {
        for root in &roots {
            commands.entity(root).try_despawn();
        }
        *drawn = None;
        return;
    };
    let lang = settings.as_ref().map_or(Lang::En, |s| Lang::of(&s.lang));
    let at_table = phase.is_some_and(|p| *p.get() != crate::DuelPhase::Closed);
    let my_table = machine.has_a_chair_to_offer();
    let visit = Visit::offered(machine, target, lobby.as_deref(), at_table);
    // Unrelated presence updates must not replace the button between
    // pointer down and release. Only hash the open contact's visible state.
    let friend_header = machine.contacts().friend(target).map(|friend| {
        (
            machine.shown_name(&friend.person),
            place_words(friend.presence.status, friend.presence.place.as_ref(), lang),
            friend.presence.status != Shown::Offline,
        )
    });
    let group = target
        .strip_prefix("grp:")
        .and_then(|id| machine.contacts().group(id));
    let call = call::entry::offered(calls.as_deref(), machine, target);
    let menu_key = (
        target.clone(),
        window::key_of(&(
            at.0.x.to_bits(),
            at.0.y.to_bits(),
            at_table,
            my_table,
            &visit,
            machine.table().map(|table| table.game.as_str()),
            lang as u8,
            machine.choice() as u8,
            machine.quiet(),
            &friend_header,
            call,
            group.map(|group| format!("{group:?}")),
        )),
    );
    if drawn.as_ref() == Some(&menu_key) && !roots.is_empty() {
        return;
    }
    *drawn = Some(menu_key);
    for root in &roots {
        commands.entity(root).try_despawn();
    }
    let mut members = Vec::new();
    let header_title: String;
    let header_sub: String;
    let header_col: Color;
    let mut entries: Vec<MenuEntry> = Vec::new();
    if target == STATUS_MENU {
        // The player's own status: how friends are shown them (kept at
        // Baylee Central, for every device), and this device's own quiet.
        let chosen = machine.choice();
        header_title = ChatPhrase::StatusLabel.fill(lang, &[choice_phrase(chosen).text(lang)]);
        header_col = tokens::INK;
        header_sub = if chosen == Choice::Offline {
            ChatPhrase::OfflineHint.text(lang).to_string()
        } else if machine.quiet() {
            ChatPhrase::QuietHint.text(lang).to_string()
        } else {
            String::new()
        };
        for (choice, icon) in [
            (Choice::Online, glyph::SUN),
            (Choice::Afk, glyph::AWAY),
            (Choice::Offline, glyph::EYE_SLASH),
        ] {
            entries.push(MenuEntry::Action {
                icon: if choice == chosen { glyph::CHECK } else { icon },
                label: choice_phrase(choice).text(lang).to_string(),
                press: DrawerPress::Choose(choice),
                danger: false,
            });
        }
        entries.push(MenuEntry::Divider);
        entries.push(MenuEntry::Action {
            icon: if machine.quiet() {
                glyph::CHECK
            } else {
                glyph::MOON
            },
            label: ChatPhrase::StatusDnd.text(lang).to_string(),
            press: DrawerPress::Quiet(!machine.quiet()),
            danger: false,
        });
    } else if let Some(group) = group {
        header_title = format!("# {}", group.name);
        header_col = rows::GROUP_INK;
        let names: Vec<String> = group
            .members
            .iter()
            .map(|m| {
                let mut name = machine.shown_name(&m.person);
                if m.owner {
                    name.push_str(" · ");
                    name.push_str(ChatPhrase::OwnerMark.text(lang));
                }
                name
            })
            .chain(
                group
                    .invited
                    .iter()
                    .map(|p| format!("{} {}", p.handle, ChatPhrase::InvitedMark.text(lang))),
            )
            .collect();
        members.extend(
            group
                .members
                .iter()
                .map(|m| &m.person)
                .chain(&group.invited)
                .zip(names),
        );
        header_sub = String::new();
        let owner = group
            .members
            .iter()
            .any(|m| m.owner && m.person.tag == machine.me().tag);
        entries.push(MenuEntry::Action {
            icon: glyph::CHAT,
            label: ChatPhrase::TabGroup.text(lang).to_string(),
            press: DrawerPress::OpenGroup(group.id.clone()),
            danger: false,
        });
        if owner {
            entries.push(MenuEntry::Action {
                icon: glyph::GEAR,
                label: ChatPhrase::RenameGroup.text(lang).to_string(),
                press: DrawerPress::RenameGroup(group.id.clone()),
                danger: false,
            });
        }
        entries.push(MenuEntry::Action {
            icon: glyph::PLUS,
            label: ChatPhrase::InviteToGroup.text(lang).to_string(),
            press: DrawerPress::InviteToGroup(group.id.clone()),
            danger: false,
        });
        entries.push(MenuEntry::Divider);
        entries.push(MenuEntry::Action {
            icon: glyph::MINUS,
            label: ChatPhrase::LeaveGroup.text(lang).to_string(),
            press: DrawerPress::LeaveGroup(group.id.clone()),
            danger: true,
        });
        if owner {
            entries.push(MenuEntry::Action {
                icon: glyph::EXILE,
                label: ChatPhrase::DeleteGroup.text(lang).to_string(),
                press: DrawerPress::DeleteGroup(group.id.clone()),
                danger: true,
            });
        }
    } else {
        let Some((title, place, online)) = friend_header else {
            return;
        };
        let tag = target.clone();
        header_title = title;
        header_col = rows::sender_colour(&tag, false, None, &rows::LOBBY_INKS);
        header_sub = place;
        entries.push(MenuEntry::Action {
            icon: glyph::CHAT,
            label: ChatPhrase::WhisperButton.text(lang).to_string(),
            press: DrawerPress::Whisper(tag.clone()),
            danger: false,
        });
        for film in call.map(|_| [false, true]).into_iter().flatten() {
            let (icon, words) = call::entry::Offer::Free.button(film);
            let label = words.text(lang).to_string();
            entries.push(if call == Some(call::entry::Offer::Busy) {
                MenuEntry::Off {
                    icon,
                    label,
                    reason: ChatPhrase::CallDuring.text(lang),
                }
            } else {
                MenuEntry::Action {
                    icon,
                    label,
                    press: DrawerPress::Ring {
                        tag: tag.clone(),
                        film,
                    },
                    danger: false,
                }
            });
        }
        if let Some(visit) = visit {
            entries.push(MenuEntry::Action {
                icon: visit.icon(),
                label: visit.words(lang),
                press: DrawerPress::Visit(visit),
                danger: false,
            });
        }
        if online && my_table {
            entries.push(MenuEntry::Action {
                icon: glyph::PLUS,
                label: ChatPhrase::InviteToTable.text(lang).to_string(),
                press: DrawerPress::InviteToTable(tag.clone()),
                danger: false,
            });
        }
        entries.push(MenuEntry::Action {
            icon: glyph::GEAR,
            label: ChatPhrase::NicknameButton.text(lang).to_string(),
            press: DrawerPress::Nickname(tag.clone()),
            danger: false,
        });
        entries.push(MenuEntry::Action {
            icon: glyph::SHIELD,
            label: ChatPhrase::SafetyButton.text(lang).to_string(),
            press: DrawerPress::Safety(tag.clone()),
            danger: false,
        });
        entries.push(MenuEntry::Divider);
        entries.push(MenuEntry::Action {
            icon: glyph::MINUS,
            label: ChatPhrase::RemoveFriend.text(lang).to_string(),
            press: DrawerPress::Unfriend(tag.clone()),
            danger: true,
        });
        entries.push(MenuEntry::Action {
            icon: glyph::EXILE,
            label: ChatPhrase::BlockButton.text(lang).to_string(),
            press: DrawerPress::Block(tag),
            danger: true,
        });
    }
    let ui_scale = scale.as_deref().map_or(1.0, |s| s.0);
    let win_space = windows.iter().next().map_or(Vec2::new(1280.0, 720.0), |w| {
        crate::hud::scale::desktop_space(w, scale.as_deref())
    });
    let menu_w = 220.0 * zoom.0;
    let est_h = (68.0 + entries.len() as f32 * 32.0) * zoom.0;
    let raw_pos = if at.0.length_squared() > 1.0 {
        at.0 / ui_scale
    } else {
        Vec2::new((win_space.x - menu_w - 28.0).max(12.0), 180.0)
    };
    let left = raw_pos
        .x
        .min((win_space.x - menu_w - 10.0).max(8.0))
        .max(8.0);
    let top = raw_pos
        .y
        .min((win_space.y - est_h - 10.0).max(8.0))
        .max(8.0);
    let root = commands
        .spawn((
            DrawerContextMenu,
            DrawerMenuAnim(0.0),
            ChatSurface,
            RelativeCursorPosition::default(),
            Node {
                position_type: PositionType::Absolute,
                left: Val::Px(left),
                top: Val::Px(top),
                width: zpx(220.0),
                flex_direction: FlexDirection::Column,
                row_gap: zpx(2.0),
                // A menu of the kit's (`surfaces::menu`): its padding,
                // radius, ground and rim.
                padding: UiRect::all(zpx(8.0)),
                border: UiRect::all(zpx(1.0)),
                border_radius: BorderRadius::all(Val::Px(tokens::RADIUS_PANEL)),
                max_height: Val::Px((win_space.y - top - 8.).max(40.)),
                overflow: Overflow::scroll_y(),
                ..default()
            },
            UiTransform {
                scale: Vec2::splat(0.90),
                translation: Val2::px(0.0, -4.0),
                ..default()
            },
            BackgroundColor(Color::NONE),
            crate::shellkit::glass::ground(crate::shellkit::glass::Density::Solid),
            crate::shellkit::glass::rim(),
            crate::shellkit::surfaces::elevation_popover(),
            crate::shellkit::sheen::Sheen,
            window::stacked(60),
        ))
        .id();
    let header = commands
        .spawn((
            Node {
                width: Val::Percent(100.0),
                flex_direction: FlexDirection::Column,
                row_gap: zpx(2.0),
                padding: UiRect::new(zpx(8.0), zpx(8.0), zpx(4.0), zpx(6.0)),
                margin: UiRect::bottom(zpx(2.0)),
                border: UiRect::bottom(zpx(1.0)),
                ..default()
            },
            BorderColor::all(tokens::BORDER.with_alpha(0.55)),
            Pickable::IGNORE,
            children![
                (
                    Text::new(header_title),
                    tf_bold(&fonts, z(12.0)),
                    TextColor(header_col),
                    Pickable::IGNORE,
                ),
                (
                    Text::new(header_sub),
                    tf(&fonts, z(10.0)),
                    TextColor(tokens::MUTED),
                    TextLayout::new(Justify::Left, LineBreak::WordOrCharacter),
                    Pickable::IGNORE,
                ),
            ],
        ))
        .id();
    if !members.is_empty() {
        let line = commands
            .spawn((
                Node {
                    flex_wrap: FlexWrap::Wrap,
                    column_gap: zpx(4.),
                    ..default()
                },
                ChildOf(header),
            ))
            .id();
        for (person, name) in members {
            let member = commands
                .spawn((
                    Text::new(name),
                    tf(&fonts, z(10.)),
                    TextColor(tokens::MUTED),
                    Pickable::default(),
                    ChildOf(line),
                ))
                .id();
            super::super::card::link(&mut commands, member, &person.handle, person.guest);
        }
    }
    commands.entity(root).add_child(header);
    for entry in entries {
        match entry {
            MenuEntry::Divider => {
                let div = commands
                    .spawn((
                        Node {
                            width: Val::Percent(100.0),
                            height: zpx(1.0),
                            margin: UiRect::vertical(zpx(3.0)),
                            ..default()
                        },
                        BackgroundColor(tokens::BORDER.with_alpha(0.45)),
                        Pickable::IGNORE,
                    ))
                    .id();
                commands.entity(root).add_child(div);
            }
            MenuEntry::Action {
                icon,
                label,
                press,
                danger,
            } => {
                let ink = if danger {
                    palette::DANGER
                } else {
                    tokens::ACCENT
                };
                let words = if danger { palette::DANGER } else { tokens::INK };
                let item = row(&mut commands, &fonts, icon, label, ink, words);
                commands.entity(item).insert((
                    UiButton,
                    press,
                    Feel::tinting_to(
                        Color::NONE,
                        if danger {
                            palette::DANGER.with_alpha(0.14)
                        } else {
                            tokens::SELECTED
                        },
                    ),
                ));
                commands.entity(root).add_child(item);
            }
            MenuEntry::Off {
                icon,
                label,
                reason,
            } => {
                let ink = tokens::DISABLED;
                let item = row(&mut commands, &fonts, icon, label, ink, ink);
                commands.entity(item).insert(hint_bundle(reason));
                commands.entity(root).add_child(item);
            }
        }
    }
}

/// One line of the menu: its sign on a small plate, and its words.
fn row(
    commands: &mut Commands,
    fonts: &UiFonts,
    icon: char,
    label: String,
    ink: Color,
    words: Color,
) -> Entity {
    commands
        .spawn((
            Node {
                width: Val::Percent(100.0),
                min_height: zoom::least(),
                flex_direction: FlexDirection::Row,
                align_items: AlignItems::Center,
                flex_shrink: 0.0,
                column_gap: zpx(9.0),
                padding: UiRect::axes(zpx(8.0), zpx(5.0)),
                border_radius: BorderRadius::all(Val::Px(tokens::RADIUS_CONTROL)),
                ..default()
            },
            BackgroundColor(Color::NONE),
            children![
                (
                    Node {
                        width: zpx(22.0),
                        height: zpx(22.0),
                        align_items: AlignItems::Center,
                        justify_content: JustifyContent::Center,
                        border_radius: BorderRadius::all(zpx(5.0)),
                        flex_shrink: 0.0,
                        ..default()
                    },
                    BackgroundColor(ink.with_alpha(0.16)),
                    Pickable::IGNORE,
                    children![(
                        Text::new(icon.to_string()),
                        icon_tf(fonts, z(10.5)),
                        TextColor(ink),
                        Pickable::IGNORE,
                    )],
                ),
                (
                    Text::new(label),
                    tf_bold(fonts, z(12.0)),
                    TextColor(words),
                    Pickable::IGNORE,
                ),
            ],
        ))
        .id()
}

/// Smoothly animates the floating [`DrawerContextMenu`] on open.
pub(super) fn animate_context_menu(
    time: Option<Res<Time>>,
    prefs: Option<Res<crate::prefs::Prefs>>,
    mut menus: Query<(&mut DrawerMenuAnim, &mut UiTransform), With<DrawerContextMenu>>,
) {
    let dt = time.map_or(0.016, |t| t.delta_secs()).clamp(0.0, 0.05);
    let reduce = prefs.is_some_and(|p| p.all().reduce_motion);
    for (mut anim, mut transform) in &mut menus {
        if anim.0 >= 1.0 {
            continue;
        }
        anim.0 = if reduce {
            1.0
        } else {
            (anim.0 + dt * 5.0).min(1.0)
        };
        let eased = 1.0 - (1.0 - anim.0).powi(3);
        let s = 0.90 + 0.10 * eased;
        let y = -4.0 * (1.0 - eased);
        transform.scale = Vec2::splat(s);
        transform.translation = Val2::px(0.0, y);
    }
}
