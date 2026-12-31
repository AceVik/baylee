//! A question the player was answering when the client went away: the small
//! document that keeps its choice over a restart (`docs/client/zones.md`
//! §"While a question waits").
//!
//! Only this player's own device holds it, and only what they were asked and
//! what they had chosen: the question names cards by their number in the
//! game, which says nothing to anybody else. It is one game's, and gone with
//! the answer.

use crate::guard::{InDialog, in_dialog};
use crate::interaction::{Interaction, Saved};
use baylee_core::ids::PlayerId;
use baylee_engine::choice::Pending;
use baylee_engine::engine::DecisionNote;
use serde::{Deserialize, Serialize};

/// The document, beside the settings.
pub const FILE: &str = "waiting-question.json";

/// How this version writes it. Another is not read.
pub const SHAPE: u32 = 1;

/// The document's contents.
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Waiting {
    shape: u32,
    /// The game it was asked in.
    game: String,
    /// The seat it was asked of: this one, or a player this one controls.
    seat: PlayerId,
    question: Pending,
    /// The card that asks ([`Interaction::note`]).
    note: Option<Box<DecisionNote>>,
    chosen: Saved,
    /// The dialog's own state.
    pub sheet: Sheet,
    /// The last line of this seat's log that says the house answered for it,
    /// and how often: a later one means this question is over.
    pub answered_for: (u64, u32),
}

/// What the player had done with the dialog.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Sheet {
    /// The words in its search box.
    pub filter: String,
    /// It was put aside.
    pub aside: bool,
}

impl Waiting {
    /// What there is to keep of `asked`; `None` where nothing is: it is not
    /// this seat's, it is answered, or it is no question with a draft.
    #[must_use]
    pub fn of(
        game: &str,
        asked: &Interaction,
        sheet: Sheet,
        answered_for: (u64, u32),
    ) -> Option<Self> {
        let kept = !game.is_empty()
            && asked.is_mine()
            && !asked.is_sent()
            && in_dialog(asked.pending()) != InDialog::Never;
        kept.then(|| Self {
            shape: SHAPE,
            game: game.to_owned(),
            seat: asked.subject(),
            question: asked.pending().clone(),
            note: asked.note().cloned().map(Box::new),
            chosen: asked.saved(),
            sheet,
            answered_for,
        })
    }

    /// The document as text.
    #[must_use]
    pub fn text(&self) -> String {
        serde_json::to_string(self).unwrap_or_default()
    }

    /// Reads the document for `game`. Another game's, another version's and
    /// one nobody can read are all none.
    #[must_use]
    pub fn read(text: &str, game: &str) -> Option<Self> {
        serde_json::from_str::<Self>(text)
            .ok()
            .filter(|kept| kept.shape == SHAPE && !game.is_empty() && kept.game == game)
    }

