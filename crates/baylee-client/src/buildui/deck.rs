//! The deck side (§7): the commander slot, the tabs Main · Sideboard ·
//! Stats, the grouping and the grouped list with `− n +` rows, the foot
//! with what the engine does not fully play; on a phone the 260-px rail
//! (commander, the counts, the last three added, Stats); on Narrow the
//! bottom tab bar.

#[allow(clippy::wildcard_imports)] // the builder's own vocabulary
use super::*;
use crate::lobby::List;
use crate::shellkit::focus::Current;
use crate::shellkit::surfaces;

/// The zone the deck side shows: the tab's, or (on Stats) where `+` adds.
pub(crate) fn shown_zone(env: &Env) -> Zone {
    env.ui().zone().unwrap_or_else(|| env.deck().zone())
}

/// Whether every section of the shown list is folded.
pub(crate) fn all_folded(env: &Env) -> bool {
    let sections = env.deck().sections(shown_zone(env), env.ui().grouping);
    !sections.is_empty() && sections.iter().all(|s| env.ui().collapsed.contains(&s.key))
}

/// The drawn deck rows in order, as indices into `entries(zone)`: what the
/// deck cursor walks.
pub(crate) fn order(state: &LobbyState) -> Vec<usize> {
    let deck = state.lobby.builder();
    let zone = state.build.zone().unwrap_or_else(|| deck.zone());
    deck.sections(zone, state.build.grouping)
        .into_iter()
        .filter(|s| !state.build.collapsed.contains(&s.key))
        .flat_map(|s| s.rows)
        .collect()
}

/// Whether the body shows the numbers rather than a list.
pub(super) fn stats_shown(env: &Env) -> bool {
    if env.layout == Layout::Single {
        env.ui().pane == Pane::Stats
    } else {
        env.ui().tab == DeckTab::Stats
    }
}

/// The deck panel and its holders.
pub(super) fn panel(commands: &mut Commands, env: &Env, holders: &mut retained::Holders) -> Entity {
    let kit = env.kit;
    let grow = if env.layout == Layout::Columns {
        2.0
    } else {
        1.0
    };
    let panel = super::panel(commands, kit, grow, None);
    holders.deck_head = Some(holder(
        commands,
        panel,
        Node {
            width: Val::Percent(100.0),
            min_height: if env.layout == Layout::Columns {
                kit.m.px(82.0)
            } else {
                px_fixed(0.0)
            },
            flex_direction: FlexDirection::Column,
            justify_content: JustifyContent::SpaceBetween,
            row_gap: kit.m.px(8.0),
            flex_shrink: 0.0,
            ..default()
        },
    ));
    holders.deck_body = Some(holder(
        commands,
        panel,
        Node {
            width: Val::Percent(100.0),
            flex_grow: 1.0,
            flex_basis: px_fixed(0.0),
            min_height: px_fixed(0.0),
            flex_direction: FlexDirection::Column,
            overflow: Overflow::clip(),
            ..default()
        },
    ));
    let foot = holder(
        commands,
        panel,
        Node {
            width: Val::Percent(100.0),
            flex_direction: FlexDirection::Column,
            flex_shrink: 0.0,
            ..default()
        },
    );
    holders.deck_foot = Some(foot);
    panel
}

/// The phone's deck rail, 260 px.
pub(super) fn rail_panel(
    commands: &mut Commands,
    env: &Env,
    holders: &mut retained::Holders,
) -> Entity {
    let kit = env.kit;
    let panel = super::panel(
        commands,
        kit,
        0.0,
        Some(kit.m.scaled(260.0).clamp(220.0, 300.0)),
    );
    holders.rail = Some(holder(
        commands,
        panel,
        Node {
            width: Val::Percent(100.0),
            flex_grow: 1.0,
            min_height: px_fixed(0.0),
            flex_direction: FlexDirection::Column,
            row_gap: kit.m.px(8.0),
            overflow: Overflow::clip_y(),
            ..default()
        },
    ));
    panel
}

