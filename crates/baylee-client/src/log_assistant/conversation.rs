//! A bounded, window-local discussion. The protocol is a series of independent
//! questions. Model prose never becomes automatic input to a second job.
use super::{Duel, Phrase, Questions};
use baylee_client_core::assistant::MAX_PROMPT_CHARS;
use std::{collections::VecDeque, fmt::Write};

const HISTORY: usize = 4;
const CONTEXT_BUDGET: usize = 120;

#[derive(Default)]
pub(super) struct Thread {
    pub current: String,
    pub history: VecDeque<Exchange>,
    pub expanded: bool,
    pub expanding: bool,
}

pub(super) struct Exchange {
    pub question: String,
    pub answer: String,
    // Absolute book indices. Asking for earlier turns shifts excerpt numbers.
    ranges: Vec<(usize, usize)>,
}

pub(super) fn clip(text: &str, budget: usize) -> String {
    if text.chars().nth(budget).is_none() {
        return text.to_owned();
    }
    let mut value: String = text.chars().take(budget.saturating_sub(1)).collect();
    if budget > 0 {
        value.push('…');
    }
    value
}

impl Questions {
    pub(super) fn limit(&self) -> usize {
        if self.answer.is_some() {
            MAX_PROMPT_CHARS - CONTEXT_BUDGET
        } else {
            MAX_PROMPT_CHARS
        }
    }

    pub(super) fn sending(&self) -> &str {
        if self.thread.expanding {
            &self.thread.current
        } else {
            &self.prompt
        }
    }

    fn ranges(&self) -> Vec<(usize, usize)> {
        let Some(e) = &self.excerpt else {
            return vec![];
        };
        self.evidence
            .iter()
            .map(|&(a, b, _)| (e.first + a - 1, e.first + b - 1))
            .collect()
    }

    pub(super) fn prompt_for(&self, duel: &Duel) -> String {
        let draft = Self::anonymous_prompt(duel, self.sending());
        let (question, ranges) = if self.thread.expanding {
            let Some(last) = self.thread.history.back() else {
                return draft;
            };
            (last.question.as_str(), last.ranges.clone())
        } else {
            (self.thread.current.as_str(), self.ranges())
        };
        if question.is_empty() || draft.is_empty() {
            return draft;
        }
        let mut refs = String::new();
        if let Some(e) = &self.excerpt {
            for (a, b) in ranges {
                if a >= e.first && b < e.first + e.rows.len() {
                    let start = a - e.first + 1;
                    let end = b - e.first + 1;
                    let _ = write!(refs, " #{start}");
                    if start != end {
                        let _ = write!(refs, "-{end}");
                    }
                }
            }
        }
        // The earlier question gives way first. Central counts Unicode
        // scalars; only a draft that grew past the limit while its names were
        // replaced loses its own end.
        let previous = Self::anonymous_prompt(duel, question);
        let suffix = format!("»{refs} | Follow-up: {draft}");
        let prefix = "Earlier question: «";
        let space = MAX_PROMPT_CHARS.saturating_sub(prefix.chars().chain(suffix.chars()).count());
        clip(
            &format!("{prefix}{}{suffix}", clip(&previous, space)),
            MAX_PROMPT_CHARS,
        )
    }

    /// Archive only on success. A rejected request leaves both the previous
    /// answer and the unsent draft available for correction or retry.
    pub(super) fn accept(&mut self, answer: String) {
        if !self.thread.expanding {
            if let Some(previous) = self.answer.take() {
                let exchange = Exchange {
                    ranges: self.ranges(),
                    question: std::mem::take(&mut self.thread.current),
                    answer: previous,
                };
                if self.thread.history.len() == HISTORY {
                    self.thread.history.pop_front();
                }
                self.thread.history.push_back(exchange);
            }
            self.thread.current = std::mem::take(&mut self.prompt);
        }
        self.thread.expanding = false;
        self.thread.expanded = false;
        self.clear_answer();
        self.citation = None;
        self.answer = Some(answer);
        self.preview = None;
    }

    pub(super) fn failed(&mut self, reason: Phrase) {
        if self.thread.expanding {
            self.turns = self.turns.saturating_sub(self.more.unwrap_or_default());
            self.thread.expanding = false;
        }
        self.error = Some(reason);
    }
}