    /// The answer as it stood, for the question to be asked again; `None`
    /// when it does not fit its own question.
    #[must_use]
    pub fn draft(&self) -> Option<Interaction> {
        Interaction::restored(self.question.clone(), self.seat, &self.chosen)
            .map(|draft| draft.about(self.note.clone()))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::test_support::every_question;
    use baylee_core::ids::{Defender, ObjectId};

    const GAME: &str = "0199-abc";

    fn me() -> PlayerId {
        PlayerId::new(0)
    }

    fn cards() -> [ObjectId; 2] {
        [ObjectId::new(1, 0), ObjectId::new(2, 0)]
    }

    /// Everything a hand can do to an answer, tried on every question: what
    /// does not belong to it changes nothing.
    fn half_built(question: &Pending) -> Interaction {
        let mut asked = Interaction::new(question.clone(), me());
        for card in cards() {
            asked.toggle(card);
        }
        asked.choose_index(1);
        asked.choose_index(0);
        asked.set_number(1);
        asked.toggle_player(PlayerId::new(1));
        asked.choose_card_name(baylee_core::ids::CardIndex::new(7), 0);
        asked.declare_attacker(cards()[0], Defender::Player(PlayerId::new(1)));
        asked.declare_blocker(cards()[0], cards()[1]);
        if asked.arrangement().is_some() {
            asked.nudge(crate::arrange::Nudge::Later);
        }
        asked
    }

    #[test]
    fn every_question_keeps_its_choice_over_a_restart() {
        let mut changed = 0;
        for asked in every_question(me(), &cards()) {
            let fresh = Interaction::new(asked.question.clone(), me());
            let built = half_built(&asked.question);
            changed += usize::from(fresh.saved() != built.saved());
            let sheet = Sheet {
                filter: "t:land".to_owned(),
                aside: true,
            };
            let kept = Waiting::of(GAME, &built, sheet.clone(), (7, 2));
            if in_dialog(&asked.question) == InDialog::Never {
                assert!(kept.is_none(), "{} is no question", asked.kind);
                continue;
            }
            let text = kept.expect("a question of ours").text();
            let read = Waiting::read(&text, GAME).expect("its own words");
            assert_eq!(read.sheet, sheet, "{}", asked.kind);
            assert_eq!(read.answered_for, (7, 2), "{}", asked.kind);
            let draft = read.draft().unwrap_or_else(|| {
                panic!("{}: {:?} does not fit", asked.kind, built.saved());
            });
            assert_eq!(draft.saved(), built.saved(), "{}", asked.kind);
            assert_eq!(draft.confirm(), built.confirm(), "{}", asked.kind);
            assert!(draft.is_draft_of(&asked.question, me()), "{}", asked.kind);
        }
        assert!(
            changed > 12,
            "only {changed} questions had a choice to keep"
        );
    }

    #[test]
    fn another_game_another_version_and_a_torn_file_are_none() {
        let asked = half_built(&every_question(me(), &cards())[0].question);
        let kept = Waiting::of(GAME, &asked, Sheet::default(), (0, 0)).expect("kept");
        let text = kept.text();
        assert!(Waiting::read(&text, "0199-abd").is_none());
        assert!(Waiting::read(&text, "").is_none());
        assert!(Waiting::read(&text[..text.len() / 2], GAME).is_none());
        let newer = text.replacen("\"shape\":1", "\"shape\":2", 1);
        assert_ne!(newer, text);
        assert!(Waiting::read(&newer, GAME).is_none());
    }

    /// A choice the question does not offer is no choice of it, however it
    /// came into the file.
    #[test]
    fn a_choice_that_does_not_fit_its_question_is_dropped() {
        let question = every_question(me(), &cards())
            .into_iter()
            .find(|asked| asked.kind == "ChooseCards")
            .expect("a card question")
            .question;
        let mut asked = Interaction::new(question, me());
        asked.toggle(cards()[0]);
        let mut kept = Waiting::of(GAME, &asked, Sheet::default(), (0, 0)).expect("kept");
        assert_eq!(kept.draft().expect("its own").pick_count(), 1);
        let stranger = serde_json::to_string(&ObjectId::new(99, 0)).expect("an id");
        let own = serde_json::to_string(&cards()[0]).expect("an id");
        let chosen = serde_json::to_string(&kept.chosen).expect("a choice");
        let changed = chosen.replace(&own, &stranger);
        assert_ne!(changed, chosen, "{own} is not in it");
        kept.chosen = serde_json::from_str(&changed).expect("a choice");
        assert!(kept.draft().is_none());
    }

    #[test]
    fn an_answer_that_has_left_is_not_kept() {
        let mut asked = half_built(&every_question(me(), &cards())[0].question);
        asked.mark_sent();
        assert!(Waiting::of(GAME, &asked, Sheet::default(), (0, 0)).is_none());
        let theirs = every_question(PlayerId::new(1), &cards());
        for asked in theirs {
            let asked = Interaction::new(asked.question, me());
            assert!(Waiting::of(GAME, &asked, Sheet::default(), (0, 0)).is_none());
        }
    }
}
