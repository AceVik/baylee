//! The row over the list: the search box with its help and its filter
//! builder, what orders the list and which shape it is drawn in.

use super::footer::{spawn_control, spawn_view};
#[allow(clippy::wildcard_imports)] // the dialog's own vocabulary
use super::*;
use baylee_client_core::browser::SortKey;
use baylee_client_core::browser::frame::{Dock, Frame};

/// Under this width the order is a mark with its name on hover.
const NAMED: f32 = 560.0;

/// The row over the list, with the quick filters `chips` in it where they
/// have no line of their own.
pub(super) fn spawn_controls(
    commands: &mut Commands,
    d: &Drawing<'_>,
    chips: Option<Entity>,
    offers_compare: bool,
) -> Entity {
    let phone = FINGER.get().phone;
    let row = commands
        .spawn((
            Node {
                align_items: AlignItems::Center,
                column_gap: px(air(8.0)),
                height: px(if phone {
                    crate::shellkit::phone::CONTROL + 4.0
                } else {
                    Frame::CONTROLS.max(FINGER.get().side)
                }),
                padding: UiRect::axes(px(air(TRAY_SIDE)), px(if phone { 2.0 } else { 4.0 })),
                border: UiRect::bottom(px(1)),
                flex_shrink: 0.0,
                ..default()
            },
            BorderColor::all(palette::DIALOG_LINE),
            Pickable::IGNORE,
        ))
        .id();
    // An order has nothing to search: narrowing it would hide places in it.
    // The row says what to do instead.
    if d.interaction
        .is_some_and(baylee_client_core::Interaction::is_ordering)
    {
        let hint = Phrase::BrowseOrderHint.text(d.lang);
        let hint = dialog_text(commands, d.fonts, hint, 11.5, palette::DIALOG_SOFT);
        let hint = clipped(
            commands,
            hint,
            Node {
                flex_grow: 1.0,
                flex_basis: px(0),
                min_width: px(0),
                ..default()
            },
        );
        commands.entity(row).add_child(hint);
    } else {
        let folded = chips.is_some() && super::chips::folds_to_a_lens(d);
        let field = spawn_box(commands, d, folded);
        let sorting = spawn_sorting(commands, d);
        commands.entity(row).add_child(field);
        if let Some(chips) = chips {
            commands.entity(row).add_child(chips);
        }
        commands.entity(row).add_children(&sorting);
    }
    let mut tools = Vec::new();
    if d.browser.two_piles().is_some() && !d.browser.compares() {
        tools.push(tool(
            commands,
            d,
            TrayAct::Sides,
            '\u{f0db}',
            Phrase::BrowseSides,
            d.browser.sides().is_some(),
        ));
    }
    if offers_compare {
        let lit = d.browser.gathers() || d.browser.compares();
        let tip = if lit {
            Phrase::BrowseEndCompare
        } else {
            Phrase::BrowseCompare
        };
        tools.push(tool(commands, d, TrayAct::Compare, '\u{f24e}', tip, lit));
    }
    tools.extend(super::helper::spawn_help_button(commands, d));
    tools.push(tool(
        commands,
        d,
        TrayAct::Figures,
        glyph::CHART,
        Phrase::BuildTabStats,
        d.browser.figures().is_some(),
    ));
    if d.look.dock == Some(Dock::Bottom) {
        // Tiles are the one shape there is room for.
        commands.entity(row).add_children(&tools);
        return row;
    }
    let views = commands
        .spawn((
            Node {
                align_items: AlignItems::Center,
                height: percent(100),
                flex_shrink: 0.0,
                ..default()
            },
            Pickable::IGNORE,
        ))
        .id();
    // Three buttons and not one that turns: a shape is looked at, a key of
    // the order is one of several that mean the same thing.
    let segments: Vec<Entity> = ViewMode::ALL
        .into_iter()
        .map(|each| spawn_view(commands, d.fonts, each, each == d.look.mode))
        .collect();
    commands.entity(views).add_children(&segments);
    commands.entity(row).add_child(views).add_children(&tools);
    row
}

