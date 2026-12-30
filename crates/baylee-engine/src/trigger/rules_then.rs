//! The rules about triggering as they stood at an event.
//!
//! What triggered is collected once a resolution has finished, and several
//! instructions can have run by then: a creature is put onto the battlefield
//! first and Torpor Orb after it. The creature's ability had triggered (CR
//! 603.2, 603.6a), and a table of the rules that stand now would take it back.
//! So the table is noted at the end of every instruction, and an event is asked
//! about under the one noted next after it. What came or left together with the
//! event is therefore in the table, or out of it, as it is right after the
//! event. A battlefield departure also keeps the answer from just before
//! the event, for the abilities that look back (CR 603.10a).

use baylee_cards_dsl::ReplacementRule;
use smallvec::SmallVec;

use crate::state::{GameState, ReplacementEntry};

/// The rules about triggering up to a point of the journal, oldest first.
///
/// Forgotten with each scan for triggers, which is the only reader.
#[derive(Clone, Debug, Default)]
pub struct TriggerRules {
    spans: SmallVec<[Span; 1]>,
    pub(crate) departures: Vec<super::ended_grants::Departure>,
}

#[derive(Clone, Debug, Hash)]
struct Span {
    /// The last event the rules stood for.
    until: u64,
    rules: SmallVec<[ReplacementEntry; 1]>,
}

pub(super) const fn is_about_triggering(entry: &ReplacementEntry) -> bool {
    matches!(
        entry.rule,
        ReplacementRule::EntryTriggerSuppress(_)
            | ReplacementRule::TriggerSuppress { .. }
            | ReplacementRule::TriggerMultiplier { .. }
            | ReplacementRule::TriggerMultiplierMatching { .. }
    )
}

impl TriggerRules {
    /// The scan has passed every event the rules were noted for.
    pub(crate) fn forget(&mut self) {
        self.spans.clear();
        self.departures.clear();
    }

    /// The spans of a resolution in progress, or `None` where they say nothing
    /// the state does not: no rule about triggering stood or stands.
    pub(crate) fn hashed(&self, now: &[ReplacementEntry]) -> Option<impl core::hash::Hash + '_> {
        (!self.spans.is_empty()
            && (now.iter().any(is_about_triggering)
                || self.spans.iter().any(|span| !span.rules.is_empty())))
        .then_some(&self.spans)
    }
}

impl GameState {
    /// Notes the rules about triggering that stand after everything the journal
    /// holds. Called where one instruction has ended and the next has not begun,
    /// with the rules of whatever arrived registered.
    pub(crate) fn note_trigger_rules(&mut self) {
        // COMPAT(rules_revision 6): below it nothing is noted, so an event is
        // asked about under the rules that stand as the scan runs.
        if self.rules_revision < 6 {
            return;
        }
        let until = self.journal.last_seq();
        let standing = || {
            self.replacement_rules
                .iter()
                .filter(|e| is_about_triggering(e))
        };
        let same = |a: &ReplacementEntry, b: &ReplacementEntry| {
            a.source == b.source && a.controller == b.controller && a.rule == b.rule
        };
        if let Some(last) = self.trigger_rules.spans.last_mut()
            && last.rules.len() == standing().count()
            && last.rules.iter().zip(standing()).all(|(a, b)| same(a, b))
        {
            last.until = until;
            return;
        }
        let rules = standing().copied().collect();
        self.trigger_rules.spans.push(Span { until, rules });
    }

    /// The rules under which the event numbered `seq` triggers abilities, or
    /// those that stand now for one the journal does not number.
    pub(super) fn trigger_rules_at(&self, seq: Option<u64>) -> &[ReplacementEntry] {
        seq.and_then(|seq| self.trigger_rules.spans.iter().find(|s| s.until >= seq))
            .map_or(&self.replacement_rules, |span| &span.rules)
    }
}
