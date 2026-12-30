//! The choice so far, kept over a restart of the client
//! ([`baylee_client_core::waiting`] holds the document and its rules).
//!
//! What is read back becomes the draft a lost link would have left
//! ([`Duel::kept_draft`]), so the question that comes back meets one
//! judgement of whether it is still the same one, and not two.

use super::AnsweredFor;
use crate::host::{DuelHost, LinkState};
use crate::settings::store;
use crate::{Duel, InstalledHost};
use baylee_client_core::waiting::{FILE, Sheet, Waiting};
use bevy::prelude::*;

/// How long a change waits before it is written, in seconds: a player who
/// ticks five cards writes once.
const REST: f32 = 0.5;

/// What stands in the document, as far as this client knows.
#[derive(Default)]
pub struct Written {
    /// Its text; `None` where there is no document.
    text: Option<String>,
    /// The game it is kept for ([`game_of`]), once that is known and the
    /// document of an earlier run was looked at.
    game: Option<String>,
    /// What the question told of the dialog, until it is asked again.
    pub(crate) sheet: Option<Sheet>,
    /// Seconds since the document was last looked after.
    rest: f32,
}

/// What tells this game from every other: the gateway's number, or the name
/// of the record of a game this client hosts itself, whose games are all
/// called the same. `None` for a replay, which asks nobody anything.
fn game_of(duel: &Duel, host: &dyn DuelHost) -> Option<String> {
    if host.replay().is_some() {
        return None;
    }
    if matches!(host.link(), LinkState::Local) {
        return host.resume_point().map(|point| point.record);
    }
    let game = &duel.statics.as_ref()?.game_id;
    (!game.is_empty()).then(|| game.clone())
}

impl Duel {
    /// Reads the document once this client knows which game it is in, before
    /// the first question arrives.
    pub(crate) fn remember_the_question(&mut self, host: &dyn DuelHost) {
        if self.written.game.is_some() {
            return;
        }
        let Some(game) = game_of(self, host) else {
            return;
        };
        if let Some(text) = store::read_named(FILE) {
            self.take_up(&text, &game);
            self.written.text = Some(text);
        }
        self.written.game = Some(game);
    }

    /// Takes up the draft in `text`, if it is one of `game` and no question
    /// has been asked yet.
    pub(crate) fn take_up(&mut self, text: &str, game: &str) {
        if self.interaction.is_some() || self.kept_draft.is_some() {
            return;
        }
        let Some(kept) = Waiting::read(text, game) else {
            return;
        };
        let Some(draft) = kept.draft() else {
            return;
        };
        self.kept_draft = Some(draft);
        self.answered_for = AnsweredFor::from(kept.answered_for);
        self.written.sheet = Some(kept.sheet);
    }

    /// The dialog of a question taken up again, as the player left it.
    /// Called once its question has opened it.
    pub(crate) fn lay_out_the_sheet(&mut self) {
        let Some(sheet) = self.written.sheet.take() else {
            return;
        };
        if !self
            .interaction
            .as_ref()
            .is_some_and(baylee_client_core::Interaction::is_kept)
        {
            return;
        }
        if self.browser.answering() {
            self.browser.set_filter(sheet.filter);
        }
        if sheet.aside {
            self.put_the_sheet_down();
        }
    }

    /// What the document should hold now.
    fn waiting(&self) -> Option<Waiting> {
        let asked = self.interaction.as_ref().or(self.kept_draft.as_ref())?;
        let sheet = self.written.sheet.clone().unwrap_or_else(|| Sheet {
            filter: self.browser.filter().to_owned(),
            aside: self.question_is_aside(),
        });
        let heard = self.answered_for.into();
        Waiting::of(self.written.game.as_deref()?, asked, sheet, heard)
    }
}

impl From<(u64, u32)> for AnsweredFor {
    fn from((line, times): (u64, u32)) -> Self {
        Self { line, times }
    }
}

impl From<AnsweredFor> for (u64, u32) {
    fn from(heard: AnsweredFor) -> Self {
        (heard.line, heard.times)
    }
}

/// Keeps the document in step with the question: written a moment after the
/// player's last change, at once when the client goes, and removed as soon
/// as the question is over.
pub fn keep_the_question(
    mut duel: ResMut<Duel>,
    host: Option<Res<InstalledHost>>,
    time: Option<Res<Time<Real>>>,
    mut leaving: MessageReader<AppExit>,
) {
    let leaving = leaving.read().count() > 0;
    let duel = duel.bypass_change_detection();
    if duel.view.is_none() {
        return;
    }
    if let Some(host) = host {
        duel.remember_the_question(&*host.0);
    }
    if duel.written.game.is_none() {
        return;
    }
    let over = duel.kept_draft.is_none()
        && duel
            .interaction
            .as_ref()
            .is_some_and(|i| i.is_sent() || !i.is_mine());
    duel.written.rest += time.map_or(0.0, |time| time.delta_secs());
    if !(leaving || over && duel.written.text.is_some()) && duel.written.rest < REST {
        return;
    }
    duel.written.rest = 0.0;
    let now = duel.waiting().map(|kept| kept.text());
    if now == duel.written.text {
        return;
    }
    match &now {
        Some(text) => store::write_named(FILE, text),
        None => store::remove_named(FILE),
    }
    duel.written.text = now;
}

