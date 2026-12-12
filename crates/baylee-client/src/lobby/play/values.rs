//! The editable values on the table sheet. Keep drafts numeric and leave
//! partial edits visible until the player finishes typing or picks a preset.
use super::{Field, LobbyState, model::ClockPreset};
use bevy::prelude::*;

fn number(text: &str) -> Option<u32> {
    let digits = text.trim();
    if !digits.bytes().all(|c| c.is_ascii_digit()) {
        return None;
    }
    digits.parse().ok()
}

fn seconds(text: &str) -> Option<u32> {
    let text = text.trim();
    if let Some((minutes, secs)) = text.split_once(':') {
        if secs.len() != 2 || !secs.bytes().all(|c| c.is_ascii_digit()) {
            return None;
        }
        let secs = number(secs).filter(|s| *s < 60)?;
        return number(minutes)?.checked_mul(60)?.checked_add(secs);
    }
    let lower = text.to_ascii_lowercase();
    if let Some(mins) = lower
        .strip_suffix("min")
        .or_else(|| lower.strip_suffix('m'))
    {
        return number(mins)?.checked_mul(60);
    }
    number(lower.strip_suffix('s').unwrap_or(&lower))
}

pub(super) fn duration(secs: u32) -> String {
    format!("{}:{:02}", secs / 60, secs % 60)
}

/// A gateway may offer two clocks with the same duration but different
/// reconnect policies. Keep the current one if its duration matches.
fn clock_index(clocks: &[ClockPreset], current: usize, text: &str) -> Option<usize> {
    let secs = seconds(text)?;
    if clocks.get(current).is_some_and(|c| c.decide_secs == secs) {
        return Some(current);
    }
    clocks.iter().position(|c| c.decide_secs == secs)
}

pub(in crate::lobby) fn valid(state: &LobbyState, field: Field) -> bool {
    let text = state.lobby.field(field);
    match field {
        Field::TableLife => number(text).is_some_and(|n| (1..=999).contains(&n)),
        Field::TableTime => {
            !state.can_play_online()
                || matches!(state.play.sheet, Some((_, true)))
                || seconds(text)
                    .is_some_and(|s| state.lobby.clocks().iter().any(|c| c.decide_secs == s))
        }
        Field::TableMulligans => number(text).is_some_and(|n| n <= 7),
        _ => true,
    }
}

const FIELDS: [Field; 3] = [Field::TableLife, Field::TableTime, Field::TableMulligans];

pub(in crate::lobby) fn write(state: &mut LobbyState, field: Field) {
    let Some((draft, _)) = &state.play.sheet else {
        return;
    };
    let value = match field {
        Field::TableLife => draft.life.to_string(),
        Field::TableTime => {
            let clocks = state.lobby.clocks();
            let Some(clock) = clocks.get(draft.clock) else {
                return;
            };
            duration(clock.decide_secs)
        }
        Field::TableMulligans => draft.mulligans.to_string(),
        _ => return,
    };
    state.lobby.set_field(field, &value);
}

pub(in crate::lobby) fn write_all(state: &mut LobbyState) {
    for f in FIELDS {
        write(state, f);
    }
}

/// A valid entry immediately selects its matching shortcut. An incomplete
/// entry never changes the last good value used by a step button.
pub(in crate::lobby) fn read(state: &mut LobbyState) -> bool {
    let online = state.can_play_online();
    let Some((draft, editing)) = &mut state.play.sheet else {
        return false;
    };
    let life = number(state.lobby.field(Field::TableLife))
        .and_then(|n| i32::try_from(n).ok())
        .filter(|n| (1..=999).contains(n));
    let mulligans = number(state.lobby.field(Field::TableMulligans))
        .and_then(|n| u8::try_from(n).ok())
        .filter(|n| *n <= 7);
    let clock = if online && !*editing {
        clock_index(
            &state.lobby.clocks(),
            draft.clock,
            state.lobby.field(Field::TableTime),
        )
    } else {
        Some(draft.clock)
    };
    if let Some(n) = life {
        draft.life = n;
    }
    if let Some(n) = mulligans {
        draft.mulligans = n;
    }
    if let Some(i) = clock {
        draft.clock = i;
    }
    life.is_some() && mulligans.is_some() && clock.is_some()
}

pub(in crate::lobby) fn sync(mut state: ResMut<LobbyState>) {
    if state.is_changed() && state.play.sheet.is_some() {
        read(state.bypass_change_detection());
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn exact_decision_times_follow_the_gateway() {
        let mut clocks = super::super::model::known_clocks();
        clocks.reverse();
        for (input, expected) in [
            ("1:30", 90),
            ("90", 90),
            ("90 s", 90),
            ("3 MIN", 180),
            ("10m", 600),
            ("0", 0),
            ("0:00", 0),
            ("60:00", 3600),
        ] {
            let index = clock_index(&clocks, 0, input).unwrap();
            assert_eq!(clocks[index].decide_secs, expected);
            assert_eq!(seconds(&duration(expected)), Some(expected));
        }
        for invalid in [
            "",
            "-1",
            "1:60",
            "1:3",
            ":30",
            "1:2:3",
            "0:01",
            "30 min s",
            "7.5",
            "4294967295m",
        ] {
            assert_eq!(clock_index(&clocks, 0, invalid), None, "{invalid}");
        }
        clocks.retain(|c| c.decide_secs != 90);
        assert_eq!(clock_index(&clocks, 0, "90"), None);
    }
}
