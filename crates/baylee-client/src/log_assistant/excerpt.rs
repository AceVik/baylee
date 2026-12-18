//! One immutable window per question. Its indices belong to the seat's book,
//! never to the filtered, folded or virtualised list on screen.
use super::{
    Ask, Assist, Duel, Lang, LogAsk, LogCitations, LogMarkKind, Phrase, Questions, Scope, Task,
    cards, context, receive, single,
};
use baylee_client_core::assistant::{
    Answer, ExplanationAsk, ExplanationLine, MAX_PROMPT_CHARS, MarkKind,
};

pub(super) const INITIAL: u32 = 3;
const MAX_TURNS: u32 = 9;

pub(super) struct Excerpt {
    end: u32,
    /// Exclusive book position. An expansion never adds newer events.
    until: usize,
    pub(super) first: usize,
    turns: u32,
    pub(super) rows: Vec<ExplanationLine>,
}

impl Scope {
    pub(super) fn changed(&mut self, duel: Option<&Duel>) -> bool {
        match (&mut self.book, duel) {
            (Some((id, seat, revision, len)), Some(d)) => {
                let changed = d.statics.as_ref().map_or("", |s| s.game_id.as_str()) != id.as_str()
                    || *seat != d.reader()
                    || *revision != d.log.rewrites()
                    || *len > d.log.len();
                *len = d.log.len();
                changed
            }
            (None, None) => false,
            _ => true,
        }
    }

    pub(super) fn remember(&mut self, duel: Option<&Duel>) {
        self.book = duel.map(|d| {
            (
                d.statics.as_ref().map_or_default(|s| s.game_id.clone()),
                d.reader(),
                d.log.rewrites(),
                d.log.len(),
            )
        });
    }
}

fn phase(value: Option<baylee_view::Phase>) -> &'static str {
    use baylee_view::Phase;
    match value {
        Some(Phase::Beginning) => "Beginning",
        Some(Phase::FirstMain) => "Precombat main",
        Some(Phase::Combat) => "Combat",
        Some(Phase::SecondMain) => "Postcombat main",
        Some(Phase::Ending) => "Ending",
        None => "Setup or unspecified",
    }
}

impl Excerpt {
    fn build(duel: &Duel, end: u32, turns: u32, until: usize) -> (Self, Vec<cards::Card>) {
        let mut rows = Vec::new();
        let mut cards = Vec::<cards::Card>::new();
        let mut budget = super::MAX_LOG_CHARS;
        let mut first = until;
        let words = super::anonymous(duel);
        for index in (0..until).rev().take(super::MAX_LOG_LINES) {
            let Some(entry) = duel.log.entries().get(index) else {
                break;
            };
            if entry.turn > end || end - entry.turn >= turns {
                break;
            }
            let Some(line) = duel.log.line(index, &words) else {
                break;
            };
            let text = super::bounded_text(single(&line.plain(Lang::En)));
            let size = text.chars().count();
            if text.is_empty() || size > budget {
                break;
            }
            let mut links = Vec::new();
            for card in cards::visible(duel, &line) {
                if !cards.iter().any(|c| c.link == card.link) {
                    if cards.len() == 32 {
                        continue;
                    }
                    cards.push(card.clone());
                }
                links.push(card.link);
            }
            rows.push(ExplanationLine {
                turn: entry.turn,
                phase: phase(entry.phase).into(),
                text,
                cards: links,
            });
            first = index;
            budget -= size;
        }
        rows.reverse();
        (
            Self {
                end,
                until,
                first,
                turns,
                rows,
            },
            cards,
        )
    }
}

impl Questions {
    pub(super) fn clear_answer(&mut self) {
        self.copied = None;
        self.answer = None;
        self.more = None;
        self.answer_cards.clear();
        self.evidence.clear();
        self.evidence_text.clear();
        self.citation = Some(super::CitationAction::Clear);
    }

    pub(super) fn reset_context(&mut self) {
        self.thread = super::conversation::Thread::default();
        self.clear_answer();
        self.legacy = None;
        self.preview = None;
        self.turns = INITIAL;
        self.excerpt = None;
        self.selected.clear();
        self.cards.clear();
    }

    pub(super) fn toggle_card(&mut self, index: usize) {
        if index >= self.cards.len() || self.progress.is_some() {
            return;
        }
        if let Some(i) = self.selected.iter().position(|v| *v == index) {
            self.selected.remove(i);
        } else if self.selected.len() < 8 {
            self.selected.push(index);
        } else {
            return;
        }
        self.error = None;
    }

