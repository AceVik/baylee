//! Table-specific stops only pause local automatic priority passes.
use super::parts::{caption, chip, row, scroll};
use super::{Duel, Lang, MenuZoom, Phrase, UiFonts};
use crate::hud::Hint;
use baylee_client_core::automation::{
    RailPhase,
    stops::{Stop, Stops},
};
use baylee_core::ids::PlayerId;
use bevy::prelude::*;

#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) struct Page {
    stops: Stops,
    opponents: Vec<(PlayerId, String)>,
}

pub(super) fn available(duel: &Duel) -> bool {
    !duel.watching
        && duel.replay.is_none()
        && !duel.my_seat_eliminated()
        && duel.view.is_some()
        && duel.ending().is_none()
}

impl Page {
    pub(super) fn read(duel: &Duel) -> Self {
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
        }
    }
}

#[derive(Clone, Copy)]
enum Action {
    Page(bool),
    Set(Stop, bool),
    Reset,
}

impl Action {
    fn apply(self, duel: &mut Duel, panel: &mut MenuZoom) {
        match self {
            Self::Page(open) => panel.stops = open,
            _ if !panel.stops => (),
            Self::Set(stop, value) => duel.priority_stops.set(stop, value),
            Self::Reset => duel.priority_stops = Stops::default(),
        }
    }

    fn pressed(self) -> impl Fn(super::parts::Pressed<'_>) + Send + Sync + 'static {
        move |on| self.apply(on.duel, on.panel)
    }
}

pub(super) fn entry(
    commands: &mut Commands,
    fonts: &UiFonts,
    lang: Lang,
    count: usize,
    finger: bool,
) -> Entity {
    let title = Phrase::GuidePriority.text(lang);
    let label = if count == 0 {
        title.to_owned()
    } else {
        format!("{title} · {count}")
    };
    let press = Action::Page(true).pressed();
    if finger {
        return super::parts::row_button(commands, fonts, &label, press);
    }
    super::parts::loose_chip(commands, fonts, &label, count > 0, press)
}

pub(super) fn show(
    commands: &mut Commands,
    panel: Entity,
    fonts: &UiFonts,
    lang: Lang,
    page: &Page,
) {
    let top = row(commands, panel);
    chip(
        commands,
        top,
        fonts,
        Phrase::Back.text(lang),
        false,
        Action::Page(false).pressed(),
    );
    chip(
        commands,
        top,
        fonts,
        Phrase::GuideReset.text(lang),
        false,
        Action::Reset.pressed(),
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
            Action::Set(action, !enabled).pressed(),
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
}