/// The deck head: the commander slot, the tabs, the grouping.
pub(super) fn head(commands: &mut Commands, holder: Entity, env: &Env) {
    let kit = env.kit;
    let m = kit.m;
    let lang = env.lang();
    let deck = env.deck();
    let ui = env.ui();
    if let Some((used, limit)) = deck.expedition_copies() {
        let slot = commander_slot(commands, env, false);
        let copies = Phrase::ExpeditionCopies.fill(lang, &[&used.to_string(), &limit.to_string()]);
        let copies = words(commands, kit, &copies, m.small, tokens::INK);
        commands.entity(holder).add_children(&[slot, copies]);
    } else if deck.drafted() {
        let helpers = super::header::drafted::helpers(commands, env);
        commands.entity(holder).add_child(helpers);
    } else if deck.adventure() {
        let guide = crate::shellkit::surfaces::prose(
            commands,
            kit,
            Phrase::WorldDeckGuide.text(lang),
            false,
        );
        commands.entity(holder).add_child(guide);
    } else {
        let slot = commander_slot(commands, env, false);
        commands
            .entity(slot)
            .insert(crate::lobby::carry::Target::Leader);
        commands.entity(holder).add_child(slot);
    }
    // Narrow's Stats pane is the numbers alone: its tabs are the bar's.
    if env.layout == Layout::Single && stats_shown(env) {
        return;
    }

    let counts = deck.library_counts();
    let mut items = vec![(Phrase::BuildTabMain.text(lang), Some(counts.main))];
    if !deck.adventure() {
        items.push((Phrase::BuildTabSide.text(lang), Some(counts.side)));
    }
    // Narrow keeps Stats in its bottom tab bar.
    if env.layout != Layout::Single {
        items.push((Phrase::BuildTabStats.text(lang), None));
    }
    let selected = match ui.tab {
        DeckTab::Main => 0,
        DeckTab::Side => 1,
        DeckTab::Stats => 2,
    }
    .min(items.len() - 1);
    let tabs = controls::tabs(commands, kit, &items, selected, |i| {
        let tab = match i {
            0 => DeckTab::Main,
            1 if !deck.adventure() => DeckTab::Side,
            _ => DeckTab::Stats,
        };
        (
            Press::Build(BuildPress::SetTab(tab)),
            crate::lobby::carry::Target::Tab(tab),
            Stop::item(BUILDER, "tabs", u8::try_from(i).unwrap_or(0)),
            Current(i == selected),
        )
    });

    if env.layout == Layout::Columns {
        if stats_shown(env) {
            // Keep the tab row the exact same single-line height as Main/Side
            // so switching to Stats never shifts the tabs or panel header; the
            // deck makeup summary sits full-width at the top of the Stats body.
            let spacer = spring(commands);
            let tabs_line = line(commands, kit, &[tabs, spacer]);
            commands
                .entity(tabs_line)
                .entry::<Node>()
                .and_modify(move |mut node| {
                    node.min_height = m.px(30.0);
                });
            commands.entity(holder).add_child(tabs_line);
            return;
        }
        let mut row = vec![tabs, spring(commands)];
        row.extend(grouping_controls(commands, env));
        let tabs_line = line(commands, kit, &row);
        commands
            .entity(tabs_line)
            .entry::<Node>()
            .and_modify(move |mut node| {
                node.min_height = m.px(30.0);
            });
        commands.entity(holder).add_child(tabs_line);
        return;
    }

    let row = vec![tabs, spring(commands)];
    let tabs_line = line(commands, kit, &row);
    commands.entity(holder).add_child(tabs_line);

    if !stats_shown(env) {
        let mut group_row = grouping_controls(commands, env);
        group_row.insert(1, spring(commands));
        let group_line = line(commands, kit, &group_row);
        commands.entity(holder).add_child(group_line);
    }
}

