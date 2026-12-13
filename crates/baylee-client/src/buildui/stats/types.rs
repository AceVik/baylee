#[allow(clippy::wildcard_imports)] // The builder's dashboard vocabulary.
use super::*;

#[allow(clippy::too_many_lines)] // Build the controls in display order.
pub(super) fn draw(commands: &mut Commands, env: &Env, rarity_counts: [u32; 4]) -> Entity {
    let kit = env.kit;
    let m = kit.m;
    let lang = env.lang();
    let deck = env.deck();
    let counts = deck.counts();
    let type_head = caption(commands, kit, Phrase::BuildByType.text(lang));
    let mut type_items = vec![type_head];
    for (group, n) in deck.group_counts() {
        let share = (f64::from(n) / f64::from(counts.main.max(1))) * 100.0;
        let name = cell(
            commands,
            kit,
            group.label().text(lang),
            m.small,
            tokens::INK,
            false,
        );
        commands.entity(name).insert(Node {
            width: m.px(110.0),
            flex_shrink: 0.0,
            ..default()
        });
        let track = commands
            .spawn((
                Node {
                    flex_grow: 1.0,
                    height: m.px(7.0),
                    border_radius: BorderRadius::all(px_fixed(tokens::RADIUS_PILL)),
                    overflow: Overflow::clip(),
                    ..default()
                },
                BackgroundColor(tokens::CONTROL),
                Pickable::IGNORE,
            ))
            .id();
        let fill = commands
            .spawn((
                Node {
                    width: Val::Percent(share as f32),
                    height: Val::Percent(100.0),
                    ..default()
                },
                BackgroundColor(if group == baylee_client_core::deckbuilder::Group::Land {
                    tokens::GOLD
                } else {
                    tokens::ACCENT.with_alpha(0.8)
                }),
                Pickable::IGNORE,
            ))
            .id();
        commands.entity(track).add_child(fill);
        let count_lbl = cell(
            commands,
            kit,
            &format!("{n} ({share:.0}%)"),
            m.small * 0.9,
            tokens::MUTED,
            true,
        );
        commands.entity(count_lbl).insert(Node {
            width: m.px(64.0),
            justify_content: JustifyContent::FlexEnd,
            flex_shrink: 0.0,
            ..default()
        });
        type_items.push(line(commands, kit, &[name, track, count_lbl]));
    }

    let rarity_head = caption(commands, kit, Phrase::BuildRarityDistribution.text(lang));
    type_items.push(rarity_head);
    let rarity_row = commands
        .spawn((
            Node {
                width: Val::Percent(100.0),
                flex_wrap: FlexWrap::Wrap,
                column_gap: m.px(8.0),
                row_gap: m.px(6.0),
                ..default()
            },
            Pickable::IGNORE,
        ))
        .id();
    for (idx, rarity) in [
        Rarity::Common,
        Rarity::Uncommon,
        Rarity::Rare,
        Rarity::Mythic,
    ]
    .into_iter()
    .enumerate()
    {
        let cnt = rarity_counts[idx];
        let pill = commands
            .spawn((
                Node {
                    align_items: AlignItems::Center,
                    column_gap: m.px(6.0),
                    padding: UiRect::axes(m.px(8.0), m.px(4.0)),
                    border: UiRect::all(px_fixed(1.0)),
                    border_radius: BorderRadius::all(px_fixed(6.0)),
                    ..default()
                },
                BackgroundColor(tokens::CONTROL.with_alpha(0.55)),
                BorderColor::all(tokens::BORDER),
                Pickable::IGNORE,
            ))
            .id();
        let dot = crate::buildui::rows::pool::rarity_dot(commands, kit, rarity, lang);
        let txt = cell(
            commands,
            kit,
            &format!("{} \u{b7} {cnt}", rarity_label(rarity, lang)),
            m.small * 0.88,
            tokens::INK,
            cnt > 0,
        );
        commands.entity(pill).add_children(&[dot, txt]);
        commands.entity(rarity_row).add_child(pill);
    }
    type_items.push(rarity_row);
    stat_card(commands, kit, &type_items)
}
