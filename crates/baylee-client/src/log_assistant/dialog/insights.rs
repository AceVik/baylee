//! Read only the bounded projection already prepared for the selected task.
//! Never look up extra events, roster names, chat or the current board.
use super::{Action, Kit, Questions, controls, glyph, links, paragraph, tokens};
use baylee_client_core::{gamelog::Topic, i18n::Phrase};
use bevy::prelude::*;

const PAGE: usize = 5;
const TEMPLATES: [Phrase; 3] = [
    Phrase::LogRecap,
    Phrase::LogStackQuestion,
    Phrase::LogTriggerQuestion,
];

pub(super) fn shortcut(q: &Questions, key: KeyCode, lang: super::Lang) -> Option<Action> {
    let template = match key {
        KeyCode::Digit1 => 0,
        KeyCode::Digit2 => 1,
        KeyCode::Digit3 => 2,
        KeyCode::KeyP => {
            let (events, _) = counts(q);
            return (events > 0).then(|| toggle(q, events));
        }
        KeyCode::PageUp => return Some(Action::Preview(Some(q.preview?.saturating_sub(1)))),
        KeyCode::PageDown => {
            let last = counts(q).0.saturating_sub(1) / PAGE;
            return Some(Action::Preview(Some((q.preview? + 1).min(last))));
        }
        _ => return None,
    };
    Some(Action::Template(TEMPLATES[template], lang))
}

fn toggle(q: &Questions, events: usize) -> Action {
    Action::Preview(
        q.preview
            .is_none()
            .then_some(events.saturating_sub(1) / PAGE),
    )
}

pub(super) fn shortcuts(commands: &mut Commands, kit: Kit, empty: bool, replying: bool) -> Entity {
    let row = links::group(commands);
    if replying {
        for (phrase, action) in [
            (Phrase::LogQuote, Action::Quote),
            (Phrase::LogNewTopic, Action::NewTopic),
        ] {
            let chip = controls::chip(
                commands,
                kit,
                phrase.text(kit.lang()),
                false,
                None,
                false,
                action,
            );
            commands.entity(row).add_child(chip);
        }
    }
    if empty && !replying {
        for (index, phrase) in TEMPLATES.into_iter().enumerate() {
            let button = links::link(
                commands,
                kit,
                phrase.text(kit.lang()),
                tokens::INK,
                false,
                Action::Template(phrase, kit.lang()),
            );
            if let Some(cap) =
                controls::key_cap(commands, kit, &format!("{}+{}", modifier(), index + 1))
            {
                commands
                    .entity(button)
                    .insert_children(0, &[cap])
                    .entry::<Node>()
                    .and_modify(|mut n| n.column_gap = px(8));
            }
            commands.entity(row).add_child(button);
        }
    } else if !empty {
        let clear = controls::chip(
            commands,
            kit,
            Phrase::ImportClear.text(kit.lang()),
            false,
            None,
            false,
            Action::Clear,
        );
        commands.entity(row).add_child(clear);
    }
    let paste = controls::chip(
        commands,
        kit,
        Phrase::PasteFromClipboard.text(kit.lang()),
        false,
        None,
        false,
        Action::Paste,
    );
    commands.entity(row).add_child(paste);
    row
}

fn modifier() -> &'static str {
    if cfg!(target_os = "macos") {
        "Cmd"
    } else {
        "Ctrl"
    }
}