/// A tool at the end of the row, lit while it is in use.
fn tool(
    commands: &mut Commands,
    d: &Drawing<'_>,
    act: TrayAct,
    mark: char,
    tip: Phrase,
    open: bool,
) -> Entity {
    let ground = if open {
        palette::DIALOG_LIT
    } else {
        palette::DIALOG
    };
    commands
        .spawn((
            act,
            UiButton,
            crate::hud::Hint(tip.text(d.lang).to_string()),
            Node {
                width: px(tall(TRAY_CTRL_H)),
                height: percent(100),
                align_items: AlignItems::Center,
                justify_content: JustifyContent::Center,
                border: UiRect::all(px(1)),
                border_radius: btn_radius(),
                flex_shrink: 0.0,
                ..default()
            },
            BackgroundColor(ground),
            BorderColor::all(if open {
                palette::CANDLE
            } else {
                palette::DIALOG_LINE
            }),
            Feel::new(ground),
            children![(
                Text::new(mark.to_string()),
                icon_tf(d.fonts, 11.0),
                TextColor(if open {
                    palette::CANDLE
                } else {
                    palette::DIALOG_SOFT
                }),
                Pickable::IGNORE,
            )],
        ))
        .id()
}

/// The key the list is ordered by and which way it runs, two buttons for two
/// questions.
fn spawn_sorting(commands: &mut Commands, d: &Drawing<'_>) -> [Entity; 2] {
    let name = d.browser.sort().label().text(d.lang);
    let named = d.frame().list >= NAMED;
    let mark = match d.browser.sort() {
        SortKey::Place => glyph::RECENT,
        SortKey::Name => glyph::BY_NAME,
        SortKey::ManaValue => glyph::COINS,
        SortKey::Type => glyph::LAYERS,
    };
    let key = if named {
        spawn_control(commands, d.fonts, TraySort { reverse: false }, name, 9.0)
    } else {
        let key = spawn_control(commands, d.fonts, TraySort { reverse: false }, "", 9.0);
        let icon = commands
            .spawn((
                Text::new(mark.to_string()),
                icon_tf(d.fonts, 11.0),
                TextColor(palette::DIALOG_INK),
                Pickable::IGNORE,
            ))
            .id();
        commands.entity(key).add_child(icon);
        key
    };
    commands
        .entity(key)
        .insert(crate::hud::Hint(Phrase::SortBy.fill(d.lang, &[name])));
    let direction = spawn_control(
        commands,
        d.fonts,
        TraySort { reverse: true },
        if d.browser.descending() {
            "\u{2193}"
        } else {
            "\u{2191}"
        },
        8.0,
    );
    let side = FINGER.get().side;
    commands
        .entity(direction)
        .entry::<Node>()
        .and_modify(move |mut node| {
            node.min_width = px(side);
            node.justify_content = JustifyContent::Center;
        });
    [key, direction]
}