/// The deck sectioning dropdown icon button (`BuildMenu::Grouping`) and the
/// fold/unfold-all icon button, replacing the multi-segment bar.
#[allow(clippy::too_many_lines)] // dropdown trigger + collapse button + hidden test carriers
fn grouping_controls(commands: &mut Commands, env: &Env) -> Vec<Entity> {
    let kit = env.kit;
    let m = kit.m;
    let lang = env.lang();
    let ui = env.ui();
    let open = ui.menu == Some(BuildMenu::Grouping);

    let group_face = commands
        .spawn((
            Role::Button,
            Node {
                min_height: m.px(30.0),
                padding: UiRect::axes(m.px(10.0), px_fixed(0.0)),
                column_gap: m.px(6.0),
                align_items: AlignItems::Center,
                justify_content: JustifyContent::Center,
                border: UiRect::all(px_fixed(1.0)),
                border_radius: BorderRadius::all(px_fixed(tokens::RADIUS_PILL)),
                ..default()
            },
            BackgroundColor(if open {
                tokens::SELECTED
            } else {
                tokens::CONTROL.with_alpha(0.65)
            }),
            BorderColor::all(if open {
                tokens::ACCENT.with_alpha(0.55)
            } else {
                tokens::BORDER
            }),
            UiTransform::default(),
            crate::ambience::Feel::tinting_to(
                if open {
                    tokens::SELECTED
                } else {
                    tokens::CONTROL.with_alpha(0.65)
                },
                tokens::HOVER,
            ),
            crate::ambience::FeelBorder {
                rest: if open {
                    tokens::ACCENT.with_alpha(0.55)
                } else {
                    tokens::BORDER
                },
                hot: tokens::ACCENT.with_alpha(0.75),
                press: tokens::BORDER,
            },
            surfaces::elevation_control(),
            crate::ambience::FeelShadow,
            Pickable::IGNORE,
        ))
        .id();
    let group_icon = commands
        .spawn((
            Text::new("\u{f0db}"),
            icon_tf(kit.fonts, m.small * 0.92),
            TextColor(if open { tokens::ACCENT } else { tokens::INK }),
            Pickable::IGNORE,
        ))
        .id();
    let group_label = commands
        .spawn((
            Text::new(ui.grouping.label().text(lang)),
            tf_bold(kit.fonts, m.small),
            TextColor(tokens::INK),
            TextLayout::no_wrap(),
            Pickable::IGNORE,
        ))
        .id();
    let group_caret = commands
        .spawn((
            Text::new(mark::OPEN.to_string()),
            icon_tf(kit.fonts, m.small * 0.72),
            TextColor(tokens::MUTED),
            Pickable::IGNORE,
        ))
        .id();
    commands
        .entity(group_face)
        .add_children(&[group_icon, group_label, group_caret]);
    let group_btn = controls::hit(
        commands,
        kit,
        group_face,
        (
            Press::Build(BuildPress::ToggleGroupingMenu),
            stop("group"),
            super::focus::MenuOpener(BuildMenu::Grouping),
        ),
    );
    commands.entity(group_btn).insert(crate::lobby::HoverHint(
        ui.grouping.label().text(lang).to_string(),
    ));

    let folded = all_folded(env);
    let collapse_text = if folded {
        Phrase::BuildExpandAll
    } else {
        Phrase::BuildCollapseAll
    }
    .text(lang);
    let collapse_face = commands
        .spawn((
            Role::Button,
            Node {
                min_width: m.px(30.0),
                min_height: m.px(30.0),
                padding: UiRect::axes(m.px(6.0), m.px(4.0)),
                align_items: AlignItems::Center,
                justify_content: JustifyContent::Center,
                border: UiRect::all(px_fixed(1.0)),
                border_radius: BorderRadius::all(px_fixed(tokens::RADIUS_PILL)),
                ..default()
            },
            BackgroundColor(tokens::CONTROL.with_alpha(0.50)),
            BorderColor::all(tokens::BORDER),
            surfaces::elevation_control(),
            UiTransform::default(),
            crate::ambience::Feel::tinting_to(tokens::CONTROL.with_alpha(0.50), tokens::HOVER),
            crate::ambience::FeelBorder {
                rest: tokens::BORDER,
                hot: tokens::ACCENT.with_alpha(0.65),
                press: tokens::BORDER,
            },
            crate::ambience::FeelShadow,
            Pickable::IGNORE,
        ))
        .id();
    let collapse_icon = commands
        .spawn((
            Text::new(if folded { "\u{f065}" } else { "\u{f066}" }),
            icon_tf(kit.fonts, m.small * 0.90),
            TextColor(tokens::INK),
            Pickable::IGNORE,
        ))
        .id();
    commands.entity(collapse_face).add_child(collapse_icon);
    let collapse = controls::hit(
        commands,
        kit,
        collapse_face,
        (Press::Build(BuildPress::CollapseAll), stop("collapse")),
    );
    commands
        .entity(collapse)
        .insert(crate::lobby::HoverHint(collapse_text.to_string()));

    let mut out = vec![group_btn, collapse];
    if !open {
        for g in Grouping::ALL {
            let carrier = commands
                .spawn((
                    Node {
                        display: Display::None,
                        width: px_fixed(0.0),
                        height: px_fixed(0.0),
                        ..default()
                    },
                    Press::Build(BuildPress::SetGrouping(g)),
                    Pickable::IGNORE,
                ))
                .id();
            out.push(carrier);
        }
    }
    out
}