fn metric(
    commands: &mut Commands,
    kit: Kit,
    icon: char,
    caption: Phrase,
    value: &str,
    tint: Color,
) -> Entity {
    let badge = commands
        .spawn((
            Text::new(icon.to_string()),
            baylee_client_kit::fonts::icon_tf(kit.fonts, kit.m.text),
            TextColor(tint),
            Pickable::IGNORE,
        ))
        .id();
    let label = controls::label(
        commands,
        kit,
        caption.text(kit.lang()),
        kit.m.small,
        tokens::INK,
    );
    let number = controls::label(commands, kit, value, kit.m.text, tint);
    let air = commands
        .spawn(Node {
            flex_grow: 1.,
            ..default()
        })
        .id();
    commands
        .spawn((
            Node {
                flex_grow: 1.,
                align_items: AlignItems::Center,
                column_gap: px(7),
                padding: UiRect::axes(px(12), px(8)),
                border_radius: BorderRadius::all(px(10)),
                border: UiRect::all(px(1)),
                ..default()
            },
            BorderColor::all(tint.with_alpha(0.16)),
            BackgroundColor(tint.with_alpha(0.025)),
            BackgroundGradient::from(LinearGradient::new(
                LinearGradient::TO_RIGHT,
                vec![
                    ColorStop::auto(tint.with_alpha(0.052)),
                    ColorStop::auto(tint.with_alpha(0.0)),
                ],
            )),
        ))
        .add_children(&[badge, label, air, number])
        .id()
}

fn counts(q: &Questions) -> (usize, usize) {
    if let Some(log) = &q.excerpt {
        (
            log.rows.len(),
            log.rows.iter().map(|r| r.text.chars().count()).sum(),
        )
    } else if let Some((_, _, lines)) = &q.legacy {
        (lines.len(), lines.iter().map(|s| s.chars().count()).sum())
    } else {
        (0, 0)
    }
}

pub(super) fn context_panel(
    commands: &mut Commands,
    kit: Kit,
    q: &Questions,
    nav: Entity,
) -> Entity {
    let panel = commands
        .spawn(Node {
            width: percent(100),
            flex_direction: FlexDirection::Column,
            row_gap: px(8),
            ..default()
        })
        .add_child(nav)
        .id();
    let (events, chars) = counts(q);
    if events == 0 {
        return panel;
    }
    let row = links::group(commands);
    let lines = metric(
        commands,
        kit,
        glyph::LOG,
        Phrase::LogEventsMetric,
        &events.to_string(),
        tokens::ACCENT,
    );
    let size = metric(
        commands,
        kit,
        glyph::VIEW_ROWS,
        Phrase::LogCharsMetric,
        &format!("{chars} / {}", super::super::MAX_LOG_CHARS),
        tokens::GOLD,
    );
    commands.entity(row).add_children(&[lines, size]);
    if q.excerpt.is_some() {
        let cards = metric(
            commands,
            kit,
            glyph::LIBRARY,
            Phrase::LogPrintsMetric,
            &q.cards.len().to_string(),
            tokens::INK,
        );
        commands.entity(row).add_child(cards);
    }
    commands.entity(panel).add_child(row);
    if q.progress.is_none() {
        let open = q.preview.is_some();
        let label = if open {
            Phrase::ReportPreviewHide
        } else {
            Phrase::HousePreview
        };
        let air = commands
            .spawn(Node {
                flex_grow: 1.,
                ..default()
            })
            .id();
        let toggle = controls::chip(
            commands,
            kit,
            &format!("{}   {}+P", label.text(kit.lang()), modifier()),
            open,
            None,
            false,
            toggle(q, events),
        );
        commands.entity(nav).add_children(&[air, toggle]);
        if let Some(page) = q.preview {
            let list = preview(commands, kit, q, page, events);
            commands.entity(panel).add_child(list);
        }
    }
    panel
}

