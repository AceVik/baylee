//! What an administrator of Baylee Central does to an account, an AI player and a
//! gateway from here, and the question before each: `central:docs/administration.md`
//! §"What an administrator orders (29 December 2026)".

use central_api::admin::client::Change;
use central_api::ranked::bar::{MAX_BAR_REASON, valid_reason};

use super::orders::{Pick, Typed};
use super::own::Words;
use super::sheet::Weight;
use crate::i18n::{Lang, Phrase};
use crate::manage::central::Id;

/// For how many days an account is kept out of ranked matches.
const BARS: [(Phrase, u16); 5] = [
    (Phrase::ManageForOneDay, 1),
    (Phrase::ManageForSevenDays, 7),
    (Phrase::ManageForThirtyDays, 30),
    (Phrase::ManageForNinetyDays, 90),
    (Phrase::ManageForOneYear, 365),
];

/// Something to be done at Central.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum AtCentral {
    /// A form with a review before the final press.
    Form(Box<super::office::Form>),
    /// Every session of an account ends.
    SignOut {
        /// Whose.
        account: Id,
        /// What they are called.
        name: String,
    },
    /// It is kept out of ranked matches for a while.
    Bar {
        /// Whom.
        account: Id,
        /// What they are called.
        name: String,
    },
    /// It may play them again.
    LiftBar {
        /// Whom.
        account: Id,
        /// What they are called.
        name: String,
    },
    /// How many games a day an AI player may play.
    AiGames {
        /// Which.
        account: Id,
        /// What it is called.
        name: String,
        /// How many now; none for no bound.
        games: Option<u32>,
        /// The most it may be allowed.
        most: u32,
    },
    /// A gateway hosts no more ranked matches.
    StopHosting {
        /// Which.
        gateway: Id,
        /// What it is called.
        name: String,
        /// The matches there now.
        matches: u32,
        /// Those of them that nobody else could take over.
        alone: u32,
    },
}

impl AtCentral {
    /// A week, for a bar.
    pub(super) const fn first(&self) -> [usize; 3] {
        match self {
            Self::Bar { .. } => [1, 0, 0],
            _ => [0; 3],
        }
    }

    /// The most characters it takes; 0 where there is nothing to type.
    pub(super) const fn most(&self) -> usize {
        match self {
            Self::Form(form) => form.most(),
            Self::Bar { .. } => MAX_BAR_REASON,
            Self::AiGames { .. } => 6,
            _ => 0,
        }
    }

    pub(super) fn typed(&self, lang: Lang) -> Option<Typed> {
        let label = match self {
            Self::Form(form) => return form.typed(lang),
            Self::Bar { .. } => Phrase::ManageBanReason,
            Self::AiGames { .. } => Phrase::ManageNewValue,
            _ => return None,
        };
        Some(Typed {
            label: label.text(lang).to_owned(),
            most: self.most(),
        })
    }

    pub(super) fn picks(&self, lang: Lang, chosen: [usize; 3]) -> Vec<Pick> {
        if !matches!(self, Self::Bar { .. }) {
            return Vec::new();
        }
        vec![Pick {
            label: Phrase::ManageHowLong.text(lang).to_owned(),
            options: BARS.map(|(name, _)| name.text(lang).to_owned()).into(),
            chosen: chosen[0].min(BARS.len() - 1),
        }]
    }

    pub(super) fn words(&self, lang: Lang) -> Words {
        let say = |phrase: Phrase| phrase.text(lang).to_owned();
        let count = |count: u32| lang.grouped(u64::from(count));
        match self {
            Self::Form(form) => form.words(lang),
            Self::SignOut { name, .. } => (
                Phrase::ManageSignOutTitle.fill(lang, &[name]),
                vec![say(Phrase::ManageSignOutBody)],
                Phrase::ManageSignOutAll,
                Weight::Danger,
            ),
            Self::Bar { name, .. } => (
                Phrase::ManageBarTitle.fill(lang, &[name]),
                vec![say(Phrase::ManageBarBody)],
                Phrase::ManageBar,
                Weight::Danger,
            ),
            Self::LiftBar { name, .. } => (
                Phrase::ManageLiftBarTitle.fill(lang, &[name]),
                vec![say(Phrase::ManageLiftBarBody)],
                Phrase::ManageLiftBar,
                Weight::First,
            ),
            Self::AiGames {
                name, games, most, ..
            } => {
                let now = games.map_or_else(|| say(Phrase::ManageNoBound), count);
                (
                    Phrase::ManageAiGamesTitle.fill(lang, &[name]),
                    vec![Phrase::ManageAiGamesBody.fill(lang, &[&now, &count(*most)])],
                    Phrase::ManageSet,
                    Weight::First,
                )
            }
            Self::StopHosting {
                name,
                matches,
                alone,
                ..
            } => {
                let mut body = vec![Phrase::ManageStopHostingBody.fill(lang, &[&count(*matches)])];
                if *matches > 0 {
                    body.push(Phrase::ManageStopHostingEnds.fill(lang, &[&count(*alone)]));
                }
                (
                    Phrase::ManageStopHostingTitle.fill(lang, &[name]),
                    body,
                    Phrase::ManageStopHosting,
                    Weight::Danger,
                )
            }
        }
    }

