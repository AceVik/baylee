//! A compact role breakdown. The wand only prepares a filter request.
#[allow(clippy::wildcard_imports)] // The builder's shared widgets.
use super::*;
use crate::lobby::assistant::{Action, search};
use baylee_client_core::deckbuilder::advisor::{Goal, Swap};

pub(super) fn panel(
    commands: &mut Commands,
    env: &Env,
    library: LibraryStatistics,
) -> Option<Entity> {
    let deck = env.deck();
    let roles = deck.library_roles();
    let tip = if deck.limited().is_none() && deck.missing().is_empty() {
        roles.swap(library)
    } else {
        None
    };
    if roles.total == 0 && tip.is_none() {
        return None;
    }
    let kit = env.kit;
    let lang = env.lang();
    let mut items = Vec::new();
    if let Some(swap) = tip {
        items.push(scenario(commands, env, swap));
    }
    if roles.total == 0 {
        return Some(stat_card(commands, kit, &items));
    }
    items.push(caption(commands, kit, Phrase::AdvisorTitle.text(lang)));
    for (goal, count) in roles.rows() {
        let label = wrapping(
            commands,
            kit,
            goal.label().text(lang),
            kit.m.small,
            tokens::INK,
        );
        commands
            .entity(label)
            .entry::<Node>()
            .and_modify(|mut node| {
                node.flex_basis = Val::Percent(40.0);
                node.min_width = px_fixed(0.0);
                node.flex_shrink = 1.0;
            });
        let share = count as f32 / roles.checked.max(1) as f32;
        let track = bars::horizontal(
            commands,
            kit,
            bars::Series::Role(goal as u8),
            share,
            if tip.is_some_and(|swap| swap.goal == goal) {
                tokens::GOLD
            } else {
                tokens::ACCENT
            },
        );
        let number = if roles.checked == 0 {
            "—".to_string()
        } else {
            count.to_string()
        };
        let text = cell(commands, kit, &number, kit.m.text, tokens::INK, true);
        commands.entity(text).insert(Node {
            width: kit.m.px(30.0),
            flex_shrink: 0.0,
            ..default()
        });
        let mut row = vec![label, track, text];
        if deck.limited().is_none() {
            row.push(wand(commands, env, goal));
        }
        items.push(line(commands, kit, &row));
    }
    let sample = Phrase::AdvisorSample.fill(
        lang,
        &[&roles.checked.to_string(), &roles.total.to_string()],
    );
    items.push(wrapping(commands, kit, &sample, kit.m.small, tokens::MUTED));
    Some(stat_card(commands, kit, &items))
}

fn scope(env: &Env) -> &'static str {
    if env.ui().stats_sheet {
        BUILDER_SHEET
    } else {
        BUILDER
    }
}

fn scenario(commands: &mut Commands, env: &Env, swap: Swap) -> Entity {
    let kit = env.kit;
    let lang = env.lang();
    let m = kit.m;
    let panel = commands
        .spawn((
            Node {
                width: Val::Percent(100.0),
                flex_direction: FlexDirection::Column,
                padding: UiRect::all(m.px(9.0)),
                row_gap: m.px(4.0),
                border_radius: BorderRadius::all(m.px(8.0)),
                border: UiRect::all(px_fixed(1.0)),
                flex_shrink: 0.0,
                ..default()
            },
            BorderColor::all(tokens::GOLD.with_alpha(0.35)),
            BackgroundColor(tokens::GOLD.with_alpha(0.06)),
            Pickable::IGNORE,
        ))
        .id();
    let title = Phrase::AdvisorSwap.fill(
        lang,
        &[swap.goal.label().text(lang), &swap.extra.to_string()],
    );
    let title = wrapping(commands, kit, &title, m.text, tokens::GOLD);
    let percent = |value: f64| format!("{:.1}%", value * 100.0);
    let before = cell(
        commands,
        kit,
        &percent(swap.before),
        m.text,
        tokens::INK,
        true,
    );
    let after = cell(
        commands,
        kit,
        &percent(swap.after),
        m.text,
        tokens::ACCENT,
        true,
    );
    let arrow = glyph(
        commands,
        kit,
        crate::hud::glyph::ARROW_RIGHT,
        m.small,
        tokens::MUTED,
    );
    let result = line(commands, kit, &[before, arrow, after]);
    let why = Phrase::AdvisorWindow.fill(lang, &[&swap.minimum.to_string()]);
    let note = wrapping(commands, kit, &why, m.small, tokens::INK);
    commands.entity(panel).add_children(&[title, result, note]);
    if search::advisor_off(env.state).is_none() {
        let ask = controls::button_with_icon(
            commands,
            kit,
            crate::hud::glyph::ASSIST,
            Phrase::AdvisorSearch.text(lang),
            Weight::Secondary,
            Live::Yes,
            None,
            (
                Press::Assist(Action::Advise(swap.goal)),
                Stop::item(scope(env), "advisor", 5_u8),
            ),
        );
        commands.entity(panel).add_child(ask);
    }
    panel
}

fn wand(commands: &mut Commands, env: &Env, goal: Goal) -> Entity {
    let action = (
        Press::Assist(Action::Advise(goal)),
        Stop::item(scope(env), "advisor", goal as u8),
    );
    let mark = crate::hud::glyph::ASSIST;
    let lang = env.lang();
    if let Some(reason) = search::advisor_off(env.state) {
        return icon_button_off(commands, env.kit, mark, reason.text(lang), action);
    }
    let button = icon_button(commands, env.kit, mark, false, action);
    let tip = format!(
        "{} · {}",
        Phrase::AdvisorSearch.text(lang),
        goal.label().text(lang)
    );
    controls::attach_tooltip(commands, button, env.kit, &tip);
    button
}
