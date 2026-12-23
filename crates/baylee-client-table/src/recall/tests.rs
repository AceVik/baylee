//! The moment of an answer, on Hagra Diabolist ("you may have target player
//! lose life equal to the number of Allies you control"): the click that is
//! the yes, a run of four, a remembered target and its beat, and what stops
//! it.

use super::*;
use crate::prefs::Prefs;
use baylee_client_core::test_support::{ViewBuilder, token};
use baylee_core::generated::index;
use baylee_core::ids::{AbilityRef, ObjectId};
use baylee_engine::choice::{TargetPrompt, YesNoPrompt};
use baylee_view::{PublicObject, RulesFace, StackText, TargetingContext};
use std::time::Duration;

pub(crate) const ME: PlayerId = PlayerId::new(0);
pub(crate) const THEM: PlayerId = PlayerId::new(1);
pub(crate) const THIRD: PlayerId = PlayerId::new(2);

fn hagra() -> Subject {
    AbilityRef::new(index::HAGRA_DIABOLIST, 0).into()
}

fn view(life: i32) -> PlayerView {
    let mut view = ViewBuilder::new(3).build();
    for seat in &mut view.seats {
        seat.life = life;
    }
    let line = baylee_cards::lines::ability_line(index::HAGRA_DIABOLIST, 0, 0).expect("printed");
    let mut source = token(2, 0, "source", 2, 2);
    source.rules = Some(RulesFace {
        card: index::HAGRA_DIABOLIST,
        face: 0,
    });
    view.targeting = Some(TargetingContext {
        source,
        whole_spell: false,
        text: Some(StackText {
            face: 0,
            line: line.line,
            of: line.of,
        }),
        second: false,
        batch_count: 1,
        side: None,
    });
    view
}

fn ally(slot: u32) -> PublicObject {
    let mut object = token(slot, 0, "Ally", 2, 2);
    object.subtypes = baylee_core::types::SubtypeSet::from_slice(&[
        baylee_core::generated::subtypes::creature::ALLY,
    ]);
    object
}

pub(crate) fn question() -> Pending {
    Pending::ChooseTargets {
        player: ME,
        options: vec![],
        player_options: vec![ME, THEM, THIRD],
        min: 0,
        max: 1,
        reason: TargetPrompt::Targets,
    }
}

/// A table on which the memory runs, and the question it asks.
pub(crate) struct Table(App, Pending);

impl Table {
    pub(crate) fn new() -> Self {
        let mut duel = Duel::default();
        duel.receive_view(view(20));
        Self::of(duel, question())
    }

    /// The table with this duel, after a test did something else with it.
    pub(crate) fn of(duel: Duel, question: Pending) -> Self {
        let mut app = App::new();
        app.insert_resource(duel)
            .init_resource::<Prefs>()
            .init_resource::<ButtonInput<KeyCode>>()
            .insert_resource(Time::<Real>::default())
            .add_systems(Update, answer_what_is_known);
        Self(app, question)
    }

    /// Two Tuktuk Scrappers and an Ally of the player's, two artifacts of the
    /// opponent's, and four of the triggers waiting.
    pub(crate) fn scrapping() -> (Self, [ObjectId; 2]) {
        let mut table = Self::new();
        let artifacts = [20, 21].map(|slot| {
            let mut object = token(slot, 1, &format!("Relic {slot}"), 0, 1);
            object.types = baylee_core::types::TypeSet::ARTIFACT;
            object
        });
        let ids = artifacts.each_ref().map(|object| object.id);
        let mut board = view(20);
        board.battlefield.extend((10..13).map(ally));
        board.battlefield.extend(artifacts);
        let line =
            baylee_cards::lines::ability_line(index::TUKTUK_SCRAPPER, 0, 0).expect("printed");
        let context = board.targeting.as_mut().expect("a trigger");
        context.source.rules = Some(RulesFace {
            card: index::TUKTUK_SCRAPPER,
            face: 0,
        });
        context.text = Some(StackText {
            face: 0,
            line: line.line,
            of: line.of,
        });
        context.batch_count = 4;
        table.duel().receive_view(board);
        table.1 = Pending::ChooseTargets {
            player: ME,
            options: ids.to_vec(),
            player_options: vec![],
            min: 0,
            max: 1,
            reason: TargetPrompt::Targets,
        };
        (table, ids)
    }

    /// The table's duel, for a test of what reads it.
    pub(crate) fn into_duel(mut self) -> Duel {
        std::mem::take(&mut *self.duel())
    }

