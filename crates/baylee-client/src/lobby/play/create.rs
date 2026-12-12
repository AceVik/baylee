//! The Create-table sheet (§5): one form, read top to bottom (`lobby::form`),
//! with the primary settings immediately accessible.
//!
//! Name, players, template and what the template brings; the access and the
//! clock of an online table. *Adjust* opens the free mulligans and the
//! loop rule in a box inside its own row. The same sheet edits the rules of
//! an open room (**Apply**), without the assistant and the clock.

#[allow(clippy::wildcard_imports)] // the Play screen's own vocabulary
use super::*;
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
    }
}

/// Whether the form stands its captions over their controls: the frames
/// `lobby::form` stacks.
fn stacked(kit: Kit) -> bool {
    matches!(kit.m.frame, ShellFrame::Phone | ShellFrame::Compact)
}

/// Holds a control to its own width in a line it shares with words: the
/// words give way, the control never wraps or shrinks.
fn hold(commands: &mut Commands, control: Entity) {
    commands
        .entity(control)
        .entry::<Node>()
        .and_modify(|mut node| node.flex_shrink = 0.0);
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
                min_height: px_fixed(kit.m.control * 1.4),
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
            crate::ambience::ClickPulse::secondary(),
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

/// A setting inside the Adjust box: its words (and the assistant's mark)
/// at one end, its control at the other.
fn setting(commands: &mut Commands, kit: Kit, words: &[Entity], control: Entity) -> Entity {
    let line = commands
        .spawn((
            Node {
                flex_grow: 1.0,
                flex_basis: px(0),
                min_width: px(0),
                min_height: px_fixed(kit.m.hit),
                align_items: AlignItems::Center,
                justify_content: JustifyContent::SpaceBetween,
                column_gap: kit.m.px(8.0),
                row_gap: kit.m.px(4.0),
                // Only a window too narrow for both lets the control go
                // under its words.
                flex_wrap: if stacked(kit) {
                    FlexWrap::Wrap
                } else {
                    FlexWrap::NoWrap
                },
                ..default()
            },
            Pickable::IGNORE,
        ))
        .id();
    let lead = commands
        .spawn((
            Node {
                align_items: AlignItems::Center,
                column_gap: kit.m.px(6.0),
                ..default()
            },
            Pickable::IGNORE,
        ))
        .id();
    commands.entity(lead).add_children(words);
    commands.entity(line).add_children(&[lead, control]);
    line
}

/// The same arrangement for both shortcuts: common values at the left,
/// fine adjustments at the right. Stack the two controls on narrow sheets.
fn with_presets(
    commands: &mut Commands,
    kit: Kit,
    presets: Entity,
    stepper: Entity,
) -> Vec<Entity> {
    if stacked(kit) {
        return vec![presets, stepper];
    }
    hold(commands, stepper);
    commands
        .entity(presets)
        .entry::<Node>()
        .and_modify(|mut n| {
            n.flex_grow = 1.;
            n.flex_basis = px(0);
            n.min_width = px(0);
        });
    vec![form::beside(commands, kit, &[presets, stepper])]
}

fn life_controls(commands: &mut Commands, kit: Kit, life: i32) -> Vec<Entity> {
    const VALUES: [i32; 6] = [20, 25, 30, 40, 60, 100];
    let labels = VALUES.map(|v| v.to_string());
    let presets = controls::segmented(
        commands,
        kit,
        &labels.each_ref().map(String::as_str),
        VALUES
            .iter()
            .position(|v| *v == life)
            .unwrap_or(VALUES.len()),
        |at| Press::Play(PlayPress::LifePreset(VALUES[at])),
    );
    orders::items_of(commands, presets, &orders::CREATE, "life-presets");
    // Align the two pairs of +/- buttons with the clock's longest standard value.
    let stepper = controls::stepper_room(
        commands,
        kit,
        &life.to_string(),
        Phrase::ClockUntimed.text(kit.lang()),
        Press::Play(PlayPress::Life(-1)),
        Press::Play(PlayPress::Life(1)),
    );
    orders::items_of(commands, stepper, &orders::CREATE, "life");
    with_presets(commands, kit, presets, stepper)
}

/// Take indices from this gateway, even when it reorders or omits presets.
fn clock_controls(
    commands: &mut Commands,
    kit: Kit,
    clocks: &[model::ClockPreset],
    current: usize,
    stepper: Entity,
) -> Vec<Entity> {
    let choices: Vec<_> = [30, 60, 180, 600, 0]
        .into_iter()
        .filter_map(|secs| clocks.iter().position(|c| c.decide_secs == secs))
        .collect();
    if choices.len() < 2 {
        return vec![stepper];
    }
    let labels: Vec<_> = choices
        .iter()
        .map(|&i| model::clock_duration(kit.lang(), &clocks[i]))
        .collect();
    let labels: Vec<_> = labels.iter().map(String::as_str).collect();
    let presets = controls::segmented(
        commands,
        kit,
        &labels,
        choices
            .iter()
            .position(|i| *i == current)
            .unwrap_or(choices.len()),
        |at| Press::Play(PlayPress::ClockPreset(choices[at])),
    );
    orders::items_of(commands, presets, &orders::CREATE, "clock-presets");
    with_presets(commands, kit, presets, stepper)
}

/// What *Adjust* opens: free mulligans and the loop rule with its explanation.
fn adjust_box(commands: &mut Commands, state: &LobbyState, kit: Kit, draft: &TableDraft) -> Entity {
    let lang = state.lobby.lang();
    let ink = |commands: &mut Commands, text: &str| {
        controls::label(commands, kit, text, kit.m.text, tokens::INK)
    };
    let mark = |commands: &mut Commands, field: Filled| {
        create_assist::marked(state, field).then(|| create_assist::mark(commands, kit, lang))
    };

    let mut mull_words = vec![ink(commands, Phrase::CreateMulligans.text(lang))];
    mull_words.extend(mark(commands, Filled::Mulligans));
    let mull_step = controls::stepper(
        commands,
        kit,
        &draft.mulligans.to_string(),
        Press::Play(PlayPress::Mulligans(false)),
        Press::Play(PlayPress::Mulligans(true)),
    );
    orders::items_of(commands, mull_step, &orders::CREATE, "mulligans");
    let mulligans = setting(commands, kit, &mull_words, mull_step);

    let policies = [
        LoopPolicy::Off,
        LoopPolicy::RunOnceThenBreak,
        LoopPolicy::CompRulesDraw,
    ];
    let selected = policies
        .iter()
        .position(|policy| *policy == draft.loop_policy)
        .unwrap_or(0);
    let loops = controls::segmented(
        commands,
        kit,
        &[
            Phrase::TableLoopsOff.text(lang),
            Phrase::TableLoopsBreak.text(lang),
            Phrase::TableLoopsDraw.text(lang),
        ],
        selected,
        |at| Press::Play(PlayPress::LoopPolicy(policies[at])),
    );
    orders::items_of(commands, loops, &orders::CREATE, "loops");
    let loop_words = ink(commands, Phrase::CreateLoops.text(lang));
    let loop_line = setting(commands, kit, &[loop_words], loops);
    for line in [mulligans, loop_line] {
        commands
            .entity(line)
            .entry::<Node>()
            .and_modify(|mut node| {
                node.flex_grow = 0.0;
                node.flex_basis = Val::Auto;
                node.width = percent(100);
            });
    }
    let hint = match draft.loop_policy {
        LoopPolicy::Off => Phrase::TableLoopsOffHint,
        LoopPolicy::RunOnceThenBreak => Phrase::TableLoopsBreakHint,
        LoopPolicy::CompRulesDraw => Phrase::TableLoopsDrawHint,
    };
    // Two lines high whatever it says: the longest of the three wraps, and
    // choosing a rule must not move the rows under the box.
    let hint = form::status(commands, kit, Tone::Plain, hint.text(lang));
    commands
        .entity(hint)
        .entry::<Node>()
        .and_modify(move |mut node| {
            node.min_height = px_fixed(kit.m.small * 1.35 * 2.0);
        });

    let inset = form::inset(commands, kit);
    commands
        .entity(inset)
        .add_children(&[mulligans, loop_line, hint]);
    inset
}

/// Keep related controls together, including the expanded rule editor.
fn section(commands: &mut Commands, kit: Kit, rows: &[Entity], accent: Color) -> Entity {
    commands
        .spawn((
            Node {
                width: percent(100),
                flex_direction: FlexDirection::Column,
                row_gap: kit.m.px(if stacked(kit) { 10. } else { 14. }),
                padding: UiRect::all(kit.m.px(if stacked(kit) { 12. } else { 17. })),
                border: UiRect::all(px_fixed(1.)),
                border_radius: BorderRadius::all(px_fixed(10.)),
                flex_shrink: 0.,
                ..default()
            },
            BackgroundColor(tokens::PANEL.with_alpha(0.82)),
            BackgroundGradient::from(LinearGradient::to_right(vec![
                ColorStop::new(accent.with_alpha(0.065), percent(0)),
                ColorStop::new(Color::NONE, percent(80)),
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
    let lobby = &state.lobby;
    let lang = lobby.lang();
    let phone = kit.m.frame == ShellFrame::Phone;
    let stacked = stacked(kit);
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
    group.push(form::row_with(commands, kit, &caption, &[name_field]));

    // ---- Players, and what a table of that many is
    let players = if phone {
        controls::stepper(
            commands,
            kit,
            &draft.players.to_string(),
            Press::Play(PlayPress::StepPlayers(false)),
            Press::Play(PlayPress::StepPlayers(true)),
        )
    } else {
        let counts: Vec<String> = (2..=8).map(|n| n.to_string()).collect();
        let items: Vec<&str> = counts.iter().map(String::as_str).collect();
        controls::segmented(
            commands,
            kit,
            &items,
            draft.players.saturating_sub(2),
            |i| Press::Play(PlayPress::Players(i + 2)),
        )
    };
    orders::items_of(commands, players, &orders::CREATE, "players");
    let seat_hint = match draft.players {
        2 => Phrase::CreateSeatHintTwo,
        3 => Phrase::CreateSeatHintThree,
        4 => Phrase::CreateSeatHintFour,
        _ => Phrase::CreateSeatHintMany,
    };
    let seat_hint = form::status(commands, kit, Tone::Plain, seat_hint.text(lang));
    let caption = marked(commands, Phrase::SheetPlayers.text(lang), Filled::Players);
    let content = if stacked {
        vec![players, seat_hint]
    } else {
        hold(commands, players);
        vec![form::beside(commands, kit, &[players, seat_hint])]
    };
    group.push(form::row_with(commands, kit, &caption, &content));
    body.push(section(commands, kit, &group, tokens::ACCENT));
    group.clear();

    // ---- Template: four tiles; what the chosen one is stands in the next row
    let tiles = commands
        .spawn((
            Node {
                display: Display::Grid,
                width: percent(100),
                grid_template_columns: vec![RepeatedGridTrack::flex(
                    if stacked { 2 } else { 4 },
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
    group.push(form::row_with(commands, kit, &caption, &[tiles]));

    let caption = marked(commands, Phrase::CreateLife.text(lang), Filled::Life);
    let life = life_controls(commands, kit, draft.life);
    group.push(form::row_with(commands, kit, &caption, &life));

    // ---- Starting rules: the numbers the table starts with over what the
    // template is, two lines in a control's height, and Adjust at their end
    let summary = controls::label(commands, kit, &draft.summary(lang), kit.m.text, tokens::INK);
    let about = controls::label(
        commands,
        kit,
        template_visuals(draft.template, lang).2,
        kit.m.small,
        tokens::MUTED,
    );
    let words = commands
        .spawn((
            Node {
                flex_direction: FlexDirection::Column,
                flex_grow: 1.0,
                flex_basis: px(0),
                min_width: px(0),
                min_height: px_fixed(kit.m.hit),
                justify_content: JustifyContent::Center,
                overflow: Overflow::clip_x(),
                ..default()
            },
            Pickable::IGNORE,
        ))
        .id();
    commands.entity(words).add_children(&[summary, about]);
    let adjust = parts::menu_button_open(
        commands,
        kit,
        Phrase::SheetAdjust.text(lang),
        Weight::Ghost,
        draft.adjust,
        Press::Play(PlayPress::Adjust),
    );
    orders::stop(commands, adjust, &orders::CREATE, "adjust");
    let mut rules = vec![form::beside(commands, kit, &[words, adjust])];
    if draft.adjust {
        rules.push(adjust_box(commands, state, kit, draft));
    }
    group.push(form::row(
        commands,
        kit,
        Phrase::CreateRules.text(lang),
        &rules,
    ));
    let accent = template_visuals(draft.template, lang).1;
    body.push(section(commands, kit, &group, accent));
    group.clear();

    // Spectators, room passwords and gateway clocks apply only to online tables.
    if state.can_play_online() {
        // ---- Access: the password, and who may watch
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
        let watch = commands
            .spawn((
                Node {
                    align_items: AlignItems::Center,
                    column_gap: kit.m.px(8.0),
                    flex_shrink: 0.0,
                    ..default()
                },
                Pickable::IGNORE,
            ))
            .id();
        let watch_words = controls::label(
            commands,
            kit,
            Phrase::AllowSpectators.text(lang),
            kit.m.text,
            tokens::INK,
        );
        commands.entity(watch).add_child(watch_words);
        create_assist::mark_after(
            commands,
            kit,
            lang,
            watch,
            create_assist::marked(state, Filled::Spectators),
        );
        let toggle = controls::toggle(
            commands,
            kit,
            draft.spectators,
            Press::Play(PlayPress::Spectators),
        );
        orders::stop(commands, toggle, &orders::CREATE, "spectators");
        commands.entity(watch).add_child(toggle);
        let content = if stacked {
            vec![password, watch]
        } else {
            commands
                .entity(password)
                .entry::<Node>()
                .and_modify(|mut node| {
                    node.width = Val::Auto;
                    node.flex_grow = 1.0;
                    node.flex_basis = px(0);
                    node.min_width = px(0);
                });
            vec![form::beside(commands, kit, &[password, watch])]
        };
        group.push(form::row(
            commands,
            kit,
            Phrase::CreateAccess.text(lang),
            &content,
        ));

        // ---- The clock: the gateway's list, the first the default (M-4). A
        // room's clock is set when it opens, so Apply offers no change.
        if !editing {
            let clocks = lobby.clocks();
            let labels: Vec<String> = clocks
                .iter()
                .map(|c| model::clock_duration(lang, c))
                .collect();
            let at_clock = draft.clock.min(clocks.len().saturating_sub(1));
            let widest = labels
                .iter()
                .max_by_key(|l| l.chars().count())
                .cloned()
                .unwrap_or_default();
            let clock_step = controls::stepper_room(
                commands,
                kit,
                labels.get(at_clock).map_or("", String::as_str),
                &widest,
                Press::Play(PlayPress::StepClock(false)),
                Press::Play(PlayPress::StepClock(true)),
            );
            orders::items_of(commands, clock_step, &orders::CREATE, "clock");
            let help = clocks.get(at_clock).map_or_default(|clock| {
                let name = model::clock_label(lang, clock);
                let description = model::clock_help(lang, clock);
                if description.is_empty() {
                    name
                } else {
                    format!("{name}  ·  {description}")
                }
            });
            let help = form::status(commands, kit, Tone::Plain, &help);
            let caption = marked(commands, Phrase::SheetClock.text(lang), Filled::Clock);
            let mut content = clock_controls(commands, kit, &clocks, at_clock, clock_step);
            content.push(help);
            group.push(form::row_with(commands, kit, &caption, &content));
        }
        body.push(section(commands, kit, &group, tokens::MUTED));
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
        if lobby.busy() {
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
        kit,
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
                n.width = kit.m.px(834.);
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
