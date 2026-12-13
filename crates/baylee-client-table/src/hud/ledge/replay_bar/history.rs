//! From a filtered history to the corresponding stops on this exact tape.
//! Timelines never hold a card name or reveal a future hand.
use super::{
    BarAsk, BarLook, Command, Duel, Lang, ReplayAsk, ReplayAsks, ReplayPhrase, Speed, UiFonts,
    pill, round,
};
use crate::{
    hud::{Hint, glyph, log_search::LogSearch, logpanel::insights},
    replay::SharedTimeline,
};
use baylee_client_core::{gamelog::Topic, replay::Timeline};
use bevy::{picking::events::PointerClick, prelude::*};

#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub(super) struct Look {
    open: bool,
    topic: Option<Topic>,
}

impl Look {
    pub(super) fn new(open: bool, search: Option<&LogSearch>) -> Self {
        Self {
            open,
            topic: search.filter(|_| open).and_then(|s| s.topic),
        }
    }

    pub(super) fn paint(self, commands: &mut Commands, track: Entity, timeline: &Timeline) {
        let Some(topic) = self.topic else { return };
        let (_, color) = insights::style(topic);
        // Separate stops remain individually seekable when their tick marks
        // merge. The visual layer stays bounded even on very long recordings.
        let mut last = -1.;
        for &step in timeline.events(topic) {
            let x = timeline.fraction_of(step);
            if x - last < 0.008 {
                continue;
            }
            last = x;
            commands.entity(track).with_child((
                Node {
                    position_type: PositionType::Absolute,
                    left: percent(x * 100.0),
                    margin: UiRect::left(px(-2)),
                    bottom: px(1),
                    width: px(4),
                    height: px(7),
                    border_radius: BorderRadius::MAX,
                    ..default()
                },
                BackgroundColor(color),
                Pickable::IGNORE,
            ));
        }
    }

    pub(super) fn buttons(
        self,
        commands: &mut Commands,
        fonts: &UiFonts,
        lang: Lang,
        middle: Entity,
        tape: Option<&SharedTimeline>,
    ) {
        let Some(tape) = tape else { return };
        let pause = BarAsk::Host(ReplayAsk::Transport(Command::Pause));
        let door = round(
            commands,
            fonts,
            glyph::LOG,
            false,
            ReplayPhrase::HistoryEvents.text(lang),
            pause,
        );
        commands
            .entity(door)
            .observe(|_: On<PointerClick>, mut duel: ResMut<Duel>| {
                if duel.replay.is_some() && !duel.game_menu && duel.ending().is_none() {
                    duel.log_open = !duel.log_open;
                    duel.chat_door = Some(crate::ChatDoor::Log);
                }
            });
        if self.open {
            commands
                .entity(door)
                .insert(BorderColor::all(crate::hud::palette::CANDLE))
                .entry::<Node>()
                .and_modify(|mut node| node.border = UiRect::all(px(1)));
        }
        commands.entity(middle).add_child(door);
        let Some(topic) = self.topic else {
            for (glyph, label, command) in [
                (
                    glyph::ARROW_LEFT,
                    ReplayPhrase::HistoryPhaseBack,
                    Command::PrevPhase,
                ),
                (
                    glyph::ARROW_RIGHT,
                    ReplayPhrase::HistoryPhaseNext,
                    Command::NextPhase,
                ),
            ] {
                let phase = round(
                    commands,
                    fonts,
                    glyph,
                    false,
                    label.text(lang),
                    BarAsk::Host(ReplayAsk::Transport(command)),
                );
                commands.entity(middle).add_child(phase);
            }
            return;
        };
        for (next, glyph, label) in [
            (false, glyph::ARROW_LEFT, ReplayPhrase::HistoryPrev),
            (true, glyph::ARROW_RIGHT, ReplayPhrase::HistoryNext),
        ] {
            let expected = tape.clone();
            let seek = round(commands, fonts, glyph, false, label.text(lang), pause);
            if tape.0.events(topic).is_empty() {
                commands.entity(seek).insert(Visibility::Hidden);
            } else {
                commands
                    .entity(seek)
                    .insert(BorderColor::all(insights::style(topic).1))
                    .entry::<Node>()
                    .and_modify(|mut node| node.border = UiRect::all(px(1)));
            }
            commands.entity(seek).observe(
                move |_: On<PointerClick>,
                      duel: Res<Duel>,
                      search: Res<LogSearch>,
                      mut asks: ResMut<ReplayAsks>| {
                    let Some(status) = &duel.replay else { return };
                    if !duel.log_open
                        || duel.game_menu
                        || search.topic != Some(topic)
                        || status.timeline.as_ref() != Some(&expected)
                        || status.loading.is_some()
                    {
                        return;
                    }
                    if let Some(step) = expected.0.nearby_event(topic, status.step, next) {
                        asks.0
                            .push(BarAsk::Host(ReplayAsk::Transport(Command::Seek(step))));
                    }
                },
            );
            commands.entity(middle).add_child(seek);
        }
    }
}

/// Keep every speed reachable on narrow displays without clipping the
/// transport. The selected rate doubles as the shortcut back to normal.
pub(super) fn speeds(commands: &mut Commands, fonts: &UiFonts, parent: Entity, look: &BarLook) {
    let active = look.speed;
    let mut add = |label: &str, speed: Speed, selected: bool| {
        let target = if selected { Speed::One } else { speed };
        let button = pill(
            commands,
            fonts,
            label,
            selected,
            BarAsk::Host(ReplayAsk::Transport(Command::SetSpeed(target))),
        );
        commands.entity(button).insert(Hint(format!(
            "{} · {}",
            ReplayPhrase::Speed.text(look.lang),
            target.label()
        )));
        if !selected && speed == active {
            commands.entity(button).insert(Visibility::Hidden);
        }
        commands.entity(parent).add_child(button);
    };
    if look.window_w < 1100 {
        add("−", active.slower(), false);
        add(active.label(), active, true);
        add("+", active.faster(), false);
    } else {
        for speed in Speed::ALL {
            add(speed.label(), speed, speed == active);
        }
    }
}