/// The search box: empty it says what it is for, typed into it shows its
/// caret, and its rim says that the keyboard is in it.
fn spawn_box(commands: &mut Commands, d: &Drawing<'_>, folded: bool) -> Entity {
    let browser = d.browser;
    let typing = browser.types_in_the_box();
    let empty = browser.filter().trim().is_empty();
    let ink = if typing || !empty {
        palette::DIALOG_INK
    } else {
        palette::DIALOG_SOFT
    };
    let words = if folded {
        Vec::new()
    } else if typing {
        filter_runs(commands, d.fonts, browser, ink)
    } else if empty {
        let hint = Phrase::BrowseFilter.text(d.lang);
        vec![elided(commands, tf(d.fonts, 11.5), hint, ink)]
    } else {
        vec![elided(commands, tf(d.fonts, 11.5), browser.filter(), ink)]
    };
    let lens = commands
        .spawn((
            Text::new(glyph::MAGNIFIER.to_string()),
            icon_tf(d.fonts, 10.5),
            TextColor(palette::DIALOG_SOFT),
            Node {
                flex_shrink: 0.0,
                margin: UiRect::right(px(if folded { 0.0 } else { 7.0 })),
                ..default()
            },
            Pickable::IGNORE,
        ))
        .id();
    let field = commands
        .spawn((
            TrayFilter,
            crate::shellkit::pointer::Writable,
            UiButton,
            Node {
                flex_grow: if folded { 0.0 } else { 1.0 },
                flex_basis: px(if folded {
                    crate::shellkit::phone::CONTROL
                } else {
                    0.0
                }),
                flex_shrink: if folded { 0.0 } else { 1.0 },
                min_width: px(0),
                height: percent(100),
                align_items: AlignItems::Center,
                justify_content: if folded {
                    JustifyContent::Center
                } else {
                    JustifyContent::Start
                },
                padding: if folded {
                    UiRect::ZERO
                } else {
                    UiRect::left(px(9)).with_right(px(3))
                },
                border: UiRect::all(px(1)),
                border_radius: btn_radius(),
                overflow: Overflow::clip(),
                ..default()
            },
            BackgroundColor(palette::DIALOG),
            BorderColor::all(if typing {
                palette::CANDLE
            } else {
                palette::DIALOG_LINE
            }),
            Feel::new(palette::DIALOG),
        ))
        .id();
    if folded {
        commands.entity(field).add_child(lens);
        return field;
    }
    let line = spawn_words(commands, &words, typing);
    let tools = spawn_tools(commands, d);
    commands
        .entity(field)
        .add_children(&[lens, line])
        .add_children(&tools);
    field
}

/// The words in the box, in the room its buttons leave: a long hint ends
/// in an ellipsis, and of a long filter being typed the end is seen, where
/// the caret is.
fn spawn_words(commands: &mut Commands, words: &[Entity], typing: bool) -> Entity {
    let node = Node {
        align_items: AlignItems::Center,
        flex_grow: 1.0,
        flex_basis: px(0),
        min_width: px(0),
        overflow: Overflow::clip_x(),
        ..default()
    };
    if !typing {
        return commands
            .spawn((node, Pickable::IGNORE))
            .add_children(words)
            .id();
    }
    // As wide as the room at least, so that a short line starts at its left.
    let run = commands
        .spawn((
            Node {
                align_items: AlignItems::Center,
                min_width: percent(100),
                flex_shrink: 0.0,
                ..default()
            },
            Pickable::IGNORE,
        ))
        .add_children(words)
        .id();
    commands
        .spawn((
            Node {
                justify_content: JustifyContent::FlexEnd,
                ..node
            },
            Pickable::IGNORE,
        ))
        .add_child(run)
        .id()
}

/// What stands at the box's end: its help, and the builder of filters. Beside
/// a page of figures the box has room for one of them a finger can hit: the
/// builder, or the help while it is open, so that it can be shut there.
fn spawn_tools(commands: &mut Commands, d: &Drawing<'_>) -> Vec<Entity> {
    let one =
        FINGER.get().side > 0.0 && d.frame().list < NAMED && d.look.dock != Some(Dock::Bottom);
    match (one, d.look.syntax_open) {
        (false, _) => vec![spawn_help(commands, d), spawn_gear(commands, d)],
        (true, true) => vec![spawn_help(commands, d)],
        (true, false) => {
            let gear = spawn_gear(commands, d);
            commands
                .entity(gear)
                .entry::<Node>()
                .and_modify(|mut node| node.margin = UiRect::left(Val::Auto));
            vec![gear]
        }
    }
}

/// The help on how to write a filter, lit while it is open.
fn spawn_help(commands: &mut Commands, d: &Drawing<'_>) -> Entity {
    let help = spawn_in_box(
        commands,
        d.fonts,
        glyph::QUESTION_CIRCLE,
        d.look.syntax_open,
    );
    commands
        .entity(help)
        .insert((
            crate::hud::tray::TraySyntaxHelp,
            crate::hud::Hint(Phrase::BuildSyntaxTitle.text(d.lang).to_string()),
        ))
        .observe(toggle_tray_syntax)
        .entry::<Node>()
        // At the far end, so that typing never walks them along.
        .and_modify(|mut node| node.margin = UiRect::left(Val::Auto));
    help
}

