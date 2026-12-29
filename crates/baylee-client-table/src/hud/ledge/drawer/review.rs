//! A single review strip for a local draft. During combat the estimate and
//! Undo stay together. For targets and numbers the existing tally or stepper
//! occupies that space instead, keeping the sheet short on a phone.

#[allow(clippy::wildcard_imports)] // drawer inputs, typography and theme
use super::*;
use baylee_client_core::{Interaction, combat::LineEnd, interaction::UNDO};
use baylee_client_kit::elide::ElideText;

#[derive(Clone, Debug, PartialEq)]
pub(super) struct Review {
    undo: String,
    available: bool,
    estimate: Option<Estimate>,
}

#[derive(Clone, Debug, PartialEq)]
struct Estimate {
    caveat: String,
    figures: Vec<Figure>,
    deaths: Vec<ObjectId>,
    losses: Option<String>,
}

#[derive(Clone, Debug, PartialEq)]
struct Figure {
    name: String,
    totals: String,
    icon: char,
    hit: String,
    danger: bool,
    healing: bool,
    /// Whether the fight changes it at all.
    changes: bool,
}

impl Review {
    pub(super) fn read(
        duel: &Duel,
        i: &Interaction,
        lang: Lang,
        texts: &crate::cardtext::CardTexts,
        cache: &mut ForecastCache,
    ) -> Self {
        Self {
            undo: Phrase::ShellUndo.text(lang).into(),
            available: i.can_undo() && !duel.outbox.iter().any(crate::answers_the_question),
            estimate: i
                .is_combat()
                .then(|| Estimate::of(duel, i, lang, texts, cache)),
        }
    }

    /// [`Estimate::outcome`], of a fight.
    pub(super) fn outcome(&self) -> Option<String> {
        self.estimate.as_ref()?.outcome()
    }

    pub(super) fn combat(&self) -> bool {
        self.estimate.is_some()
    }

    pub(super) fn endangered(&self, id: ObjectId) -> bool {
        self.estimate
            .as_ref()
            .is_some_and(|e| e.deaths.contains(&id))
    }

    pub(super) fn spawn(
        &self,
        commands: &mut Commands,
        fonts: &UiFonts,
        revision: &DrawerRevision,
        content: Option<Entity>,
    ) -> Entity {
        let frame = commands
            .spawn((
                Node {
                    width: percent(100),
                    min_height: px(48),
                    align_items: AlignItems::Center,
                    justify_content: JustifyContent::Center,
                    column_gap: px(8),
                    padding: UiRect::axes(px(6), px(3)),
                    border_radius: btn_radius(),
                    border: UiRect::all(px(1)),
                    ..default()
                },
                BackgroundColor(palette::DOCK_GROUND.with_alpha(0.65)),
                BorderColor::all(palette::DOCK_EDGE.with_alpha(0.65)),
                Pickable::IGNORE,
            ))
            .id();
        let body = commands
            .spawn((
                Node {
                    flex_direction: FlexDirection::Column,
                    flex_grow: 1.,
                    min_width: px(0),
                    row_gap: px(2),
                    align_items: AlignItems::Center,
                    overflow: Overflow::clip(),
                    ..default()
                },
                Pickable::IGNORE,
            ))
            .id();
        if let Some(estimate) = &self.estimate {
            estimate.fill(commands, fonts, body, revision.controls);
        } else if let Some(content) = content {
            commands.entity(body).add_child(content);
        }
        commands.entity(frame).add_child(body);
        // A phone has it on the bar, at the left thumb ([`super::super::rail`]).
        if !revision.controls.phone {
            let undo = self.undo_button(commands, fonts, revision);
            commands.entity(frame).add_child(undo);
        }
        frame
    }

