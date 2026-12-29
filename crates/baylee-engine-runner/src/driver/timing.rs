use crate::{
    Clock, Deadline, EngineRunner, Envelope, HOLD_SECS, LoopDetection, Pending, PlayerId, SeatKind,
    Session, SessionRegistry,
};
use baylee_core::preset::{IDLE_GUARD_SECS, RETURN_SECS};

/// The players of a ranked duel whose server restarted, until each has been
/// back once. They have [`RETURN_SECS`] from then, whoever else is there
/// already; after that, and for one who was back and went, the table's own
/// window holds.
#[derive(Clone, Debug)]
pub(crate) struct Returning {
    /// Until when, in Unix milliseconds.
    until: u64,
    /// Who has not been back.
    seats: Vec<u8>,
    /// Whether whoever came first was told of the others.
    told: bool,
}

impl Returning {
    /// `seats`, from `now` on.
    pub(crate) fn from(now: u64, seats: impl IntoIterator<Item = PlayerId>) -> Self {
        Self {
            until: now.saturating_add(u64::from(RETURN_SECS) * 1_000),
            seats: seats.into_iter().map(PlayerId::get).collect(),
            told: false,
        }
    }
}

impl<D: LoopDetection, R: SessionRegistry, T: crate::recording::Transport> EngineRunner<D, R, T> {
    /// What is on the clock: one clock per seat being asked, if any.
    ///
    /// A seat being asked is on exactly one of the two: the decision clock (or
    /// the idle guard, [`Deadline::Idle`]) if it can see the question, the
    /// reconnect window if its socket is gone. A
    /// player who walked away is not on a clock they cannot see — but the
    /// table is not left waiting on them forever either, which is the half
    /// that was missing.
    ///
    /// Nothing is on either clock when nobody is being asked, when the table
    /// set that limit to zero, or when the awaited seat is an AI chair — it
    /// never had a socket to lose, so its absence means nothing. Nor before
    /// the curtain is up (#256): every clock starts when the table opens, so
    /// no seat spends its decision time or its reconnect window on another
    /// seat's loading. During the
    /// opening mulligans several seats are asked at once, each on its own
    /// clock, and one seat's answer leaves every other seat's clock exactly
    /// as it was.
    #[must_use]
    pub fn clocks(&self) -> Vec<Clock> {
        if self.held {
            return Vec::new();
        }
        let Some(session) = self.session.as_ref() else {
            return Vec::new();
        };
        if session.needs_pump() {
            return Vec::new();
        }
        let mut clocks: Vec<Clock> = session
            .awaited()
            .iter()
            .filter_map(|seat| self.clock_for(session, seat))
            .collect();
        clocks.extend(self.hold_clock(session));
        clocks
    }

    /// Whether a player other than `seat` is at the table: a chair still
    /// playing over an open socket. An eliminated viewer cannot keep the
    /// reconnect clock running. What decides between waiting
    /// for a lost seat (someone is here to wait) and pausing the game
    /// (nobody is).
    pub(crate) fn another_player_here(
        &self,
        session: &Session<D, R>,
        seat: Option<PlayerId>,
    ) -> bool {
        self.attached.iter().any(|&other| {
            let other = PlayerId::new(other);
            Some(other) != seat
                && session
                    .seat_kind(other)
                    .is_some_and(SeatKind::answers_over_socket)
                && !session.has_left(other)
        })
    }

    /// A player's chair still in the game whose socket is gone.
    pub(crate) fn absent_players(&self, session: &Session<D, R>) -> Vec<PlayerId> {
        (0..session.seat_count())
            .filter_map(|seat| u8::try_from(seat).ok())
            .map(PlayerId::new)
            .filter(|&seat| !self.attached.contains(&seat.get()))
            .filter(|&seat| {
                matches!(
                    session.seat_kind(seat),
                    Some(SeatKind::Human | SeatKind::StandIn(_))
                )
            })
            .filter(|&seat| !session.has_left(seat))
            .collect()
    }

    /// The table's hold, while nobody is at it ([`Deadline::Hold`]).
    pub(crate) fn hold_clock(&self, session: &Session<D, R>) -> Option<Clock> {
        if self.curtain.is_some() || self.ended || self.another_player_here(session, None) {
            return None;
        }
        if matches!(session.pending(), Pending::GameOver(_)) {
            return None;
        }
        let away = self.absent_players(session);
        let seat = *away.first()?;
        Some(Clock {
            seat,
            what: Deadline::Hold,
            seq: 0,
            secs: if self.ranked_duel {
                // Whoever has the longest to come back keeps the table.
                away.iter()
                    .map(|&seat| {
                        self.returns_within(seat)
                            .unwrap_or_else(|| session.reconnect_window_secs())
                    })
                    .max()?
            } else {
                HOLD_SECS
            },
        })
    }

