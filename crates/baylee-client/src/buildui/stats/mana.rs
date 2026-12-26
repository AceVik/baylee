#[allow(clippy::wildcard_imports)] // The builder's dashboard vocabulary.
use super::*;

#[allow(clippy::too_many_lines)] // Build the controls in display order.
pub(super) fn draw(commands: &mut Commands, env: &Env, mana_sources: [u32; 5]) -> Option<Entity> {
    let kit = env.kit;
    let m = kit.m;
    let lang = env.lang();
    let deck = env.deck();
    let pips = deck.pips();
    let total_pips: u32 = pips.iter().map(|p| u32::from(*p)).sum();
    let total_sources: u32 = mana_sources.iter().copied().sum();
    if total_pips > 0 || total_sources > 0 {
        let pips_head = caption(
            commands,
            kit,
            &format!(
                "{} \u{b7} {}",
                Phrase::BuildColourPips.text(lang),
                Phrase::BuildPipsVsSources.text(lang)
            ),
        );
        let mut pip_items = vec![pips_head];
        if total_pips > 0 {
            let strip = commands
                .spawn((
                    Node {
                        width: Val::Percent(100.0),
                        height: m.px(10.0),
                        flex_shrink: 0.0,
                        border_radius: BorderRadius::all(px_fixed(tokens::RADIUS_CONTROL)),
                        overflow: Overflow::clip(),
                        ..default()
                    },
                    Pickable::IGNORE,
                ))
                .id();
            for (at, count) in pips.iter().copied().enumerate() {
                if count == 0 {
                    continue;
                }
                let letter = "WUBRG".chars().nth(at).unwrap_or('C');
                let share = f32::from(count) / total_pips as f32;
                let part = commands
                    .spawn((
                        Node {
                            width: Val::Percent(share * 100.0),
                            height: Val::Percent(100.0),
                            align_items: AlignItems::Center,
                            justify_content: JustifyContent::Center,
                            overflow: Overflow::clip(),
                            ..default()
                        },
                        BackgroundColor(mana_tone(letter)),
                        Pickable::IGNORE,
                    ))
                    .id();
                commands.entity(strip).add_child(part);
            }
            pip_items.push(strip);
        }

        let balance_row = commands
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
        for (at, letter) in "WUBRG".chars().enumerate() {
            let p_cnt = pips[at];
            let s_cnt = mana_sources[at];
            if p_cnt == 0 && s_cnt == 0 {
                continue;
            }
            let badge = commands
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
                    BorderColor::all(mana_tone(letter).with_alpha(0.65)),
                    Pickable::IGNORE,
                ))
                .id();
            let disc = crate::manaui::spawn_identity(
                commands,
                kit.fonts,
                &letter.to_string(),
                m.scaled(16.0),
                px_fixed(0.0),
            );
            // Even a single pip gets a readable share. An in-bar label
            // could be narrower than a single glyph in a five-colour deck.
            let mut words =
                Phrase::BuildPipsDetail.fill(lang, &[&p_cnt.to_string(), &s_cnt.to_string()]);
            if let Some(pct) = (u32::from(p_cnt) * 100 + total_pips / 2).checked_div(total_pips) {
                words = format!("{pct}% · {words}");
            }
            let detail = wrapping(commands, kit, &words, m.small * 0.88, tokens::INK);
            commands.entity(badge).add_children(&[disc, detail]);
            commands.entity(balance_row).add_child(badge);
        }
        pip_items.push(balance_row);
        pip_items.push(wrapping(
            commands,
            kit,
            Phrase::BuildAnalysisSources.text(lang),
            m.small,
            tokens::MUTED,
        ));
        if deck.missing().is_empty() {
            let leader = deck.leader_pips();
            for (at, colour) in ["W", "U", "B", "R", "G"].iter().enumerate() {
                if (pips[at] > 0 || leader[at] > 0) && mana_sources[at] == 0 {
                    pip_items.push(wrapping(
                        commands,
                        kit,
                        &Phrase::BuildAnalysisNoSource.fill(lang, &[colour]),
                        m.small,
                        tokens::GOLD,
                    ));
                }
            }
        }
        return Some(stat_card(commands, kit, &pip_items));
    }
    None
}
