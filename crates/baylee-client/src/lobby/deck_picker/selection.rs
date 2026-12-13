//! Currently selected deck and disclosure button.
#[allow(clippy::wildcard_imports)]
use super::*;

/// Rich interactive trigger card showing the currently selected deck (artwork,
/// color identity, format, stats, legality/rank badge) with animated chevron.
#[allow(clippy::too_many_arguments, clippy::too_many_lines)]
pub(crate) fn trigger_card(
    commands: &mut Commands,
    kit: Kit,
    lang: Lang,
    deck: Option<&DeckSummary>,
    fallback_title: &str,
    rank_badge: Option<&str>,
    open: bool,
    press: Press,
) -> Entity {
    let identity = deck.map_or("", |d| d.identity.as_str());
    let rim = if open {
        tokens::ACCENT.with_alpha(0.85)
    } else {
        tokens::BORDER
    };
    let card = commands
        .spawn((
            Role::Button,
            Node {
                width: Val::Percent(100.0),
                flex_direction: FlexDirection::Row,
                align_items: AlignItems::Center,
                column_gap: kit.m.px(10.0),
                padding: UiRect::axes(kit.m.px(10.0), kit.m.px(8.0)),
                border: UiRect::all(px_fixed(if open { 1.5 } else { 1.0 })),
                border_radius: BorderRadius::all(px_fixed(tokens::RADIUS_CONTROL)),
                overflow: Overflow::clip(),
                ..default()
            },
            BorderColor::all(rim),
            Pickable::default(),
            parts::identity_gradient(identity),
            surfaces::elevation_control(),
            Feel::rising_to(Color::NONE, tokens::HOVER),
            FeelBorder {
                rest: rim,
                hot: tokens::ACCENT.with_alpha(0.75),
                press: tokens::ACCENT.with_alpha(0.55),
            },
            FeelShadow,
            Sheen,
            press,
        ))
        .id();

    if let Some(deck) = deck {
        let thumb = deck_thumbnail(commands, kit, deck, 76.0);
        commands.entity(card).add_child(thumb);

        let info = commands
            .spawn((
                Node {
                    flex_direction: FlexDirection::Column,
                    flex_grow: 1.0,
                    flex_basis: px_fixed(0.0),
                    min_width: px_fixed(0.0),
                    row_gap: kit.m.px(3.0),
                    overflow: Overflow::clip_x(),
                    ..default()
                },
                Pickable::IGNORE,
            ))
            .id();

        let title_row = commands
            .spawn((
                Node {
                    width: Val::Percent(100.0),
                    align_items: AlignItems::Center,
                    column_gap: kit.m.px(6.0),
                    min_width: px_fixed(0.0),
                    ..default()
                },
                Pickable::IGNORE,
            ))
            .id();
        let name = commands
            .spawn((
                Text::new(&deck.name),
                tf_bold(kit.fonts, kit.m.text),
                TextColor(tokens::INK),
                TextLayout::no_wrap(),
                crate::buildui::ElideText::new(&deck.name),
                Node {
                    flex_shrink: 1.0,
                    min_width: px_fixed(0.0),
                    ..default()
                },
                Pickable::IGNORE,
            ))
            .id();
        commands.entity(title_row).add_child(name);
        if !deck.identity.is_empty() {
            let discs = parts::identity_discs(commands, kit, &deck.identity);
            commands.entity(title_row).add_child(discs);
        }
        commands.entity(info).add_child(title_row);

        let meta_row = parts::row(commands, kit, true);
        let fmt = shelf::format_label(lang, &deck.format);
        let fmt_pill = parts::badge(commands, kit, &fmt, tokens::ACCENT);
        commands.entity(meta_row).add_child(fmt_pill);

        let counts = count_summary(deck, lang);
        if !counts.is_empty() {
            let stats = parts::line(commands, kit, &counts, kit.m.small, tokens::MUTED);
            commands.entity(meta_row).add_child(stats);
        }
        if let Some(rank_text) = rank_badge {
            let rb = parts::badge_with(commands, kit, glyph::TROPHY, rank_text, tokens::GOLD);
            commands.entity(meta_row).add_child(rb);
        }
        if let Some(status) = default_status_badge(deck, lang) {
            let sb = match status.icon {
                Some(ic) => parts::badge_with(commands, kit, ic, &status.text, status.color),
                None => parts::badge(commands, kit, &status.text, status.color),
            };
            commands.entity(meta_row).add_child(sb);
        }
        commands.entity(info).add_child(meta_row);

        if !deck.commanders.is_empty() {
            let cmd = deck.commanders.join(" · ");
            let cmd_line = parts::marked_line(
                commands,
                kit,
                glyph::CROWN,
                &cmd,
                kit.m.small * 0.92,
                tokens::MUTED,
            );
            commands.entity(info).add_child(cmd_line);
        }

        if let Some(art) = deck.art() {
            let credit = parts::art_credit(commands, kit, lang, &art);
            commands.entity(info).add_child(credit);
        }
        commands.entity(card).add_child(info);
    } else {
        let placeholder = parts::line(commands, kit, fallback_title, kit.m.text, tokens::MUTED);
        commands.entity(card).add_child(placeholder);
        let grow = parts::grow(commands);
        commands.entity(card).add_child(grow);
    }

    let caret = commands
        .spawn((
            Text::new(
                if open {
                    glyph::CHEVRON_UP
                } else {
                    glyph::CHEVRON_DOWN
                }
                .to_string(),
            ),
            icon_tf(kit.fonts, kit.m.small),
            TextColor(if open { tokens::ACCENT } else { tokens::MUTED }),
            Pickable::IGNORE,
        ))
        .id();
    commands.entity(card).add_child(caret);
    card
}
