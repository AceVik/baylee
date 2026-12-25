#[allow(clippy::wildcard_imports)] // The builder's dashboard vocabulary.
use super::*;

/// Spawns a compact KPI tile for the top metrics row.
fn kpi_tile(
    commands: &mut Commands,
    kit: Kit,
    icon_ch: char,
    accent: Color,
    label_txt: &str,
    value_txt: &str,
    sub_txt: &str,
) -> Entity {
    let m = kit.m;
    let box_node = commands
        .spawn((
            Node {
                flex_grow: 1.0,
                flex_basis: Val::Percent(45.0),
                min_width: m.px(160.0),
                flex_direction: FlexDirection::Column,
                row_gap: m.px(2.0),
                padding: UiRect::axes(m.px(10.0), m.px(6.0)),
                border: UiRect::all(px_fixed(1.0)),
                border_radius: BorderRadius::all(px_fixed(tokens::RADIUS_CONTROL)),
                overflow: Overflow::clip(),
                ..default()
            },
            BackgroundColor(tokens::CONTROL.with_alpha(0.55)),
            BorderColor::all(accent.with_alpha(0.42)),
            surfaces::elevation_subcard(),
            Pickable::IGNORE,
        ))
        .id();
    let ico = glyph(commands, kit, icon_ch, m.small * 0.9, accent);
    let lbl = cell(
        commands,
        kit,
        label_txt,
        m.small * 0.86,
        tokens::MUTED,
        true,
    );
    commands.entity(lbl).insert(Node {
        flex_grow: 1.0,
        flex_shrink: 1.0,
        flex_basis: px_fixed(0.0),
        min_width: px_fixed(0.0),
        overflow: Overflow::clip_x(),
        ..default()
    });
    let top_row = line(commands, kit, &[ico, lbl]);
    let val = cell(commands, kit, value_txt, m.head * 0.98, tokens::INK, true);
    commands.entity(val).insert(Node {
        width: Val::Percent(100.0),
        min_width: px_fixed(0.0),
        overflow: Overflow::clip_x(),
        ..default()
    });
    let sub = cell(commands, kit, sub_txt, m.small * 0.86, accent, false);
    commands.entity(sub).insert(Node {
        width: Val::Percent(100.0),
        min_width: px_fixed(0.0),
        overflow: Overflow::clip_x(),
        ..default()
    });
    commands.entity(box_node).add_children(&[top_row, val, sub]);
    box_node
}

pub(super) fn draw(commands: &mut Commands, env: &Env) -> (Entity, [u32; 4]) {
    let kit = env.kit;
    let m = kit.m;
    let lang = env.lang();
    let deck = env.deck();
    let counts = deck.library_counts();
    let stats = deck.statistics();
    let nonlands = counts.main.saturating_sub(counts.lands);
    let tempo = stats.instant_speed.map_or_else(
        || "—".into(),
        |n| {
            let pct = f64::from(n) * 100.0 / f64::from(nonlands.max(1));
            format!("{n} ({pct:.0}%)")
        },
    );

    let deck_key = deck.editing().unwrap_or("new");
    let record = env.prefs.stats_for_deck(deck_key);
    let tier = record.rank_tier();
    let tier_lvl = tier.level();
    let tier_title = tier.title(lang);
    let win_pct = record.win_rate_pct().unwrap_or(0);

    // ---- 1. Top KPI Row
    let kpi_row = commands
        .spawn((
            Node {
                width: Val::Percent(100.0),
                flex_wrap: FlexWrap::Wrap,
                column_gap: m.px(8.0),
                row_gap: m.px(8.0),
                ..default()
            },
            Pickable::IGNORE,
        ))
        .id();
    let kpi_mv = kpi_tile(
        commands,
        kit,
        '\u{f51e}',
        tokens::READY,
        Phrase::BuildStatAvgMana.text(lang),
        &stats
            .average_mana
            .map_or_else(|| "—".into(), |avg| format!("{avg:.2}")),
        &Phrase::BuildStatManaSub.fill(
            lang,
            &[&stats.total_mana.to_string(), &nonlands.to_string()],
        ),
    );
    let kpi_lands = kpi_tile(
        commands,
        kit,
        '\u{f6fc}',
        tokens::GOLD,
        Phrase::BuildStatLandShare.text(lang),
        &stats
            .land_share
            .map_or_else(|| "—".into(), |share| format!("{:.0}%", share * 100.0)),
        &Phrase::BuildLandShare.fill(lang, &[&counts.lands.to_string(), &counts.main.to_string()]),
    );
    let kpi_tempo = kpi_tile(
        commands,
        kit,
        '\u{f0e7}',
        Color::srgb(0.45, 0.78, 0.96),
        Phrase::BuildStatInstantSpeed.text(lang),
        &tempo,
        &stats.legendary.map_or_else(
            || "—".into(),
            |n| Phrase::BuildStatLegendary.fill_count(lang, n, &[&n.to_string()]),
        ),
    );
    let kpi_record = kpi_tile(
        commands,
        kit,
        '\u{f091}',
        if tier_lvl >= 5 {
            tokens::GOLD
        } else {
            tokens::READY
        },
        Phrase::BuildStatRecord.text(lang),
        &if record.games_played > 0 {
            Phrase::BuildStatRecordLine.fill(
                lang,
                &[
                    &record.wins.to_string(),
                    &record.games_played.to_string(),
                    &win_pct.to_string(),
                ],
            )
        } else {
            Phrase::BuildStatNoGames.text(lang).to_string()
        },
        &Phrase::BuildStatTierLine.fill(lang, &[&tier_lvl.to_string(), tier_title]),
    );
    commands
        .entity(kpi_row)
        .add_children(&[kpi_mv, kpi_lands, kpi_tempo, kpi_record]);
    (kpi_row, stats.rarities)
}