    /// What is left of [`RETURN_SECS`] for `seat`, in whole seconds rounded
    /// up and at least one, as [`Self::stand_in_secs`] counts; `None` for a
    /// seat that was here since the restart, and where there was none.
    pub(crate) fn returns_within(&self, seat: PlayerId) -> Option<u32> {
        let returning = self.returning.as_ref()?;
        returning.seats.contains(&seat.get()).then(|| {
            let left = returning.until.saturating_sub(self.now).div_ceil(1_000);
            u32::try_from(left).unwrap_or(RETURN_SECS).max(1)
        })
    }

    /// `seat` is back after its table's server restarted. Says who else is
    /// waited for, and how long, the first time: nobody saw them go.
    pub(crate) fn returned(&mut self, seat: PlayerId) {
        let Some(returning) = &mut self.returning else {
            return;
        };
        returning.seats.retain(|other| *other != seat.get());
        if returning.seats.is_empty() {
            self.returning = None;
            return;
        }
        if std::mem::replace(&mut returning.told, true) {
            return;
        }
        for other in returning.seats.clone() {
            let left = self.returns_within(PlayerId::new(other));
            let Some(session) = self.session.as_mut() else {
                return;
            };
            if session.connection_lost(PlayerId::new(other), left) && !self.lost.contains(&other) {
                self.lost.push(other);
            }
        }
    }

    /// `seat`'s clock, if it is on one.
    pub(crate) fn clock_for(&self, session: &Session<D, R>, seat: PlayerId) -> Option<Clock> {
        if self.curtain.is_some() {
            return None;
        }
        // Zero is a limit the table does not have. A ranked clock with
        // nothing left is armed all the same, and falls due at once.
        let (what, secs) = if self.attached.contains(&seat.get()) {
            match Self::deciding_on(session, seat) {
                (_, 0) => return None,
                (what, whole) => (what, self.deciding_secs(session, seat, whole)),
            }
        } else if session
            .seat_kind(seat)
            .is_some_and(SeatKind::answers_over_socket)
            // Nobody else at the table: nobody is waiting, so the game is
            // paused rather than handed to the house (owner, 10.10.2026).
            && self.another_player_here(session, Some(seat))
        {
            (Deadline::StandIn, self.stand_in_secs(session, seat)?)
        } else {
            return None;
        };
        Some(Clock {
            seat,
            what,
            seq: session.asked_at(seat)?,
            secs,
        })
    }

    /// The clock `seat` is on while it is here, and the seconds a whole
    /// question has on it; zero where the table sets no limit.
    pub(crate) fn deciding_on(session: &Session<D, R>, seat: PlayerId) -> (Deadline, u32) {
        if session.idle_guarded(seat) {
            (Deadline::Idle, IDLE_GUARD_SECS)
        } else {
            (Deadline::Decide, session.decision_timeout_secs())
        }
    }

    /// What is left of `seat`'s reconnect window, in whole seconds rounded
    /// up: counted from the **loss** ([`Session::reconnect_deadline_ms`]),
    /// not from the question the seat is asked next, so a player lost
    /// between questions is waited for the window once and every view's
    /// countdown ([`baylee_view::PlayerView::lost`]) names the same moment.
    /// At least one second: a window already past fires on the next turn of
    /// the loop. A seat with no recorded loss (lost before the curtain, or
    /// while the game was paused) gets the whole window from its question.
    /// At a ranked duel never more than that question has left of it
    /// ([`Self::away_secs`]). `None` where the table waits for good.
    pub(crate) fn stand_in_secs(&self, session: &Session<D, R>, seat: PlayerId) -> Option<u32> {
        if let Some(left) = self.returns_within(seat) {
            return Some(left);
        }
        let window = session.reconnect_window_secs();
        if window == 0 {
            return None;
        }
        let from_loss = session.reconnect_deadline_ms(seat).map_or(window, |until| {
            let left = until.saturating_sub(self.now).div_ceil(1_000);
            u32::try_from(left).unwrap_or(window).clamp(1, window)
        });
        Some(from_loss.min(self.away_secs(session, seat)))
    }

