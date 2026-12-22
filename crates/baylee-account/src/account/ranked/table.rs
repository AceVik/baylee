//! What both chairs of a ranked match play, and this chair's deck title.
//!
//! Central can have this switched off, and answers then as one that never
//! learnt the request. A title is the player's own text, so it is not sent
//! to find out: the same question is asked without one first, and the title
//! follows only once Central has answered it in this session.
use super::{Account, Error};
use crate::ranked::{
    Format, Id,
    replica::{SeatRequest, SeatResponse, TableDeck},
};
use std::sync::atomic::{AtomicBool, Ordering};

/// What Central showed of a match's two decks.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TableDecks {
    /// The format Central holds the match in.
    pub format: Format,
    /// Both chairs in seat order. The other chair's details are missing
    /// until the game has started.
    pub decks: [TableDeck; 2],
    /// Central has taken this chair's title, or refused it for this match:
    /// it is not sent again.
    pub title_settled: bool,
}

/// Whether this session's Central has answered a request for table decks.
#[derive(Debug, Default)]
pub(in crate::account) struct TakesPart(AtomicBool, AtomicBool);

/// A failure that says nothing about the question.
const fn passing(error: Error) -> bool {
    matches!(error, Error::Busy | Error::Unavailable)
}

fn read(
    takes_part: &TakesPart,
    match_id: Id,
    title: Option<String>,
    mut ask: impl FnMut(SeatRequest) -> Result<SeatResponse, Error>,
) -> Result<TableDecks, Error> {
    let mut decks = |title: Option<String>, title_settled| {
        let request = |placement_credit| SeatRequest::TableDecks {
            match_id,
            title: title.clone(),
            placement_credit,
        };
        let modern = !takes_part.1.load(Ordering::Acquire);
        let response = match ask(request(modern)) {
            // Probe older Central only without a title. Cache a successful
            // legacy read for this session, never retry a write.
            Err(Error::Rejected) if modern && title.is_none() => {
                let legacy = ask(request(false))?;
                takes_part.1.store(true, Ordering::Release);
                legacy
            }
            other => other?,
        };
        match response {
            SeatResponse::TableDecks {
                match_id: answered,
                format,
                decks,
            } if answered == match_id => Ok(TableDecks {
                format,
                decks,
                title_settled,
            }),
            _ => Err(Error::Rejected),
        }
    };
    let mut refused = false;
    if title.is_some() && takes_part.0.load(Ordering::Acquire) {
        match decks(title.clone(), true) {
            Err(error) if !passing(error) => refused = true,
            answer => return answer,
        }
    }
    let untitled = match decks(None, refused) {
        Ok(untitled) => untitled,
        Err(error) => {
            // Switched off, or the match is over: the next title waits for
            // an answer again.
            if !passing(error) {
                takes_part.0.store(false, Ordering::Release);
            }
            return Err(error);
        }
    };
    takes_part.0.store(true, Ordering::Release);
    if title.is_none() || refused {
        return Ok(untitled);
    }
    // Reading is open to more accounts than publishing (one whose terms are
    // out of date reads), so a refused title leaves what was read standing.
    decks(title, true).or_else(|error| {
        Ok(TableDecks {
            title_settled: !passing(error),
            ..untitled
        })
    })
}