/// The builder of filters, lit while it is open, with how many are on.
fn spawn_gear(commands: &mut Commands, d: &Drawing<'_>) -> Entity {
    let gear = spawn_in_box(
        commands,
        d.fonts,
        glyph::GEAR,
        d.browser.builder().is_some(),
    );
    commands.entity(gear).insert(TrayGear);
    let active = d.browser.builder().map_or_else(
        || crate::filterui::query_active_count(d.browser.filter()),
        crate::filterui::active_count,
    );
    if let Some(badge) =
        crate::filterui::gear_badge(commands, d.fonts, active, crate::filterui::Register::TRAY)
    {
        commands.entity(badge).entry::<Node>().and_modify(|mut n| {
            n.top = px(-3.0);
            n.right = px(-4.0);
        });
        commands.entity(gear).add_child(badge);
    }
    gear
}

/// A small button inside the search box.
fn spawn_in_box(commands: &mut Commands, fonts: &UiFonts, mark: char, open: bool) -> Entity {
    let rest = if open {
        palette::CANDLE_WASH
    } else {
        Color::NONE
    };
    let side = tall(TRAY_CTRL_H - 8.0).min(TRAY_CTRL_H.max(FINGER.get().side - 6.0));
    commands
        .spawn((
            UiButton,
            Node {
                width: px(side),
                height: px(side),
                align_items: AlignItems::Center,
                justify_content: JustifyContent::Center,
                flex_shrink: 0.0,
                margin: UiRect::left(px(2)),
                border_radius: btn_radius(),
                ..default()
            },
            BackgroundColor(rest),
            Feel::tinting_to(rest, palette::CANDLE_WASH_LIT),
            children![(
                Text::new(mark.to_string()),
                icon_tf(fonts, 11.0),
                TextColor(if open {
                    palette::CANDLE
                } else {
                    palette::DIALOG_SOFT
                }),
                Pickable::IGNORE,
            )],
        ))
        .id()
}

/// The filter builder over the list, with a press beside it that shuts it.
pub(super) fn spawn_builder(
    commands: &mut Commands,
    d: &Drawing<'_>,
    surface: baylee_client_core::cardquery::Surface<'_>,
) -> Option<[Entity; 2]> {
    let panel = d.browser.builder()?;
    let place = d.look.place;
    let left = place.left + d.frame().rail.width() + TRAY_SIDE;
    let width = (d.frame().list - 2.0 * TRAY_SIDE).clamp(300.0, 460.0);
    let veil = commands
        .spawn((
            TrayGear,
            UiButton,
            Node {
                position_type: PositionType::Absolute,
                left: px(-4000.0),
                right: px(-4000.0),
                top: px(-4000.0),
                bottom: px(-4000.0),
                ..default()
            },
            BackgroundColor(Color::NONE),
            GlobalZIndex(crate::shellkit::tokens::z::POPOVER - 1),
        ))
        .id();
    let built = crate::filterui::floating_popover(
        commands,
        d.fonts,
        panel,
        surface,
        // The dialog filters once. Its piles pick a zone rather than
        // narrowing one, so there is no second truth to declare.
        None,
        d.lang,
        crate::filterui::Register::TRAY,
        place.top + Frame::HEAD + Frame::CONTROLS + 6.0,
    );
    commands
        .entity(built)
        .entry::<Node>()
        .and_modify(move |mut node| {
            node.left = px(left);
            node.right = Val::Auto;
            node.width = px(width);
        });
    Some([veil, built])
}

