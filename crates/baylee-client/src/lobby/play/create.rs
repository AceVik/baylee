//! Table identity, access and seats first, then the starting rules. On a
//! wide desktop these are parallel columns under the assistant. Editing a
//! running room keeps its single column and fixed clock.

#[allow(clippy::wildcard_imports)] // the Play screen's own vocabulary
use super::*;
mod archenemy;
mod inputs;
mod overview;
use crate::lobby::form::{self, Tone};
use baylee_client_core::assistant::Filled;
use baylee_core::preset::LoopPolicy;

/// Returns `(icon, accent_color, subtitle)` for each table `Template`.
fn template_visuals(template: Template, lang: Lang) -> (char, Color, &'static str) {
    match template {
        Template::Commander => (
            crate::hud::glyph::CROWN,
            tokens::GOLD,
            Phrase::CreateTemplateCommander.text(lang),
        ),
        Template::Duel => (
            '\u{f6de}',
            tokens::ACCENT,
            Phrase::CreateTemplateDuel.text(lang),
        ),
        Template::FiveLand => (
            crate::hud::glyph::ENERGY,
            Color::srgb(0.38, 0.84, 0.56),
            Phrase::CreateTemplateFiveLand.text(lang),
        ),
        Template::Mixed => (
            '\u{f074}',
            Color::srgb(0.74, 0.56, 0.96),
            Phrase::CreateTemplateMixed.text(lang),
        ),
        Template::TwoHeadedGiant => (
            '\u{f0c0}',
            Color::srgb(0.35, 0.79, 1.0),
            Phrase::CreateTemplateGiant.text(lang),
        ),
    }
}

/// Whether the form stands its captions over their controls: the frames
/// `lobby::form` stacks.
fn stacked(kit: Kit) -> bool {
    matches!(kit.m.frame, ShellFrame::Phone | ShellFrame::Compact)
}

fn split(kit: Kit, state: &LobbyState) -> bool {
    matches!(state.play.sheet, Some((_, false)))
        && matches!(kit.m.frame, ShellFrame::Wide | ShellFrame::Vast)
        && !kit.m.touch()
}

/// What stands on a template's tile: its mark on a disc of its colour over
/// its `name`, and a check in the corner of the chosen one.
fn tile_inside(
    commands: &mut Commands,
    kit: Kit,
    face: Entity,
    (glyph, colour): (char, Color),
    name: &str,
    on: bool,
) {
    let disc = commands
        .spawn((
            Node {
                width: kit.m.px(24.0),
                height: kit.m.px(24.0),
                align_items: AlignItems::Center,
                justify_content: JustifyContent::Center,
                border_radius: BorderRadius::all(px_fixed(tokens::RADIUS_PILL)),
                flex_shrink: 0.0,
                ..default()
            },
            BackgroundColor(colour.with_alpha(if on { 0.24 } else { 0.12 })),
            Pickable::IGNORE,
        ))
        .id();
    let mark = commands
        .spawn((
            Text::new(glyph.to_string()),
            crate::hud::icon_tf(kit.fonts, kit.m.small),
            TextColor(colour),
            Pickable::IGNORE,
        ))
        .id();
    commands.entity(disc).add_child(mark);
    let words = controls::label(
        commands,
        kit,
        name,
        kit.m.small * 1.08,
        if on { tokens::INK } else { tokens::MUTED },
    );
    form::fit_label(commands, words, Justify::Center);
    commands.entity(face).add_children(&[disc, words]);
    if on {
        // The check in the tile's corner, out of the flow: the name keeps
        // the tile's whole width.
        let tick = commands
            .spawn((
                Text::new(crate::hud::glyph::CHECK.to_string()),
                crate::hud::icon_tf(kit.fonts, kit.m.small * 0.85),
                TextColor(tokens::ACCENT),
                Node {
                    position_type: PositionType::Absolute,
                    top: kit.m.px(6.0),
                    right: kit.m.px(8.0),
                    ..default()
                },
                Pickable::IGNORE,
            ))
            .id();
        commands.entity(face).add_child(tick);
    }
}