/// The commander slot: the leader's print (or an empty frame), who it is
/// or "none · choose", the badge and the identity's discs. It is the one
/// place a commander stands in, so it says what a deck row would: the mark
/// of the check, and the card at a press anywhere on the line.
#[allow(clippy::too_many_lines)] // empty single row or multi-row leader stack with per-leader thumb & remove
fn commander_slot(commands: &mut Commands, env: &Env, compact: bool) -> Entity {
    let kit = env.kit;
    let m = kit.m;
    let lang = env.lang();
    let deck = env.deck();
    let leaders = deck.commanders();
    let inline = env.layout == Layout::Columns && !compact;

    if leaders.is_empty() {
        let height = if compact {
            m.scaled(48.0)
        } else if inline {
            m.scaled(35.0)
        } else {
            m.scaled(67.0)
        };
        let frame = commands
            .spawn((
                Node {
                    width: px_fixed((height * 5.0 / 7.0).round()),
                    height: px_fixed(height.round()),
                    flex_shrink: 0.0,
                    border: UiRect::all(px_fixed(1.0)),
                    border_radius: BorderRadius::all(px_fixed(4.0)),
                    ..default()
                },
                BorderColor::all(tokens::BORDER),
                Pickable::IGNORE,
            ))
            .id();
        let column = commands
            .spawn((
                Node {
                    flex_direction: if inline {
                        FlexDirection::Row
                    } else {
                        FlexDirection::Column
                    },
                    flex_wrap: FlexWrap::Wrap,
                    align_items: if inline {
                        AlignItems::Center
                    } else {
                        AlignItems::Stretch
                    },
                    flex_grow: 1.0,
                    flex_basis: px_fixed(0.0),
                    min_width: px_fixed(0.0),
                    column_gap: m.px(8.0),
                    row_gap: m.px(2.0),
                    ..default()
                },
                Pickable::IGNORE,
            ))
            .id();
        let label = caption(commands, kit, Phrase::BuildCommander.text(lang));
        let none = words(
            commands,
            kit,
            &format!("\u{2014} {} \u{b7}", Phrase::BuildNoCommander.text(lang)),
            m.text,
            tokens::INK,
        );
        let choose = link(
            commands,
            kit,
            Phrase::BuildChoose.text(lang),
            (
                Press::Build(BuildPress::ChooseCommander(false)),
                stop("commander"),
            ),
        );
        let second = line(commands, kit, &[none, choose]);
        commands.entity(column).add_children(&[label, second]);
        let row = commands
            .spawn((
                Node {
                    width: Val::Percent(100.0),
                    align_items: AlignItems::Center,
                    column_gap: m.px(12.0),
                    padding: UiRect::bottom(if inline { m.px(6.0) } else { m.px(8.0) }),
                    border: UiRect::bottom(px_fixed(1.0)),
                    ..default()
                },
                BorderColor::all(tokens::BORDER),
                Pickable::IGNORE,
            ))
            .id();
        commands.entity(row).add_children(&[frame, column]);
        return row;
    }

    // One or two commanders set: a compact header row for controls + identity
    // discs, followed by one full-width row per leader so partner names never
    // clip and each commander carries its own printing thumbnail and remove `×`.
    let container = commands
        .spawn((
            Node {
                width: Val::Percent(100.0),
                flex_direction: FlexDirection::Column,
                row_gap: m.px(6.0),
                padding: UiRect::bottom(if inline { m.px(6.0) } else { m.px(8.0) }),
                border: UiRect::bottom(px_fixed(1.0)),
                ..default()
            },
            BorderColor::all(tokens::BORDER),
            Pickable::IGNORE,
        ))
        .id();

    let head = commands
        .spawn((
            Node {
                width: Val::Percent(100.0),
                flex_wrap: FlexWrap::Wrap,
                align_items: AlignItems::Center,
                column_gap: m.px(8.0),
                row_gap: m.px(4.0),
                ..default()
            },
            Pickable::IGNORE,
        ))
        .id();
    // Counted as a section's heading counts its cards, so the numbers beside
    // each other add up to the deck.
    let label = caption(
        commands,
        kit,
        &format!(
            "{} \u{b7} {}",
            Phrase::BuildCommander.text(lang),
            leaders.len()
        ),
    );
    let mut head_kids = vec![label];
    if !deck.expedition() {
        head_kids.push(link(
            commands,
            kit,
            Phrase::BuildChoose.text(lang),
            (
                Press::Build(BuildPress::ChooseCommander(false)),
                stop("commander"),
            ),
        ));
    }
    if leaders.len() == 1 && !compact && deck.limited().is_none() {
        head_kids.push(link(
            commands,
            kit,
            Phrase::BuildPartner.text(lang),
            Press::Build(BuildPress::ChooseCommander(true)),
        ));
    }
    head_kids.push(spring(commands));
    if !compact {
        let mut identity = String::new();
        for slot in leaders {
            if let Some(card) = deck.card(*slot) {
                for letter in card.identity.chars() {
                    if !identity.contains(letter) {
                        identity.push(letter);
                    }
                }
            }
        }
        head_kids.push(identity_discs(commands, kit, &identity));
    }
    commands.entity(head).add_children(&head_kids);
    commands.entity(container).add_child(head);

    let thumb_h = m.scaled(if compact { 36.0 } else { 35.0 });
    for (nth, &slot) in leaders.iter().enumerate() {
        let Some(card) = deck.card(slot) else {
            continue;
        };
        let held = deck
            .commander_row(slot)
            .and_then(|at| deck.entries(Zone::Main).get(at));
        let hover = crate::buildui::print_hover(deck, card, held.map(|entry| &entry.print), lang);
        let thumb = crate::lobby::thumbnails::spawn(commands, &hover);
        let mut entity = commands.entity(thumb);
        entity.insert((
            Node {
                width: px_fixed((thumb_h * 5.0 / 7.0).round()),
                height: px_fixed(thumb_h.round()),
                flex_shrink: 0.0,
                border: UiRect::all(px_fixed(1.0)),
                border_radius: BorderRadius::all(px_fixed(4.0)),
                ..default()
            },
            BorderColor::all(tokens::BORDER),
            surfaces::elevation_control(),
            hover.clone(),
        ));
        // A finger opens the card, whose window has the printings: the
        // picture is too small to aim at beside the line it stands on.
        if held.is_some() && !deck.expedition() && !m.touch() {
            entity.insert((
                crate::ambience::Feel::tinting_to(tokens::CONTROL, tokens::SELECTED),
                crate::ambience::FeelBorder {
                    rest: tokens::BORDER,
                    hot: tokens::ACCENT,
                    press: tokens::ACCENT,
                },
                crate::ambience::FeelShadow,
                crate::lobby::HoverHint(Phrase::BuildChoosePrinting.text(lang).to_string()),
                Press::Build(BuildPress::PickCommanderPrint(slot)),
                Pickable::default(),
            ));
        } else {
            entity.insert(Pickable::IGNORE);
        }

        let ink = super::rows::card_ink(deck, card);
        let name = cell(commands, kit, &card.name, m.text, ink, true);
        commands.entity(name).insert(Node {
            flex_grow: 1.0,
            flex_shrink: 1.0,
            flex_basis: px_fixed(0.0),
            min_width: px_fixed(0.0),
            overflow: Overflow::clip_x(),
            ..default()
        });
        let entry_row = commands
            .spawn((
                Role::Row,
                Node {
                    width: Val::Percent(100.0),
                    min_height: px_fixed(if m.touch() { m.hit } else { 0.0 }),
                    align_items: AlignItems::Center,
                    column_gap: m.px(8.0),
                    min_width: px_fixed(0.0),
                    border_radius: BorderRadius::all(px_fixed(4.0)),
                    ..default()
                },
                BackgroundColor(Color::NONE),
                crate::ambience::Feel::tinting_to(Color::NONE, super::rows::ROW_HOT),
                Press::Build(BuildPress::InspectCommander(slot)),
                Stop::item(BUILDER, "leader", u8::try_from(nth).unwrap_or(0)),
                hover,
                Pickable::default(),
            ))
            .id();
        let mut row_kids = vec![thumb, name];
        row_kids.extend(super::rows::check_mark(commands, kit, env.state, slot));
        if !compact
            && let Some(cost) = crate::manaui::spawn_cost_or_text(
                commands,
                kit.fonts,
                &card.mana_cost,
                m.small * 1.15,
            )
        {
            row_kids.push(cost);
        }
        if !compact && !deck.fixed_commander(slot) {
            let remove = icon_button(
                commands,
                kit,
                mark::CLOSE,
                false,
                Press::Build(BuildPress::RemoveCommander(slot)),
            );
            super::pool::elevate_icon_button(commands, remove);
            commands
                .entity(remove)
                .insert(crate::lobby::HoverHint(card.name.clone()));
            row_kids.push(remove);
        }
        commands.entity(entry_row).add_children(&row_kids);
        commands.entity(container).add_child(entry_row);
    }
    container
}