    pub(super) fn jump(&mut self, index: usize) {
        if let Some(&(first, _, _)) = self.evidence.get(index)
            && let Some(excerpt) = &self.excerpt
            && (1..=excerpt.rows.len()).contains(&first)
        {
            let target = excerpt.first + first - 1;
            self.close();
            self.citation = Some(super::CitationAction::Jump(target));
        }
    }

    pub(super) fn expand(&mut self) {
        if let Some(extra) = self.more
            && extra > 0
            && extra <= MAX_TURNS.saturating_sub(self.turns)
            && self.open
            && self.prompt.trim().is_empty()
            && !self.thread.current.is_empty()
            && self.progress.is_none()
            && self.hold.is_none()
        {
            self.thread.expanding = true;
            self.turns += extra;
            self.send();
        }
    }

    pub(super) fn needs_excerpt(&self, duel: &Duel, latest: u32) -> bool {
        self.excerpt.as_ref().is_none_or(|e| {
            e.turns != self.turns
                || (!self.requested
                    && self.progress.is_none()
                    && self.answer.is_none()
                    && (e.end != self.turn.unwrap_or(latest)
                        || (self.turn.is_none() && e.until != duel.log.len())))
        })
    }

    pub(super) fn needs_legacy(&self, duel: &Duel, latest: u32) -> bool {
        self.legacy.as_ref().is_none_or(|(n, t, _)| {
            *t != self.turn.unwrap_or(latest) || (self.turn.is_none() && *n != duel.log.len())
        })
    }

    pub(super) fn refresh_legacy(&mut self, duel: &Duel, latest: u32) {
        let end = self.turn.unwrap_or(latest);
        self.impact = duel.log.impact(Some(end));
        let until = duel.log.entries().partition_point(|e| e.turn <= end);
        self.legacy = Some((until, end, context(duel, self.turn)));
    }

    pub(super) fn refresh(&mut self, duel: &Duel, latest: u32) {
        self.turns = self.turns.clamp(INITIAL, MAX_TURNS);
        let end = self.turn.unwrap_or(latest);
        if self
            .excerpt
            .as_ref()
            .is_none_or(|e| e.end != end || e.turns >= self.turns)
        {
            self.impact = duel.log.impact(Some(end));
        }
        let until = self
            .excerpt
            .as_ref()
            .filter(|e| e.end == end && e.turns != self.turns)
            .map_or_else(
                || duel.log.entries().partition_point(|e| e.turn <= end),
                |e| e.until,
            );
        let (excerpt, cards) = Excerpt::build(duel, end, self.turns, until);
        self.selected = self
            .selected
            .iter()
            .filter_map(|&i| {
                let old = self.cards.get(i)?;
                cards.iter().position(|c| c.link == old.link)
            })
            .collect();
        self.cards = cards;
        self.excerpt = Some(excerpt);
        if self.fallback == super::Fallback::Unlinked {
            self.unlink();
        }
    }

    /// Whether the structured ask names any printing.
    fn linked(&self) -> bool {
        !self.selected.is_empty()
            || self
                .excerpt
                .as_ref()
                .is_some_and(|e| e.rows.iter().any(|row| !row.cards.is_empty()))
    }

    fn unlink(&mut self) {
        self.selected.clear();
        self.cards.clear();
        if let Some(excerpt) = &mut self.excerpt {
            for row in &mut excerpt.rows {
                row.cards.clear();
            }
        }
    }

    /// Central refused the structured ask before running it. A printing its
    /// catalog does not list (a token, a digital or unlisted printing, a
    /// finish that printing never had) does that, and would block every
    /// question about this window. Ask the same question again without
    /// links, then as the plain log question about the same lines the
    /// player saw, for as long as the sheet stays open. False when it was
    /// already the plain question.
    pub(super) fn refused(&mut self) -> bool {
        let Some(excerpt) = self.excerpt.as_ref() else {
            return false;
        };
        if self.fallback == super::Fallback::Linked && self.linked() {
            self.fallback = super::Fallback::Unlinked;
            self.unlink();
        } else {
            // The window the sheet showed, newest first as `window` wants
            // it, and never the wider legacy context.
            let lines = super::window(
                excerpt
                    .rows
                    .iter()
                    .rev()
                    .map(|row| (row.turn, row.text.clone())),
            );
            self.legacy = Some((excerpt.until, excerpt.end, lines));
            self.fallback = super::Fallback::Plain;
            self.excerpt = None;
            self.preview = None;
            self.unlink();
        }
        self.requested = true;
        true
    }

