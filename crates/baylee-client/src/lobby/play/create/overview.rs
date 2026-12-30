//! All readouts come from the draft. Empty chairs preview capacity only:
//! no players have joined and the room does not exist yet.
#[allow(clippy::wildcard_imports)]
use super::*;
use crate::hud::{glyph, icon_tf, tf_bold};

/// In the two-column sheet the captions sit above their controls, so the
/// shortcuts have the full track and keep the same hit area.
pub(super) fn row(
    commands: &mut Commands,
    kit: Kit,
    columns: bool,
    caption: &[Entity],
    content: &[Entity],
) -> Entity {
    if !columns {
        return form::row_with(commands, kit, caption, content);
    }
    let title = form::beside(commands, kit, caption);
    commands
        .spawn((
            Node {
                width: percent(100),
                flex_direction: FlexDirection::Column,
                row_gap: kit.m.px(5.),
                flex_shrink: 0.,
                ..default()
            },
            Pickable::IGNORE,
        ))
        .add_child(title)
        .add_children(content)
        .id()
}

fn icon(commands: &mut Commands, kit: Kit, mark: char, accent: Color, size: f32) -> Entity {
    commands
        .spawn((
            Text::new(mark.to_string()),
            icon_tf(kit.fonts, size),
            TextColor(accent),
            Pickable::IGNORE,
        ))
        .id()
}

pub(super) fn heading(
    commands: &mut Commands,
    kit: Kit,
    mark: char,
    title: Phrase,
    accent: Color,
) -> Entity {
    let mark = icon(commands, kit, mark, accent, kit.m.text);
    let name = commands
        .spawn((
            Text::new(title.text(kit.lang())),
            tf_bold(kit.fonts, kit.m.text * 1.1),
            TextColor(tokens::INK),
            Pickable::IGNORE,
        ))
        .id();
    let line = commands
        .spawn((
            Node {
                flex_grow: 1.,
                height: px_fixed(1.),
                ..default()
            },
            BackgroundGradient::from(LinearGradient::to_right(vec![
                ColorStop::new(accent.with_alpha(0.52), percent(0)),
                ColorStop::new(accent.with_alpha(0.02), percent(100)),
            ])),
            Pickable::IGNORE,
        ))
        .id();
    form::beside(commands, kit, &[mark, name, line])
}

/// Clock presets are gateway-specific. Keep arbitrary typed durations exact.
fn duration(lang: Lang, secs: u32) -> String {
    match secs {
        0 => Phrase::ClockUntimed.text(lang).to_owned(),
        1..60 => Phrase::ClockSeconds.fill(lang, &[&secs.to_string()]),
        _ => format!("{}:{:02}", secs / 60, secs % 60),
    }
}

pub(super) fn summary(
    commands: &mut Commands,
    kit: Kit,
    state: &LobbyState,
    draft: &TableDraft,
) -> Entity {
    let online = state.can_play_online();
    let track = commands
        .spawn((
            Node {
                width: percent(100),
                display: Display::Grid,
                grid_template_columns: vec![RepeatedGridTrack::flex(
                    if online { 3 } else { 2 },
                    1.,
                )],
                padding: UiRect::vertical(kit.m.px(8.)),
                border_radius: BorderRadius::all(kit.m.px(tokens::RADIUS_CONTROL)),
                ..default()
            },
            BackgroundColor(Color::BLACK.with_alpha(0.24)),
            Pickable::IGNORE,
        ))
        .id();
    let mut stats = vec![
        (
            Field::TableLife,
            glyph::HEART,
            Phrase::CreateLife,
            Some(draft.archenemy().map_or_else(
                || draft.life.to_string(),
                |s| {
                    let base = draft.template.life();
                    format!(
                        "{} / {}",
                        s.boss_life.unwrap_or(2 * base),
                        s.ally_life.unwrap_or(base)
                    )
                },
            )),
            Color::srgb(1., 0.54, 0.48),
        ),
        (
            Field::TableMulligans,
            glyph::HAND,
            Phrase::CreateMulligans,
            Some(draft.mulligans.to_string()),
            tokens::GOLD,
        ),
    ];
    if online {
        stats.push((
            Field::TableTime,
            glyph::CLOCK,
            Phrase::SheetClock,
            draft
                .clock
                .seconds(&state.lobby.clocks())
                .map(|s| duration(kit.lang(), s)),
            tokens::ACCENT,
        ));
    }
    for (field, mark, label, value, tint) in stats {
        // The draft retains its last valid settings while a field is
        // incomplete. Do not present those as the player's current input.
        let value = value.filter(|_| values::valid(state, field));
        let cell = metric(commands, kit, mark, label, value.as_deref(), tint);
        commands.entity(track).add_child(cell);
    }
    track
}

