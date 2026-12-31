//! A tab's filter dialog.

#[allow(clippy::wildcard_imports)] // the window's own vocabulary
use super::*;

/// The filter dialog's root.
#[derive(Component)]
pub(crate) struct FilterDialog;

/// Closing and re-opening mounts a new sheet. A checkbox press only updates
/// the marks, preserving the pressed button and the glass layer.
pub(super) struct MountedFilters {
    key: (ChatTab, Lang, bool),
    filter: TabFilter,
    controls: Vec<Control>,
}

struct Control {
    kind: FilterKind,
    button: Entity,
    mark: Entity,
    label: Entity,
}

impl Control {
    fn enabled(&self, filter: &TabFilter) -> bool {
        match self.kind {
            FilterKind::Global => filter.global,
            FilterKind::Log => filter.log,
            FilterKind::Table => filter.table,
            FilterKind::Team => filter.team,
            FilterKind::Whispers => filter.whispers,
            FilterKind::Groups => filter.groups != baylee_client_core::social::GroupPick::None,
            FilterKind::Notices => filter.notices,
            FilterKind::Presence => filter.friends_presence,
            FilterKind::Timestamps => filter.timestamps,
        }
    }

    fn paint(&self, commands: &mut Commands, enabled: bool, inks: Inks) {
        let border = if enabled {
            inks.accent.with_alpha(0.52)
        } else {
            inks.line
        };
        let bg = if enabled {
            inks.accent.with_alpha(0.12)
        } else {
            Color::NONE
        };
        commands.entity(self.button).insert((
            BackgroundColor(bg),
            BorderColor::all(border),
            Feel::new(bg),
        ));
        commands.entity(self.mark).insert((
            Text::new(if enabled { glyph::CHECK } else { glyph::MINUS }.to_string()),
            TextColor(if enabled {
                inks.accent
            } else {
                inks.soft.with_alpha(0.54)
            }),
        ));
        commands
            .entity(self.label)
            .insert(TextColor(if enabled { inks.ink } else { inks.soft }));
    }
}

/// The boxes of a tab's dialog. A person's and a group's tab shows its own
/// conversation always: there is nothing to pick but what stands beside it.
fn choices(tab: ChatTab, at_table: bool) -> Vec<(FilterKind, ChatPhrase)> {
    let beside = [
        (FilterKind::Notices, ChatPhrase::KindNotices),
        (FilterKind::Timestamps, ChatPhrase::KindTimestamps),
    ];
    if matches!(tab, ChatTab::Private | ChatTab::Group) {
        return beside.to_vec();
    }
    let mut boxes = vec![
        (FilterKind::Global, ChatPhrase::KindGlobal),
        (FilterKind::Whispers, ChatPhrase::KindWhispers),
        (FilterKind::Table, ChatPhrase::KindTable),
        (FilterKind::Team, ChatPhrase::KindTeam),
        (FilterKind::Groups, ChatPhrase::KindGroups),
        if at_table {
            (FilterKind::Log, ChatPhrase::KindLog)
        } else {
            (FilterKind::Presence, ChatPhrase::KindPresence)
        },
    ];
    boxes.extend(beside);
    boxes
}

fn controls(
    commands: &mut Commands,
    fonts: &UiFonts,
    root: Entity,
    lang: Lang,
    (tab, at_table): (ChatTab, bool),
    filter: &TabFilter,
    inks: Inks,
) -> Vec<Control> {
    let grid = commands
        .spawn((
            Node {
                display: Display::Grid,
                // A phone's low glass has the width for all of them in two rows.
                grid_template_columns: vec![RepeatedGridTrack::flex(
                    if super::super::zoom::a_sheet() { 4 } else { 2 },
                    1.0,
                )],
                row_gap: zpx(6.0),
                column_gap: zpx(6.0),
                ..default()
            },
            Pickable::IGNORE,
        ))
        .id();
    commands.entity(root).add_child(grid);
    let mut controls = Vec::new();
    for (kind, phrase) in choices(tab, at_table) {
        let mark = commands
            .spawn((
                icon_tf(fonts, z(11.0)),
                Node {
                    width: zpx(13.0),
                    flex_shrink: 0.0,
                    ..default()
                },
                Pickable::IGNORE,
            ))
            .id();
        let label = commands
            .spawn((
                Text::new(phrase.text(lang)),
                tf(fonts, z(12.5)),
                if super::super::zoom::a_sheet() {
                    Node {
                        // The box's whole width: a hyphen is a place to
                        // break, and a text that may shrink breaks there
                        // first.
                        flex_grow: 1.0,
                        flex_basis: px(0.0),
                        min_width: zpx(0.0),
                        ..default()
                    }
                } else {
                    Node {
                        min_width: zpx(0.0),
                        ..default()
                    }
                },
                Pickable::IGNORE,
            ))
            .id();
        let button = commands
            .spawn((
                UiButton,
                ChatPress::Filter(kind),
                Node {
                    min_height: fpx(36.0),
                    min_width: zpx(0.0),
                    padding: UiRect::axes(zpx(8.0), zpx(4.0)),
                    column_gap: zpx(6.0),
                    align_items: AlignItems::Center,
                    border: UiRect::all(zpx(1.0)),
                    border_radius: BorderRadius::all(zpx(crate::shellkit::tokens::RADIUS_CONTROL)),
                    ..default()
                },
            ))
            .add_children(&[mark, label])
            .id();
        commands.entity(grid).add_child(button);
        let control = Control {
            kind,
            button,
            mark,
            label,
        };
        control.paint(commands, control.enabled(filter), inks);
        controls.push(control);
    }
    controls
}

