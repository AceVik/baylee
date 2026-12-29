//! How Baylee's own page takes its seat in a Tower game. An installed client's
//! account asks the Tower itself between the gateway's answers; a page has the
//! Tower's socket and nothing else of it, so both questions about the place go
//! over that, and the account does the gateway's part between them.
use super::{Finished, central};
use baylee_account::{Admission, Error, TowerPlay, TowerSeat};
use baylee_client_core::echoes::api::{Host, Location, Request};
use std::sync::{Arc, Mutex};
use uuid::Uuid;

type Given = Arc<Mutex<Option<Result<(Admission, TowerSeat), Error>>>>;

pub(super) struct Seating {
    /// What the page did before this: its answer stands, whatever comes of the
    /// seat.
    pub(super) done: Finished,
    run: Uuid,
    step: Step,
}

enum Step {
    /// The Tower is asked where the game is.
    Where,
    /// The gateway it named is asked for the seat.
    Gateway(Host, Given),
    /// The Tower is asked again: the game may have gone elsewhere meanwhile.
    Confirm(Host, Admission, TowerSeat),
}

impl Seating {
    pub(super) const fn new(done: Finished, run: Uuid) -> Self {
        let step = Step::Where;
        Self { done, run, step }
    }

    /// What the Tower is to be asked now.
    pub(super) const fn question(&self) -> Option<Request> {
        match self.step {
            Step::Gateway(..) => None,
            Step::Where | Step::Confirm(..) => Some(Request::Locate { run: self.run }),
        }
    }

    /// Takes the Tower's answer: `true` once the seat is had.
    pub(super) fn heard(
        &mut self,
        location: &Location,
        handle: Option<&central::Handle>,
    ) -> Result<bool, Error> {
        match std::mem::replace(&mut self.step, Step::Where) {
            Step::Where => {
                let host = location.host.clone().ok_or(Error::Conflict)?;
                let given = Given::default();
                let (slot, origin, run) = (Arc::clone(&given), host.origin.clone(), self.run);
                let asked = handle.is_some_and(|handle| {
                    handle.submit(async move |account| {
                        let seat = account.tower_seat(origin, run).await;
                        if let Ok(mut slot) = slot.lock() {
                            *slot = Some(seat);
                        }
                    })
                });
                if !asked {
                    return Err(Error::Busy);
                }
                self.step = Step::Gateway(host, given);
                Ok(false)
            }
            Step::Gateway(..) => Err(Error::Rejected),
            Step::Confirm(selected, admission, seat) => {
                let seat = TowerPlay::confirmed(self.run, &selected, admission, seat, location)?;
                self.done.seat = Some(seat);
                Ok(true)
            }
        }
    }

    /// Looks whether the gateway has answered: `true` when the Tower is to be
    /// asked again.
    pub(super) fn given(&mut self) -> Result<bool, Error> {
        let Step::Gateway(host, given) = &self.step else {
            return Ok(false);
        };
        let Some(answer) = given.lock().ok().and_then(|mut slot| slot.take()) else {
            return Ok(false);
        };
        let host = host.clone();
        let (admission, seat) = answer?;
        self.step = Step::Confirm(host, admission, seat);
        Ok(true)
    }
}