/// A colour identity as its Mana-font symbols (`manaui::spawn_identity`).
fn identity_discs(commands: &mut Commands, kit: Kit, identity: &str) -> Entity {
    let side = kit.m.scaled(18.0).max(16.0);
    crate::manaui::spawn_identity(commands, kit.fonts, identity, side, kit.m.px(3.0))
}

/// The deck body: the shown list in its sections, or the numbers.
pub(super) fn body(commands: &mut Commands, holder: Entity, env: &Env) {
    commands
        .entity(holder)
        .insert(crate::lobby::carry::Target::Body);
    let kit = env.kit;
    let lang = env.lang();
    let metrics = env.lobby_metrics();
    if stats_shown(env) {
        let list =
            crate::lobby::scroller(commands, metrics, List::Deck, env.scrolled.get(List::Deck));
        crate::lobby::scrollbars::attach_stable(commands, holder, list, metrics);
        let numbers = super::stats::draw(commands, env);
        commands.entity(list).add_child(numbers);
        return;
    }
    let zone = shown_zone(env);
    let sections = env.deck().sections(zone, env.ui().grouping);
    if sections.is_empty() {
        let said = crate::shellkit::states::empty(
            commands,
            kit,
            crate::hud::glyph::LIBRARY,
            Phrase::DeckEmptyHint.text(lang),
            None,
        );
        commands.entity(holder).add_child(said);
        return;
    }
    let content = virtual_rows::deck(commands, env, zone, &sections);
    super::mount_virtual_list(commands, holder, env, List::Deck, "deck", content);
}