    pub(crate) fn duel(&mut self) -> Mut<'_, Duel> {
        self.0.world_mut().resource_mut::<Duel>()
    }

    /// Lets this much time pass in one frame.
    fn frame(&mut self, seconds: f32) -> Vec<PlayerAction> {
        self.0
            .world_mut()
            .resource_mut::<Time<Real>>()
            .advance_by(Duration::from_secs_f32(seconds));
        self.0.update();
        self.duel().take_outbox()
    }

    /// Lets this much time pass, in frames, one at least.
    pub(crate) fn wait(&mut self, seconds: f32) -> Vec<PlayerAction> {
        let mut left = seconds;
        let mut sent = Vec::new();
        loop {
            let step = left.min(LONGEST_FRAME);
            sent.extend(self.frame(step));
            left -= step;
            if left < 0.001 {
                return sent;
            }
        }
    }

    /// The question comes and has stood for a moment.
    pub(crate) fn ask(&mut self) {
        let question = self.1.clone();
        self.duel().receive_choice(question);
        assert_eq!(self.wait(0.0), []);
        assert_eq!(self.wait(0.4), []);
    }

    /// The question comes, and the memory reads it.
    pub(crate) fn receive(&mut self) {
        let question = self.1.clone();
        self.duel().receive_choice(question);
        assert_eq!(self.wait(0.0), []);
    }

    pub(crate) fn click(&mut self, seat: PlayerId) {
        self.duel()
            .interaction
            .as_mut()
            .expect("a question")
            .toggle_player(seat);
    }

    /// This many more triggers of the kind wait behind the next question.
    pub(crate) fn waiting(&mut self, times: usize) {
        self.duel()
            .view
            .as_mut()
            .unwrap()
            .targeting
            .as_mut()
            .unwrap()
            .batch_count = u32::try_from(times).unwrap();
    }

    pub(crate) fn kept(&self) -> Kept {
        self.0.world().resource::<Prefs>().all().recall.clone()
    }

    pub(crate) fn remember(&mut self, presses: usize) {
        let kept = self.kept();
        for _ in 0..presses {
            self.duel().press_remember(&kept);
        }
    }
}

pub(crate) fn at(seat: PlayerId) -> PlayerAction {
    PlayerAction::ChooseTargets {
        objects: vec![],
        players: vec![seat],
    }
}

fn nobody() -> PlayerAction {
    PlayerAction::ChooseObjects { objects: vec![] }
}

#[test]
fn one_click_on_an_opponent_is_the_whole_answer() {
    let mut table = Table::new();
    table.ask();
    table.click(THEM);
    assert_eq!(table.wait(0.1), [at(THEM)]);
}

/// The player's own face is a slip far more often than a plan.
#[test]
fn a_click_on_the_own_side_waits_for_the_confirm() {
    let mut table = Table::new();
    table.ask();
    table.click(ME);
    assert_eq!(table.wait(0.1), []);
    let duel = table.duel();
    assert_eq!(
        second_thought(&duel, Pick::Seat(ME)),
        Some(Phrase::RunOwnSide)
    );
    assert_eq!(
        duel.interaction.as_ref().unwrap().confirm(),
        Some(at(ME)),
        "and it is still theirs to give"
    );
}

/// The second half of a double click lands on the next trigger's question:
/// it picks there and sends nothing.
#[test]
fn a_click_on_a_question_that_has_only_just_come_is_not_a_yes() {
    let mut table = Table::new();
    table.duel().receive_choice(question());
    table.wait(0.0);
    table.click(THEM);
    assert_eq!(table.wait(0.1), []);
    assert_eq!(table.wait(1.0), []);
}

#[test]
fn dont_is_an_answer_and_an_empty_confirm_is_none() {
    let mut table = Table::new();
    table.ask();
    assert!(crate::input::untargeted_trigger(&table.duel()));
    assert!(table.duel().decline_target());
    assert_eq!(table.duel().take_outbox(), [nobody()]);
}

/// Four Allies entered: one click and one confirm send all four, as many of
/// them in one message as the engine calls the same.
#[test]
fn four_triggers_take_one_click_and_one_confirm() {
    let mut table = Table::new();
    table.waiting(4);
    table.ask();
    table.click(THEM);
    assert_eq!(table.wait(0.1), [], "a run is sent by its confirm");
    assert!(table.duel().send_all_at_one());
    assert_eq!(
        table.duel().take_outbox(),
        [PlayerAction::ChooseTargetBatch {
            objects: vec![],
            players: vec![THEM],
            count: 4,
        }]
    );
    assert_eq!(table.duel().recall.plan, None, "nothing is left to give");
}