/// A custom filter may deliberately hide the tab's own channel. Explain
/// that state instead of claiming the player has never received messages. A
/// person's and a group's tab cannot be hidden from itself.
pub(super) fn hidden_channel(tab: ChatTab, filter: &TabFilter) -> Option<FilterKind> {
    match tab {
        ChatTab::Global if !filter.global => Some(FilterKind::Global),
        ChatTab::Table if !filter.table => Some(FilterKind::Table),
        ChatTab::Team if !filter.team => Some(FilterKind::Team),
        _ => None,
    }
}

pub(super) fn hidden_notice(
    commands: &mut Commands,
    fonts: &UiFonts,
    lang: Lang,
    tab: ChatTab,
    inks: Inks,
) -> Entity {
    let bg = inks.accent.with_alpha(0.09);
    commands
        .spawn((
            UiButton,
            ChatPress::RevealChannel(tab),
            Node {
                align_items: AlignItems::Center,
                column_gap: zpx(8.0),
                flex_shrink: 0.0,
                min_height: least(),
                padding: UiRect::axes(zpx(9.0), zpx(7.0)),
                border_radius: BorderRadius::all(zpx(crate::shellkit::tokens::RADIUS_CONTROL)),
                ..default()
            },
            BackgroundColor(bg),
            Feel::new(bg),
            children![
                (
                    Text::new(glyph::EYE_SLASH.to_string()),
                    icon_tf(fonts, z(11.0)),
                    TextColor(inks.accent),
                    Pickable::IGNORE
                ),
                (
                    Text::new(ChatPhrase::ChannelHidden.text(lang)),
                    tf(fonts, z(11.5)),
                    TextColor(inks.ink),
                    Node {
                        min_width: zpx(0.0),
                        flex_grow: 1.0,
                        ..default()
                    },
                    Pickable::IGNORE,
                ),
                (
                    Text::new(ChatPhrase::RevealMessages.text(lang)),
                    tf_bold(fonts, z(11.5)),
                    TextColor(inks.accent),
                    Node {
                        min_width: zpx(0.0),
                        ..default()
                    },
                    Pickable::IGNORE,
                )
            ],
        ))
        .id()
}

