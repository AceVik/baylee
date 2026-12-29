//! A ranked duel's clocks count across a reconnect, played on a timeline as
//! the attach loop runs it: deadlines armed, read, and fired.

use super::record::{flush, pieces};
use super::resume::{a_ranked_duel_after_a_restart, packed, resume_on};
use super::*;
use baylee_core::preset::{HouseRules, IDLE_GUARD_SECS};

/// Wall time when a timeline starts.
const START: u64 = 1_800_000_000_000;

/// A table and the deadlines its caller has armed, in milliseconds.
struct Timeline {
    runner: EngineRunner,
    armed: Armed<u64>,
    ms: u64,
}

impl Timeline {
    fn new(mut runner: EngineRunner) -> Self {
        runner.tell_time(START);
        Self {
            runner,
            armed: Armed::default(),
            ms: 0,
        }
    }

    /// Two people at an open table with these rules, both asked for their
    /// opening hand.
    fn opening(rules: HouseRules) -> Self {
        let mut preset = two_humans(0);
        preset.house_rules = rules;
        let mut runner = EngineRunner::new();
        setup(&mut runner, &preset);
        sit_both(&mut runner);
        Self::new(runner)
    }

    /// The same once seat 1 has kept: seat 0 alone is asked.
    fn seated(rules: HouseRules) -> Self {
        let mut table = Self::opening(rules);
        act(&mut table.runner, 1, &PlayerAction::MulliganKeep);
        table
    }

    fn ranked() -> Self {
        Self::seated(HouseRules::ranked())
    }

    /// What the loop does before it waits.
    fn arm(&mut self) {
        let now = self.ms;
        self.runner.wait_from(now);
        self.armed.sync(&self.runner.clocks(), |clock| {
            now + u64::from(clock.secs) * 1_000
        });
    }

    /// `ms` pass. What a deadline that falls due meanwhile sends is returned.
    fn wait(&mut self, ms: u64) -> Vec<Envelope> {
        let end = self.ms + ms;
        let mut out = Vec::new();
        while !self.runner.finished() {
            self.arm();
            let due = self.armed.next().filter(|(_, at)| *at <= end);
            self.ms = due.map_or(end, |(_, at)| at);
            self.runner.measure_until(self.ms);
            self.runner.tell_time(START + self.ms);
            let Some((clock, _)) = due else {
                break;
            };
            self.armed.fired(clock);
            out.extend(self.runner.timeout(clock));
        }
        out
    }

    /// `ms` pass in which the engine is at work and the loop does not wait.
    fn work(&mut self, ms: u64) {
        self.arm();
        self.runner.measure_until(self.ms);
        self.ms += ms;
        self.runner.tell_time(START + self.ms);
    }

    fn secs(&mut self, secs: u64) -> Vec<Envelope> {
        self.wait(secs * 1_000)
    }

    fn send(&mut self, msg: v1::envelope::Msg) -> Vec<Envelope> {
        self.arm();
        let now = self.ms;
        let read = self
            .armed
            .remaining(|at| u32::try_from(at.saturating_sub(now)).unwrap());
        self.runner.handle(Envelope { msg: Some(msg) }, &read)
    }

    fn lose(&mut self, seat: u32) -> Vec<Envelope> {
        self.send(v1::envelope::Msg::SeatDetached(v1::SeatDetached {
            seat,
            left: false,
        }))
    }

    fn back(&mut self, seat: u32) -> Vec<Envelope> {
        self.send(v1::envelope::Msg::SeatAttached(v1::SeatAttached {
            seat,
            resync: false,
        }))
    }

    /// `seat`'s clock as it is armed: what it waits for, and its seconds.
    fn clock(&self, seat: u8) -> (Deadline, u32) {
        let clock = clock_of(&self.runner, seat).expect("the seat is asked");
        (clock.what, clock.secs)
    }
}

/// Who won, once the game is over.
fn winners(out: &[Envelope]) -> Option<Vec<u32>> {
    out.iter().find_map(|frame| match &frame.msg {
        Some(v1::envelope::Msg::GameEnded(ended)) => Some(ended.winners.clone()),
        _ => None,
    })
}