/// Two here and one there, the fourth not at all: the answers go out as the
/// questions come, without a further press.
#[test]
fn a_run_is_aimed_one_by_one_and_the_rest_declined() {
    let mut table = Table::new();
    table.waiting(4);
    table.ask();
    for seat in [THEM, THIRD, THEM] {
        table.click(seat);
    }
    assert!(!table.duel().send_all_at_one(), "they are not all at one");
    assert!(table.duel().decline_target());
    assert_eq!(table.duel().take_outbox(), [at(THEM)]);
    for (left, given) in [(3, at(THIRD)), (2, at(THEM)), (1, nobody())] {
        table.waiting(left);
        table.duel().receive_choice(question());
        assert_eq!(table.wait(0.0), [given]);
    }
    table.waiting(1);
    table.duel().receive_choice(question());
    assert_eq!(table.wait(0.0), [], "a fifth is a new question");
}

/// An answer the game refuses ends the run: what follows is asked.
#[test]
fn a_refusal_ends_the_run() {
    let mut table = Table::new();
    table.waiting(3);
    table.ask();
    table.click(THEM);
    table.click(THIRD);
    let action = table
        .duel()
        .interaction
        .as_ref()
        .unwrap()
        .confirm()
        .unwrap();
    table.duel().submit(action);
    table.duel().take_outbox();
    table.duel().recall.refused();
    table.duel().receive_choice(question());
    assert_eq!(table.wait(0.0), []);
}

/// "Remember" and the click: the next one is answered after a beat, seen on
/// the shelf until then, and told afterwards.
#[test]
fn a_remembered_target_is_given_after_a_beat_and_told() {
    let mut table = Table::new();
    table.ask();
    table.remember(2);
    table.click(THEM);
    assert_eq!(table.wait(0.1), [at(THEM)]);
    table.wait(0.0);
    assert_eq!(
        table.duel().recall.note.as_ref().map(|note| note.said),
        Some(Said::Learned(Span::Game))
    );

    table.duel().receive_choice(question());
    assert_eq!(table.wait(0.0), []);
    assert_eq!(
        table.duel().answering(),
        Some(Given::Target(Pick::Seat(THEM)))
    );
    assert_eq!(table.wait(0.3), [], "the beat is not over");
    assert_eq!(table.wait(0.4), [at(THEM)]);
    assert_eq!(
        table.duel().recall.note.as_ref().map(|note| note.said),
        Some(Said::Answered(1))
    );

    // The next in the row is quicker, and counted.
    table.duel().receive_choice(question());
    table.wait(0.0);
    assert_eq!(table.wait(0.3), [at(THEM)]);
    assert_eq!(
        table.duel().recall.note.as_ref().map(|note| note.said),
        Some(Said::Answered(2))
    );
}

/// A key held down stops the clock; another target, or the stop, takes the
/// answer over, and the stop holds for the turn.
#[test]
fn a_held_key_waits_a_click_takes_over_and_a_stop_lasts_the_turn() {
    let mut table = Table::new();
    table.ask();
    table.remember(2);
    table.click(THEM);
    table.wait(0.1);
    table.wait(0.0);

    table.duel().receive_choice(question());
    table.wait(0.0);
    table
        .0
        .world_mut()
        .resource_mut::<ButtonInput<KeyCode>>()
        .press(KeyCode::ShiftLeft);
    assert_eq!(table.wait(5.0), [], "held");
    table
        .0
        .world_mut()
        .resource_mut::<ButtonInput<KeyCode>>()
        .release(KeyCode::ShiftLeft);
    table.click(THIRD);
    assert_eq!(table.wait(0.0), [], "the player has it now");
    assert_eq!(table.wait(0.1), [at(THIRD)], "and answers with one click");

    table.duel().receive_choice(question());
    table.wait(0.0);
    assert!(
        table.duel().recall.is_answering(),
        "an exception changed nothing"
    );
    table.duel().stop_remembered(true);
    assert_eq!(table.wait(5.0), []);
    assert!(
        table.duel().interaction.as_ref().unwrap().is_suggested(),
        "the answer still lies there"
    );
    table.duel().submit(at(THEM));
    table.duel().take_outbox();
    table.duel().receive_choice(question());
    table.wait(0.0);
    assert_eq!(table.wait(5.0), []);
    assert_eq!(table.duel().why_asked(), Some(Why::Paused));
}

