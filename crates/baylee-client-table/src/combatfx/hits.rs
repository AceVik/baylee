//! A combat gesture can be blocked or prevented. Only damage that the
//! public log actually reports gets an impact, including noncombat spells.
use baylee_client_core::{board::KeywordBadge, combat::LineEnd};
use baylee_core::ids::PlayerId;
use baylee_view::{LogEvent, LogObject, LogTail, LogTarget, PlayerView};

const CAP: usize = 24;

/// A bounded queue of live log edges. An initial history or reconnect
/// never replays old combat over the current position.
#[derive(Default)]
pub struct Hits {
    retold: Option<u64>,
    pub(super) pending: Vec<Hit>,
}

pub(super) struct Hit {
    pub target: LineEnd,
    pub amount: u32,
    pub heal: Option<PlayerId>,
    pub combat: bool,
}

impl Hits {
    pub(crate) fn note(
        &mut self,
        tail: &LogTail,
        added: usize,
        before: Option<&PlayerView>,
        view: &PlayerView,
    ) {
        if tail.entries.is_empty() {
            return;
        }
        if tail.from == 0 {
            self.retold = Some(view.seq);
        }
        if self.retold == Some(view.seq) || added > tail.entries.len() {
            return;
        }
        let fresh = &tail.entries[tail.entries.len() - added..];
        for line in fresh {
            if self.pending.len() >= CAP {
                break;
            }
            let LogEvent::Damage {
                source,
                target,
                amount,
                combat,
            } = &line.event
            else {
                continue;
            };
            if *amount == 0 {
                continue;
            }
            let target = match target {
                LogTarget::Player(id) => LineEnd::Seat(*id),
                LogTarget::Object(LogObject::Known { id, .. } | LogObject::FaceDown { id }) => {
                    LineEnd::Object(*id)
                }
                LogTarget::Object(LogObject::Hidden) => continue,
            };
            let heal = if let Some(LogObject::Known { id, .. }) = source {
                before.and_then(|v| v.object(*id)).or_else(|| view.object(*id))
                    .filter(|card| card.keywords & KeywordBadge::Lifelink.bit() != 0)
                    .map(|card| card.controller)
                    .filter(|seat| fresh.iter().any(|e|
                        matches!(e.event, LogEvent::Life { player, old, new } if new > old && player == *seat)
                    ))
            } else {
                None
            };
            self.pending.push(Hit {
                target,
                amount: *amount,
                heal,
                combat: *combat,
            });
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use baylee_client_core::test_support::{ViewBuilder, token};
    use baylee_view::LogEntry;

    fn line(event: LogEvent) -> LogEntry {
        LogEntry {
            event,
            turn: 1,
            repeat: 1,
            at: 1,
            phase: None,
            step: None,
        }
    }

    #[test]
    fn only_a_live_hit_and_confirmed_gain_from_a_visible_lifelinker_emit_a_return() {
        let mut creature = token(1, 0, "Sun", 2, 2);
        creature.keywords |= KeywordBadge::Lifelink.bit();
        let source = Some(LogObject::Known {
            id: creature.id,
            card: None,
            token: None,
            name: "Sun".into(),
        });
        let mut view = ViewBuilder::new(2)
            .with_battlefield(0, vec![creature])
            .build();
        let mut tail = LogTail {
            from: 0,
            entries: vec![
                line(LogEvent::Damage {
                    source,
                    target: LogTarget::Player(PlayerId::new(1)),
                    amount: 2,
                    combat: true,
                }),
                line(LogEvent::Life {
                    player: PlayerId::new(0),
                    old: 18,
                    new: 20,
                }),
            ],
        };
        let mut hits = Hits::default();
        hits.note(&tail, 2, None, &view);
        tail.from = 2;
        hits.note(&tail, 2, None, &view);
        assert!(hits.pending.is_empty(), "replaying a history");
        view.seq += 1;
        hits.note(&tail, 2, None, &view);
        hits.note(&tail, 0, None, &view);
        assert_eq!(hits.pending.len(), 1);
        assert_eq!(hits.pending[0].heal, Some(PlayerId::new(0)));
        tail.entries.truncate(1);
        hits.note(&tail, 1, None, &view);
        assert!(hits.pending[1].heal.is_none());
        tail.entries = vec![line(LogEvent::Damage {
            source: None,
            target: LogTarget::Object(LogObject::Hidden),
            amount: 3,
            combat: false,
        })];
        hits.note(&tail, 1, None, &view);
        assert_eq!(hits.pending.len(), 2);
    }
}