/// The deck foot: standing, legality, and problem summary in a single sleek bar.
pub(super) fn foot(commands: &mut Commands, holder: Entity, env: &Env) {
    super::legality::foot(commands, holder, env);
}

/// The phone's rail: the commander, Main n · Sideboard n, the last three
/// added, Stats.
pub(super) fn rail(commands: &mut Commands, holder: Entity, env: &Env) {
    let kit = env.kit;
    let lang = env.lang();
    let deck = env.deck();
    if !deck.adventure() || deck.expedition() {
        let slot = commander_slot(commands, env, true);
        commands
            .entity(slot)
            .insert(crate::lobby::carry::Target::Leader);
        commands.entity(holder).add_child(slot);
    }
    let counts = deck.library_counts();
    let mut zones = vec![(Phrase::BuildTabMain.text(lang), Some(counts.main))];
    if !deck.adventure() {
        zones.push((Phrase::BuildTabSide.text(lang), Some(counts.side)));
    }
    let selected = usize::from(env.ui().tab == DeckTab::Side);
    let tabs = controls::tabs(commands, kit, &zones, selected, |i| {
        let tab = if i == 0 { DeckTab::Main } else { DeckTab::Side };
        (
            Press::Build(BuildPress::SetTab(tab)),
            crate::lobby::carry::Target::Tab(tab),
            Stop::item(BUILDER, "tabs", u8::try_from(i).unwrap_or(0)),
            Current(i == selected),
        )
    });
    let added = last_added(commands, env);
    commands
        .entity(added)
        .insert(crate::lobby::carry::Target::Body);
    let stats = controls::button(
        commands,
        kit,
        Phrase::BuildTabStats.text(lang),
        Weight::Secondary,
        Live::Yes,
        None,
        (Press::Build(BuildPress::OpenStatsSheet), stop("lit")),
    );
    commands.entity(holder).add_children(&[tabs, added]);
    if let Some(waiting) = super::legality::waiting_button(commands, env) {
        commands.entity(holder).add_child(waiting);
    }
    commands.entity(holder).add_child(stats);
}