/// The hit that would now kill is the player's to give, with the old answer
/// laid out; given once more it is remembered for that too.
#[test]
fn a_lethal_one_is_asked_with_the_answer_laid_out() {
    let mut table = Table::new();
    let mut board = view(20);
    board.battlefield.extend((10..14).map(ally));
    table.duel().receive_view(board.clone());
    table.ask();
    table.remember(2);
    table.click(THEM);
    table.wait(0.1);
    table.wait(0.0);

    for seat in &mut board.seats {
        seat.life = 4;
    }
    table.duel().receive_view(board);
    table.duel().receive_choice(question());
    table.wait(0.0);
    assert_eq!(table.wait(5.0), []);
    assert_eq!(table.duel().why_asked(), Some(Why::Kills));
    let action = table.duel().interaction.as_ref().unwrap().confirm();
    assert_eq!(action, Some(at(THEM)));
    table.duel().submit(action.unwrap());
    table.duel().take_outbox();
    table.wait(0.0);

    table.duel().receive_choice(question());
    table.wait(0.0);
    assert!(table.duel().recall.is_answering(), "said for both now");
}

/// The switch pressed until it is off forgets.
#[test]
fn the_switch_goes_round_and_off_forgets() {
    let mut table = Table::new();
    table.ask();
    let shown = |table: &mut Table| {
        let kept = table.kept();
        table.duel().remembering(&kept)
    };
    assert_eq!(shown(&mut table), None);
    table.remember(1);
    assert_eq!(shown(&mut table), Some(Span::Turn));
    table.remember(1);
    assert_eq!(shown(&mut table), Some(Span::Game));
    // "Don't" can be kept for ever, a seat of this table cannot.
    table.remember(1);
    assert_eq!(shown(&mut table), Some(Span::Always));
    assert!(table.duel().decline_target());
    table.duel().take_outbox();
    table.wait(0.0);
    let kept = table.kept();
    assert_eq!(kept.len(), 1, "it is the account's");
    assert_eq!(
        kept.entries().next().map(|entry| entry.subject),
        Some(hagra())
    );

    table.duel().stop_remembered(true);
    table.ask();
    assert_eq!(shown(&mut table), Some(Span::Always));
    table.remember(1);
    assert_eq!(shown(&mut table), None);
    table.click(THEM);
    // A suggested "no target" lays nothing out, so the click is the pick.
    assert_eq!(table.wait(0.1), [at(THEM)]);
    table.wait(0.0);
    assert!(table.kept().is_empty());
}

/// "You may gain life equal to the number of Allies you control."
pub(crate) fn may(prompt: YesNoPrompt) -> Pending {
    Pending::YesNo {
        player: ME,
        prompt,
        source: Some(AbilityRef::new(index::ONDU_CLERIC, 0)),
    }
}

/// The other kind of "may", asked as the ability resolves: remembered from
/// the same switch, and a price is not one of them.
#[test]
fn a_yes_is_remembered_and_a_price_is_never_answered() {
    let mut table = Table::new();
    table.duel().receive_choice(may(YesNoPrompt::MayDo));
    table.wait(0.0);
    table.remember(2);
    table.duel().submit(PlayerAction::YesNo(true));
    table.duel().take_outbox();
    table.wait(0.0);

    table.duel().receive_choice(may(YesNoPrompt::MayDo));
    table.wait(0.0);
    assert_eq!(table.wait(0.7), [PlayerAction::YesNo(true)]);
}

/// A table that remembers "don't" for this game, with the question standing
/// again and the memory about to give it.
fn declining() -> Table {
    let mut table = Table::new();
    table.ask();
    table.remember(2);
    assert!(table.duel().decline_target());
    assert_eq!(table.duel().take_outbox(), [nobody()]);
    table.wait(0.0);
    table.receive();
    assert_eq!(table.duel().answering(), Some(Given::No));
    table
}

/// A target clicked while the memory is about to say "don't" is what goes
/// out, and the "don't" is not.
#[test]
fn a_target_clicked_during_the_beat_beats_a_remembered_dont() {
    let mut table = declining();
    assert_eq!(table.wait(0.4), []);
    table.click(THEM);
    assert_eq!(table.wait(5.0), [at(THEM)]);

    // As soon as the question came it only picks, as it does without a memory.
    let mut table = declining();
    table.click(THEM);
    assert_eq!(table.wait(5.0), []);
    let action = table.duel().interaction.as_ref().unwrap().confirm();
    assert_eq!(action, Some(at(THEM)));

    let mut table = declining();
    assert_eq!(table.wait(5.0), [nobody()], "untouched it goes out");
}

