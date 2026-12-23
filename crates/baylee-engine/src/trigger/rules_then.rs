//! The rules about triggering as they stood at an event.
//!
//! What triggered is collected once a resolution has finished, and several
//! instructions can have run by then: a creature is put onto the battlefield
//! first and Torpor Orb after it. The creature's ability had triggered (CR
//! 603.2, 603.6a), and a table of the rules that stand now would take it back.
//! So the table is noted at the end of every instruction, and an event is asked
//! about under the one noted next after it. What came together with the event
//! is therefore in the table, as it is right after the event.
//!
//! An ability that triggers as something leaves looks back instead (CR
//! 603.10a), and so do the rules about it: it is asked about under the table
//! noted last before the event. Teysa Karlov, destroyed together with other
//! creatures, still counts for each of them.

use baylee_cards_dsl::{Modifier, ReplacementRule, StaticRule, TriggerEventKind};
use smallvec::SmallVec;

use crate::effects::ContinuousEffect;
use crate::event::{GameEvent, JournalEntry};
use crate::state::{GameState, ReplacementEntry};
use crate::zone::Zone;

/// The rules about triggering up to a point of the journal, oldest first.
///
/// Forgotten with each scan for triggers, which is the only reader.
#[derive(Clone, Debug, Default)]
pub struct TriggerRules {
    spans: SmallVec<[Span; 1]>,
}

#[derive(Clone, Debug)]
pub(crate) struct Span {
    /// The last event of the first instruction after which these rules stood;
    /// they stood before every later one of this span.
    first: u64,
    /// The last event the rules stood for.
    until: u64,
    pub(super) rules: SmallVec<[ReplacementEntry; 1]>,
    /// The continuous effects by which abilities trigger once more.
    pub(super) again: Vec<ContinuousEffect>,
}

const fn is_about_triggering(entry: &ReplacementEntry) -> bool {
    matches!(
        entry.rule,
        ReplacementRule::EntryTriggerSuppress(_)
            | ReplacementRule::TriggerSuppress { .. }
            | ReplacementRule::TriggerMultiplier { .. }
            | ReplacementRule::TriggerMultiplierMatching { .. }
    )
}

/// Whether abilities of `kind` that trigger on `event` look back in time (CR
/// 603.10a): what leaves the battlefield or a graveyard, and what everybody
/// sees put into a hand or a library.
const fn looks_back(event: &GameEvent, kind: TriggerEventKind) -> bool {
    let GameEvent::ZoneChanged { from, to, .. } = event else {
        return false;
    };
    if matches!(kind, TriggerEventKind::EntersBattlefield) {
        return false;
    }
    match from {
        Zone::Battlefield | Zone::Graveyard => !matches!(to, Zone::Battlefield),
        Zone::Exile | Zone::Stack | Zone::Command => matches!(to, Zone::Hand | Zone::Library),
        _ => false,
    }
}

impl TriggerRules {
    /// The scan has passed every event the rules were noted for.
    pub(crate) fn forget(&mut self) {
        self.spans.clear();
    }

    /// The spans of a resolution in progress, or none where they say nothing
    /// the state does not: no rule about triggering stood or stands.
    pub(crate) fn hashed(&self, now: &[ReplacementEntry]) -> &[Span] {
        let said = now.iter().any(is_about_triggering)
            || self
                .spans
                .iter()
                .any(|span| !span.rules.is_empty() || !span.again.is_empty());
        if said { &self.spans } else { &[] }
    }

    /// The rules under which abilities of `kind` trigger on `entry`, or `None`
    /// for those that stand now.
    fn at(&self, entry: &JournalEntry, kind: TriggerEventKind) -> Option<&Span> {
        let after = self.spans.iter().position(|span| span.until >= entry.seq);
        if !looks_back(&entry.event, kind) {
            return after.map(|at| &self.spans[at]);
        }
        match after {
            // The rules changed with the instruction that has the event, and
            // those before it end the span before.
            Some(at) if at > 0 && entry.seq <= self.spans[at].first => self.spans.get(at - 1),
            Some(at) => self.spans.get(at),
            None => self.spans.last(),
        }
    }
}

impl Span {
    /// What a hash of the state has to say of it, without the effects.
    pub(crate) fn said(&self) -> (u64, u64, &[ReplacementEntry]) {
        (self.first, self.until, &self.rules)
    }

    /// The effects by which abilities trigger once more.
    pub(crate) fn again(&self) -> &[ContinuousEffect] {
        &self.again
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
        let twice = StaticRule::TriggersAgain;
        let again: Vec<ContinuousEffect> = if self.effects.may_have_rules(twice.bit()) {
            let says = |fx: &&ContinuousEffect| {
                fx.modifier == Modifier::Rule(twice)
                    && crate::effects::source_is_present(self, fx)
            };
            self.effects.iter().filter(says).cloned().collect()
        } else {
            Vec::new()
        };
        if let Some(last) = self.trigger_rules.spans.last_mut()
            && last.rules.len() == standing().count()
            && last.rules.iter().zip(standing()).all(|(a, b)| same(a, b))
            && last.again.len() == again.len()
            && last.again.iter().zip(&again).all(|(a, b)| a.id == b.id)
        {
            last.until = until;
            return;
        }
        let rules = standing().copied().collect();
        self.trigger_rules.spans.push(Span {
            first: until,
            until,
            rules,
            again,
        });
    }

    /// The rules under which abilities of `kind` trigger on `entry`, or `None`
    /// for those that stand now.
    pub(super) fn trigger_rules_for(
        &self,
        entry: Option<&JournalEntry>,
        kind: TriggerEventKind,
    ) -> Option<&Span> {
        self.trigger_rules.at(entry?, kind)
    }

    /// The rules under which the event numbered `seq` triggers abilities, or
    /// those that stand now for one the journal does not number.
    pub(super) fn trigger_rules_at(&self, seq: Option<u64>) -> &[ReplacementEntry] {
        seq.and_then(|seq| self.trigger_rules.spans.iter().find(|s| s.until >= seq))
            .map_or(&self.replacement_rules, |span| &span.rules)
    }
}