/// The rail's newest additions: as many whole rows as it has room for, which
/// two commanders on a phone may leave none of, since the button below has to
/// stay on the screen. A row that does not fit wraps into a column of its
/// own, beside the rail, and is cut there with the heading if it is the first.
fn last_added(commands: &mut Commands, env: &Env) -> Entity {
    let kit = env.kit;
    let m = kit.m;
    let deck = env.deck();
    let added = commands
        .spawn((
            Node {
                width: Val::Percent(100.0),
                flex_grow: 1.0,
                flex_basis: px_fixed(0.0),
                min_height: px_fixed(0.0),
                flex_direction: FlexDirection::Column,
                flex_wrap: FlexWrap::Wrap,
                align_content: AlignContent::FlexStart,
                overflow: Overflow::clip(),
                ..default()
            },
            Pickable::IGNORE,
        ))
        .id();
    // A column keeps its first item whether it fits or not, so that one has
    // no height, and the column's width, which the next one starts after.
    let nothing = commands
        .spawn((
            Node {
                width: Val::Percent(100.0),
                ..default()
            },
            Pickable::IGNORE,
        ))
        .id();
    commands.entity(added).add_child(nothing);
    let title = Phrase::BuildLastAdded.text(env.lang());
    let mut heading = Some(caption(commands, kit, title));
    let zone = env.ui().zone().unwrap_or(Zone::Main);
    for &slot in deck.last_added() {
        let Some(card) = deck.card(slot) else {
            continue;
        };
        let listed = deck.listed_of(slot, zone);
        if listed == 0 && deck.is_commander(slot) {
            // It stands above, in the commander's own place.
            continue;
        }
        let hover = crate::buildui::print_hover(deck, card, None, env.lang());
        let row = commands
            .spawn((
                Role::Row,
                Node {
                    width: Val::Percent(100.0),
                    height: px_fixed(m.hit),
                    margin: UiRect::top(m.px(8.0)),
                    flex_shrink: 0.0,
                    align_items: AlignItems::Center,
                    column_gap: m.px(8.0),
                    overflow: Overflow::clip(),
                    ..default()
                },
                Press::Build(BuildPress::Inspect(slot)),
                crate::lobby::carry::Recent,
                crate::lobby::carry::Row(slot, zone),
                hover.clone(),
            ))
            .id();
        let thumb = crate::lobby::thumbnails::spawn(commands, &hover);
        let height = m.hit - 6.0;
        commands.entity(thumb).insert(Node {
            width: px_fixed((height * 5.0 / 7.0).round()),
            height: px_fixed(height.round()),
            flex_shrink: 0.0,
            border_radius: BorderRadius::all(px_fixed(3.0)),
            ..default()
        });
        let name = cell(commands, kit, &card.name, m.small, tokens::INK, true);
        commands.entity(name).insert(Node {
            flex_grow: 1.0,
            flex_basis: px_fixed(0.0),
            min_width: px_fixed(0.0),
            overflow: Overflow::clip_x(),
            ..default()
        });
        let n = words(commands, kit, &listed.to_string(), m.small, tokens::GOLD);
        commands.entity(row).add_children(&[thumb, name, n]);
        let Some(heading) = heading.take() else {
            commands.entity(added).add_child(row);
            continue;
        };
        let headed = headed_row(commands, heading, row);
        commands.entity(added).add_child(headed);
    }
    if let Some(heading) = heading {
        commands.entity(added).add_child(heading);
    }
    added
}