/// One template's tile: its mark over its name, lit when it is the chosen
/// one, and saying what it brings on hover.
fn template_tile(
    commands: &mut Commands,
    kit: Kit,
    lang: Lang,
    template: Template,
    on: bool,
) -> Entity {
    let (glyph, colour, about) = template_visuals(template, lang);
    // The chosen tile's border is a pixel wider; its padding gives the pixel
    // back, so nothing in it or beside it moves.
    let extra = if on { 1.0 } else { 0.0 };
    let face = commands
        .spawn((
            Role::Segment,
            Node {
                width: percent(100),
                min_height: px_fixed(kit.m.control * if kit.m.touch() { 1.1 } else { 1.4 }),
                flex_grow: 1.0,
                flex_direction: FlexDirection::Column,
                row_gap: kit.m.px(2.0),
                padding: UiRect::axes(
                    px_fixed((kit.m.scaled(8.0) - extra).max(0.0)),
                    px_fixed((kit.m.scaled(5.0) - extra).max(0.0)),
                ),
                align_items: AlignItems::Center,
                justify_content: JustifyContent::Center,
                border: UiRect::all(px_fixed(1.0 + extra)),
                border_radius: BorderRadius::all(px_fixed(tokens::RADIUS_CONTROL)),
                ..default()
            },
            BackgroundColor(if on {
                tokens::SELECTED
            } else {
                tokens::CONTROL
            }),
            BackgroundGradient::from(LinearGradient::to_bottom(vec![
                ColorStop::new(colour.with_alpha(if on { 0.24 } else { 0.075 }), percent(0)),
                ColorStop::new(tokens::PANEL.with_alpha(0.86), percent(100)),
            ])),
            BorderColor::all(if on { colour } else { tokens::BORDER }),
            surfaces::elevation_control(),
            crate::ambience::Feel {
                lift: 0.0,
                ..crate::ambience::Feel::new(if on {
                    tokens::SELECTED
                } else {
                    tokens::CONTROL
                })
            },
            crate::ambience::FeelBorder {
                rest: if on { colour } else { tokens::BORDER },
                hot: colour.with_alpha(0.88),
                press: tokens::PRIMARY_EDGE,
            },
            crate::ambience::FeelShadow,
            crate::ambience::ClickPulse::secondary(&crate::shellkit::look::TAVERN),
        ))
        .id();
    tile_inside(
        commands,
        kit,
        face,
        (glyph, colour),
        template.phrase().text(lang),
        on,
    );
    let hit = controls::hit(
        commands,
        kit,
        face,
        Press::Play(PlayPress::Template(template)),
    );
    // Holding another tile can preview it without changing the draft.
    commands
        .entity(hit)
        .insert(super::super::hint::HoverHint(about.to_string()))
        .entry::<Node>()
        .and_modify(|mut node| {
            node.width = percent(100);
            node.flex_grow = 1.0;
        });
    orders::item(
        commands,
        hit,
        &orders::CREATE,
        "templates",
        template as usize,
    );
    hit
}

/// The eye and the sliding switch share a single hit target and focus stop.
fn spectator_toggle(commands: &mut Commands, kit: Kit, state: &LobbyState, on: bool) -> Entity {
    let hit = controls::toggle(commands, kit, on, Press::Play(PlayPress::Spectators));
    let (glyph, tip, color) = if on {
        (crate::hud::glyph::EYE, Phrase::TableWatchOn, tokens::ACCENT)
    } else {
        (
            crate::hud::glyph::EYE_SLASH,
            Phrase::TableWatchOff,
            tokens::MUTED,
        )
    };
    let icon = commands
        .spawn((
            Text::new(glyph.to_string()),
            crate::hud::icon_tf(kit.fonts, kit.m.text),
            TextColor(color),
            Node {
                width: kit.m.px(26.),
                ..default()
            },
            Pickable::IGNORE,
        ))
        .id();
    commands
        .entity(hit)
        .insert_children(0, &[icon])
        .entry::<Node>()
        .and_modify(move |mut node| {
            node.column_gap = kit.m.px(8.);
            node.margin.left = Val::Auto;
        });
    if kit.m.touch() || split(kit, state) {
        // Keep the text, eye and switch in one target. Both states reserve
        // the same space so toggling never moves the player count buttons.
        let label = controls::label(commands, kit, tip.text(kit.lang()), kit.m.small, color);
        form::fit_label(commands, label, Justify::Left);
        commands
            .entity(label)
            .entry::<Node>()
            .and_modify(move |mut n| {
                n.width = if kit.m.touch() { kit.m.px(160.) } else { px(0) };
                n.flex_grow = 1.;
            });
        commands.entity(hit).insert_children(1, &[label]);
        if split(kit, state) {
            commands.entity(hit).entry::<Node>().and_modify(|mut n| {
                n.width = percent(100);
            });
        }
    } else {
        controls::attach_tooltip(commands, hit, kit, tip.text(kit.lang()));
    }
    orders::stop(commands, hit, &orders::CREATE, "spectators");
    create_assist::mark_after(
        commands,
        kit,
        kit.lang(),
        hit,
        create_assist::marked(state, Filled::Spectators),
    );
    hit
}

