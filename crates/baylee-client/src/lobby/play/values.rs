//! The editable values on the table sheet. Keep drafts numeric and leave
//! partial edits visible until the player finishes typing or picks a preset.
use super::{
    Field, LobbyState,
    model::{ClockChoice, ClockPreset},
};
use bevy::prelude::*;

fn number(text: &str) -> Option<u32> {
    let digits = text.trim();
    if !digits.bytes().all(|c| c.is_ascii_digit()) {
        return None;
    }
    digits.parse().ok()
}

// Bare numbers are seconds. A colon or a minute suffix makes minutes
// explicit. Normalize overflow like 1:75, never truncate or wrap the total.
fn seconds(text: &str) -> Option<u32> {
    let lower = text.trim().to_ascii_lowercase();
    let combine = |m: &str, s: &str| number(m)?.checked_mul(60)?.checked_add(number(s)?);
    if let Some((mins, secs)) = lower.split_once(':') {
        return combine(mins, secs);
    }
    if let Some((mins, tail)) = lower.split_once('m') {
        let tail = tail.strip_prefix("in").unwrap_or(tail).trim();
        if !tail.is_empty() {
            return combine(mins, tail.strip_suffix('s').unwrap_or(tail));
        }
        // Decimal minutes are useful in both locales. Only accept fractions
        // that resolve to whole seconds.
        if let Some((whole, fraction)) = mins.trim().split_once([',', '.']) {
            let divisor = 10u32.checked_pow(u32::try_from(fraction.len()).ok()?)?;
            let scaled = number(fraction)?.checked_mul(60)?;
            if !scaled.is_multiple_of(divisor) {
                return None;
            }
            return number(whole)?
                .checked_mul(60)?
                .checked_add(scaled / divisor);
        }
        return number(mins)?.checked_mul(60);
    }
    number(lower.strip_suffix('s').unwrap_or(&lower))
}

fn duration(secs: u32) -> String {
    format!("{}:{:02}", secs / 60, secs % 60)
}

fn clock_choice(text: &str, clocks: &[ClockPreset]) -> Option<ClockChoice<usize>> {
    ClockChoice::from_seconds(seconds(text)?, clocks)
}

pub(in crate::lobby) fn valid(state: &LobbyState, field: Field) -> bool {
    let text = state.lobby.field(field);
    match field {
        Field::TableLife => {
            state
                .play
                .sheet
                .as_ref()
                .is_some_and(|(d, _)| d.template == super::Template::TwoHeadedGiant)
                || number(text).is_some_and(|n| (1..=999).contains(&n))
        }
        Field::TableTime => {
            !state.can_play_online()
                || matches!(state.play.sheet, Some((_, true)))
                || clock_choice(text, &state.lobby.clocks()).is_some()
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
            let Some(secs) = draft.clock.seconds(&state.lobby.clocks()) else {
                return;
            };
            duration(secs)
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
    let life = if draft.template == super::Template::TwoHeadedGiant {
        Some(draft.life)
    } else {
        number(state.lobby.field(Field::TableLife))
            .and_then(|n| i32::try_from(n).ok())
            .filter(|n| (1..=999).contains(n))
    };
    let mulligans = number(state.lobby.field(Field::TableMulligans))
        .and_then(|n| u8::try_from(n).ok())
        .filter(|n| *n <= 7);
    let clock = if online && !*editing {
        clock_choice(state.lobby.field(Field::TableTime), &state.lobby.clocks())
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
            ("10", 10),
            ("0:11", 11),
            ("1:7", 67),
            ("1:17", 77),
            ("1m17s", 77),
            ("1 min 17 s", 77),
            ("1:75", 135),
            ("1,5 min", 90),
            ("1.25m", 75),
            ("59:59", 3599),
        ] {
            let clock = clock_choice(input, &clocks).unwrap();
            assert_eq!(clock.seconds(&clocks), Some(expected), "{input}");
            assert_eq!(seconds(&duration(expected)), Some(expected));
        }
        for invalid in [
            "",
            "-1",
            "9",
            "1:",
            ":30",
            "1:2:3",
            "0:01",
            "30 min s",
            "7.5",
            "1.01 min",
            "4294967295m",
            "60:01",
            "3601",
            "1m-2s",
        ] {
            assert_eq!(clock_choice(invalid, &clocks), None, "{invalid}");
        }
        assert!(matches!(
            clock_choice("90", &clocks),
            Some(ClockChoice::Preset(_))
        ));
        clocks.retain(|c| c.decide_secs != 90);
        assert_eq!(clock_choice("90", &clocks), Some(ClockChoice::Seconds(90)));
    }
}
