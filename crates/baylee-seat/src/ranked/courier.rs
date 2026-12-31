//! What a language model's seat says to Central while its match runs
//! (baylee-central `central:docs/play/ai-setup.md` §13 and §"14. Faults an
//! AI noticed"): that another model or the house finishes the match, and
//! the faults of the program the model noticed. Nothing here is ever waited
//! for in the game's way: a message is queued, and a task of its own sends
//! it, again and again while Central does not answer.

use super::Player;
use baylee_account::Error;
use baylee_account::ranked::Id;
use baylee_account::ranked::ai::{Request, fault::Fault, fault::PER_MATCH, league::Path};
use std::sync::atomic::{AtomicU32, Ordering};
use std::sync::{Arc, Mutex, PoisonError};
use std::time::Duration;
use tokio::sync::mpsc;
use tokio::task::JoinHandle;

/// The first wait after Central did not answer, and the longest.
const AGAIN: Duration = Duration::from_secs(2);
const AGAIN_AT_MOST: Duration = Duration::from_mins(1);

/// One match's messages to Central.
#[derive(Clone)]
pub struct Courier(Arc<Held>);

struct Held {
    match_id: Id,
    queue: Mutex<Option<mpsc::UnboundedSender<Request>>>,
    waiting: Arc<AtomicU32>,
    faults: AtomicU32,
    task: Mutex<Option<JoinHandle<()>>>,
}

impl std::fmt::Debug for Courier {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("Courier").finish_non_exhaustive()
    }
}

/// What sends one message: Central's answer, or a stand-in in tests.
type Send = Arc<dyn Fn(Request) -> Sending + std::marker::Send + Sync>;
type Sending = std::pin::Pin<Box<dyn Future<Output = Result<(), Error>> + std::marker::Send>>;

impl Courier {
    /// The messages of `player`'s match `match_id`.
    #[must_use]
    pub fn new(player: &Player, match_id: Id) -> Self {
        let player = player.clone();
        Self::through(
            match_id,
            Arc::new(move |request| {
                let player = player.clone();
                Box::pin(async move { player.call(|a| a.ai(request)).await.map(drop) })
            }),
        )
    }

    pub(crate) fn through(match_id: Id, send: Send) -> Self {
        let (queue, mut messages) = mpsc::unbounded_channel::<Request>();
        let waiting = Arc::new(AtomicU32::new(0));
        let left = Arc::clone(&waiting);
        // Ends once the queue is closed and empty; a match's end closes it.
        let task = tokio::spawn(async move {
            while let Some(message) = messages.recv().await {
                deliver(&send, message).await;
                left.fetch_sub(1, Ordering::AcqRel);
            }
        });
        Self(Arc::new(Held {
            match_id,
            queue: Mutex::new(Some(queue)),
            waiting,
            faults: AtomicU32::new(0),
            task: Mutex::new(Some(task)),
        }))
    }

    /// The match.
    #[must_use]
    pub fn match_id(&self) -> Id {
        self.0.match_id
    }

    fn post(&self, message: Request) {
        let queue = self.0.queue.lock().unwrap_or_else(PoisonError::into_inner);
        if let Some(queue) = &*queue {
            self.0.waiting.fetch_add(1, Ordering::AcqRel);
            if queue.send(message).is_err() {
                self.0.waiting.fetch_sub(1, Ordering::AcqRel);
            }
        }
    }

    /// The model noticed `fault`; one that says nothing Central would keep,
    /// or one past [`PER_MATCH`], goes nowhere. Whether it goes.
    pub fn fault(&self, fault: Fault) -> bool {
        if !fault.valid() || self.0.faults.fetch_add(1, Ordering::AcqRel) >= PER_MATCH {
            return false;
        }
        self.post(Request::Fault {
            fault: Box::new(fault),
        });
        true
    }