/// Two at one player and one at another, sent by the run's own press: each
/// where it was aimed, and the one without a target is asked.
#[test]
fn a_run_sent_with_different_picks_sends_each_as_it_was_picked() {
    let mut table = Table::new();
    table.waiting(4);
    table.ask();
    for seat in [THEM, THIRD, THEM] {
        table.click(seat);
    }
    assert!(table.duel().send_the_run());
    assert_eq!(table.duel().take_outbox(), [at(THEM)]);
    for (left, given) in [(3, THIRD), (2, THEM)] {
        table.waiting(left);
        table.duel().receive_choice(question());
        assert_eq!(table.wait(0.0), [at(given)]);
    }
    table.waiting(1);
    table.duel().receive_choice(question());
    assert_eq!(table.wait(5.0), [], "nobody aimed the fourth");
}

/// Four times the same artifact is nothing: with one of four aimed, one goes
/// out, and the same press for four at one player is one message.
#[test]
fn a_run_sent_with_one_pick_sends_one_where_hits_do_not_add_up() {
    let (mut table, [relic, _]) = Table::scrapping();
    table.ask();
    table.duel().interaction.as_mut().unwrap().toggle(relic);
    assert!(table.duel().send_the_run());
    assert_eq!(
        table.duel().take_outbox(),
        [PlayerAction::ChooseObjects {
            objects: vec![relic]
        }]
    );
    table.waiting(3);
    let question = table.1.clone();
    table.duel().receive_choice(question);
    assert_eq!(table.wait(5.0), []);

    let mut table = Table::new();
    table.waiting(4);
    table.ask();
    for _ in 0..4 {
        table.click(THEM);
    }
    assert!(table.duel().send_the_run());
    assert!(matches!(
        table.duel().take_outbox()[..],
        [PlayerAction::ChooseTargetBatch { count: 4, .. }]
    ));
}

/// A table that remembers "at them" for this game, with the question
/// standing again and the memory about to give it.
fn aiming() -> Table {
    let mut table = Table::new();
    table.ask();
    table.remember(2);
    table.click(THEM);
    assert_eq!(table.wait(0.1), [at(THEM)]);
    table.receive();
    assert!(table.duel().recall.is_answering());
    table
}

/// Whoever asked to stop on the stack is asked: the answer lies there, and
/// the memory does not send it.
#[test]
fn a_stack_stop_and_a_marked_entry_hold_the_memory() {
    let mut table = aiming();
    table.duel().stack_stop_requested = true;
    assert_eq!(table.wait(5.0), []);
    let action = table.duel().interaction.as_ref().unwrap().confirm();
    assert_eq!(action, Some(at(THEM)));

    let mut table = aiming();
    let top = token(60, 0, "marked", 0, 0);
    table.duel().stack_selected = Some(top.id);
    table.duel().view.as_mut().unwrap().stack.push(top);
    assert_eq!(table.wait(5.0), []);
}

/// A frame that hangs does not eat the time the player has to stop it.
#[test]
fn a_frame_that_hangs_is_not_the_beat() {
    let mut table = aiming();
    assert_eq!(table.frame(3.0), []);
    assert_eq!(table.wait(0.3), []);
    assert_eq!(table.wait(0.4), [at(THEM)]);
}

/// "Always" was said about an ordinary trigger. Confirmed once where it
/// kills, it goes out once, and the next such trigger is asked again.
#[test]
fn one_confirmation_does_not_change_what_always_means() {
    let mut table = Table::new();
    table.ask();
    table.remember(3);
    assert!(table.duel().decline_target());
    table.duel().take_outbox();
    table.wait(0.0);
    let taught = table.kept();
    assert_eq!(taught.len(), 1);

    // Declining a hit that would kill: worth a question, every time.
    let mut board = view(4);
    board.battlefield.extend((10..14).map(ally));
    table.duel().receive_view(board);
    for _ in 0..2 {
        table.ask();
        assert_eq!(table.duel().why_asked(), Some(Why::Kills));
        assert!(table.duel().decline_target());
        assert_eq!(table.duel().take_outbox(), [nobody()]);
        table.wait(0.0);
        assert_eq!(table.kept(), taught);
    }
}

/// An opponent's answer that has resolved is still why the player might
/// answer otherwise; the next exchange is a new one.
#[test]
fn a_resolved_response_is_asked_about_until_the_stack_is_done_with() {
    let mut table = aiming();
    assert_eq!(table.wait(0.7), [at(THEM)]);
    let mut board = view(20);
    board.stack = vec![token(70, 0, "mine", 0, 0), token(71, 1, "theirs", 0, 0)];
    table.duel().receive_view(board);
    table.duel().receive_view(view(20));
    table.receive();
    assert_eq!(table.wait(5.0), []);
    assert_eq!(table.duel().why_asked(), Some(Why::Responded));

    table.duel().receive_choice(Pending::Priority {
        player: ME,
        legal: Box::default(),
    });
    table.wait(0.0);
    table.receive();
    assert!(table.duel().recall.is_answering());
}