fn metric(
    commands: &mut Commands,
    kit: Kit,
    mark: char,
    label: Phrase,
    value: Option<&str>,
    tint: Color,
) -> Entity {
    let color = if value.is_some() {
        tokens::INK
    } else {
        tokens::GOLD
    };
    let mark = icon(commands, kit, mark, tint, kit.m.small);
    // Let ordinary values keep their intrinsic width. A zero minimum
    // with character wrapping made the auto-sized row one digit wide.
    let long_clock = value.is_some_and(|text| text.chars().count() > 9);
    let number = commands
        .spawn((
            Text::new(value.unwrap_or("—")),
            tf_bold(kit.fonts, if long_clock { kit.m.small } else { kit.m.text }),
            if long_clock {
                TextLayout::new(Justify::Center, bevy::text::LineBreak::WordBoundary)
            } else {
                TextLayout::no_wrap()
            },
            TextColor(color),
            Pickable::IGNORE,
        ))
        .id();
    let reading = form::beside(commands, kit, &[mark, number]);
    commands
        .entity(reading)
        .entry::<Node>()
        .and_modify(|mut n| {
            n.justify_content = JustifyContent::Center;
        });
    let words = controls::label(
        commands,
        kit,
        label.text(kit.lang()),
        kit.m.small,
        tokens::MUTED,
    );
    form::fit_label(commands, words, Justify::Center);
    commands
        .spawn((
            Node {
                min_width: px(0),
                flex_direction: FlexDirection::Column,
                row_gap: kit.m.px(3.),
                padding: UiRect::horizontal(kit.m.px(3.)),
                ..default()
            },
            Pickable::IGNORE,
        ))
        .add_children(&[reading, words])
        .id()
}

/// Positions on an oval with the first chair at the near edge.
fn chair(at: usize, total: usize) -> Vec2 {
    let angle = std::f32::consts::TAU * f32::from(u8::try_from(at).unwrap_or_default())
        / f32::from(u8::try_from(total).unwrap_or(8).max(2));
    Vec2::new(108. * angle.sin(), 39. * angle.cos())
}

pub(super) fn seats(
    commands: &mut Commands,
    kit: Kit,
    draft: &TableDraft,
    accent: Color,
) -> Entity {
    let table = commands
        .spawn((
            Node {
                width: kit.m.px(218.),
                height: kit.m.px(80.),
                align_self: AlignSelf::Center,
                justify_content: JustifyContent::Center,
                align_items: AlignItems::Center,
                column_gap: kit.m.px(8.),
                border: UiRect::all(kit.m.px(1.)),
                margin: UiRect::vertical(kit.m.px(12.)),
                border_radius: BorderRadius::all(px_fixed(tokens::RADIUS_PILL)),
                ..default()
            },
            BackgroundColor(tokens::CONTROL),
            BackgroundGradient::from(LinearGradient::to_bottom(vec![
                ColorStop::new(tokens::ACCENT.with_alpha(0.19), percent(0)),
                ColorStop::new(tokens::ACCENT.with_alpha(0.04), percent(100)),
            ])),
            BorderColor::all(tokens::GOLD.with_alpha(0.58)),
            Pickable::IGNORE,
        ))
        .id();
    let count = Phrase::SeatCount.fill(kit.lang(), &[&draft.players.to_string()]);
    let glyph = template_visuals(draft.template, kit.lang()).0;
    let symbol = icon(commands, kit, glyph, accent, kit.m.text);
    let label = controls::label(commands, kit, &count, kit.m.text, tokens::INK);
    commands.entity(table).add_children(&[symbol, label]);
    for at in 0..draft.players {
        let p = chair(at, draft.players);
        let mark = icon(commands, kit, glyph::CHAIR, tokens::ACCENT, kit.m.small);
        let seat = commands
            .spawn((
                Node {
                    position_type: PositionType::Absolute,
                    left: kit.m.px(96. + p.x),
                    top: kit.m.px(27. + p.y),
                    width: kit.m.px(24.),
                    height: kit.m.px(24.),
                    align_items: AlignItems::Center,
                    justify_content: JustifyContent::Center,
                    border: UiRect::all(px_fixed(1.)),
                    border_radius: BorderRadius::all(px_fixed(tokens::RADIUS_PILL)),
                    ..default()
                },
                BackgroundColor(tokens::OPAQUE),
                BorderColor::all(tokens::ACCENT.with_alpha(0.6)),
                Pickable::IGNORE,
            ))
            .add_child(mark)
            .id();
        commands.entity(table).add_child(seat);
    }
    table
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn preview_chairs_never_overlap() {
        for n in 2..=8 {
            for i in 0..n {
                let seat = chair(i, n);
                for j in 0..i {
                    assert!(seat.distance(chair(j, n)) > 24.);
                }
            }
        }
    }

    #[test]
    fn clock_keeps_partial_minutes_and_untimed_tables() {
        assert_eq!(duration(Lang::De, 77), "1:17");
        assert_eq!(duration(Lang::De, 0), Phrase::ClockUntimed.text(Lang::De));
        assert_eq!(duration(Lang::En, 3600), "60:00");
    }
}