    fn undo_button(
        &self,
        commands: &mut Commands,
        fonts: &UiFonts,
        revision: &DrawerRevision,
    ) -> Entity {
        let (ground, edge, ink) = PANEL_KEY;
        let alpha = if self.available { 1. } else { 0.46 };
        let mut spoken = accesskit::Node::new(accesskit::Role::Button);
        spoken.set_label(self.undo.clone());
        if !self.available {
            spoken.set_disabled();
        }
        let control = commands
            .spawn((
                Node {
                    min_width: px(revision.controls.hit.max(44.)),
                    min_height: px(revision.controls.hit.max(36.)),
                    flex_direction: if revision.controls.roomy() {
                        FlexDirection::Column
                    } else {
                        FlexDirection::Row
                    },
                    flex_shrink: 0.,
                    padding: UiRect::horizontal(px(9)),
                    column_gap: px(6),
                    row_gap: px(3),
                    justify_content: JustifyContent::Center,
                    align_items: AlignItems::Center,
                    border_radius: btn_radius(),
                    border: UiRect::all(px(1)),
                    ..default()
                },
                bevy::a11y::AccessibilityNode(spoken),
                BorderColor::all(edge.with_alpha(alpha)),
                BackgroundColor(ground),
                Pickable::IGNORE,
            ))
            .id();
        if self.available {
            commands.entity(control).insert((
                ChoiceButton {
                    decision_id: revision.decision_id,
                    index: UNDO,
                },
                crate::ui_button::UiButton,
                crate::hud::Hint(self.undo.clone()),
                Pickable::default(),
                Feel::new(ground),
            ));
        }
        let icon = mark(
            commands,
            fonts,
            glyph::HISTORY,
            palette::CANDLE.with_alpha(alpha),
            revision.controls,
        );
        commands.entity(control).add_child(icon);
        if !revision.phone || revision.controls.gestures {
            let text = label(
                commands,
                fonts,
                &self.undo,
                ink.with_alpha(alpha),
                revision.controls,
            );
            commands.entity(control).add_child(text);
        }
        control
    }
}

impl Estimate {
    fn of(
        duel: &Duel,
        i: &Interaction,
        lang: Lang,
        texts: &crate::cardtext::CardTexts,
        cache: &mut ForecastCache,
    ) -> Self {
        let unknown = || Self {
            caveat: Phrase::ForecastUnknown.text(lang).into(),
            figures: Vec::new(),
            deaths: Vec::new(),
            losses: None,
        };
        let Some(view) = &duel.view else {
            return unknown();
        };
        let Some(forecast) = cache.read(view, i) else {
            return unknown();
        };
        let public = |id| view.battlefield.iter().find(|o| o.id == id);
        let name = |id| {
            public(id).map_or_else(
                || Phrase::APermanent.text(lang).into(),
                |o| crate::face::name_in(o, view, texts, lang),
            )
        };
        let figures = forecast
            .balances
            .iter()
            .map(|b| {
                let (name, icon) = match b.at {
                    LineEnd::Seat(p) if view.two_headed_giant() => {
                        let name = duel
                            .display_statics()
                            .and_then(|s| s.seats.iter().find(|seat| seat.player == p)?.team)
                            .map_or_else(
                                || Phrase::TemplateGiant.text(lang).to_owned(),
                                |team| Phrase::SeatSide.fill(lang, &[&team.to_string()]),
                            );
                        (name, glyph::HEART)
                    }
                    LineEnd::Seat(p) => (target_seat_name(duel, lang, p), glyph::HEART),
                    LineEnd::Object(id) => (
                        name(id),
                        if public(id).is_some_and(|o| o.loyalty.is_some()) {
                            glyph::CROWN
                        } else {
                            glyph::SHIELD
                        },
                    ),
                };
                // A lifelink-only entry shows a gain. A "0 damage" label
                // there looks like a second attack and adds a whole row.
                let mut hit = if b.gain > 0 && b.damage == 0 {
                    String::new()
                } else {
                    format!("{} {}", Phrase::RailDamage.text(lang), b.damage)
                };
                if b.poison > 0 {
                    hit = format!(
                        "{hit} · {} +{}",
                        Phrase::ForecastPoison.text(lang),
                        b.poison
                    );
                }
                let totals = if b.gain > 0 {
                    format!("+{} · {} → {}", b.gain, b.before, b.after)
                } else {
                    format!("{} → {}", b.before, b.after)
                };
                Figure {
                    name,
                    icon,
                    hit,
                    totals,
                    danger: b.after <= 0,
                    healing: b.after > b.before,
                    changes: b.after != b.before || b.poison > 0,
                }
            })
            .collect();
        let losses = Self::losses(&forecast.deaths, lang, name);
        let note = if forecast.split {
            Phrase::ForecastSplit
        } else {
            Phrase::ForecastBase
        };
        Self {
            caveat: note.text(lang).into(),
            figures,
            deaths: forecast.deaths.clone(),
            losses,
        }
    }

    /// A fight's outcome on one line: who is hit for how much, or what falls.
    fn outcome(&self) -> Option<String> {
        let hits = self.figures.iter().filter(|figure| figure.changes);
        let mut said: Vec<String> = hits
            .map(|figure| {
                let of = [figure.hit.as_str(), figure.totals.as_str()];
                let words: Vec<&str> = of.into_iter().filter(|w| !w.is_empty()).collect();
                format!("{}: {}", figure.name, words.join(" · "))
            })
            .collect();
        said.extend(self.losses.clone());
        (!said.is_empty()).then(|| said.join("  "))
    }