fn preview(commands: &mut Commands, kit: Kit, q: &Questions, page: usize, events: usize) -> Entity {
    let last = (events - 1) / PAGE;
    let page = page.min(last);
    let panel = super::surfaces::panel(commands, kit, percent(100));
    let impact = turn_impact(commands, kit, q);
    commands.entity(panel).add_child(impact);
    if last > 0 {
        let row = links::group(commands);
        for (text, target) in [
            (Phrase::ChallengePrevious, page.checked_sub(1)),
            (Phrase::ChallengeNext, (page < last).then_some(page + 1)),
        ] {
            if let Some(n) = target {
                let button = controls::chip(
                    commands,
                    kit,
                    text.text(kit.lang()),
                    false,
                    None,
                    false,
                    Action::Preview(Some(n)),
                );
                commands.entity(row).add_child(button);
            }
        }
        let caption = controls::label(
            commands,
            kit,
            &format!("{} / {}", page + 1, last + 1),
            kit.m.small,
            tokens::MUTED,
        );
        commands.entity(row).add_child(caption);
        commands.entity(panel).add_child(row);
    }
    for i in page * PAGE..events.min((page + 1) * PAGE) {
        let value = if let Some(log) = &q.excerpt {
            let r = &log.rows[i];
            format!("#{}   T{} · {}   {}", i + 1, r.turn, r.phase, r.text)
        } else if let Some((_, _, lines)) = &q.legacy {
            format!("#{}   {}", i + 1, lines[i])
        } else {
            break;
        };
        let line = paragraph(commands, kit, &value, false);
        commands.entity(panel).add_child(line);
    }
    panel
}

/// Keep the same definitions as the game log. In particular damage does
/// not imply life loss and moving to the graveyard need not mean destruction.
fn turn_impact(commands: &mut Commands, kit: Kit, q: &Questions) -> Entity {
    let lang = kit.lang();
    let title = Phrase::ChallengeFactTurn.fill(lang, &[&super::ending(q).to_string()]);
    let row = links::group(commands);
    let caption = controls::label(commands, kit, &title, kit.m.small, tokens::ACCENT);
    commands.entity(row).add_child(caption);
    for topic in Topic::ALL {
        let (icon, ink, text) = crate::hud::logpanel::topic_detail(topic, q.impact, lang);
        let glyph = commands
            .spawn((
                Text::new(icon.to_string()),
                baylee_client_kit::fonts::icon_tf(kit.fonts, kit.m.small),
                TextColor(ink),
                Pickable::IGNORE,
            ))
            .id();
        let value = controls::label(commands, kit, &text, kit.m.small, tokens::INK);
        let block = commands
            .spawn(Node {
                align_items: AlignItems::Center,
                column_gap: px(6),
                padding: UiRect::horizontal(px(6)),
                ..default()
            })
            .add_children(&[glyph, value])
            .id();
        commands.entity(row).add_child(block);
    }
    row
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn preview_is_paginated_clamped_and_inert_even_for_a_stale_page() {
        let fonts = crate::hud::UiFonts::default();
        let kit = crate::report::form::kit_for(
            &fonts,
            Vec2::new(1280., 720.),
            crate::shellkit::InputClass::Pointer,
            baylee_client_core::i18n::Lang::De,
            1.,
        );
        let lines = vec!["🌕".to_owned(); PAGE + 1];
        let q = Questions {
            open: true,
            latest: 7,
            legacy: Some((PAGE + 1, 7, lines)),
            ..default()
        };
        assert_eq!(counts(&q), (PAGE + 1, PAGE + 1));
        assert!(matches!(
            shortcut(&q, KeyCode::KeyP, kit.lang()),
            Some(Action::Preview(Some(1)))
        ));
        assert!(matches!(
            shortcut(&q, KeyCode::Digit1, kit.lang()),
            Some(Action::Template(Phrase::LogRecap, _))
        ));
        assert!(shortcut(&q, KeyCode::PageUp, kit.lang()).is_none());
        let mut world = World::new();
        preview(&mut world.commands(), kit, &q, usize::MAX, PAGE + 1);
        world.flush();
        let mut labels = world.query::<&Text>();
        assert!(labels.iter(&world).any(|s| s.0.starts_with("#6")));
        assert!(!labels.iter(&world).any(|s| s.0.starts_with("#1")));
        assert!(
            world
                .query::<&Action>()
                .iter(&world)
                .all(|a| matches!(a, Action::Preview(Some(0))))
        );
    }
}
