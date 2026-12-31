//! Local rules execution for the renderer, paired local players and the house.
use baylee_core::{ids::PlayerId, preset::GamePreset};
use baylee_engine::{
    choice::PlayerAction,
    engine::{DetectLoops, LoopDetection},
};
use baylee_gamehost::Session;
use baylee_local_link::{
    HostMessage, ResumePoint,
    envelopes::{SeatViews, host_message, push_host_message},
};
use baylee_protocol::v1::Envelope;
use std::collections::BTreeMap;
mod boxed;
mod external;
pub use boxed::{Game, open, reopen};

/// A duel hosted inside this process.
///
/// Used for solo play against the house AI, for the open world's embedded
/// duels, and for tests — a headless test can play a whole game through the
/// same code path a networked client uses, because the messages are identical.
pub struct LocalGame<D: LoopDetection = DetectLoops> {
    session: Session<D>,
    seat: PlayerId,
    /// The opening payload, still encoded — see [`LocalGame::absorb`].
    statics: Option<Envelope>,
    pending_out: Vec<HostMessage>,
    /// What this seat's frames left it.
    views: SeatViews,
    external: BTreeMap<PlayerId, external::Chair>,
    /// The game's record so far: the same JSON Lines a hosted game's engine
    /// writes (#315), taken from the session after every step.
    record: Vec<u8>,
    /// The local seat's decklist, for the creature-type chooser's quick list.
    deck: Vec<baylee_core::ids::CardIndex>,
    /// The record's file name, and what each seat is called: what a restart
    /// needs to rebuild this game ([`LocalGame::resume_point`]).
    record_name: String,
    names: Vec<String>,
    /// Maximum house AI steps answered in one `poll` or `submit` slice before
    /// yielding intermediate `HostMessage::View` updates to the UI.
    pump_budget: usize,
}

/// What the house may spend on trying its options in copies of the game before
/// it answers, at every table of this program and within each level's own bound
/// (`docs/house-ai.md` §"Foresight at a host"): no search past `expert`'s bound,
/// one search at a time, given up after `LOCAL_WALL` of wall time for the level's
/// own answer, and one searched answer per slice so the table moves while the
/// house thinks.
#[must_use]
pub fn house_search() -> baylee_gamehost::HostForesight {
    /// How long one house search at a table of this program may take
    /// before it is given up and the level's own answer stands: as long
    /// as an engine server gives one by default
    /// (`baylee_engine_server::foresight::WALL_MS`).
    const LOCAL_WALL: std::time::Duration = std::time::Duration::from_secs(3);
    /// The wall guard's clock: the time since this program first asked.
    fn monotonic() -> std::time::Duration {
        static ORIGIN: std::sync::OnceLock<web_time::Instant> = std::sync::OnceLock::new();
        ORIGIN.get_or_init(web_time::Instant::now).elapsed()
    }
    static SEARCHES: std::sync::OnceLock<std::sync::Arc<baylee_gamehost::Searches>> =
        std::sync::OnceLock::new();
    let permits = std::sync::Arc::clone(SEARCHES.get_or_init(|| baylee_gamehost::Searches::new(1)));
    baylee_gamehost::HostForesight {
        percent: 100,
        ceiling: baylee_core::preset::AIProfile::EXPERT_WORK,
        wall: Some(baylee_gamehost::WallGuard {
            clock: monotonic,
            limit: LOCAL_WALL,
        }),
        permits: Some(permits),
        yields: true,
        needs_a_person: true,
    }
}

impl<D: LoopDetection> LocalGame<D> {
    /// This table with the house searching as [`house_search`] allows. A table
    /// built for a test plays without it unless it asks.
    pub fn enable_search(&mut self) {
        self.session.set_foresight(true);
        self.session.set_foresight_host(house_search());
    }

    /// Sets the maximum number of house AI steps answered per slice before
    /// streaming intermediate views.
    pub const fn set_pump_budget(&mut self, budget: usize) {
        self.pump_budget = if budget == 0 { 1 } else { budget };
    }

    /// Starts a game from a preset, with the local player on `seat`.
    ///
    /// Returns `None` when the preset does not produce a playable game — a
    /// malformed deck, or a seat count the engine refuses.
    #[must_use]
    pub fn with_detection(
        preset: &GamePreset,
        seat: PlayerId,
        seat_names: &[&str],
        record_name: String,
    ) -> Option<Self> {
        // Untimed: nothing here runs a decision clock — that is the
        // engine-server's attach loop — so a limit would only be drawn,
        // counted down to nought in plain sight now that the client shows
        // every clock in full, and then never enforced.
        let mut preset = preset.clone();
        preset.house_rules.decision_timeout_secs = 0;
        let mut session = Session::recorded_with_detection(&preset, baylee_build::short())?;
        session.watch_after_loss(seat);
        session.describe(
            "local".to_string(),
            seat_names.iter().map(|n| (*n).to_string()).collect(),
        );
        let statics = session.game_static_envelope(seat);
        let mut host = Self {
            session,
            seat,
            statics: Some(statics),
            pending_out: Vec::new(),
            views: SeatViews::default(),
            external: BTreeMap::new(),
            record: Vec::new(),
            deck: baylee_local_link::own_deck(&preset, seat),
            record_name,
            names: seat_names.iter().map(|n| (*n).to_string()).collect(),
            pump_budget: 4096,
        };
        host.take_the_record();
        Some(host)
    }

