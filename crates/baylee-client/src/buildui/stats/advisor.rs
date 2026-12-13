//! A compact role breakdown. The wand only prepares a filter request.
#[allow(clippy::wildcard_imports)] // The builder's shared widgets.
use super::*;
use crate::lobby::assistant::{Action, search};
use baylee_client_core::deckbuilder::advisor::Goal;

pub(super) fn panel(commands: &mut Commands, env: &Env) -> Option<Entity> {
    let deck = env.deck();
    let roles = deck.library_roles();
    if roles.total == 0 {
        return None;
    }
    let kit = env.kit;
    let lang = env.lang();
    let heading = caption(commands, kit, Phrase::AdvisorTitle.text(lang));
    let mut items = vec![heading];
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
        let track = bar(commands, kit, count, roles.checked);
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

fn bar(commands: &mut Commands, kit: Kit, count: u32, checked: u32) -> Entity {
    let radius = BorderRadius::all(kit.m.px(4.0));
    let track = commands
        .spawn((
            Node {
                flex_grow: 1.0,
                flex_basis: px_fixed(0.0),
                height: kit.m.px(6.0),
                border_radius: radius,
                ..default()
            },
            BackgroundColor(tokens::BORDER.with_alpha(0.55)),
            Pickable::IGNORE,
        ))
        .id();
    if count > 0 {
        // The entire deck holds at most 250 cards.
        let percent = 100.0 * count as f32 / checked.max(1) as f32;
        let fill = commands
            .spawn((
                Node {
                    width: Val::Percent(percent),
                    height: Val::Percent(100.0),
                    border_radius: radius,
                    ..default()
                },
                BackgroundColor(tokens::ACCENT),
                Pickable::IGNORE,
            ))
            .id();
        commands.entity(track).add_child(fill);
    }
    track
}

fn wand(commands: &mut Commands, env: &Env, goal: Goal) -> Entity {
    let group = if env.ui().stats_sheet {
        BUILDER_SHEET
    } else {
        BUILDER
    };
    let action = (
        Press::Assist(Action::Advise(goal)),
        Stop::item(group, "advisor", goal as u8),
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
