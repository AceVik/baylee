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

#[allow(clippy::too_many_lines)] // Build the controls in display order.
pub(super) fn draw(commands: &mut Commands, env: &Env) -> (Entity, [u32; 4]) {
    let kit = env.kit;
    let m = kit.m;
    let lang = env.lang();
    let deck = env.deck();
    let counts = deck.counts();
    // ---- Compute detailed deck statistics from main deck entries
    let mut nonland_count = 0_u32;
    let mut total_cmc = 0_u32;
    let mut instant_speed = 0_u32;
    let mut legendary_count = 0_u32;
    let mut rarity_counts = [0_u32; 4]; // Common, Uncommon, Rare, Mythic

    for entry in deck.entries(Zone::Main) {
        let Some(card) = deck.card(entry.slot) else {
            continue;
        };
        let n = u32::from(entry.count);
        let is_land = card.is("Land");
        if !is_land {
            nonland_count += n;
            total_cmc += card.cmc * n;
        }
        if card.is("Instant")
            || card.oracle_text.contains("Flash")
            || card.oracle_text.contains("Aufblitzen")
        {
            instant_speed += n;
        }
        if card.type_line.contains("Legendary") || card.type_line.contains("Legendär") {
            legendary_count += n;
        }
        match deck.entry_rarity(entry) {
            Rarity::Common => rarity_counts[0] += n,
            Rarity::Uncommon => rarity_counts[1] += n,
            Rarity::Rare => rarity_counts[2] += n,
            Rarity::Mythic | Rarity::Special | Rarity::Bonus => rarity_counts[3] += n,
        }
    }

    let avg_cmc = if nonland_count > 0 {
        f64::from(total_cmc) / f64::from(nonland_count)
    } else {
        0.0
    };
    let land_share = f64::from(counts.lands) / f64::from(counts.main.max(1));
    let land_pct = (land_share * 100.0).round() as u32;
    let instant_pct =
        ((f64::from(instant_speed) / f64::from(nonland_count.max(1))) * 100.0).round() as u32;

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
        tokens::ACCENT,
        Phrase::BuildStatAvgMana.text(lang),
        &format!("{avg_cmc:.2}"),
        &Phrase::BuildStatManaSub.fill(lang, &[&total_cmc.to_string(), &nonland_count.to_string()]),
    );
    let kpi_lands = kpi_tile(
        commands,
        kit,
        '\u{f6fc}',
        tokens::GOLD,
        Phrase::BuildStatLandShare.text(lang),
        &format!("{land_pct}%"),
        &Phrase::BuildLandShare.fill(lang, &[&counts.lands.to_string(), &counts.main.to_string()]),
    );
    let kpi_tempo = kpi_tile(
        commands,
        kit,
        '\u{f0e7}',
        Color::srgb(0.45, 0.78, 0.96),
        Phrase::BuildStatInstantSpeed.text(lang),
        &format!("{instant_speed} ({instant_pct}%)"),
        &Phrase::BuildStatLegendary.fill(lang, &[&legendary_count.to_string()]),
    );
    let kpi_record = kpi_tile(
        commands,
        kit,
        '\u{f091}',
        if tier_lvl >= 5 {
            tokens::GOLD
        } else {
            tokens::ACCENT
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
    (kpi_row, rarity_counts)
}