fn toggle_tray_syntax(
    mut click: On<bevy::picking::events::PointerClick>,
    mut commands: Commands,
    mut duel: ResMut<crate::Duel>,
    syntax: Option<Res<super::TraySyntax>>,
) {
    click.propagate(false);
    let next = !syntax.is_some_and(|s| s.open);
    if next {
        duel.browser.close_builder();
    }
    commands.insert_resource(super::TraySyntax { open: next });
}

/// Which `SYNTAX` examples apply to a given `cardquery::Surface`.
pub(in crate::hud) fn syntax_for_surface(
    surface: baylee_client_core::cardquery::Surface<'_>,
) -> Vec<(&'static str, Phrase)> {
    use baylee_client_core::cardquery::Key;
    let has_oracle = surface.keys.contains(&Key::Oracle);
    let has_facts = surface.pool_facts().is_some();
    let has_lists = surface.lists().is_some();
    baylee_client_core::cardquery::SYNTAX
        .iter()
        .copied()
        .filter(|(example, _)| match *example {
            "o:draw" | "id<=wu" | "m:{G}{G}" | "is:partial" => has_oracle,
            "r:rare" | "s:m21" | "f:modern" | "banned:commander" => has_facts,
            "list:\"My Commander\"" => has_lists,
            _ => true,
        })
        .collect()
}

pub(super) fn spawn_syntax_help(
    commands: &mut Commands,
    fonts: &UiFonts,
    lang: Lang,
    surface: baylee_client_core::cardquery::Surface<'_>,
) -> Entity {
    let sheet = commands
        .spawn((
            Node {
                width: percent(100),
                flex_direction: FlexDirection::Column,
                row_gap: px(2.0),
                padding: UiRect::axes(px(10.0), px(8.0)),
                margin: UiRect::top(px(6.0)),
                border: UiRect::all(px(1)),
                border_radius: btn_radius(),
                max_height: px(220.0),
                overflow: Overflow::scroll_y(),
                ..default()
            },
            BackgroundColor(palette::DIALOG),
            BorderColor::all(palette::DIALOG_LINE),
            super::super::Scrolls,
            ScrollPosition::default(),
        ))
        .id();
    let title = dialog_label(
        commands,
        fonts,
        Phrase::BuildSyntaxTitle.text(lang),
        11.0,
        palette::DIALOG_INK,
    );
    commands.entity(sheet).add_child(title);
    for (example, meaning) in syntax_for_surface(surface) {
        let row = commands
            .spawn((
                UiButton,
                Node {
                    width: percent(100),
                    min_height: px(24.0),
                    align_items: AlignItems::Center,
                    column_gap: px(10.0),
                    padding: UiRect::axes(px(6.0), px(2.0)),
                    border_radius: btn_radius(),
                    flex_shrink: 0.0,
                    ..default()
                },
                BackgroundColor(Color::NONE),
                Feel::tinting_to(Color::NONE, palette::CANDLE_WASH_LIT),
            ))
            .observe(
                move |mut click: On<bevy::picking::events::PointerClick>,
                      mut commands: Commands,
                      mut duel: ResMut<crate::Duel>| {
                    click.propagate(false);
                    let current = duel.browser.filter().to_owned();
                    let next = if current.is_empty() || current.ends_with(' ') {
                        format!("{current}{example}")
                    } else {
                        format!("{current} {example}")
                    };
                    duel.browser.set_filter(&next);
                    duel.browser.start_typing();
                    commands.insert_resource(super::TraySyntax { open: false });
                },
            )
            .id();
        let code = commands
            .spawn((
                Text::new(example),
                tf_bold(fonts, 11.0),
                TextColor(palette::CANDLE),
                TextLayout::no_wrap(),
                Node {
                    width: px(140.0),
                    flex_shrink: 0.0,
                    ..default()
                },
                Pickable::IGNORE,
            ))
            .id();
        let what = dialog_text(
            commands,
            fonts,
            meaning.text(lang),
            10.5,
            palette::DIALOG_SOFT,
        );
        commands.entity(row).add_children(&[code, what]);
        commands.entity(sheet).add_child(row);
    }
    sheet
}
