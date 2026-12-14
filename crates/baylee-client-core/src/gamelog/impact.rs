//! Facts visible to the reader. A graveyard move alone cannot distinguish
//! destruction, sacrifice, zero toughness or lethal damage.
use super::{BTreeMap, LogBook, LogEntry, LogEvent, LogTarget, LogZone, handle};

/// Independent views of the projected log. Damage need not cause life loss.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Topic {
    /// Damage to any recipient.
    Damage,
    /// Any change in a player's life total.
    Life,
    /// A battlefield permanent went to the graveyard.
    Graveyard,
    /// A confirmed triggered ability went onto the stack.
    Trigger,
}

impl Topic {
    /// The four chips, always in reading order.
    pub const ALL: [Self; 4] = [Self::Damage, Self::Life, Self::Graveyard, Self::Trigger];

    /// Only explicit facts on this entry, independent of the UI language.
    #[must_use]
    pub const fn of(entry: &LogEntry) -> Option<Self> {
        match entry.event {
            LogEvent::Damage { .. } => Some(Self::Damage),
            LogEvent::Life { .. } => Some(Self::Life),
            LogEvent::Moved {
                from: LogZone::Battlefield,
                to: LogZone::Graveyard,
                ..
            } => Some(Self::Graveyard),
            LogEvent::Ability {
                activated: Some(false),
                ..
            } => Some(Self::Trigger),
            _ => None,
        }
    }
}

/// Statistics through the visible end of the log, across all players.
#[derive(Default, Debug, Clone, Copy, PartialEq, Eq)]
pub struct Impact {
    /// All recipients and sources, including combat.
    pub damage: u64,
    /// The subset explicitly flagged as combat.
    pub combat: u64,
    /// Life gained from all causes.
    pub gained: u64,
    /// Life lost from all causes.
    pub lost: u64,
    /// Permanents moved from the battlefield into a graveyard.
    pub graveyard: u64,
    /// Triggered abilities put on the stack, regardless of resolution.
    pub triggered: u64,
}

fn folded_damage(entry: &LogEntry, amount: u32) -> u64 {
    u64::from(amount) * u64::from(entry.repeat.max(1))
}

impl Impact {
    fn add(&mut self, entry: &LogEntry, topic: Topic) {
        let times = u64::from(entry.repeat.max(1));
        match (&entry.event, topic) {
            (LogEvent::Damage { amount, combat, .. }, _) => {
                let amount = folded_damage(entry, *amount);
                self.damage = self.damage.saturating_add(amount);
                if *combat {
                    self.combat = self.combat.saturating_add(amount);
                }
            }
            (LogEvent::Life { old, new, .. }, _) => {
                // Host folding already carries the first old and final new
                // value. Its repeat count must not multiply that difference.
                let delta = u64::from(new.abs_diff(*old));
                let flow = if new > old {
                    &mut self.gained
                } else {
                    &mut self.lost
                };
                *flow = flow.saturating_add(delta);
            }
            (_, Topic::Graveyard) => self.graveyard = self.graveyard.saturating_add(times),
            (_, Topic::Trigger) => self.triggered = self.triggered.saturating_add(times),
            _ => {}
        }
    }
}

#[derive(Default, Debug, Clone)]
pub(super) struct Totals {
    game: Impact,
    turns: BTreeMap<u32, Impact>,
}

impl Totals {
    pub(super) fn add(&mut self, entry: &LogEntry) {
        if let Some(topic) = Topic::of(entry) {
            self.game.add(entry, topic);
            self.turns.entry(entry.turn).or_default().add(entry, topic);
        }
    }
}

impl LogBook {
    /// Totals for the entire visible game or one turn.
    #[must_use]
    pub fn impact(&self, turn: Option<u32>) -> Impact {
        turn.map_or(self.totals.game, |n| {
            self.totals.turns.get(&n).copied().unwrap_or_default()
        })
    }

    /// The line and combined amount of a preceding hit on this exact
    /// recipient in the same step. This is chronological context only.
    /// Never infer card identity from names, later information, an unknown
    /// step or two hidden recipients.
    #[must_use]
    pub fn earlier_damage(&self, row: usize) -> Option<(usize, u64)> {
        let current = self.entries.get(row)?;
        current.step?;
        let (player, object) = match &current.event {
            LogEvent::Life { player, old, new } if new < old => (Some(*player), None),
            LogEvent::Moved {
                object,
                from: LogZone::Battlefield,
                to: LogZone::Graveyard,
                ..
            } => (None, Some(handle(object)?)),
            _ => return None,
        };
        // Work stays bounded even for a turn with thousands of events.
        for (i, entry) in self.entries[..row].iter().enumerate().rev().take(32) {
            if (entry.turn, entry.phase, entry.step) != (current.turn, current.phase, current.step)
            {
                break;
            }
            match &entry.event {
                LogEvent::Life { player: p, .. } if player == Some(*p) => break,
                LogEvent::Moved { object: card, .. }
                    if object.is_some() && handle(card) == object =>
                {
                    break;
                }
                LogEvent::Damage { target, amount, .. } => {
                    let same = match target {
                        LogTarget::Player(p) => player == Some(*p),
                        LogTarget::Object(card) => object.is_some() && handle(card) == object,
                    };
                    if same {
                        return Some((i, folded_damage(entry, *amount)));
                    }
                }
                _ => {}
            }
        }
        None
    }
}
