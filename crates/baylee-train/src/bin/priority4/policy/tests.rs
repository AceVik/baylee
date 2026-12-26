use super::*;
use crate::{Seat, Stats};
use baylee_core::ids::{CardIndex, PlayerId};
use baylee_core::mana::{ManaCost, ManaPayment};
use baylee_core::preset::AIProfile;
use baylee_gamehost::Session;
use baylee_train::{housedeck::HouseDeck, selfplay};

const ME: PlayerId = PlayerId::new(0);
const THEM: PlayerId = PlayerId::new(1);

fn id(slot: u32) -> ObjectId {
    ObjectId::new(slot, 0)
}

fn fixture() -> (PlayerView, Pending) {
    let deck = HouseDeck::named("victory").unwrap();
    let mut preset = selfplay::table(915, &deck, &deck, [AIProfile::STEADY; 2]);
    let mut land = preset.seats[0].deck[0];
    land.card = baylee_cards::decks::by_name("Island").unwrap();
    land.rule_print = None;
    preset.seats[0].starting_battlefield = vec![land];
    let session = Session::new(&preset).unwrap();
    let mut view = session.observe_view_with_context(ME);
    view.decision_player = Some(ME);
    let mut spell = view.battlefield[0].clone();
    spell.stack_item = Some(StackItem::Spell);
    spell.controller = THEM;
    spell.id = id(300);
    view.stack = vec![spell];
    let legal = LegalActions {
        can_pass: true,
        mana_abilities: vec![view.battlefield[0].id],
        ..LegalActions::default()
    };
    (
        view,
        Pending::Priority {
            player: ME,
            legal: Box::new(legal),
        },
    )
}

fn taught(key: Question, action: &PlayerAction) -> Policy {
    let mut model = Policy::default();
    for seed in [10, 10, 11, 11] {
        model.teach(seed, key, action);
    }
    model
}

#[test]
fn two_thousand_objects_stop_before_the_mark_or_when_it_vanishes() {
    let mut plan = Plan::new((0..2000).map(id), |i| i > 50).unwrap();
    assert_eq!(plan.mark, Some(id(50)));
    for length in (52..=2000).rev() {
        assert!(plan.advance((0..length).map(id)));
    }
    assert!(!plan.advance((0..51).map(id)));
    let mut cut = Plan::new((0..2000).map(id), |i| i > 50).unwrap();
    assert!(!cut.advance((0..50).map(id)));
    assert!(Plan::new((0..1).map(id), |_| false).is_none());
}

#[test]
fn a_single_order_reaches_the_last_spell_in_a_two_thousand_item_view() {
    let (mut view, pending) = fixture();
    let model = taught(
        question(&view, &pending).unwrap(),
        &PlayerAction::PassPriority,
    );
    let mut seat = Seat::default();
    let mut stats = Stats::default();
    let mut spell = view.stack[0].clone();
    view.stack[0].controller = ME;
    for i in 1..2000 {
        spell.id = id(300 + i);
        view.stack.push(spell.clone());
    }
    // Synthetic views exercise the whole proposal path, including the
    // model's choice of the mark and the opponent's priority frames.
    while view.stack.len() > 1 {
        seat.observe(&view);
        seat.compare(
            &view,
            &pending,
            &PlayerAction::PassPriority,
            &model,
            &mut stats,
        );
        view.decision_player = Some(THEM);
        seat.observe(&view);
        view.decision_player = Some(ME);
        view.stack.pop();
    }
    seat.observe(&view);
    assert_eq!(seat.propose(&view, &pending, &model, &mut stats), None);
    assert_eq!(stats.pass_to_mark, 1);
    assert_eq!(stats.continued, 1998);
    assert_eq!(stats.proposals, 1999);
    assert_eq!(stats.interrupted, 1);
}

#[test]
fn whole_stack_expires_on_empty_growth_or_replacement_at_equal_depth() {
    let new = || Plan::new((0..3).map(id), |_| true).unwrap();
    assert_eq!(new().mark, None);
    assert!(!new().advance(std::iter::empty()));
    assert!(!new().advance([id(0), id(1), ObjectId::new(2, 1)].into_iter()));
    let mut plan = new();
    assert!(plan.advance((0..2).map(id)));
    assert!(!plan.advance((0..3).map(id)));
}