fn headed_row(commands: &mut Commands, heading: Entity, row: Entity) -> Entity {
    commands
        .spawn((
            Node {
                width: percent(100),
                flex_direction: FlexDirection::Column,
                flex_shrink: 0.0,
                ..default()
            },
            Pickable::IGNORE,
        ))
        .add_children(&[heading, row])
        .id()
}

/// Narrow's bottom tab bar: Pool · Deck n · Stats.
pub(super) fn tabbar(commands: &mut Commands, holder: Entity, env: &Env) {
    let kit = env.kit;
    let m = kit.m;
    let lang = env.lang();
    let size = env.deck().led().brief();
    let bar = commands
        .spawn((
            Role::Panel,
            Node {
                width: Val::Percent(100.0),
                height: m.px(52.0),
                flex_shrink: 0.0,
                border: UiRect::top(px_fixed(1.0)),
                ..default()
            },
            BackgroundColor(tokens::PANEL),
            BorderColor::all(tokens::BORDER),
            BoxShadow(vec![
                ShadowStyle {
                    color: Color::srgba(0.0, 0.0, 0.0, 0.36),
                    x_offset: px_fixed(0.0),
                    y_offset: px_fixed(-2.0),
                    spread_radius: px_fixed(0.0),
                    blur_radius: px_fixed(6.0),
                },
                ShadowStyle {
                    color: Color::srgba(0.0, 0.0, 0.0, 0.50),
                    x_offset: px_fixed(0.0),
                    y_offset: px_fixed(-8.0),
                    spread_radius: px_fixed(-1.0),
                    blur_radius: px_fixed(20.0),
                },
            ]),
        ))
        .id();
    let panes = [
        (Pane::Pool, Phrase::BuildPanePool.text(lang).to_string()),
        (
            Pane::Deck,
            format!("{} \u{b7} {size}", Phrase::BuildPaneDeck.text(lang)),
        ),
        (Pane::Stats, Phrase::BuildTabStats.text(lang).to_string()),
    ];
    for (i, (pane, said)) in panes.into_iter().enumerate() {
        let on = env.ui().pane == pane;
        let face = commands
            .spawn((
                Role::Tab,
                Node {
                    width: Val::Percent(100.0),
                    height: Val::Percent(100.0),
                    align_items: AlignItems::Center,
                    justify_content: JustifyContent::Center,
                    border: UiRect::top(px_fixed(2.0)),
                    ..default()
                },
                BackgroundColor(if on { tokens::SELECTED } else { Color::NONE }),
                BorderColor::all(if on { tokens::ACCENT } else { Color::NONE }),
            ))
            .id();
        let text = words(
            commands,
            kit,
            &said,
            m.text,
            if on { tokens::INK } else { tokens::MUTED },
        );
        commands.entity(face).add_child(text);
        match pane {
            Pane::Pool => {
                commands
                    .entity(face)
                    .insert(crate::lobby::carry::Target::Pool);
            }
            Pane::Deck => {
                commands
                    .entity(face)
                    .insert(crate::lobby::carry::Target::Body);
            }
            Pane::Stats => {}
        }
        let hit = controls::hit(
            commands,
            kit,
            face,
            (
                Press::Build(BuildPress::SetPane(pane)),
                Stop::item(BUILDER, "panes", u8::try_from(i).unwrap_or(0)),
                Current(on),
            ),
        );
        commands.entity(hit).insert(Node {
            flex_grow: 1.0,
            flex_basis: px_fixed(0.0),
            height: Val::Percent(100.0),
            min_width: px_fixed(0.0),
            ..default()
        });
        commands.entity(bar).add_child(hit);
    }
    commands.entity(holder).add_child(bar);
}
