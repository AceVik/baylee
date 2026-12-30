//! Same edit column and step buttons for all three game values.
#[allow(clippy::wildcard_imports)]
use super::*;

struct Input {
    field: Field,
    filled: Filled,
    label: Phrase,
    range: Phrase,
    stops: [&'static str; 4],
    steps: [PlayPress; 2],
}

const LIFE: Input = Input {
    field: Field::TableLife,
    filled: Filled::Life,
    label: Phrase::CreateLife,
    range: Phrase::TableLifeRange,
    stops: ["life-presets", "life-less", "life-value", "life-more"],
    steps: [PlayPress::Life(-1), PlayPress::Life(1)],
};
const CLOCK: Input = Input {
    field: Field::TableTime,
    filled: Filled::Clock,
    label: Phrase::SheetClock,
    range: Phrase::TableTimeFormat,
    stops: ["clock-presets", "clock-less", "clock-value", "clock-more"],
    steps: [PlayPress::StepClock(false), PlayPress::StepClock(true)],
};
const MULLIGANS: Input = Input {
    field: Field::TableMulligans,
    filled: Filled::Mulligans,
    label: Phrase::CreateMulligans,
    range: Phrase::TableMulliganRange,
    stops: [
        "mulligan-presets",
        "mulligan-less",
        "mulligan-value",
        "mulligan-more",
    ],
    steps: [PlayPress::Mulligans(false), PlayPress::Mulligans(true)],
};

pub(super) fn invalid(state: &LobbyState) -> Option<Phrase> {
    [LIFE, CLOCK, MULLIGANS]
        .iter()
        .find(|i| !values::valid(state, i.field))
        .map(|i| i.range)
}

impl Input {
    fn editor(
        &self,
        commands: &mut Commands,
        kit: Kit,
        metrics: Metrics,
        state: &LobbyState,
    ) -> Entity {
        let field = self.field;
        let editor = text_field(
            commands,
            kit.fonts,
            metrics,
            "",
            &FieldLook {
                buffer: state.lobby.buffer(field),
                focused: state.lobby.focus() == field && !state.lobby.caret_parked(),
                mask: None,
                press: Press::Shared(SharedPress::Focus(field)),
                lead: None,
                hint: None,
                tail: None,
            },
        );
        let width = kit.m.px(if kit.m.touch() && !stacked(kit) {
            106.
        } else {
            94.
        });
        commands
            .entity(editor)
            .entry::<Node>()
            .and_modify(move |mut node| {
                node.width = width;
                node.flex_shrink = 0.;
            });
        let step = |commands: &mut Commands, text: &str, action: PlayPress| {
            let button = controls::button(
                commands,
                kit,
                text,
                Weight::Secondary,
                Live::Yes,
                None,
                Press::Play(action),
            );
            if kit.m.touch() {
                let min = px_fixed(kit.m.hit.max(kit.m.scaled(68.)));
                commands
                    .entity(button)
                    .entry::<Node>()
                    .and_modify(move |mut n| {
                        n.min_width = min;
                    });
            }
            button
        };
        let minus = step(commands, "−", self.steps[0]);
        let plus = step(commands, "+", self.steps[1]);
        orders::stop(commands, minus, &orders::CREATE, self.stops[1]);
        orders::field(commands, editor, &orders::CREATE, self.stops[2]);
        if !kit.m.touch() {
            let hint = self.range.text(kit.lang());
            commands.queue(move |world: &mut World| {
                if let Some(boxed) = world
                    .get::<Children>(editor)
                    .and_then(|c| c.last().copied())
                {
                    world
                        .entity_mut(boxed)
                        .insert(crate::lobby::hint::HoverHint(hint.to_owned()));
                }
            });
        }
        orders::stop(commands, plus, &orders::CREATE, self.stops[3]);
        let row = form::beside(commands, kit, &[minus, editor, plus]);
        commands.entity(row).entry::<Node>().and_modify(|mut n| {
            n.width = Val::Auto;
            n.justify_content = JustifyContent::Center;
            n.flex_shrink = 0.;
        });
        row
    }

    fn caption(&self, commands: &mut Commands, kit: Kit, state: &LobbyState) -> Vec<Entity> {
        let lang = kit.lang();
        let mut caption = create_assist::caption(
            commands,
            kit,
            lang,
            self.label.text(lang),
            create_assist::marked(state, self.filled),
        );
        let detail = match self.field {
            Field::TableTime => Some(Phrase::TablePerDecision.text(lang)),
            Field::TableLife if kit.m.touch() => Some("1–999"),
            Field::TableMulligans if kit.m.touch() => Some("0–7"),
            _ => None,
        };
        if let Some(detail) = detail {
            let unit = controls::label(commands, kit, detail, kit.m.small, tokens::MUTED);
            form::fit_label(commands, unit, Justify::Left);
            let column = commands
                .spawn((
                    Node {
                        min_width: px_fixed(0.0),
                        width: percent(100),
                        flex_direction: FlexDirection::Column,
                        ..default()
                    },
                    Pickable::IGNORE,
                ))
                .add_children(&[caption[0], unit])
                .id();
            caption[0] = column;
        }
        caption
    }