#[cfg(test)]
mod tests {
    use super::*;
    use baylee_client_core::Interaction;
    use baylee_client_core::guard::{InDialog, in_dialog};
    use baylee_client_core::test_support::{ViewBuilder, every_question, printed};
    use baylee_core::ids::{ObjectId, PlayerId};
    use baylee_engine::choice::Pending;
    use baylee_view::{ClockAnswer, LogEntry, LogEvent, LogTail};

    const GAME: &str = "0199-abc";

    fn cards() -> [ObjectId; 2] {
        [ObjectId::new(1, 0), ObjectId::new(2, 0)]
    }

    /// A client at the table of [`GAME`], before its first question.
    fn sits_down() -> Duel {
        let mut duel = Duel::default();
        duel.written.game = Some(GAME.to_owned());
        duel
    }

    fn is_asked(duel: &mut Duel, question: &Pending) {
        let lying = cards()
            .map(|id| printed(id.slot(), 0, "Forest", 3))
            .to_vec();
        let view = ViewBuilder::new(2);
        duel.receive_view(
            match in_dialog(question) {
                InDialog::AboutShownCards => view.with_looking_at(lying),
                _ => view.with_graveyard(0, lying),
            }
            .build(),
        );
        duel.receive_question(question.clone(), None);
    }

    /// Every question that opens the dialog, half answered and put aside or
    /// not; the client is started again and is asked the same.
    #[test]
    fn a_restarted_client_finds_the_question_as_it_was_left() {
        for asked in every_question(PlayerId::new(0), &cards())
            .into_iter()
            .filter(|asked| in_dialog(&asked.question) != InDialog::Never)
        {
            for aside in [false, true] {
                let mut before = sits_down();
                is_asked(&mut before, &asked.question);
                if let Some(answer) = before.building() {
                    answer.toggle(cards()[0]);
                    answer.set_number(1);
                }
                before.browser.set_filter("t:land");
                if aside {
                    before.put_the_sheet_down();
                }
                let text = before.waiting().expect("a question of ours").text();
                let chosen = |duel: &Duel| duel.interaction.as_ref().map(Interaction::saved);

                let mut after = sits_down();
                after.take_up(&text, GAME);
                is_asked(&mut after, &asked.question);
                let kind = asked.kind;
                assert_eq!(chosen(&after), chosen(&before), "{kind}");
                assert_eq!(after.question_is_aside(), aside, "{kind}");
                assert_eq!(after.browser.is_open(), !aside, "{kind}");
                assert_eq!(after.browser.filter(), "t:land", "{kind}");
                assert_eq!(after.outbox(), &[], "{kind}: a restart answered it");
            }
        }
    }

    /// The house answered while the client was away, another card asks, or
    /// it is another game: the draft is nobody's.
    #[test]
    fn a_question_that_is_over_leaves_nothing_behind() {
        let question = every_question(PlayerId::new(0), &cards())
            .into_iter()
            .find(|asked| asked.kind == "ChooseCards")
            .expect("a card question")
            .question;
        let mut before = sits_down();
        is_asked(&mut before, &question);
        before.building().expect("asked").toggle(cards()[0]);
        before.put_the_sheet_down();
        let text = before.waiting().expect("ours").text();
        let picked = |duel: &Duel| duel.interaction.as_ref().map(Interaction::pick_count);

        let mut timed_out = sits_down();
        timed_out.take_up(&text, GAME);
        timed_out.hear_who_answered(
            &LogTail {
                from: 4,
                entries: vec![LogEntry {
                    turn: 3,
                    repeat: 1,
                    at: 0,
                    event: LogEvent::TimedOut {
                        player: PlayerId::new(0),
                        answer: ClockAnswer::Declined,
                    },
                    phase: None,
                    step: None,
                }],
            },
            PlayerId::new(0),
        );
        is_asked(&mut timed_out, &question);
        assert_eq!(picked(&timed_out), Some(0));
        assert!(timed_out.browser.is_open(), "the next one is out of sight");

        let mut elsewhere = sits_down();
        elsewhere.take_up(&text, "0199-abd");
        is_asked(&mut elsewhere, &question);
        assert_eq!(picked(&elsewhere), Some(0));

        before.bring_the_question_back();
        let answer = before.interaction.as_ref().and_then(Interaction::confirm);
        assert!(before.submit(answer.expect("a whole answer")));
        assert!(before.waiting().is_none(), "an answer that left is kept");
    }
}