    /// The clock ran out. Acts for the seat, and only for that seat and the
    /// question it was armed for — the seat may have answered between the
    /// timer firing and this being called, and one seat's expired clock must
    /// never take another seat's decision, nor this seat's next one.
    pub fn timeout(&mut self, clock: Clock) -> Vec<Envelope> {
        if self.held || self.curtain.is_some() {
            return Vec::new();
        }
        if clock.what == Deadline::Hold {
            return self.hold_expired();
        }
        // The last other player may have left or been eliminated between
        // arming this clock and its delivery, even on the same question.
        if clock.what == Deadline::StandIn && !self.another_player_here_now(clock.seat) {
            return Vec::new();
        }
        if self.ranked_duel {
            // A detach/reattach can race a queued timer for the same question.
            let current = self
                .session
                .as_ref()
                .and_then(|s| self.clock_for(s, clock.seat));
            if current.is_none_or(|active| active.what != clock.what || active.seq != clock.seq) {
                return Vec::new();
            }
            // The idle guard always concedes: a seat that left a question
            // for thirty minutes walked away, whatever the question was.
            let explicit = clock.what == Deadline::Decide
                && self
                    .session
                    .as_ref()
                    .is_some_and(|session| session.explicit_timeout_for(clock.seat).is_some());
            if !explicit {
                return self.forfeit_ranked(clock.seat);
            }
        }
        let budget = self.pump_budget;
        let Some(session) = self.session.as_mut() else {
            return Vec::new();
        };
        if session.asked_at(clock.seat) != Some(clock.seq) {
            return Vec::new();
        }
        match clock.what {
            // One answer, because the seat is there and simply took too long
            // over this question. The idle guard is a ranked duel's and has
            // conceded above; it is named here only to keep the match whole.
            // Through the session's clock door rather than `apply`, so the
            // views sent on the way out say the clock answered this one.
            Deadline::Decide | Deadline::Idle => {
                match session.answer_by_clock_slice(clock.seat, clock.seq, budget) {
                    None => Vec::new(),
                    Some(Ok(routed)) => {
                        let mut out = self.route(&routed);
                        out.extend(self.ending());
                        out
                    }
                    Some(Err(reason)) => self.refused(clock.seat, &reason),
                }
            }
            // A change of who answers, because the seat is not there at all.
            // The same race as above, in the other direction: the socket may
            // have come back between the timer firing and this being called,
            // and a player at the table must not have their chair taken.
            Deadline::Hold => Vec::new(),
            Deadline::StandIn => {
                if self.attached.contains(&clock.seat.get()) {
                    return Vec::new();
                }
                if !session.stand_in(clock.seat) {
                    return Vec::new();
                }
                let routed = session.pump_slice(budget);
                let mut out = self.route(&routed);
                out.extend(self.ending());
                out
            }
        }
    }

    /// Hands the session the decision clock's remainder, so the views it is
    /// about to build can carry it.
    ///
    /// This is where the four cases that have no clock are decided, and it is
    /// here rather than in the session because three of the four are things
    /// only this side knows. [`EngineRunner::clock`] already answers all of
    /// them — nobody being asked, a zero allowance, an AI chair — and the
    /// fourth is the one this function adds: a [`Deadline::StandIn`] is not a
    /// decision clock. The seat it belongs to has no socket and is being
    /// waited *for* rather than deciding, and a countdown drawn against it on
    /// everyone else's screen would name the wrong thing happening. A
    /// [`Deadline::Idle`] is not told either: that seat is meant to think
    /// without a countdown, so no view, its own or the AI's, carries one.
    ///
    /// With nothing read for exactly this clock, the seat gets what the clock
    /// is armed with, which is what a question nobody has spent time on is
    /// worth. A reading of the reconnect window is not one: a seat that has
    /// just come back is shown the clock it is armed now, whole, or at a
    /// ranked duel what is left of its question
    /// ([`EngineRunner::allowance_back`]).
    pub(crate) fn absorb_clock(&mut self) {
        let Some(session) = self.session.as_ref() else {
            return;
        };
        let resolved: Vec<(PlayerId, u64, Option<u32>)> = session
            .awaited()
            .iter()
            .filter_map(|seat| {
                let asked_at = session.asked_at(seat)?;
                let remaining = self
                    .clock_for(session, seat)
                    .filter(|clock| clock.what == Deadline::Decide)
                    .map(|clock| {
                        self.readings
                            .iter()
                            .find(|(armed, _)| *armed == clock)
                            .map_or_else(|| clock.secs.saturating_mul(1_000), |(_, ms)| *ms)
                    });
                Some((seat, asked_at, remaining))
            })
            .collect();
        if let Some(session) = self.session.as_mut() {
            for (seat, asked_at, remaining) in resolved {
                session.set_decision_remaining(seat, asked_at, remaining);
            }
        }
    }
}