    pub(super) fn anonymous_prompt(duel: &Duel, input: &str) -> String {
        let mut prompt = single(input);
        if let Some(roster) = &duel.statics {
            let mut names: Vec<_> = roster
                .seats
                .iter()
                .map(|seat| single(&seat.display_name))
                .filter(|name| !name.is_empty())
                .collect();
            names.sort_unstable_by_key(|name| std::cmp::Reverse(name.len()));
            for name in names {
                prompt = prompt.replace(&name, "[player]");
            }
        }
        // A short name grows into its placeholder, so a question typed up to
        // the limit can outgrow it here; Central would refuse the whole ask.
        super::conversation::clip(&prompt, MAX_PROMPT_CHARS)
    }

    fn structured(&self, duel: &Duel) -> Result<Ask, Phrase> {
        let excerpt = self.excerpt.as_ref().ok_or(Phrase::GameLogEmpty)?;
        if excerpt.rows.is_empty() {
            return Err(Phrase::GameLogEmpty);
        }
        let cards = self
            .selected
            .iter()
            .map(|&i| {
                self.cards
                    .get(i)
                    .map(|c| c.link.clone())
                    .ok_or(Phrase::AssistFailed)
            })
            .collect::<Result<Vec<_>, _>>()?;
        Ok(Ask::LogExplanation(ExplanationAsk {
            prompt: self.prompt_for(duel),
            cards,
            lines: excerpt.rows.clone(),
            turns: u8::try_from(excerpt.turns).map_err(|_| Phrase::AssistFailed)?,
        }))
    }

    pub(super) fn ask(&self, duel: &Duel) -> Result<Ask, Phrase> {
        if self.excerpt.is_some() {
            self.structured(duel)
        } else {
            Ok(Ask::GameLog(LogAsk {
                prompt: self.prompt_for(duel),
                lines: self
                    .legacy
                    .as_ref()
                    .map_or_else(|| context(duel, self.turn), |(_, _, lines)| lines.clone()),
            }))
        }
    }

    pub(super) fn land(
        &mut self,
        assist: &mut Assist,
        marks: Option<&mut LogCitations>,
        duel: &Duel,
    ) -> Result<(), Phrase> {
        if self.excerpt.is_none() {
            let reply = receive(assist, Task::GameLog)?;
            let answer = Answer::GameLog(reply.clone());
            answer
                .check(&self.ask(duel)?)
                .map_err(|_| Phrase::AssistUnreadable)?;
            self.accept(reply.explanation);
            return Ok(());
        }
        let plan = assist.explanation.take().ok_or_else(|| {
            assist
                .core
                .said(Task::LogExplanation)
                .unwrap_or(Phrase::AssistFailed)
        })?;
        let answer = Answer::LogExplanation(plan);
        answer
            .check(&self.structured(duel)?)
            .map_err(|_| Phrase::AssistUnreadable)?;
        let Answer::LogExplanation(plan) = answer else {
            return Err(Phrase::AssistUnreadable);
        };
        let answer_cards = plan
            .cards
            .iter()
            .map(|link| {
                self.cards
                    .iter()
                    .position(|c| &c.link == link)
                    .ok_or(Phrase::AssistUnreadable)
            })
            .collect::<Result<Vec<_>, _>>()?;
        self.accept(plan.explanation);
        self.answer_cards = answer_cards;
        let excerpt = self.excerpt.as_ref().ok_or(Phrase::AssistFailed)?;
        for card in &mut self.cards {
            card.authorize(&plan.art);
        }
        let mut ranges = Vec::new();
        for mark in plan.marks {
            let first = usize::from(mark.first);
            let last = usize::from(mark.last);
            let kind = match mark.kind {
                MarkKind::Cause => LogMarkKind::Cause,
                MarkKind::Effect => LogMarkKind::Effect,
                MarkKind::Error => LogMarkKind::Error,
                MarkKind::Note => LogMarkKind::Note,
            };
            let row = &excerpt.rows[first - 1];
            self.evidence_text
                .push(format!("T{} · {} · {}", row.turn, row.phase, row.text));
            self.evidence.push((first, last, kind));
            ranges.push((excerpt.first + first - 1, excerpt.first + last - 1, kind));
        }
        if let Some(marks) = marks {
            marks.replace(ranges);
        }
        let extra = u32::from(plan.more_turns);
        if extra > 0
            && excerpt.first > 0
            && excerpt.rows.len() < super::MAX_LOG_LINES
            && Excerpt::build(duel, excerpt.end, excerpt.turns + extra, excerpt.until)
                .0
                .first
                < excerpt.first
        {
            self.more = Some(extra);
        }
        Ok(())
    }
}