    /// What Central is asked for. None while what was typed is nothing it takes.
    pub(super) fn change(&self, chosen: [usize; 3], text: &str) -> Option<Change> {
        Some(match self {
            Self::Form(form) => return form.change(text),
            Self::SignOut { account, .. } => Change::SignOut { account: *account },
            Self::Bar { account, .. } => {
                if !valid_reason(text) {
                    return None;
                }
                Change::BarRanked {
                    account: *account,
                    days: BARS[chosen[0].min(BARS.len() - 1)].1,
                    reason: text.to_owned(),
                }
            }
            Self::LiftBar { account, .. } => Change::LiftRankedBar { account: *account },
            Self::AiGames {
                account,
                games,
                most,
                ..
            } => {
                let to: u32 = text.parse().ok()?;
                if to > *most || *games == Some(to) {
                    return None;
                }
                Change::SetAiDailyGames {
                    account: *account,
                    games: Some(to),
                }
            }
            Self::StopHosting { gateway, .. } => Change::StopRankedHosting { gateway: *gateway },
        })
    }

    pub(super) fn done(&self, lang: Lang) -> String {
        let (phrase, name) = match self {
            Self::Form(_) => return Phrase::ManageRunDone.text(lang).to_owned(),
            Self::SignOut { name, .. } => (Phrase::ManageSignedOut, name),
            Self::Bar { name, .. } => (Phrase::ManageBarred, name),
            Self::LiftBar { name, .. } => (Phrase::ManageBarLifted, name),
            Self::AiGames { name, .. } => (Phrase::ManageAiGamesDone, name),
            Self::StopHosting { name, .. } => (Phrase::ManageStoppedHosting, name),
        };
        phrase.fill(lang, &[name])
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const ID: Id = [7; 16];

    fn games() -> AtCentral {
        AtCentral::AiGames {
            account: ID,
            name: "Quill".into(),
            games: Some(12),
            most: 10_000,
        }
    }

    fn bar() -> AtCentral {
        AtCentral::Bar {
            account: ID,
            name: "Mica#af03".into(),
        }
    }

    #[test]
    fn every_one_names_whom_it_is_about_and_is_one_central_takes() {
        let name = || "Mica#af03".to_owned();
        for order in [
            AtCentral::SignOut {
                account: ID,
                name: name(),
            },
            bar(),
            AtCentral::LiftBar {
                account: ID,
                name: name(),
            },
            games(),
            AtCentral::StopHosting {
                gateway: ID,
                name: name(),
                matches: 3,
                alone: 1,
            },
        ] {
            for lang in Lang::ALL {
                let (title, body, go, _) = order.words(lang);
                assert!(
                    title.contains("Mica#af03") || title.contains("Quill"),
                    "{title}"
                );
                assert!(!body.is_empty() && !go.text(lang).is_empty());
                assert!(!order.done(lang).is_empty());
                assert_eq!(order.typed(lang).is_some(), order.most() > 0);
            }
            let change = order.change(order.first(), "30").expect("a change");
            assert!(change.valid(), "{change:?}");
        }
    }

    #[test]
    fn a_bar_needs_a_reason_and_lasts_as_long_as_was_chosen() {
        for text in ["", "a\nb", &"x".repeat(MAX_BAR_REASON + 1)] {
            assert_eq!(bar().change([1, 0, 0], text), None);
        }
        for (at, (_, chosen)) in BARS.iter().enumerate() {
            assert!(matches!(
                bar().change([at, 0, 0], "Left four matches."),
                Some(Change::BarRanked { days, .. }) if days == *chosen
            ));
        }
    }

    #[test]
    fn the_games_a_day_are_a_number_it_does_not_have_yet() {
        for text in ["", "many", "-1", "12", "10001"] {
            assert_eq!(games().change([0; 3], text), None, "{text}");
        }
        for (text, to) in [("0", 0), ("10000", 10_000)] {
            assert!(matches!(
                games().change([0; 3], text),
                Some(Change::SetAiDailyGames { games: Some(games), .. }) if games == to
            ));
        }
    }

    #[test]
    fn a_gateway_without_matches_ends_none() {
        let words = |matches, alone| {
            AtCentral::StopHosting {
                gateway: ID,
                name: "Kitchen".into(),
                matches,
                alone,
            }
            .words(Lang::En)
            .1
        };
        assert_eq!(words(0, 0).len(), 1);
        assert!(words(3, 1)[1].contains('1'));
    }
}