    /// The game kept as `record` (the file `record_name` among the kept
    /// records) picked up where it stops, the local player on `seat`: what
    /// a restart into an update comes back to (`docs/client/restart.md`
    /// §"Restarting into an update"). The record goes on in the same file.
    ///
    /// No Mana-AI is seated before the replay, on purpose: this host never
    /// seats one when it plays (only the engine server does), so its own
    /// records are paid by the planner, and a net seated here would refuse
    /// them wherever the two differ. A record a hosted game wrote with the
    /// net paying is not resumed here; it goes through the server's
    /// `resume_for_execution_prepared`.
    ///
    /// # Errors
    /// Why the record did not rebuild the game, in words for the log.
    pub fn resume_with_detection(
        record: Vec<u8>,
        record_name: &str,
        seat: PlayerId,
        seat_names: &[String],
    ) -> Result<Self, String> {
        let mut session =
            Session::resume_with_detection(&record).map_err(|why| format!("{why:?}"))?;
        session.describe("local".to_string(), seat_names.to_vec());
        let preset = record
            .split(|b| *b == b'\n')
            .next()
            .and_then(|header| serde_json::from_slice(header).ok())
            .and_then(|line| match line {
                baylee_gamehost::record::Line::Header { preset, .. } => Some(preset),
                _ => None,
            })
            .ok_or("the record has no header")?;
        if seat.get() as usize >= preset.seats.len() {
            return Err("no such seat".to_string());
        }
        session.watch_after_loss(seat);
        let statics = session.game_static_envelope(seat);
        Ok(Self {
            session,
            seat,
            statics: Some(statics),
            pending_out: Vec::new(),
            views: SeatViews::default(),
            external: BTreeMap::new(),
            record,
            deck: baylee_local_link::own_deck(&preset, seat),
            record_name: record_name.to_string(),
            names: seat_names.to_vec(),
            pump_budget: 4096,
        })
    }

    /// The name of the record that the owner persists.
    #[must_use]
    pub fn record_name(&self) -> &str {
        &self.record_name
    }

    /// Read-only session state for embedded callers.
    #[must_use]
    pub const fn session(&self) -> &Session<D> {
        &self.session
    }

    /// The engine's hash, as a record writes it.
    #[must_use]
    pub fn hash(&self) -> String {
        format!("{:016x}", self.session.snapshot_hash())
    }
}

impl<D: LoopDetection> LocalGame<D> {
    /// Drains the session's fresh record after each slice.
    fn take_the_record(&mut self) {
        let fresh = self.session.take_record();
        if fresh.is_empty() {
            return;
        }
        self.record.extend(fresh);
    }

    /// Decodes the session's envelopes for this seat.
    ///
    /// The local host deliberately goes through the same protobuf envelopes a
    /// socket would carry rather than reaching into the engine: if the wire
    /// encoding loses something, solo play loses it too, and the bug is found
    /// at a desk instead of in a match.
    fn absorb(&mut self, routed: Vec<(PlayerId, Envelope)>) {
        for (player, envelope) in routed {
            if player != self.seat {
                if let Some(chair) = self.external.get_mut(&player) {
                    chair.absorb(envelope);
                }
                continue;
            }
            push_host_message(&mut self.pending_out, envelope, &mut self.views);
        }
        // Nothing is lost between a session and this host, so a view that did
        // not place is a bug here; a seat in a game is still owed its table.
        if self.views.take_lost() {
            for envelope in self.session.resume(self.seat, 0) {
                push_host_message(&mut self.pending_out, envelope, &mut self.views);
            }
        }
    }
}

/// The wall time the game log stamps its lines with (#300), through
/// `web_time`, because `std::time::SystemTime::now` panics in a browser.
fn wall_ms() -> u64 {
    web_time::SystemTime::now()
        .duration_since(web_time::UNIX_EPOCH)
        .map_or(0, |since| {
            u64::try_from(since.as_millis()).unwrap_or(u64::MAX)
        })
}

impl<D: LoopDetection> LocalGame<D> {
    /// Pumps one slice of the game and emits only this seat's messages.
    pub fn poll(&mut self) -> Vec<HostMessage> {
        let mut out = Vec::new();
        let opening = self.statics.take();
        let opens = opening.is_some();
        if let Some(statics) = opening {
            out.extend(host_message(statics, &mut self.views));
        }
        if opens || (self.pending_out.is_empty() && self.session.needs_pump()) {
            self.session.tell_time(wall_ms());
            let routed = self.session.pump_slice(self.pump_budget);
            self.absorb(routed);
        }
        out.append(&mut self.pending_out);
        self.take_the_record();
        // A table of one seat is open as soon as it is dealt: nobody else is
        // loading, and no clock runs here. Said anyway, and last, because
        // every host that serves a seat does (#256).
        if opens {
            out.push(HostMessage::Curtain);
        }
        out
    }