/// The tab's filter dialog (§3.5): a small sheet over the panel, a box per
/// kind of line and the timestamps, Reset and Done.
#[allow(clippy::too_many_arguments, clippy::too_many_lines)] // one part, top to bottom
pub(super) fn filter_dialog(
    mut commands: Commands,
    host: Res<SocialHost>,
    ui: Res<ChatUi>,
    fonts: Res<UiFonts>,
    settings: Option<Res<crate::settings::ClientSettings>>,
    phase: Option<Res<State<DuelPhase>>>,
    roots: Query<Entity, With<FilterDialog>>,
    mut drawn: Local<Option<MountedFilters>>,
    zoom: Res<super::super::zoom::Zoom>,
) {
    let _zoom = super::super::zoom::Scope::new(*zoom);
    let Some((machine, tab)) = host.machine().zip(ui.filters) else {
        for root in &roots {
            commands.entity(root).try_despawn();
        }
        *drawn = None;
        return;
    };
    let filter = machine.prefs().filter(tab);
    let lang = settings.as_ref().map_or(Lang::En, |s| Lang::of(&s.lang));
    let at_table =
        phase.is_some_and(|p| matches!(*p.get(), DuelPhase::Playing | DuelPhase::Finished));
    let inks = if at_table { TABLE_INKS } else { LOBBY_INKS };
    let key = (tab, lang, at_table);
    if let Some(shown) = drawn.as_mut()
        && shown.key == key
        && !roots.is_empty()
    {
        if shown.filter != filter {
            for control in &shown.controls {
                let on = control.enabled(&filter);
                if on != control.enabled(&shown.filter) {
                    control.paint(&mut commands, on, inks);
                }
            }
            shown.filter = filter;
        }
        return;
    }
    for root in &roots {
        commands.entity(root).try_despawn();
    }
    let root = commands
        .spawn((
            FilterDialog,
            ChatSurface,
            Pickable::default(),
            crate::shellkit::role::Role::Opaque,
            RelativeCursorPosition::default(),
            Node {
                position_type: PositionType::Absolute,
                left: if at_table {
                    Val::Auto
                } else {
                    Val::Percent(5.0)
                },
                right: if at_table {
                    Val::Percent(5.0)
                } else {
                    Val::Auto
                },
                bottom: Val::Percent(16.0),
                width: zpx(if super::super::zoom::a_sheet() {
                    900.0
                } else {
                    410.0
                }),
                max_width: Val::Percent(90.0),
                flex_direction: FlexDirection::Column,
                row_gap: zpx(6.0),
                padding: UiRect::all(zpx(14.0)),
                border: UiRect::all(zpx(1.0)),
                border_radius: BorderRadius::all(zpx(crate::shellkit::tokens::RADIUS_PANEL)),
                overflow: Overflow::clip(),
                ..default()
            },
            BackgroundColor(Color::NONE),
            crate::shellkit::glass::ground_of(
                inks.hour.look(),
                crate::shellkit::glass::Density::Solid,
            ),
            crate::shellkit::glass::rim_of(inks.hour.look()),
            crate::shellkit::surfaces::elevation_popover(),
            stacked(45),
        ))
        .id();
    let title = commands
        .spawn((
            Text::new(ChatPhrase::FilterTitle.fill(lang, &[tab_name(tab, lang)])),
            tf_bold(&fonts, z(13.0)),
            TextColor(inks.ink),
            Pickable::IGNORE,
        ))
        .id();
    commands.entity(root).add_child(title);
    let controls = controls(
        &mut commands,
        &fonts,
        root,
        lang,
        (tab, at_table),
        &filter,
        inks,
    );
    *drawn = Some(MountedFilters {
        key,
        filter,
        controls,
    });
    let note = commands
        .spawn((
            Text::new(ChatPhrase::FilterNote.text(lang)),
            tf_italic(&fonts, z(11.0)),
            TextColor(inks.soft),
            Pickable::IGNORE,
        ))
        .id();
    let buttons = commands
        .spawn((
            Node {
                width: Val::Percent(100.0),
                flex_direction: FlexDirection::Row,
                align_items: AlignItems::Center,
                column_gap: zpx(8.0),
                margin: UiRect::top(zpx(4.0)),
                ..default()
            },
            Pickable::IGNORE,
        ))
        .id();
    let action_btn = |commands: &mut Commands, label: &str, press: ChatPress, primary: bool| {
        let bg = if primary {
            inks.accent.with_alpha(0.22)
        } else {
            inks.hour.look().control
        };
        let border = if primary { inks.accent } else { inks.line };
        commands
            .spawn((
                UiButton,
                press,
                Node {
                    flex_grow: 1.0,
                    flex_basis: zpx(0.0),
                    min_height: fpx(32.0),
                    padding: UiRect::axes(zpx(10.0), zpx(5.0)),
                    border: UiRect::all(zpx(1.0)),
                    border_radius: BorderRadius::all(zpx(crate::shellkit::tokens::RADIUS_CONTROL)),
                    align_items: AlignItems::Center,
                    justify_content: JustifyContent::Center,
                    ..default()
                },
                BackgroundColor(bg),
                BorderColor::all(border),
                crate::shellkit::surfaces::elevation_control(),
                Feel::tinting_to(bg, crate::shellkit::tokens::HOVER),
                crate::ambience::FeelBorder {
                    rest: border,
                    hot: inks.accent,
                    press: inks.accent,
                },
                crate::ambience::FeelShadow,
                children![(
                    Text::new(label.to_string()),
                    tf(&fonts, z(12.0)),
                    TextColor(inks.ink),
                    Pickable::IGNORE,
                )],
            ))
            .id()
    };
    let reset = action_btn(
        &mut commands,
        ChatPhrase::Reset.text(lang),
        ChatPress::FilterReset,
        false,
    );
    let done = action_btn(
        &mut commands,
        ChatPhrase::Done.text(lang),
        ChatPress::FilterDone,
        true,
    );
    let rim = commands
        .spawn(super::super::glass::layer(
            inks.hour,
            super::super::glass::Glass::Panel,
            zpx(crate::shellkit::tokens::RADIUS_PANEL),
        ))
        .id();
    commands.entity(buttons).add_children(&[reset, done]);
    let compact = head::text_button(
        &mut commands,
        &fonts,
        ChatPhrase::CompactChat.text(lang),
        ChatPress::Compact,
        &inks,
    );
    commands
        .entity(root)
        .add_children(&[compact, note, buttons, rim]);
}