    fn row(
        &self,
        commands: &mut Commands,
        kit: Kit,
        metrics: Metrics,
        state: &LobbyState,
        presets: Option<Entity>,
    ) -> Entity {
        let lang = kit.lang();
        let caption = self.caption(commands, kit, state);
        let editor = self.editor(commands, kit, metrics, state);
        let mut content = match presets {
            None => vec![editor],
            Some(presets) => {
                orders::items_of(commands, presets, &orders::CREATE, self.stops[0]);
                if stacked(kit) {
                    vec![presets, editor]
                } else {
                    commands
                        .entity(presets)
                        .entry::<Node>()
                        .and_modify(|mut n| {
                            n.flex_grow = 1.;
                            n.flex_basis = px(0);
                            n.min_width = px(0);
                        });
                    vec![form::beside(commands, kit, &[presets, editor])]
                }
            }
        };
        if !values::valid(state, self.field) {
            let help = if self.field == Field::TableTime {
                Phrase::TableTimeRange
            } else {
                self.range
            };
            content.push(form::status(commands, kit, Tone::Warn, help.text(lang)));
        } else if kit.m.touch() && self.field == Field::TableTime {
            content.push(form::status(
                commands,
                kit,
                Tone::Plain,
                self.range.text(lang),
            ));
        }
        form::row_with(commands, kit, &caption, &content)
    }
}

/// A decision's time as the folded line says it: the gateway's presets by
/// their length, and a typed duration exactly.
pub(super) fn clock_words(lang: Lang, secs: u32) -> String {
    match secs {
        0 => Phrase::ClockUntimed.text(lang).to_owned(),
        1..60 => Phrase::ClockSeconds.fill(lang, &[&secs.to_string()]),
        _ if secs.is_multiple_of(60) => {
            Phrase::RunningMinutes.fill(lang, &[&(secs / 60).to_string()])
        }
        _ => format!("{}:{:02}", secs / 60, secs % 60),
    }
}

pub(super) fn life(
    commands: &mut Commands,
    kit: Kit,
    metrics: Metrics,
    state: &LobbyState,
    draft: &TableDraft,
) -> Entity {
    const VALUES: [i32; 6] = [20, 25, 30, 40, 60, 100];
    if draft.kind.shares_life() {
        let commander = format!("{} · 60", Phrase::FormatCommander.text(kit.lang()));
        let buttons = controls::segmented(
            commands,
            kit,
            &["30", &commander],
            usize::from(draft.life == 60),
            |at| Press::Play(PlayPress::LifePreset([30, 60][at])),
        );
        orders::items_of(commands, buttons, &orders::CREATE, LIFE.stops[0]);
        let title = form::caption(commands, kit, Phrase::CreateLife.text(kit.lang()));
        return form::row_with(commands, kit, &[title], &[buttons]);
    }
    let labels = VALUES.map(|n| n.to_string());
    let selected = VALUES
        .iter()
        .position(|v| *v == draft.life)
        .filter(|_| values::valid(state, LIFE.field))
        .unwrap_or(VALUES.len());
    let presets = controls::segmented(
        commands,
        kit,
        &labels.each_ref().map(String::as_str),
        selected,
        |at| Press::Play(PlayPress::LifePreset(VALUES[at])),
    );
    LIFE.row(commands, kit, metrics, state, Some(presets))
}

pub(super) fn mulligans(
    commands: &mut Commands,
    kit: Kit,
    metrics: Metrics,
    state: &LobbyState,
    draft: &TableDraft,
) -> Entity {
    let labels = ["0", "1", "2", "3", "4", "5", "6", "7"];
    let selected = if values::valid(state, MULLIGANS.field) {
        usize::from(draft.mulligans)
    } else {
        labels.len()
    };
    let presets = controls::segmented(commands, kit, &labels, selected, |at| {
        Press::Play(PlayPress::MulliganPreset(
            u8::try_from(at).unwrap_or_default(),
        ))
    });
    MULLIGANS.row(commands, kit, metrics, state, Some(presets))
}

/// Use the gateway's actual indices, even when it omits or reorders presets.
pub(super) fn clock(
    commands: &mut Commands,
    kit: Kit,
    metrics: Metrics,
    state: &LobbyState,
    draft: &TableDraft,
) -> Entity {
    let clocks = state.lobby.clocks();
    let choices: Vec<_> = [30, 60, 180, 600, 0]
        .into_iter()
        .filter_map(|secs| clocks.iter().position(|c| c.decide_secs == secs))
        .collect();
    let presets = (choices.len() >= 2).then(|| {
        let labels = choices
            .iter()
            .map(|&i| model::clock_duration(kit.lang(), &clocks[i]))
            .collect::<Vec<_>>();
        let labels = labels.iter().map(String::as_str).collect::<Vec<_>>();
        let selected = choices
            .iter()
            .position(|i| model::ClockChoice::Preset(*i) == draft.clock)
            .filter(|_| values::valid(state, CLOCK.field))
            .unwrap_or(choices.len());
        controls::segmented(commands, kit, &labels, selected, |at| {
            Press::Play(PlayPress::ClockPreset(choices[at]))
        })
    });
    CLOCK.row(commands, kit, metrics, state, presets)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_clock_is_said_by_its_length() {
        assert_eq!(clock_words(Lang::De, 77), "1:17");
        assert_eq!(
            clock_words(Lang::De, 0),
            Phrase::ClockUntimed.text(Lang::De)
        );
        assert_eq!(clock_words(Lang::En, 180), "3 min");
    }
}