/// How long the table waits for `seat`, as the other seat's view says.
fn waited_for(out: &[Envelope], seat: u8) -> Option<u32> {
    let view = last_view(out, u32::from(1 - seat)).expect("the seat still here is told");
    let mut lost = view.lost.iter();
    let lost = lost.find(|lost| lost.seat.get() == seat).expect("lost");
    lost.remaining_ms
}

/// What both seats are told `seat` has left, which is what it was armed with.
fn told(out: &[Envelope], seat: u8) -> u32 {
    let own = last_view(out, u32::from(seat)).expect("the seat is sent the table");
    let other = last_view(out, u32::from(1 - seat)).expect("so is the other one");
    let ms = own.decision_remaining_ms.expect("a clock is shown");
    let plate = other.clocks.iter().find(|clock| clock.seat.get() == seat);
    assert_eq!(plate.map(|clock| clock.remaining_ms), Some(ms));
    ms
}

/// Two losses during one question: the time to answer and the time away are
/// each one sum, and the question ends when its five minutes are used.
#[test]
fn a_ranked_question_is_one_sum_across_two_losses() {
    let mut table = Timeline::ranked();
    assert_eq!(table.clock(0), (Deadline::Decide, 300));
    table.secs(100);
    let out = table.lose(0);
    assert_eq!(waited_for(&out, 0), Some(60_000));
    assert_eq!(table.clock(0), (Deadline::StandIn, 60));
    table.secs(20);
    let out = table.back(0);
    assert_eq!(table.clock(0), (Deadline::Decide, 200));
    assert_eq!(told(&out, 0), 200_000);

    table.secs(50);
    let out = table.lose(0);
    assert_eq!(waited_for(&out, 0), Some(40_000));
    assert!(log_text(&out, 1).contains(r#"{"ConnectionLost":{"player":0,"wait_secs":40}}"#));
    assert_eq!(table.clock(0), (Deadline::StandIn, 40));
    table.secs(10);
    let out = table.back(0);
    assert_eq!(told(&out, 0), 150_000);
    // The clock runs on through what else happens, and is read exactly.
    let clock = clock_of(&table.runner, 0);
    table.wait(30_500);
    assert_eq!(clock_of(&table.runner, 0), clock);
    let out = table.send(v1::envelope::Msg::SeatAttached(v1::SeatAttached {
        seat: 0,
        resync: true,
    }));
    let view = last_view(&out, 0).expect("the seat is sent the table");
    assert_eq!(view.decision_remaining_ms, Some(119_500));

    assert_eq!(winners(&table.wait(119_499)), None);
    assert_eq!(winners(&table.wait(1)), Some(vec![1]));
}

/// Away twice during one question for the window in all: the second time only
/// what is left of it.
#[test]
fn a_ranked_window_is_one_sum_across_two_losses() {
    let mut table = Timeline::ranked();
    table.lose(0);
    table.secs(45);
    table.back(0);
    table.secs(10);
    table.lose(0);
    assert_eq!(winners(&table.secs(14)), None);
    assert_eq!(winners(&table.secs(1)), Some(vec![1]));
}

/// A loss at 290 seconds: the player is given fifteen seconds to answer in,
/// once for this question.
#[test]
fn a_player_back_at_the_last_moment_has_fifteen_seconds_once() {
    let mut table = Timeline::ranked();
    table.secs(290);
    table.lose(0);
    table.secs(5);
    let out = table.back(0);
    assert_eq!(told(&out, 0), 15_000);
    table.secs(5);
    table.lose(0);
    table.secs(1);
    let out = table.back(0);
    assert_eq!(told(&out, 0), 10_000);
    assert_eq!(winners(&table.wait(9_999)), None);
    assert_eq!(winners(&table.wait(1)), Some(vec![1]));

    // Whoever has more than that is given nothing.
    let mut table = Timeline::ranked();
    table.secs(285);
    table.lose(0);
    assert_eq!(told(&table.back(0), 0), 15_000);
    table.secs(1);
    table.lose(0);
    assert_eq!(told(&table.back(0), 0), 15_000, "not yet given");
}

/// What is left is what the armed deadline had left, the engine's own work
/// included.
#[test]
fn a_ranked_question_keeps_what_its_deadline_had_left() {
    let mut table = Timeline::ranked();
    table.secs(100);
    table.work(20_000);
    table.lose(0);
    assert_eq!(told(&table.back(0), 0), 180_000);
}

/// Clocks are armed in whole seconds and counted in milliseconds, so however
/// often a player goes and comes back, a question lasts no longer.
#[test]
fn many_short_losses_add_no_time_to_a_ranked_question() {
    for (here, away) in [(900, 10), (10, 900)] {
        let mut table = Timeline::ranked();
        let mut spent = (0, 0);
        while !table.runner.finished() {
            let from = table.ms;
            table.wait(here);
            table.lose(0);
            let gone = table.ms;
            table.wait(away);
            table.back(0);
            spent.0 += gone - from;
            spent.1 += table.ms - gone;
            // Fifteen seconds in place of the last fifteen, and at most one
            // more that a clock was rounded up by.
            assert!(spent.0 <= 302_000 && spent.1 <= 61_000, "{spent:?}");
        }
        assert!(spent.0 >= 300_000 || spent.1 >= 60_000, "{spent:?}");
    }
}

/// The next question has its whole time and its whole window again, and the
/// fifteen seconds as well.
#[test]
fn a_new_ranked_question_starts_whole_after_a_return() {
    let mut table = Timeline::ranked();
    let asked = |table: &Timeline| {
        let session = table.runner.session().unwrap();
        session.asked_at(PlayerId::new(0))
    };
    table.secs(290);
    table.lose(0);
    table.secs(30);
    assert_eq!(told(&table.back(0), 0), 15_000);
    let before = asked(&table);
    // Another opening hand is another question.
    let out = act(&mut table.runner, 0, &PlayerAction::MulliganTake);
    assert_ne!(asked(&table), before);
    assert_eq!(told(&out, 0), 300_000);
    assert_eq!(table.clock(0), (Deadline::Decide, 300));
    table.secs(295);
    assert_eq!(waited_for(&table.lose(0), 0), Some(60_000));
    table.secs(1);
    assert_eq!(told(&table.back(0), 0), 15_000);
}

/// One seat's clocks are its own: the other one answers and the first one's
/// sum stays, and a player lost before being asked is waited for from the
/// loss, but only the time since the question counts for it.
#[test]
fn time_away_counts_for_a_ranked_question_from_when_it_was_asked() {
    let mut table = Timeline::opening(HouseRules::ranked());
    table.secs(100);
    table.lose(0);
    act(&mut table.runner, 1, &PlayerAction::MulliganKeep);
    table.secs(1);
    assert_eq!(told(&table.back(0), 0), 200_000, "the same question");
    act(&mut table.runner, 0, &PlayerAction::MulliganKeep);

    let session = table.runner.session().unwrap();
    let asked = session.awaiting_seat().expect("turn 1").get();
    let next = 1 - asked;
    table.secs(1);
    table.lose(u32::from(next));
    table.secs(40);
    for _ in 0..100 {
        if clock_of(&table.runner, next).is_some() {
            break;
        }
        act(
            &mut table.runner,
            u32::from(asked),
            &PlayerAction::PassPriority,
        );
    }
    assert_eq!(table.clock(next), (Deadline::StandIn, 20));
    table.secs(10);
    table.back(u32::from(next));
    assert_eq!(table.clock(next), (Deadline::Decide, 300));
    let out = table.lose(u32::from(next));
    assert_eq!(waited_for(&out, next), Some(50_000));
}

/// While nobody is at a ranked table neither clock runs, and none is spent.
#[test]
fn a_paused_ranked_table_spends_no_clock() {
    let mut table = Timeline::ranked();
    table.secs(100);
    table.lose(1);
    table.secs(1);
    table.lose(0);
    table.secs(40);
    table.back(1);
    assert_eq!(table.clock(0), (Deadline::StandIn, 60));
    table.secs(20);
    table.back(0);
    assert_eq!(table.clock(0), (Deadline::Decide, 199));
    table.lose(0);
    assert_eq!(table.clock(0), (Deadline::StandIn, 40));
}

/// A person facing an AI has the idle guard's thirty minutes for a question,
/// however often they come back to it, and is still shown no clock.
#[test]
fn the_idle_guard_counts_across_a_reconnect_too() {
    let mut table = Timeline::seated(HouseRules::ranked_with_ai_seats(0b10));
    table.secs(1_000);
    table.lose(0);
    table.secs(1);
    let out = table.back(0);
    assert_eq!(table.clock(0), (Deadline::Idle, IDLE_GUARD_SECS - 1_000));
    let view = last_view(&out, 0).expect("a view");
    assert_eq!(view.decision_remaining_ms, None);
}

/// At any other table both clocks are armed whole each time, with the same
/// limits.
#[test]
fn a_casual_table_arms_its_clocks_whole_after_every_loss() {
    let rules = HouseRules {
        ranked_duel: false,
        ..HouseRules::ranked()
    };
    let mut table = Timeline::seated(rules);
    for _ in 0..3 {
        table.secs(290);
        assert_eq!(waited_for(&table.lose(0), 0), Some(60_000));
        assert_eq!(table.clock(0), (Deadline::StandIn, 60));
        table.secs(50);
        assert_eq!(told(&table.back(0), 0), 300_000);
        assert_eq!(table.clock(0), (Deadline::Decide, 300));
    }
}

/// The five minutes to come back in after a restart are the server's: they
/// take nothing from the window of a player who comes back and goes later.
#[test]
fn a_return_after_a_restart_is_not_time_away() {
    let (_, resumed) = a_ranked_duel_after_a_restart(START);
    let mut table = Timeline::new(resumed);
    table.secs(10);
    table.back(0);
    table.secs(200);
    assert_eq!(table.clock(1), (Deadline::StandIn, 90));
    table.back(1);
    assert_eq!(waited_for(&table.lose(1), 1), Some(60_000));
    table.secs(20);
    table.back(1);
    assert_eq!(waited_for(&table.lose(1), 1), Some(40_000));
}

/// The clocks are no input of the engine: a game whose player went twice is
/// the game nobody left, and its record gives both back.
#[test]
fn a_ranked_game_with_losses_replays_the_same() {
    let mut preset = two_humans(0);
    preset.house_rules = HouseRules::ranked();
    let play = |losses: usize| {
        let mut runner = EngineRunner::new();
        runner.tell_time(START);
        let mut out = setup(&mut runner, &preset);
        out.extend(sit(&mut runner, 0));
        out.extend(sit(&mut runner, 1));
        let mut table = Timeline::new(runner);
        for _ in 0..losses {
            table.secs(100);
            out.extend(table.lose(0));
            table.secs(20);
            out.extend(table.back(0));
        }
        for seat in [0, 1] {
            out.extend(act(&mut table.runner, seat, &PlayerAction::MulliganKeep));
        }
        assert_eq!(winners(&out), None, "nobody ran out of time");
        out.extend(flush(&mut table.runner, 1));
        let hash = table.runner.session().unwrap().snapshot_hash();
        (hash, pieces(&out))
    };
    let (untouched, _) = play(0);
    let (live, stored) = play(2);
    assert_eq!(live, untouched);

    let mut resumed = EngineRunner::new();
    let next = u32::try_from(stored.len()).unwrap();
    let out = resume_on(
        &mut resumed,
        &preset,
        baylee_build::short(),
        packed(&stored),
        next,
    );
    assert_eq!(winners(&out), None);
    assert_eq!(resumed.session().unwrap().snapshot_hash(), live);
}
