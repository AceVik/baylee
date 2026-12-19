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

/// Both chairs in seat order, and the format Central holds the match in.
pub type TableDecks = (Format, [TableDeck; 2]);

/// Whether this session's Central has answered a request for table decks.
#[derive(Debug, Default)]
pub(in crate::account) struct TakesPart(AtomicBool);

fn read(
    takes_part: &TakesPart,
    match_id: Id,
    title: Option<String>,
    mut ask: impl FnMut(SeatRequest) -> Result<SeatResponse, Error>,
) -> Result<TableDecks, Error> {
    let mut decks = |title| match ask(SeatRequest::TableDecks { match_id, title })? {
        SeatResponse::TableDecks {
            match_id: answered,
            format,
            decks,
        } if answered == match_id => Ok((format, decks)),
        _ => Err(Error::Rejected),
    };
    let answer = if title.is_none() || takes_part.0.load(Ordering::Acquire) {
        decks(title)
    } else {
        decks(None).and_then(|_| {
            takes_part.0.store(true, Ordering::Release);
            decks(title)
        })
    };
    match &answer {
        Ok(_) => takes_part.0.store(true, Ordering::Release),
        // Switched off, or the match is over: the next title waits for an
        // answer again.
        Err(Error::Rejected) => takes_part.0.store(false, Ordering::Release),
        Err(_) => {}
    }
    answer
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
        sent: Vec<Option<String>>,
    }

    impl Central {
        fn ask(&mut self, request: SeatRequest) -> Result<SeatResponse, Error> {
            let SeatRequest::TableDecks { match_id, title } = request else {
                panic!("another request");
            };
            self.sent.push(title.clone());
            if !self.answers {
                return Err(Error::Rejected);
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
            sent: Vec::new(),
        };
        for _ in 0..3 {
            let refused = central.read(&known, Some("Fjord")).unwrap_err();
            assert_eq!(refused, Error::Rejected);
        }
        assert_eq!(central.sent, [None, None, None]);
        // Switched on meanwhile: the question without a title finds out.
        central.answers = true;
        let (_, decks) = central.read(&known, Some("Fjord")).unwrap();
        assert_eq!(decks[0].title.as_deref(), Some("Fjord"));
        assert_eq!(central.sent[3..], [None, Some("Fjord".into())]);
    }

    #[test]
    fn the_answer_is_remembered_until_central_refuses_again() {
        let known = TakesPart::default();
        let mut central = Central {
            answers: true,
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
        assert_eq!(central.sent, [None]);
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