    /// Another model finishes the match, from `turn` on.
    pub fn substituted(&self, turn: u32, model: &str, path: Path) {
        self.post(Request::Substituted {
            match_id: self.0.match_id,
            turn,
            model: model.to_owned(),
            path,
        });
    }

    /// The house of `profile` (`house:expert`) finishes the match.
    pub fn house_took(&self, profile: &str) {
        self.post(Request::HouseTook {
            match_id: self.0.match_id,
            profile: profile.to_owned(),
        });
    }

    /// The match is over: nothing more is said. Waits at most `patience` for
    /// what is queued and says how much still waits then; the task goes on
    /// with it as long as the runner runs.
    pub async fn close(&self, patience: Duration) -> u32 {
        self.0
            .queue
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .take();
        let task = self
            .0
            .task
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .take();
        if let Some(task) = task {
            let _ = tokio::time::timeout(patience, task).await;
        }
        self.0.waiting.load(Ordering::Acquire)
    }
}

/// Sends `message` until Central took it or refused it for good.
async fn deliver(send: &Send, message: Request) {
    let mut wait = AGAIN;
    loop {
        match send(message.clone()).await {
            Ok(()) => return,
            Err(why @ (Error::Unavailable | Error::Busy)) => {
                tracing::info!(error = %why, "a match's message to Central waits");
                tokio::time::sleep(wait).await;
                wait = (wait * 2).min(AGAIN_AT_MOST);
            }
            Err(why) => {
                tracing::warn!(error = %why, "Central did not take a match's message");
                return;
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use baylee_account::ranked::ai::fault::Kind;

    fn fault() -> Fault {
        Fault {
            match_id: [1; 16],
            turn: 3,
            kind: Kind::Rules,
            question: "Priority".into(),
            cards: vec!["Shock".into()],
            expected: "2 damage".into(),
            rule: "120.3".into(),
            happened: "none".into(),
            untested: false,
            model: "m".into(),
            version: "v".into(),
        }
    }

    /// Central is away twice: the message waits and arrives once, and the
    /// one behind it after it.
    #[tokio::test(start_paused = true)]
    async fn a_message_waits_for_central_and_keeps_its_turn() {
        let seen: Arc<Mutex<Vec<Request>>> = Arc::default();
        let (away, taken) = (Arc::new(AtomicU32::new(2)), Arc::clone(&seen));
        let courier = Courier::through(
            [1; 16],
            Arc::new(move |request| {
                let answer = if away
                    .try_update(Ordering::AcqRel, Ordering::Acquire, |n| n.checked_sub(1))
                    .is_ok()
                {
                    Err(Error::Unavailable)
                } else {
                    taken.lock().unwrap().push(request);
                    Ok(())
                };
                Box::pin(std::future::ready(answer))
            }),
        );
        assert!(courier.fault(fault()));
        courier.house_took("house:expert");
        assert_eq!(courier.close(Duration::from_mins(1)).await, 0);
        let seen = seen.lock().unwrap();
        assert!(matches!(
            seen.as_slice(),
            [Request::Fault { .. }, Request::HouseTook { .. }]
        ));
    }

    /// A refusal is final, one beyond the match's share is not even sent,
    /// and an unsent rest is counted.
    #[tokio::test(start_paused = true)]
    async fn a_match_has_its_share_of_reports() {
        let courier = Courier::through(
            [1; 16],
            Arc::new(|_| Box::pin(std::future::ready(Err(Error::Rejected)))),
        );
        assert!(!courier.fault(Fault {
            happened: " ".into(),
            ..fault()
        }));
        for _ in 0..PER_MATCH {
            assert!(courier.fault(fault()));
        }
        assert!(!courier.fault(fault()));
        assert_eq!(courier.close(Duration::from_mins(1)).await, 0);
        let away = Courier::through(
            [1; 16],
            Arc::new(|_| Box::pin(std::future::ready(Err(Error::Unavailable)))),
        );
        away.fault(fault());
        assert_eq!(away.close(Duration::from_secs(5)).await, 1);
    }
}