    /// Plays an action from the local seat.
    pub fn submit(&mut self, action: PlayerAction) {
        self.session.tell_time(wall_ms());
        match self.session.act_slice(self.seat, action, self.pump_budget) {
            Ok(routed) => self.absorb(routed),
            // A refusal must cost the seat the action and nothing else. The
            // client drops its `Interaction` the moment it submits, so a
            // `Failed` on its own leaves the player holding no question at
            // all — every later key and click then does nothing, which reads
            // exactly like a dead client. `reask` is read-only, so handing
            // the question back cannot advance the game. It carries no log:
            // a refusal loses no frame, and `snapshot` would tell the seat
            // every line of the game again for each one.
            Err(reason) => {
                self.pending_out.push(HostMessage::Failed(reason));
                for envelope in self.session.reask(self.seat) {
                    push_host_message(&mut self.pending_out, envelope, &mut self.views);
                }
            }
        }
        self.take_the_record();
    }

    /// Changes a seat setting.
    pub fn seat_setting(&mut self, setting: baylee_view::SeatSetting) {
        self.session.tell_time(wall_ms());
        match self.session.seat_setting(self.seat, setting) {
            Ok(routed) => self.absorb(routed),
            Err(reason) => self.pending_out.push(HostMessage::Failed(reason)),
        }
        self.take_the_record();
    }

    /// The seat's opening deck.
    #[must_use]
    pub fn own_deck(&self) -> Vec<baylee_core::ids::CardIndex> {
        self.deck.clone()
    }

    /// Seat controlled by the owner.
    #[must_use]
    pub fn seat(&self) -> PlayerId {
        self.seat
    }

    /// Complete record through the most recent slice.
    #[must_use]
    pub fn record(&self) -> &[u8] {
        &self.record
    }

    /// Settled checkpoint used to restart the game.
    #[must_use]
    pub fn resume_point(&self) -> ResumePoint {
        ResumePoint {
            record: self.record_name.clone(),
            seat: self.seat,
            names: self.names.clone(),
            hash: self.hash(),
        }
    }

    /// Whether another pump slice is needed.
    #[must_use]
    pub fn busy(&self) -> bool {
        self.session.needs_pump()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use baylee_cards_pool as _;
    use baylee_core::preset::{AIProfile, SeatController};

    #[test]
    fn archenemy_reaches_the_renderer_and_the_external_chair() {
        use baylee_core::{preset::SpecialGameType, wire};
        use baylee_local_link::external::ExternalEvent;
        let mut preset = baylee_local_link::wire::recorded_preset(include_bytes!(
            "../tests/fixtures/0.2.5-beta.o1/loops.ndjson"
        ))
        .unwrap();
        preset.seats.push(preset.seats[1].clone());
        preset.house_rules.game_type = Some(SpecialGameType::Archenemy(
            baylee_core::preset::ArchenemySettings::default(),
        ));
        let seat = PlayerId::new(0);
        let mut game = LocalGame::<DetectLoops>::with_detection(
            &preset,
            seat,
            &["Solo", "North", "South"],
            "fixture".into(),
        )
        .unwrap();
        let messages = game.poll();
        let decoded: Vec<HostMessage> = wire::decode(&wire::encode(&messages)).unwrap();
        let view = decoded
            .into_iter()
            .find_map(|message| match message {
                HostMessage::View(view, _) => Some(view),
                _ => None,
            })
            .unwrap();
        assert_eq!(view.archenemy().unwrap().boss, seat);
        let facts = view.table;
        let event = ExternalEvent::State {
            seat,
            generation: 1,
            view,
            decision: None,
        };
        let ExternalEvent::State { view, .. } = wire::decode(&wire::encode(&event)).unwrap() else {
            unreachable!()
        };
        assert_eq!(view.table, facts);
    }

    #[test]
    fn polling_continues_a_budget_exhausted_house_turn() {
        let mut preset = baylee_local_link::wire::recorded_preset(include_bytes!(
            "../tests/fixtures/0.2.5-beta.o1/loops.ndjson"
        ))
        .unwrap();
        preset.seats[1].controller = SeatController::Ai(AIProfile::EXPERT);
        let mut host = LocalGame::<DetectLoops>::with_detection(
            &preset,
            PlayerId::new(0),
            &["You", "House"],
            "fixture".into(),
        )
        .unwrap();
        host.statics = None;
        assert!(host.session.pump_at_most(0).is_empty());
        assert!(host.busy());
        let messages = host.poll();
        assert!(!host.busy());
        assert!(
            messages
                .iter()
                .any(|m| matches!(m, HostMessage::Choice(_, _)))
        );
        assert!(messages.iter().any(|m| matches!(m, HostMessage::View(..))));
    }
}
