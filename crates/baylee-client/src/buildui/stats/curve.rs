#[allow(clippy::wildcard_imports)] // The builder's dashboard vocabulary.
use super::*;

/// The tallest a curve bar gets, before the text step.
const CURVE_HEIGHT: f32 = 82.0;

#[allow(clippy::too_many_lines)] // Build the controls in display order.
pub(super) fn draw(commands: &mut Commands, env: &Env) -> Entity {
    let kit = env.kit;
    let m = kit.m;
    let lang = env.lang();
    let deck = env.deck();
    let ui = env.ui();
    let mut heading = format!(
        "{} \u{b7} {}",
        Phrase::BuildManaCurve.text(lang),
        Phrase::BuildCurveNote.text(lang)
    );
    if let Some(group) = ui.lit {
        heading.push_str(" \u{b7} ");
        heading.push_str(&Phrase::BuildCurveLit.fill(lang, &[group.label().text(lang)]));
    }
    let curve_head = caption(commands, kit, &heading);

    let chips = commands
        .spawn((
            Node {
                width: Val::Percent(100.0),
                flex_wrap: FlexWrap::Wrap,
                column_gap: m.px(6.0),
                row_gap: m.px(6.0),
                ..default()
            },
            Pickable::IGNORE,
        ))
        .id();
    for (i, group) in STAT_GROUPS.iter().enumerate() {
        let on = ui.lit == Some(*group);
        let chip = controls::chip(
            commands,
            kit,
            group.label().text(lang),
            on,
            None,
            on,
            (
                Press::Build(BuildPress::SetLit(if on { None } else { Some(*group) })),
                Stop::item(scope(env), "lit", u8::try_from(i).unwrap_or(0)),
                Current(on),
            ),
        );
        commands.entity(chips).add_child(chip);
    }

    let curve = deck.curve_lit(ui.lit);
    let tallest = curve.iter().map(|(all, _)| *all).max().unwrap_or(0).max(1);
    let bars = commands
        .spawn((
            Node {
                width: Val::Percent(100.0),
                height: px_fixed(m.scaled(CURVE_HEIGHT) + m.small * 3.0),
                align_items: AlignItems::FlexEnd,
                column_gap: m.px(8.0),
                flex_shrink: 0.0,
                ..default()
            },
            Pickable::IGNORE,
        ))
        .id();
    for (bucket, (all, lit)) in curve.iter().copied().enumerate() {
        let cmc = u32::try_from(bucket).unwrap_or(0);
        let col = commands
            .spawn((
                Node {
                    flex_grow: 1.0,
                    flex_basis: px_fixed(0.0),
                    height: Val::Percent(100.0),
                    flex_direction: FlexDirection::Column,
                    justify_content: JustifyContent::FlexEnd,
                    align_items: AlignItems::Center,
                    row_gap: m.px(2.0),
                    ..default()
                },
                Press::Build(BuildPress::SetCmc(cmc)),
                Stop::item(
                    scope(env),
                    "curve-bucket",
                    u8::try_from(bucket).unwrap_or(0),
                ),
            ))
            .id();
        let n = words(
            commands,
            kit,
            &if all == 0 {
                String::new()
            } else {
                all.to_string()
            },
            m.small,
            tokens::INK,
        );
        let full = m.scaled(CURVE_HEIGHT);
        let height = 4.0 + (full - 4.0) * f32::from(all) / f32::from(tallest);
        let bar = commands
            .spawn((
                Node {
                    width: Val::Percent(100.0),
                    height: px_fixed(height),
                    flex_direction: FlexDirection::Column,
                    justify_content: JustifyContent::FlexEnd,
                    border_radius: BorderRadius::all(px_fixed(4.0)),
                    overflow: Overflow::clip(),
                    ..default()
                },
                BackgroundColor(tokens::CONTROL),
                Pickable::IGNORE,
            ))
            .id();
        if all > 0 {
            let share = if ui.lit.is_some() {
                f32::from(lit) / f32::from(all)
            } else {
                1.0
            };
            let fill = commands
                .spawn((
                    Node {
                        width: Val::Percent(100.0),
                        height: Val::Percent(100.0),
                        ..default()
                    },
                    bars::Fill(bars::Series::Curve(bucket), share),
                    BackgroundColor(tokens::ACCENT.with_alpha(0.82)),
                    Pickable::IGNORE,
                ))
                .id();
            commands.entity(bar).add_child(fill);
        }
        let label = words(
            commands,
            kit,
            &if bucket + 1 == CURVE_BUCKETS {
                format!("{cmc}+")
            } else {
                cmc.to_string()
            },
            m.small,
            tokens::MUTED,
        );
        commands.entity(col).add_children(&[n, bar, label]);
        commands.entity(bars).add_child(col);
    }
    stat_card(commands, kit, &[curve_head, chips, bars])
}