    fn losses(
        deaths: &[ObjectId],
        lang: Lang,
        name: impl Fn(ObjectId) -> String,
    ) -> Option<String> {
        (!deaths.is_empty()).then(|| {
            let cards = deaths
                .iter()
                .take(2)
                .copied()
                .map(name)
                .collect::<Vec<_>>()
                .join(", ");
            let rest = if deaths.len() > 2 {
                format!(" +{}", deaths.len() - 2)
            } else {
                String::new()
            };
            format!(
                "{} {} · {cards}{rest}",
                Phrase::ForecastDeaths.text(lang),
                deaths.len()
            )
        })
    }

    fn fill(&self, commands: &mut Commands, fonts: &UiFonts, body: Entity, controls: Controls) {
        let strip = commands
            .spawn((
                Node {
                    width: percent(100),
                    align_items: AlignItems::Center,
                    justify_content: JustifyContent::Center,
                    flex_wrap: FlexWrap::Wrap,
                    column_gap: px(10),
                    row_gap: px(3),
                    ..default()
                },
                Pickable::IGNORE,
            ))
            .id();
        for figure in &self.figures {
            let node = figure.spawn(commands, fonts, controls);
            commands.entity(strip).add_child(node);
        }
        if let Some(losses) = &self.losses {
            let row = group(commands);
            let icon = mark(commands, fonts, glyph::SKULL, palette::DANGER, controls);
            let text = caption(commands, fonts, losses, palette::DANGER, 179., controls);
            commands.entity(row).add_children(&[icon, text]);
            commands.entity(strip).add_child(row);
        }
        let note = commands
            .spawn((
                Text::new(self.caveat.clone()),
                tf(fonts, controls.size(HINT_PT)),
                TextColor(palette::DOCK_INK.with_alpha(0.88)),
                TextLayout::justify(Justify::Center),
                Node {
                    max_width: percent(100),
                    ..default()
                },
                Pickable::IGNORE,
            ))
            .id();
        commands.entity(body).add_children(&[strip, note]);
    }
}

impl Figure {
    fn spawn(&self, commands: &mut Commands, fonts: &UiFonts, controls: Controls) -> Entity {
        let row = group(commands);
        let ink = if self.danger {
            palette::DANGER
        } else if self.healing {
            palette::HEAL
        } else {
            palette::DOCK_INK
        };
        let who = caption(
            commands,
            fonts,
            &self.name,
            palette::DOCK_INK,
            154.,
            controls,
        );
        commands.entity(row).add_child(who);
        if !self.hit.is_empty() {
            let damage = mark(commands, fonts, glyph::ENERGY, palette::CANDLE, controls);
            let amount = label(commands, fonts, &self.hit, palette::CANDLE, controls);
            commands.entity(row).add_children(&[damage, amount]);
        }
        let icon = mark(commands, fonts, self.icon, ink, controls);
        let totals = label(commands, fonts, &self.totals, ink, controls);
        commands.entity(row).add_children(&[icon, totals]);
        row
    }
}

fn group(commands: &mut Commands) -> Entity {
    commands
        .spawn((
            Node {
                max_width: percent(100),
                min_width: px(0),
                align_items: AlignItems::Center,
                column_gap: px(5),
                padding: UiRect::horizontal(px(6)),
                min_height: px(21),
                border_radius: btn_radius(),
                ..default()
            },
            BackgroundColor(palette::CANDLE_WASH),
            Pickable::IGNORE,
        ))
        .id()
}

fn mark(
    commands: &mut Commands,
    fonts: &UiFonts,
    icon: char,
    ink: Color,
    controls: Controls,
) -> Entity {
    commands
        .spawn((
            Text::new(icon.to_string()),
            icon_tf(fonts, controls.size(12.)),
            TextColor(ink),
            Pickable::IGNORE,
        ))
        .id()
}

fn label(
    commands: &mut Commands,
    fonts: &UiFonts,
    text: &str,
    ink: Color,
    controls: Controls,
) -> Entity {
    commands
        .spawn((
            Text::new(text),
            tf_bold(fonts, controls.size(LINE_PT)),
            TextColor(ink),
            TextLayout::no_wrap(),
            Pickable::IGNORE,
        ))
        .id()
}

fn caption(
    commands: &mut Commands,
    fonts: &UiFonts,
    text: &str,
    ink: Color,
    width: f32,
    controls: Controls,
) -> Entity {
    let node = commands
        .spawn((
            Node {
                min_width: px(0),
                max_width: px(controls.size(width)),
                overflow: Overflow::clip_x(),
                ..default()
            },
            Pickable::IGNORE,
        ))
        .id();
    let title = label(commands, fonts, text, ink, controls);
    commands.entity(title).insert(ElideText::new(text));
    commands.entity(node).add_child(title);
    node
}

#[cfg(test)]
mod tests;