#[test]
fn a_single_seed_or_one_counterexample_prevents_the_order() {
    let (view, pending) = fixture();
    let key = question(&view, &pending).unwrap();
    let mut model = Policy::default();
    for _ in 0..2000 {
        model.teach(10, key, &PlayerAction::PassPriority);
    }
    assert_eq!(model.predict(key), None);
    model.teach(11, key, &PlayerAction::PassPriority);
    assert_eq!(model.predict(key), Some(PlayerAction::PassPriority));
    model.teach(
        12,
        key,
        &PlayerAction::ActivateManaAbility { source: id(1) },
    );
    assert_eq!(model.predict(key), None);
}

#[test]
fn passive_opponent_frame_keeps_mark_but_mark_must_wake() {
    let (mut view, pending) = fixture();
    let key = question(&view, &pending).unwrap();
    let mut stop = view.stack[0].clone();
    stop.controller = ME;
    stop.id = id(301);
    view.stack.insert(0, stop);
    let model = taught(key, &PlayerAction::PassPriority);
    let mut seat = Seat::default();
    let mut stats = Stats::default();
    seat.observe(&view);
    assert_eq!(
        seat.propose(&view, &pending, &model, &mut stats),
        Some(PlayerAction::PassPriority)
    );
    assert_eq!(stats.pass_to_mark, 1);
    view.decision_player = Some(THEM);
    seat.observe(&view);
    assert!(seat.plan.is_some());
    view.decision_player = Some(ME);
    view.stack.pop();
    seat.observe(&view);
    assert!(seat.wake);
    assert_eq!(seat.propose(&view, &pending, &model, &mut stats), None);
}

#[test]
fn prepayment_casting_control_and_a_new_counterspell_cannot_reuse_a_pass() {
    let (mut view, mut pending) = fixture();
    let key = question(&view, &pending).unwrap();
    let model = taught(key, &PlayerAction::PassPriority);
    view.owed = Some(ManaPayment::Fixed(ManaCost::ZERO));
    assert!(question(&view, &pending).is_none());
    view.owed = None;
    view.casting = Some(id(400));
    assert!(question(&view, &pending).is_none());
    view.casting = None;
    view.announced_cast = Some(id(400));
    assert!(question(&view, &pending).is_none());
    view.announced_cast = None;
    view.decision_player = Some(THEM);
    assert!(question(&view, &pending).is_none());
    view.decision_player = Some(ME);
    let Pending::Priority { legal, .. } = &mut pending else {
        unreachable!()
    };
    legal.payable.push(id(400));
    assert!(model.predict(question(&view, &pending).unwrap()).is_none());
}

#[test]
fn standing_answers_require_same_turn_ability_and_authorized_prompt() {
    let (mut view, _) = fixture();
    let source = AbilityRef::new(CardIndex::new(7), 2);
    let ask = |prompt, source| Pending::YesNo {
        player: ME,
        prompt,
        source,
    };
    let pending = ask(YesNoPrompt::MayDo, Some(source));
    let key = question(&view, &pending).unwrap();
    assert!(question(&view, &ask(YesNoPrompt::MayDo, None)).is_none());
    assert!(question(&view, &ask(YesNoPrompt::ManaAnyType, Some(source))).is_none());
    for yes in [true, false] {
        let action = PlayerAction::YesNo(yes);
        let mut model = taught(key, &action);
        let mut seat = Seat::default();
        let mut stats = Stats::default();
        seat.observe(&view);
        seat.compare(&view, &pending, &action, &model, &mut stats);
        assert_eq!(stats.proposals, 0);
        assert_eq!(
            seat.propose(&view, &pending, &model, &mut stats),
            Some(action)
        );
        let other = ask(YesNoPrompt::MayDo, Some(AbilityRef::new(source.card, 3)));
        assert_eq!(seat.propose(&view, &other, &model, &mut stats), None);
        view.turn += 1;
        seat.observe(&view);
        assert_eq!(seat.propose(&view, &pending, &model, &mut stats), None);
        model.teach(42, key, &PlayerAction::YesNo(!yes));
        assert_eq!(model.predict(key), None);
    }
}
