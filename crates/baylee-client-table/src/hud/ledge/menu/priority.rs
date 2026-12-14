//! Table-specific stops only pause local automatic priority passes.
use super::{Duel, Lang, MenuZoom, Phrase, UiButton, UiFonts, palette, tf};
use crate::ambience::Feel;
use crate::hud::{Hint, Scrolls, add_child_if_alive, glyph, icon_tf};
use baylee_client_core::automation::{
    RailPhase,
    stops::{Stop, Stops},
};
use baylee_core::ids::PlayerId;
use bevy::picking::pointer::PointerButton;
use bevy::prelude::*;

mod memory;

#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) struct Page {
    stops: Stops,
    opponents: Vec<(PlayerId, String)>,
    memory: Option<(usize, bool)>,
    pair: Option<memory::Pair>,
}

pub(super) fn available(duel: &Duel) -> bool {
    !duel.watching
        && duel.replay.is_none()
        && !duel.my_seat_eliminated()
        && duel.view.is_some()
        && duel.ending().is_none()
}

impl Page {
    pub(super) fn read(
        duel: &Duel,
        prefs: Option<&crate::prefs::Prefs>,
        selected: Option<usize>,
        texts: Option<&crate::cardtext::CardTexts>,
    ) -> Self {
        let mut opponents = Vec::new();
        if let (Some(view), Some(table)) = (&duel.view, &duel.statics) {
            let deciding = baylee_client_core::decision::resource_player(view);
            for seat in &table.seats {
                if !crate::hud::same_team(Some(table), seat.player, deciding) {
                    opponents.push((seat.player, table.seat_name(seat.player).to_owned()));
                }
            }
        }
        Self {
            opponents,
            stops: duel.priority_stops.clone(),
            pair: selected.and_then(|at| {
                memory::Pair::read(
                    &prefs?.all().trigger_order,
                    at,
                    texts.map_or(0, crate::cardtext::CardTexts::generation),
                )
            }),
            memory: prefs.map(|prefs| {
                let memory = &prefs.all().trigger_order;
                (memory.len(), memory.accept_known)
            }),
        }
    }
}

#[derive(Clone, Copy)]
enum Action {
    Page(bool),
    Set(Stop, bool),
    Reset,
    AcceptKnown(bool),
    Browse(Option<usize>),
    Reverse(memory::Pair),
    Forget(memory::Pair),
}

impl Action {
    fn apply(self, duel: &mut Duel, panel: &mut MenuZoom, prefs: Option<&mut crate::prefs::Prefs>) {
        match self {
            Self::Page(open) => {
                panel.stops = open;
                panel.pair = None;
            }
            _ if !panel.stops => (),
            Self::Browse(at) => panel.pair = at,
            Self::Reverse(pair) | Self::Forget(pair) => {
                let reverse = matches!(self, Self::Reverse(_));
                if panel.pair.is_some() && prefs.is_some_and(|p| pair.apply(p, reverse)) {
                    panel.pair = reverse.then_some(0);
                }
            }
            Self::Set(stop, value) => duel.priority_stops.set(stop, value),
            Self::Reset => duel.priority_stops = Stops::default(),
            Self::AcceptKnown(accept) => {
                if let Some(prefs) = prefs {
                    prefs.edit().trigger_order.accept_known = accept;
                }
            }
        }
    }
}

fn chip(
    commands: &mut Commands,
    parent: Entity,
    fonts: &UiFonts,
    label: &str,
    on: bool,
    action: Action,
) -> Entity {
    let fill = if on {
        palette::CANDLE_WASH_LIT
    } else {
        palette::DIALOG_LIT
    };
    let button = commands
        .spawn((
            UiButton,
            Node {
                flex_grow: 1.0,
                flex_shrink: 0.0,
                min_height: px(28),
                max_width: percent(100),
                align_items: AlignItems::Center,
                justify_content: JustifyContent::Center,
                padding: UiRect::axes(px(7), px(4)),
                column_gap: px(4),
                border: UiRect::all(px(1)),
                border_radius: BorderRadius::all(px(7)),
                ..default()
            },
            BorderColor::all(if on {
                palette::CANDLE
            } else {
                palette::DIALOG_LINE
            }),
            BackgroundColor(fill),
            Feel::tinting_to(fill, palette::PANEL_HOT),
        ))
        .with_children(|parts| {
            if on {
                parts.spawn((
                    Text::new(glyph::CHECK.to_string()),
                    icon_tf(fonts, 10.0),
                    TextColor(palette::CANDLE),
                    Pickable::IGNORE,
                ));
            }
            parts.spawn((
                Text::new(label),
                tf(fonts, 11.5),
                TextColor(palette::DIALOG_INK),
                Node {
                    min_width: px(0),
                    ..default()
                },
                Pickable::IGNORE,
            ));
        })
        .observe(
            move |mut click: On<PointerClick>,
                  mut duel: ResMut<Duel>,
                  mut panels: Query<&mut MenuZoom>,
                  mut prefs: Option<ResMut<crate::prefs::Prefs>>| {
                click.propagate(false);
                if click.button != PointerButton::Primary || !duel.game_menu || !available(&duel) {
                    return;
                }
                let Ok(mut panel) = panels.single_mut() else {
                    return;
                };
                action.apply(&mut duel, &mut panel, prefs.as_deref_mut());
            },
        )
        .id();
    add_child_if_alive(commands, parent, button);
    button
}