impl Account {
    /// Both chairs' deck titles and records in this account's live match,
    /// publishing `title` for its own chair. A Central without this feature
    /// refuses the question and never receives the title.
    ///
    /// # Errors
    /// A refusal, which says nothing the player needs to know, or Central
    /// unreachable.
    pub fn ranked_table_decks(
        &self,
        match_id: Id,
        title: Option<String>,
    ) -> Result<TableDecks, Error> {
        read(&self.table_decks, match_id, title, |request| {
            self.replica(request)
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const MATCH: Id = [7; 16];

    /// Central as one switch, and every title it was sent.
    struct Central {
        answers: bool,
        /// What it says to a title, where not "taken".
        title: Option<Error>,
        sent: Vec<Option<String>>,
    }

    impl Central {
        fn ask(&mut self, request: SeatRequest) -> Result<SeatResponse, Error> {
            let SeatRequest::TableDecks {
                match_id, title, ..
            } = request
            else {
                panic!("another request");
            };
            self.sent.push(title.clone());
            if !self.answers {
                return Err(Error::Rejected);
            }
            if let Some(refusal) = self.title.filter(|_| title.is_some()) {
                return Err(refusal);
            }
            let mine = TableDeck {
                title,
                standing: None,
            };
            Ok(SeatResponse::TableDecks {
                match_id,
                format: Format::Standard,
                decks: [mine, TableDeck::default()],
            })
        }

        fn read(&mut self, known: &TakesPart, title: Option<&str>) -> Result<TableDecks, Error> {
            read(known, MATCH, title.map(str::to_owned), |r| self.ask(r))
        }
    }

    #[test]
    fn a_central_that_does_not_answer_never_receives_the_title() {
        let known = TakesPart::default();
        let mut central = Central {
            answers: false,
            title: None,
            sent: Vec::new(),
        };
        for _ in 0..3 {
            let refused = central.read(&known, Some("Fjord")).unwrap_err();
            assert_eq!(refused, Error::Rejected);
        }
        assert_eq!(central.sent, vec![None; 6]);
        // Switched on meanwhile: the question without a title finds out.
        central.answers = true;
        let shown = central.read(&known, Some("Fjord")).unwrap();
        assert!(shown.title_settled);
        assert_eq!(shown.decks[0].title.as_deref(), Some("Fjord"));
        assert_eq!(central.sent[6..], [None, Some("Fjord".into())]);
    }

    #[test]
    fn the_answer_is_remembered_until_central_refuses_again() {
        let known = TakesPart::default();
        let mut central = Central {
            answers: true,
            title: None,
            sent: Vec::new(),
        };
        central.read(&known, Some("Fjord")).unwrap();
        central.read(&known, Some("Ridge")).unwrap();
        central.read(&known, None).unwrap();
        let sent = ["", "Fjord", "Ridge", ""].map(|t| (!t.is_empty()).then(|| t.to_owned()));
        assert_eq!(central.sent, sent);
        central.answers = false;
        assert!(central.read(&known, Some("Fjord")).is_err());
        central.sent.clear();
        assert!(central.read(&known, Some("Fjord")).is_err());
        assert_eq!(central.sent, [None, None]);
    }

    #[test]
    fn old_servers_receive_a_title_only_after_an_untitled_legacy_read() {
        let known = TakesPart::default();
        let mut central = Central {
            answers: true,
            title: None,
            sent: vec![],
        };
        let mut probes = 0;
        for _ in 0..2 {
            read(&known, MATCH, Some("Fjord".into()), |request| {
                if let SeatRequest::TableDecks {
                    placement_credit: true,
                    ref title,
                    ..
                } = request
                {
                    assert!(title.is_none());
                    probes += 1;
                    return Err(Error::Rejected);
                }
                central.ask(request)
            })
            .unwrap();
        }
        assert_eq!(probes, 1);
        assert_eq!(
            central.sent,
            [None, Some("Fjord".into()), Some("Fjord".into())]
        );
    }

    /// Outdated terms close publishing and leave reading open.
    #[test]
    fn a_refused_title_is_not_sent_again_and_hides_nothing_that_was_read() {
        let known = TakesPart::default();
        let mut central = Central {
            answers: true,
            title: Some(Error::TermsRequired),
            sent: Vec::new(),
        };
        // The first match finds out, the second knows Central answers.
        for sent in [vec![None, Some("Fjord")], vec![Some("Fjord"), None]] {
            central.sent.clear();
            let shown = central.read(&known, Some("Fjord")).unwrap();
            assert!(shown.title_settled);
            assert_eq!(shown.decks, [TableDeck::default(), TableDeck::default()]);
            let sent: Vec<_> = sent.into_iter().map(|t| t.map(str::to_owned)).collect();
            assert_eq!(central.sent, sent);
        }
        // Only a passing failure leaves the title to be sent later.
        let known = TakesPart::default();
        central.title = Some(Error::Busy);
        assert!(!central.read(&known, Some("Fjord")).unwrap().title_settled);
        assert_eq!(central.read(&known, Some("Fjord")), Err(Error::Busy));
        central.title = None;
        assert!(central.read(&known, Some("Fjord")).unwrap().title_settled);
    }

    #[test]
    fn an_unreachable_central_is_not_an_answer() {
        let known = TakesPart::default();
        let mut sent = Vec::new();
        let result = read(&known, MATCH, Some("Fjord".into()), |request| {
            sent.push(request);
            Err(Error::Unavailable)
        });
        assert_eq!(result.unwrap_err(), Error::Unavailable);
        assert!(!known.0.load(Ordering::Acquire));
        assert!(matches!(
            sent[..],
            [SeatRequest::TableDecks { title: None, .. }]
        ));
    }
}