fn loops(
    commands: &mut Commands,
    kit: Kit,
    policy: LoopPolicy,
    caption: &[Entity],
    columns: bool,
) -> Entity {
    let policies = [
        LoopPolicy::Off,
        LoopPolicy::RunOnceThenBreak,
        LoopPolicy::CompRulesDraw,
    ];
    let at = policies
        .iter()
        .position(|p| *p == policy)
        .unwrap_or_default();
    let choices = controls::segmented(
        commands,
        kit,
        &[
            Phrase::TableLoopsOff.text(kit.lang()),
            Phrase::TableLoopsBreak.text(kit.lang()),
            Phrase::TableLoopsDraw.text(kit.lang()),
        ],
        at,
        |i| Press::Play(PlayPress::LoopPolicy(policies[i])),
    );
    orders::items_of(commands, choices, &orders::CREATE, "loops");
    let help = [
        Phrase::TableLoopsOffHint,
        Phrase::TableLoopsBreakHint,
        Phrase::TableLoopsDrawHint,
    ][at];
    let hint = form::status(commands, kit, Tone::Plain, help.text(kit.lang()));
    overview::row(commands, kit, columns, caption, &[choices, hint])
}

/// What the table holds a deck to, in the line the room will say of it, and
/// the way to change it.
fn table_rules(
    commands: &mut Commands,
    kit: Kit,
    state: &LobbyState,
    draft: &TableDraft,
    columns: bool,
) -> Entity {
    let caption = form::caption(commands, kit, Phrase::RulesFormats.text(kit.lang()));
    let open = controls::button(
        commands,
        kit,
        Phrase::RulesOpen.text(kit.lang()),
        Weight::Secondary,
        Live::Yes,
        None,
        Press::Room(crate::lobby::room::RoomPress::OpenLists),
    );
    orders::stop(commands, open, &orders::CREATE, "rules");
    let said = state.lobby.draft_rules_line(draft);
    let said = form::status(commands, kit, Tone::Plain, &said);
    overview::row(commands, kit, columns, &[caption], &[open, said])
}

/// Keep the table and game settings visually separate.
fn section(commands: &mut Commands, kit: Kit, rows: &[Entity], accent: Color) -> Entity {
    let compact = stacked(kit) || kit.m.touch();
    commands
        .spawn((
            Node {
                width: percent(100),
                flex_direction: FlexDirection::Column,
                row_gap: kit.m.px(if compact { 10. } else { 12. }),
                padding: UiRect::all(kit.m.px(if compact { 12. } else { 16. })),
                min_width: px_fixed(0.),
                border: UiRect::all(px_fixed(1.)),
                border_radius: BorderRadius::all(px_fixed(tokens::RADIUS_PANEL)),
                flex_shrink: 0.,
                ..default()
            },
            BackgroundColor(tokens::PANEL.with_alpha(0.82)),
            BackgroundGradient::from(LinearGradient::to_bottom(vec![
                ColorStop::new(accent.with_alpha(0.085), percent(0)),
                ColorStop::new(Color::NONE, percent(48)),
            ])),
            BorderColor::all(accent.with_alpha(0.28)),
            Pickable::IGNORE,
        ))
        .add_children(rows)
        .id()
}