pub(super) fn entry(
    commands: &mut Commands,
    panel: Entity,
    fonts: &UiFonts,
    lang: Lang,
    count: usize,
) {
    let title = Phrase::GuidePriority.text(lang);
    let label = if count == 0 {
        title.to_owned()
    } else {
        format!("{title} · {count}")
    };
    chip(
        commands,
        panel,
        fonts,
        &label,
        count > 0,
        Action::Page(true),
    );
}

fn row(commands: &mut Commands, parent: Entity) -> Entity {
    let row = commands
        .spawn((
            Node {
                flex_wrap: FlexWrap::Wrap,
                column_gap: px(4),
                row_gap: px(4),
                flex_shrink: 0.0,
                ..default()
            },
            Pickable::IGNORE,
        ))
        .id();
    add_child_if_alive(commands, parent, row);
    row
}

fn caption(commands: &mut Commands, parent: Entity, fonts: &UiFonts, text: &str) {
    let label = commands
        .spawn((
            Text::new(text),
            tf(fonts, 11.0),
            TextColor(palette::DIALOG_SOFT),
            Node {
                flex_shrink: 0.0,
                ..default()
            },
            Pickable::IGNORE,
        ))
        .id();
    commands.entity(parent).add_child(label);
}

fn scroll(commands: &mut Commands, panel: Entity) -> Entity {
    let body = commands
        .spawn((
            Scrolls,
            ScrollPosition::default(),
            Node {
                max_height: Val::Vh(48.0),
                flex_direction: FlexDirection::Column,
                row_gap: px(5),
                overflow: Overflow::scroll_y(),
                ..default()
            },
            Pickable::default(),
        ))
        .id();
    add_child_if_alive(commands, panel, body);
    body
}

pub(super) fn show(
    commands: &mut Commands,
    panel: Entity,
    fonts: &UiFonts,
    lang: Lang,
    page: &Page,
    texts: Option<&crate::cardtext::CardTexts>,
) {
    if let Some(pair) = page.pair {
        pair.show(commands, panel, fonts, lang, texts);
        return;
    }
    let top = row(commands, panel);
    chip(
        commands,
        top,
        fonts,
        Phrase::Back.text(lang),
        false,
        Action::Page(false),
    );
    chip(
        commands,
        top,
        fonts,
        Phrase::GuideReset.text(lang),
        false,
        Action::Reset,
    );
    let body = scroll(commands, panel);
    caption(commands, body, fonts, Phrase::GuideStopNote.text(lang));
    let stop = |commands: &mut Commands, row, action, words: &str| {
        let enabled = page.stops.has(action);
        chip(
            commands,
            row,
            fonts,
            words,
            enabled,
            Action::Set(action, !enabled),
        )
    };
    let phases = row(commands, body);
    for (phase, label) in [
        (RailPhase::Beginning, Phrase::LogPhaseBeginning),
        (RailPhase::PrecombatMain, Phrase::RailMain1),
        (RailPhase::Combat, Phrase::LogPhaseCombat),
        (RailPhase::PostcombatMain, Phrase::RailMain2),
        (RailPhase::Ending, Phrase::LogPhaseEnding),
    ] {
        stop(commands, phases, Stop::Phase(phase), label.text(lang));
    }
    let events = row(commands, body);
    for (event, label) in [
        (Stop::Spell, Phrase::StackSpell),
        (Stop::Ability, Phrase::StackAbilityBare),
        (Stop::Targeted, Phrase::GuideTargeted),
    ] {
        stop(commands, events, event, label.text(lang));
    }
    if !page.opponents.is_empty() {
        caption(commands, body, fonts, Phrase::GuideTurns.text(lang));
        let seats = row(commands, body);
        for (seat, name) in &page.opponents {
            let label = format!(
                "P{} · {}",
                seat.get().saturating_add(1),
                crate::hud::stack::sentence::fit(name, 104.0, 11.5)
            );
            let button = stop(commands, seats, Stop::Turn(*seat), &label);
            commands.entity(button).insert(Hint(name.clone()));
        }
    }
    if let Some((count, accept)) = page.memory {
        let total = Phrase::TriggerOrderKept.fill(lang, &[&count.to_string()]);
        let account = Phrase::SectionAccount.text(lang);
        let heading = format!("{account} · {}", Phrase::RowTriggerOrder.text(lang));
        caption(commands, body, fonts, &heading);
        if count > 0 {
            chip(
                commands,
                body,
                fonts,
                &total,
                false,
                Action::Browse(Some(0)),
            );
        }
        chip(
            commands,
            body,
            fonts,
            Phrase::TriggerOrderAccept.text(lang),
            accept,
            Action::AcceptKnown(!accept),
        );
        caption(
            commands,
            body,
            fonts,
            Phrase::TriggerOrderAcceptDetail.text(lang),
        );
    }
}
