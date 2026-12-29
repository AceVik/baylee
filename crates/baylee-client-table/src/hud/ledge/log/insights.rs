//! Four independent filters. The totals always describe the whole visible
//! game through the playhead, even while a search narrows the rows.
use super::{
    Duel, LOG_PAD, Lang, UiButton, UiFonts, btn_radius, glyph, icon_tf, palette, search::LogSearch,
    tf,
};
use crate::hud::Hint;
use baylee_client_core::{
    gamelog::{Impact, Topic},
    i18n::ReplayPhrase,
};
use bevy::{picking::events::PointerClick, prelude::*};

pub(crate) fn style(topic: Topic) -> (char, Color) {
    match topic {
        Topic::Damage => ('\u{f06d}', palette::DANGER),
        Topic::Life => (glyph::HEART, palette::HEAL),
        Topic::Graveyard => (glyph::SKULL, palette::LOG_SOFT),
        Topic::Trigger => ('\u{f0e7}', palette::CANDLE),
    }
}

fn value(topic: Topic, impact: Impact) -> String {
    let number = match topic {
        Topic::Damage => i128::from(impact.damage),
        Topic::Life => i128::from(impact.gained) - i128::from(impact.lost),
        Topic::Graveyard => i128::from(impact.graveyard),
        Topic::Trigger => i128::from(impact.triggered),
    };
    match number {
        1000.. => "999+".to_owned(),
        ..=-1000 => "−999+".to_owned(),
        1.. if topic == Topic::Life => format!("+{number}"),
        _ => number.to_string(),
    }
}

/// The same icon, colour and localized totals in both logs and their
/// assistant's preview of a selected turn.
pub fn topic_detail(topic: Topic, impact: Impact, lang: Lang) -> (char, Color, String) {
    let (icon, tint) = style(topic);
    (icon, tint, detail(topic, impact, lang))
}

fn detail(topic: Topic, impact: Impact, lang: Lang) -> String {
    match topic {
        Topic::Damage => ReplayPhrase::HistoryDamage.fill(
            lang,
            &[&impact.damage.to_string(), &impact.combat.to_string()],
        ),
        Topic::Life => ReplayPhrase::HistoryLife.fill(
            lang,
            &[&impact.gained.to_string(), &impact.lost.to_string()],
        ),
        Topic::Graveyard => {
            ReplayPhrase::HistoryGraves.fill(lang, &[&impact.graveyard.to_string()])
        }
        Topic::Trigger => {
            ReplayPhrase::HistoryTriggers.fill(lang, &[&impact.triggered.to_string()])
        }
    }
}

#[derive(Component)]
pub(crate) struct Totals {
    item: Item,
    lang: Lang,
    previous: Option<Impact>,
}

#[derive(Clone, Copy)]
enum Item {
    Topic(Topic, Entity),
    Turn(u32),
}

pub(super) fn turn(turn: u32, lang: Lang) -> impl Bundle {
    (
        Hint(String::new()),
        Totals {
            item: Item::Turn(turn),
            lang,
            previous: None,
        },
    )
}

pub(crate) fn update(
    duel: Res<Duel>,
    mut totals: Query<(&mut Totals, &mut Hint)>,
    mut texts: Query<&mut Text>,
) {
    if !duel.log_open && duel.ending().is_none() {
        return;
    }
    for (mut count, mut hint) in &mut totals {
        let impact = duel.log.impact(match count.item {
            Item::Topic(..) => None,
            Item::Turn(turn) => Some(turn),
        });
        if count.previous == Some(impact) {
            continue;
        }
        if let Item::Topic(topic, label) = count.item
            && let Ok(mut text) = texts.get_mut(label)
        {
            let display = value(topic, impact);
            if text.0 != display {
                text.0 = display;
            }
            hint.0 = detail(topic, impact, count.lang);
        } else {
            hint.0 = turn_detail(impact, count.lang);
        }
        count.previous = Some(impact);
    }
}

pub(crate) fn topics(
    commands: &mut Commands,
    fonts: &UiFonts,
    (lang, hit): (Lang, f32),
    filter: Option<Topic>,
) -> Entity {
    let strip = commands
        .spawn((
            Node {
                padding: UiRect::new(px(LOG_PAD), px(LOG_PAD), px(4), px(0)),
                column_gap: px(4),
                flex_shrink: 0.0,
                ..default()
            },
            Pickable::IGNORE,
        ))
        .id();
    for topic in Topic::ALL {
        let selected = filter == Some(topic);
        let (glyph, color) = style(topic);
        let icon = commands
            .spawn((
                Text::new(glyph.to_string()),
                icon_tf(fonts, 13.0),
                TextColor(color),
                Pickable::IGNORE,
            ))
            .id();
        let value = commands
            .spawn((
                Text::new("0"),
                tf(fonts, 13.0),
                TextColor(palette::INK),
                Pickable::IGNORE,
            ))
            .id();
        let button = commands
            .spawn((
                UiButton,
                Totals {
                    item: Item::Topic(topic, value),
                    lang,
                    previous: None,
                },
                Hint(String::new()),
                Node {
                    flex_basis: px(0),
                    flex_grow: 1.0,
                    min_width: px(44),
                    height: px(hit),
                    align_items: AlignItems::Center,
                    justify_content: JustifyContent::Center,
                    column_gap: px(5),
                    border: UiRect::all(px(1)),
                    border_radius: btn_radius(),
                    ..default()
                },
                BackgroundColor(if selected {
                    color.with_alpha(0.17)
                } else {
                    palette::LOG_HEAD_BOTTOM
                }),
                BorderColor::all(if selected {
                    color
                } else {
                    palette::LOG_GLASS_RULE
                }),
            ))
            .add_children(&[icon, value])
            .observe(
                move |mut click: On<PointerClick>, mut state: ResMut<LogSearch>| {
                    click.propagate(false);
                    state.topic = (state.topic != Some(topic)).then_some(topic);
                },
            )
            .id();
        commands.entity(strip).add_child(button);
    }
    strip
}

pub(super) fn turn_detail(impact: Impact, lang: Lang) -> String {
    Topic::ALL
        .map(|topic| detail(topic, impact, lang))
        .join("\n")
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn bounded_widgets_keep_the_exact_numbers_in_the_detail() {
        let totals = Impact {
            gained: 10,
            lost: 13,
            damage: 12000,
            combat: 7,
            ..default()
        };
        assert_eq!(value(Topic::Damage, totals), "999+");
        assert_eq!(value(Topic::Life, totals), "-3");
        let summary = turn_detail(totals, Lang::De);
        for n in ["12000", "7", "10", "13"] {
            assert!(summary.contains(n));
        }
    }
}