/// The Create-table sheet (§5), and the same sheet over an open room
/// (`editing`): the room's rules, applied.
#[allow(clippy::too_many_lines, clippy::too_many_arguments)] // one sheet, top to bottom
pub(super) fn create_sheet(
    commands: &mut Commands,
    root: Entity,
    state: &LobbyState,
    metrics: Metrics,
    kit: Kit,
    draft: &TableDraft,
    editing: bool,
    scrolled: &Scrolled,
) {
    let (kit, metrics) = form::table_targets(kit, metrics);
    let lobby = &state.lobby;
    let lang = lobby.lang();
    let stacked = stacked(kit);
    let columns = split(kit, state);
    let (_, accent, description) = template_visuals(draft.template, lang);
    let mut body = Vec::new();
    // A row's caption, with the assistant's mark when its last answer set
    // the row's field.
    let marked = |commands: &mut Commands, text: &str, field: Filled| {
        create_assist::caption(
            commands,
            kit,
            lang,
            text,
            create_assist::marked(state, field),
        )
    };

    // ---- The assistant: words into the form (`assistant::table`)
    let mut beside = None;
    if create_assist::shown(editing) {
        let assistant = create_assist::block(commands, state, metrics, kit);
        if !stacked
            && state
                .assist
                .off(baylee_client_core::assistant::Task::Table)
                .is_some()
        {
            beside = Some(assistant);
        } else {
            body.push(assistant);
        }
    }
    let mut group = Vec::new();
    if !editing {
        group.push(overview::heading(
            commands,
            kit,
            crate::hud::glyph::CHAIR,
            Phrase::RoomTitle,
            tokens::ACCENT,
        ));
        if columns {
            group.push(overview::seats(commands, kit, draft, accent));
        }
        group.push(overview::summary(commands, kit, state, draft));
    }

    // ---- Name
    let name_field = text_field(
        commands,
        kit.fonts,
        metrics,
        "",
        &FieldLook {
            buffer: lobby.buffer(Field::RoomName),
            focused: lobby.focus() == Field::RoomName,
            mask: None,
            press: Press::Shared(SharedPress::Focus(Field::RoomName)),
            lead: Some('\u{f015}'),
            hint: None,
            tail: None,
        },
    );
    orders::field(commands, name_field, &orders::CREATE, "name");
    let caption = marked(commands, Phrase::SheetName.text(lang), Filled::Name);
    group.push(overview::row(
        commands,
        kit,
        columns,
        &caption,
        &[name_field],
    ));

    // ---- Players and spectator access
    let giant = draft.template == Template::TwoHeadedGiant;
    let players = if giant {
        controls::label(commands, kit, "2 vs 2", kit.m.text, tokens::INK)
    } else if kit.m.frame == ShellFrame::Compact {
        // Seven counts do not fit an upright page; a phone held sideways
        // has the width, and one tap instead of six.
        controls::stepper(
            commands,
            kit,
            &draft.players.to_string(),
            Press::Play(PlayPress::StepPlayers(false)),
            Press::Play(PlayPress::StepPlayers(true)),
        )
    } else {
        let range = if draft.archenemy().is_some() {
            3..=4
        } else {
            2..=8
        };
        let first = *range.start();
        let counts: Vec<String> = range.map(|n| n.to_string()).collect();
        let items: Vec<&str> = counts.iter().map(String::as_str).collect();
        controls::segmented(
            commands,
            kit,
            &items,
            draft.players.saturating_sub(first),
            |i| Press::Play(PlayPress::Players(i + first)),
        )
    };
    if !giant {
        orders::items_of(commands, players, &orders::CREATE, "players");
    }
    let caption = marked(commands, Phrase::SheetPlayers.text(lang), Filled::Players);
    let player_row = if state.can_play_online() && !editing {
        let watchable = draft.watchable(lobby.field(Field::RoomPassword));
        let watch = spectator_toggle(commands, kit, state, watchable);
        if columns || (stacked && kit.m.touch()) {
            overview::row(commands, kit, columns, &caption, &[players, watch])
        } else {
            commands
                .entity(players)
                .entry::<Node>()
                .and_modify(|mut node| {
                    node.flex_grow = 1.;
                    node.min_width = px(0);
                });
            let line = form::beside(commands, kit, &[players, watch]);
            form::row_with(commands, kit, &caption, &[line])
        }
    } else {
        overview::row(commands, kit, columns, &caption, &[players])
    };
    group.push(player_row);

    if state.can_play_online() {
        let password = text_field(
            commands,
            kit.fonts,
            metrics,
            "",
            &FieldLook {
                buffer: lobby.buffer(Field::RoomPassword),
                focused: lobby.focus() == Field::RoomPassword,
                mask: Some(Masked {
                    field: Some(Field::RoomPassword),
                    shown: lobby.showing(Field::RoomPassword),
                }),
                press: Press::Shared(SharedPress::Focus(Field::RoomPassword)),
                lead: Some(crate::hud::glyph::LOCK),
                hint: Some(Phrase::SheetNoPassword.text(lang)),
                tail: None,
            },
        );
        orders::field(commands, password, &orders::CREATE, "password");
        let access = form::caption(commands, kit, Phrase::CreateAccess.text(lang));
        group.push(overview::row(
            commands,
            kit,
            columns,
            &[access],
            &[password],
        ));
    }
    let identity = section(commands, kit, &group, tokens::ACCENT);
    group.clear();

    // Game settings.
    if !editing {
        group.push(overview::heading(
            commands,
            kit,
            crate::hud::glyph::GEAR,
            Phrase::RoomRules,
            tokens::GOLD,
        ));
    }
    let tiles = commands
        .spawn((
            Node {
                display: Display::Grid,
                width: percent(100),
                grid_template_columns: vec![RepeatedGridTrack::flex(
                    if stacked { 2 } else { 5 },
                    1.0,
                )],
                column_gap: kit.m.px(12.0),
                row_gap: kit.m.px(12.0),
                ..default()
            },
            Pickable::IGNORE,
        ))
        .id();
    for template in Template::ALL {
        let tile = template_tile(commands, kit, lang, template, draft.template == template);
        commands.entity(tiles).add_child(tile);
    }
    let caption = marked(commands, Phrase::SheetTemplate.text(lang), Filled::Template);
    let mut choices = vec![tiles];
    if giant || kit.m.touch() || !editing {
        choices.push(form::status(commands, kit, Tone::Plain, description));
    }
    group.push(overview::row(commands, kit, columns, &caption, &choices));

    if !giant && (draft.game_type.is_none() || draft.hidden_division().is_some()) {
        let label = draft.hidden_division().map_or_else(
            || Phrase::SwitchOff.text(lang).to_owned(),
            |d| {
                d.sizes
                    .iter()
                    .map(u8::to_string)
                    .collect::<Vec<_>>()
                    .join(" + ")
            },
        );
        let sizes = controls::stepper(
            commands,
            kit,
            &label,
            Press::Play(PlayPress::HiddenSizes(false)),
            Press::Play(PlayPress::HiddenSizes(true)),
        );
        orders::items_of(commands, sizes, &orders::CREATE, "hidden-sizes");
        let caption = form::caption(commands, kit, Phrase::HiddenTeams.text(lang));
        group.push(overview::row(commands, kit, columns, &[caption], &[sizes]));
        if let Some(settings) = draft.hidden_division() {
            let window = controls::stepper(
                commands,
                kit,
                &settings.top_cards.to_string(),
                Press::Play(PlayPress::HiddenWindow(false)),
                Press::Play(PlayPress::HiddenWindow(true)),
            );
            orders::items_of(commands, window, &orders::CREATE, "hidden-window");
            let caption = form::caption(commands, kit, Phrase::HiddenWindow.text(lang));
            let hint = form::status(
                commands,
                kit,
                Tone::Plain,
                Phrase::HiddenTeamsHint.text(lang),
            );
            group.push(overview::row(
                commands,
                kit,
                columns,
                &[caption],
                &[window, hint],
            ));
        }
    }

    if !giant && (draft.game_type.is_none() || draft.archenemy().is_some()) {
        archenemy::rows(commands, kit, lang, draft, columns, &mut group);
    }
    if draft.archenemy().is_none() {
        group.push(inputs::life(commands, kit, metrics, state, draft));
    }
    if state.can_play_online() && !editing {
        group.push(inputs::clock(commands, kit, metrics, state, draft));
    }
    group.push(inputs::mulligans(commands, kit, metrics, state, draft));
    let caption = marked(commands, Phrase::CreateLoops.text(lang), Filled::Loops);
    group.push(loops(commands, kit, draft.loop_policy, &caption, columns));
    group.push(table_rules(commands, kit, state, draft, columns));
    let rules = section(commands, kit, &group, tokens::GOLD);
    if columns {
        body.push(
            commands
                .spawn((
                    Node {
                        display: Display::Grid,
                        width: percent(100),
                        grid_template_columns: vec![GridTrack::flex(36.), GridTrack::flex(64.)],
                        column_gap: kit.m.px(16.),
                        flex_shrink: 0.,
                        ..default()
                    },
                    Pickable::IGNORE,
                ))
                .add_children(&[identity, rules])
                .id(),
        );
    } else {
        body.extend([identity, rules]);
    }

    let cancel = controls::button(
        commands,
        kit,
        Phrase::SheetCancel.text(lang),
        Weight::Secondary,
        Live::Yes,
        None,
        Press::Play(PlayPress::CloseSheet),
    );
    let open = controls::button_with_icon(
        commands,
        kit,
        if editing {
            crate::hud::glyph::CHECK
        } else {
            crate::hud::glyph::PLUS
        },
        if editing {
            Phrase::SheetApply
        } else {
            Phrase::SheetOpenTable
        }
        .text(lang),
        Weight::Primary,
        if let Some(reason) = inputs::invalid(state) {
            Live::No(reason.text(lang))
        } else if lobby.busy() {
            Live::No(Phrase::VeilTalking.text(lang))
        } else {
            Live::Yes
        },
        Some("Enter"),
        Press::Play(PlayPress::Open),
    );
    orders::stop(commands, cancel, &orders::CREATE, "cancel");
    orders::stop(commands, open, &orders::CREATE, "open");
    let title = if editing {
        Phrase::SheetEditRules
    } else {
        Phrase::CreateTable
    }
    .text(lang);
    let status = format!(
        "{}  ·  {}",
        draft.template.phrase().text(lang),
        Phrase::SeatCount.fill(lang, &[&draft.players.to_string()])
    );
    let mut header = surfaces::SheetHeader::new(title)
        .icon_colored(
            if editing {
                crate::hud::glyph::GEAR
            } else {
                crate::hud::glyph::CHAIR
            },
            accent,
        )
        .subtitle_colored(&status, accent);
    if let Some(button) = beside {
        header = header.beside(button);
    }
    let surface = surfaces::sheet_box_headed(
        commands,
        form::table_sheet(kit),
        SheetWidth::Medium,
        header.close(Press::Play(PlayPress::CloseSheet)),
        &body,
        &[cancel, open],
        (
            Scrollable(List::TableRules),
            ScrollPosition(Vec2::new(0.0, scrolled.get(List::TableRules))),
        ),
    );
    commands
        .entity(surface)
        .insert(BackgroundColor(Color::srgb(0.028, 0.049, 0.075)))
        .entry::<Node>()
        .and_modify(move |mut n| {
            if !stacked {
                n.width = kit.m.px(if columns {
                    1140.
                } else if kit.m.touch() {
                    1056.
                } else {
                    880.
                });
            }
        });
    let scrim = surfaces::sheet(commands, surface);
    commands
        .entity(scrim)
        .insert(Press::Play(PlayPress::CloseSheet));
    commands
        .entity(surface)
        .insert(Press::Shared(SharedPress::PickerNothing));
    commands.entity(root).add_child(scrim);
}
