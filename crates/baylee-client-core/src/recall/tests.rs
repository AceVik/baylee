//! The memory's rules, on the two cards that asked for them: Hagra
//! Diabolist ("you may have target player lose life equal to the number of
//! Allies you control") and Tuktuk Scrapper ("you may destroy target
//! artifact").

use super::kept::MAX_KEPT;
use super::run::{Order, Plan};
use super::verdict::{Given, Question, Situation, Verdict, Why, question, verdict};
use super::*;
use crate::automation::AbilityOrder;
use crate::interaction::{Interaction, Pick, Series};
use crate::test_support::{ViewBuilder, statics, token};
use baylee_cards_dsl::Amount;
use baylee_core::generated::index;
use baylee_engine::choice::{Pending, StandingAnswer, TargetPrompt, YesNoPrompt};
use baylee_view::{
    CardIdentity, PlayerView, PublicObject, RulesFace, StackItem, StackText, TargetingContext,
};

const ME: PlayerId = PlayerId::new(0);
const THEM: PlayerId = PlayerId::new(1);
const THIRD: PlayerId = PlayerId::new(2);

const fn hagra() -> Subject {
    Subject::Card(AbilityRef::new(index::HAGRA_DIABOLIST, 0))
}

const fn tuktuk() -> Subject {
    Subject::Card(AbilityRef::new(index::TUKTUK_SCRAPPER, 0))
}

fn permanent(slot: u32, controller: u8, card: CardIndex) -> PublicObject {
    let mut object = token(slot, controller, "permanent", 0, 0);
    object.card = Some(CardIdentity {
        index: card,
        print: baylee_core::ids::PrintRef::new(0),
        face: 0,
    });
    object
}

fn ask(card: CardIndex, seats: u8, board: Vec<PublicObject>) -> (PlayerView, Interaction) {
    let line = baylee_cards::lines::ability_line(card, 0, 0).expect("printed");
    let ids = board.iter().map(|o| o.id).collect();
    let mut view = ViewBuilder::new(seats).with_battlefield(1, board).build();
    for seat in &mut view.seats {
        seat.life = 20;
    }
    let mut source = token(2, 0, "source", 2, 2);
    source.rules = Some(RulesFace { card, face: 0 });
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
    let players = view.seats.iter().map(|s| s.player).collect();
    let i = Interaction::new(
        Pending::ChooseTargets {
            player: ME,
            options: ids,
            player_options: players,
            min: 0,
            max: 1,
            reason: TargetPrompt::Targets,
        },
        ME,
    );
    (view, i)
}

fn allies(n: i64) -> impl Fn(&Amount) -> Option<i64> {
    move |_: &Amount| Some(n)
}

/// Remembers an answer to the question that stands, as the chip does.
fn teach(
    memory: &mut (Session, Kept),
    situation: &Situation<'_>,
    i: &Interaction,
    given: Given,
    span: Span,
) {
    let asked = question_of(situation, i);
    let entry = Entry {
        answer: situation.keep(given, span),
        seen: situation.seen(i, asked, given),
        ..Entry::empty(asked.subject, span)
    };
    memory.0.learn(&mut memory.1, 3, entry);
}

fn question_of(situation: &Situation<'_>, i: &Interaction) -> Question {
    question(situation.view(), i).expect("the memory knows this question")
}

fn says(memory: &(Session, Kept), situation: &Situation<'_>, i: &Interaction) -> Verdict {
    let asked = question_of(situation, i);
    verdict(
        situation,
        i,
        asked,
        memory.0.current(&memory.1, 3, asked.subject),
        memory.0.is_paused(3),
    )
}

fn put_on_stack(view: &mut PlayerView, slot: u32, controller: u8, aimed: PlayerId) {
    let mut item = token(slot, controller, "trigger", 0, 0);
    item.stack_item = Some(StackItem::Ability {
        source: ObjectId::new(2, 0),
        ability: Some(AbilityRef::new(index::HAGRA_DIABOLIST, 0)),
        text: None,
        rules: None,
        token: None,
    });
    item.targets = vec![baylee_core::ids::TargetRef::Player(aimed)];
    view.stack.push(item);
}

#[test]
fn the_same_target_is_given_again_and_nothing_is_without_teaching() {
    let (view, i) = ask(index::HAGRA_DIABOLIST, 3, vec![]);
    let count = allies(4);
    let now = Situation::new(&view, None, &count);
    let mut memory = Default::default();
    assert_eq!(says(&memory, &now, &i), Verdict::Ask);
    let them = Given::Target(Pick::Seat(THEM));
    teach(&mut memory, &now, &i, them, Span::Game);
    assert_eq!(says(&memory, &now, &i), Verdict::Give(them));
}

/// Where nobody can count what it takes, nobody can say whether it kills.
#[test]
fn an_amount_that_cannot_be_counted_is_asked() {
    let (view, i) = ask(index::HAGRA_DIABOLIST, 2, vec![]);
    let (four, unknown) = (allies(4), |_: &Amount| None);
    let mut memory = Default::default();
    let them = Given::Target(Pick::Seat(THEM));
    teach(
        &mut memory,
        &Situation::new(&view, None, &four),
        &i,
        them,
        Span::Always,
    );
    assert_eq!(
        says(&memory, &Situation::new(&view, None, &unknown), &i),
        Verdict::Suggest {
            given: Some(them),
            why: Why::Uncounted
        }
    );
    assert!(!Why::Uncounted.teaches());
}

/// Four triggers of six each at twenty life: the fourth is the one that ends
/// it, and that one is the player's to give.
#[test]
fn the_hit_that_kills_is_asked_and_so_is_the_one_that_no_longer_does() {
    let (mut view, i) = ask(index::HAGRA_DIABOLIST, 2, vec![]);
    let six = allies(6);
    let mut memory = Default::default();
    let them = Given::Target(Pick::Seat(THEM));
    teach(
        &mut memory,
        &Situation::new(&view, None, &six),
        &i,
        them,
        Span::Always,
    );
    for slot in 40..43 {
        assert_eq!(
            says(&memory, &Situation::new(&view, None, &six), &i),
            Verdict::Give(them)
        );
        put_on_stack(&mut view, slot, 0, THEM);
    }
    let lethal = Situation::new(&view, None, &six);
    assert_eq!(
        says(&memory, &lethal, &i),
        Verdict::Suggest {
            given: Some(them),
            why: Why::Kills
        }
    );
    // Taught as the killing blow, it asks where it is none.
    let mut other = Default::default();
    teach(&mut other, &lethal, &i, them, Span::Always);
    assert_eq!(says(&other, &lethal, &i), Verdict::Give(them));
    view.stack.clear();
    let harmless = Situation::new(&view, None, &six);
    assert_eq!(
        says(&other, &harmless, &i),
        Verdict::Suggest {
            given: Some(them),
            why: Why::KillsNoMore
        }
    );
}

#[test]
fn saying_it_again_covers_both_situations_in_this_game_and_teaches_nothing_for_good() {
    let taught = |span| Entry {
        answer: Some(Answer::Yes),
        ..Entry::empty(hagra(), span)
    };
    let lethal = Seen {
        kills: Kills::Yes,
        ..Seen::default()
    };
    for span in [Span::Turn, Span::Game] {
        let both = taught(span).confirmed(lethal).expect("for this game");
        assert!(both.seen.kills.covers(true) && both.seen.kills.covers(false));
    }
    for span in [Span::Deck, Span::Always] {
        assert_eq!(taught(span).confirmed(lethal), None, "it was said for once");
    }
    assert!(Why::Kills.teaches() && !Why::Paused.teaches() && !Why::CostsYou.teaches());
}

#[test]
fn a_target_that_left_and_one_that_changed_sides_are_the_players_to_choose() {
    let ring = permanent(11, 1, index::SOL_RING);
    let stone = permanent(12, 1, index::MIND_STONE);
    let (mut view, i) = ask(index::TUKTUK_SCRAPPER, 2, vec![ring.clone(), stone]);
    let count = allies(2);
    let mut memory = Default::default();
    let it = Given::Target(Pick::Object(ring.id));
    teach(
        &mut memory,
        &Situation::new(&view, None, &count),
        &i,
        it,
        Span::Game,
    );
    view.battlefield[0].controller = ME;
    assert_eq!(
        says(&memory, &Situation::new(&view, None, &count), &i),
        Verdict::Suggest {
            given: Some(it),
            why: Why::OwnSide
        }
    );
    view.battlefield[0].controller = THEM;
    let without = Interaction::new(
        Pending::ChooseTargets {
            player: ME,
            options: vec![ObjectId::new(12, 0)],
            player_options: vec![],
            min: 0,
            max: 1,
            reason: TargetPrompt::Targets,
        },
        ME,
    );
    assert_eq!(
        says(&memory, &Situation::new(&view, None, &count), &without),
        Verdict::Suggest {
            given: None,
            why: Why::Gone
        }
    );
}

#[test]
fn an_opponents_answer_on_the_stack_stops_it() {
    let (mut view, i) = ask(index::HAGRA_DIABOLIST, 2, vec![]);
    let count = allies(1);
    let mut memory = Default::default();
    let them = Given::Target(Pick::Seat(THEM));
    teach(
        &mut memory,
        &Situation::new(&view, None, &count),
        &i,
        them,
        Span::Turn,
    );
    view.stack.push(token(50, 1, "a response", 0, 0));
    assert_eq!(
        says(&memory, &Situation::new(&view, None, &count), &i),
        Verdict::Suggest {
            given: Some(them),
            why: Why::Response
        }
    );
}

#[test]
fn a_controlled_player_is_not_answered_for_and_a_pause_holds_for_the_turn() {
    let (mut view, i) = ask(index::HAGRA_DIABOLIST, 2, vec![]);
    let count = allies(1);
    let mut memory: (Session, Kept) = Default::default();
    let them = Given::Target(Pick::Seat(THEM));
    teach(
        &mut memory,
        &Situation::new(&view, None, &count),
        &i,
        them,
        Span::Game,
    );
    memory.0.pause(3, true);
    let suggested = |why| Verdict::Suggest {
        given: Some(them),
        why,
    };
    assert_eq!(
        says(&memory, &Situation::new(&view, None, &count), &i),
        suggested(Why::Paused)
    );
    assert!(!memory.0.is_paused(4), "the next turn it speaks again");
    memory.0.pause(3, false);
    view.awaiting = Some(ME);
    view.decision_player = Some(THEM);
    assert_eq!(
        says(&memory, &Situation::new(&view, None, &count), &i),
        suggested(Why::OtherChooser)
    );
}

/// "The opponent" is one player at a table of two and nobody in particular
/// at a table of three: no seat is remembered into another game.
#[test]
fn a_target_kept_for_other_games_is_one_that_means_something_there() {
    let count = allies(1);
    let them = Given::Target(Pick::Seat(THEM));
    let (two, i) = ask(index::HAGRA_DIABOLIST, 2, vec![]);
    let duel = Situation::new(&two, None, &count);
    assert_eq!(
        duel.keep(them, Span::Always),
        Some(Answer::Aim(Aim::OnlyOpponent))
    );
    assert_eq!(duel.spans(them, true), Span::ALL);
    let mut memory = Default::default();
    teach(&mut memory, &duel, &i, them, Span::Always);

    let (mut three, i) = ask(index::HAGRA_DIABOLIST, 3, vec![]);
    let table = Situation::new(&three, None, &count);
    assert_eq!(table.keep(them, Span::Always), None);
    assert_eq!(table.spans(them, true), [Span::Turn, Span::Game]);
    assert_eq!(
        table.spans(Given::Target(Pick::Seat(ME)), false),
        [Span::Turn, Span::Game, Span::Always]
    );
    assert_eq!(
        says(&memory, &table, &i),
        Verdict::Suggest {
            given: None,
            why: Why::Several
        }
    );
    three.seats[2].loss = Some(baylee_view::LossCause::Life);
    assert_eq!(
        says(&memory, &Situation::new(&three, None, &count), &i),
        Verdict::Give(them),
        "with one of them out there is only one opponent again"
    );
    assert_eq!(THIRD, three.seats[2].player);
}

/// A teammate is not "the opponent", and a permanent of theirs is not one
/// to destroy unasked.
#[test]
fn a_teammate_counts_as_the_players_own_side() {
    let (view, i) = ask(
        index::TUKTUK_SCRAPPER,
        3,
        vec![permanent(11, 1, index::SOL_RING)],
    );
    let mut table = statics(0);
    table.seats[0].team = Some(1);
    let mut partner = table.seats[0].clone();
    partner.player = THEM;
    table.seats.push(partner);
    let count = allies(1);
    let team = Situation::new(&view, Some(&table), &count);
    assert!(team.is_own(Pick::Seat(THEM)));
    assert!(team.is_own(Pick::Object(ObjectId::new(11, 0))));
    // An opponent's when it was taught, and the partner's now.
    let entry = Entry {
        answer: Some(Answer::Aim(Aim::Object(ObjectId::new(11, 0)))),
        seen: Seen {
            of: Some(PlayerId::new(2)),
            ..Seen::default()
        },
        ..Entry::empty(tuktuk(), Span::Game)
    };
    assert_eq!(
        verdict(&team, &i, question_of(&team, &i), Some(&entry), false),
        Verdict::Suggest {
            given: Some(Given::Target(Pick::Object(ObjectId::new(11, 0)))),
            why: Why::OwnSide
        }
    );
}

#[test]
fn a_card_is_found_again_in_another_game_while_there_is_one_of_it() {
    let count = allies(1);
    let (first, i) = ask(
        index::TUKTUK_SCRAPPER,
        2,
        vec![permanent(11, 1, index::SOL_RING)],
    );
    let mut memory = Default::default();
    let ring = Given::Target(Pick::Object(ObjectId::new(11, 0)));
    teach(
        &mut memory,
        &Situation::new(&first, None, &count),
        &i,
        ring,
        Span::Always,
    );
    let (next, i) = ask(
        index::TUKTUK_SCRAPPER,
        2,
        vec![
            permanent(70, 1, index::MIND_STONE),
            permanent(71, 1, index::SOL_RING),
        ],
    );
    assert_eq!(
        says(&memory, &Situation::new(&next, None, &count), &i),
        Verdict::Give(Given::Target(Pick::Object(ObjectId::new(71, 0))))
    );
    let (twice, i) = ask(
        index::TUKTUK_SCRAPPER,
        2,
        vec![
            permanent(70, 1, index::SOL_RING),
            permanent(71, 1, index::SOL_RING),
        ],
    );
    assert_eq!(
        says(&memory, &Situation::new(&twice, None, &count), &i),
        Verdict::Suggest {
            given: None,
            why: Why::Several
        }
    );
}

#[test]
fn the_shortest_span_speaks_and_new_words_replace_what_they_outlast() {
    let mut session = Session::default();
    let mut kept = Kept::default();
    let entry = |span, answer| Entry {
        answer: Some(answer),
        ..Entry::empty(hagra(), span)
    };
    assert!(session.learn(&mut kept, 1, entry(Span::Always, Answer::Yes)));
    assert!(
        !session.learn(&mut kept, 1, entry(Span::Turn, Answer::No)),
        "a word for this turn is not the account's"
    );
    let now = |s: &Session, k: &Kept, turn| s.current(k, turn, hagra()).and_then(|e| e.answer);
    assert_eq!(now(&session, &kept, 1), Some(Answer::No));
    assert_eq!(now(&session, &kept, 2), Some(Answer::Yes));
    session.learn(&mut kept, 1, entry(Span::Always, Answer::No));
    assert_eq!(
        session.listed(&kept, 1).len(),
        1,
        "one line for one ability"
    );
    session.forget(&mut kept, hagra());
    assert!(session.listed(&kept, 1).is_empty());
}

#[test]
fn what_is_kept_for_a_deck_speaks_only_with_that_deck() {
    let mut kept = Kept::default();
    let mut session = Session {
        deck: Some("one".into()),
        ..Session::default()
    };
    session.learn(
        &mut kept,
        1,
        Entry {
            answer: Some(Answer::No),
            ..Entry::empty(tuktuk(), Span::Deck)
        },
    );
    assert!(session.current(&kept, 1, tuktuk()).is_some());
    session.deck = Some("two".into());
    assert!(session.current(&kept, 1, tuktuk()).is_none());
    session.forget(&mut kept, tuktuk());
    assert_eq!(
        kept.len(),
        1,
        "another deck's word is not this deck's to drop"
    );
    session.deck = None;
    session.learn(
        &mut kept,
        1,
        Entry {
            answer: Some(Answer::No),
            ..Entry::empty(hagra(), Span::Deck)
        },
    );
    assert_eq!(
        kept.len(),
        1,
        "without a deck to name it stays in this game"
    );
    assert_eq!(
        session.current(&kept, 1, hagra()).map(|e| e.span),
        Some(Span::Game)
    );
}

#[test]
fn a_kept_line_survives_being_written_and_a_strange_one_costs_only_itself() {
    let mut kept = Kept::default();
    let answers = [
        Answer::Yes,
        Answer::No,
        Answer::Aim(Aim::Myself),
        Answer::Aim(Aim::OnlyOpponent),
        Answer::Aim(Aim::Card {
            card: index::SOL_RING,
            mine: false,
        }),
    ];
    for (n, answer) in answers.into_iter().enumerate() {
        kept.push(Entry {
            answer: Some(answer),
            pass: n == 1,
            deck: (n == 2).then(|| "deck".to_owned()),
            seen: Seen {
                kills: [Kills::No, Kills::Yes, Kills::Either][n % 3],
                opposed: n == 0,
                of: None,
            },
            ..Entry::empty(
                Subject::Card(AbilityRef::new(index::HAGRA_DIABOLIST, n as u32)),
                if n == 2 { Span::Deck } else { Span::Always },
            )
        });
    }
    let text = serde_json::to_string(&kept).unwrap();
    assert_eq!(serde_json::from_str::<Kept>(&text).unwrap(), kept);
    let strange = r#"[{"k":"c1.0","a":"maybe"},7,{"k":"?"},{"k":"c1.0","a":"no"},{"k":"c2.0"}]"#;
    assert_eq!(serde_json::from_str::<Kept>(strange).unwrap().len(), 1);
}

#[test]
fn the_kept_part_is_bounded_and_the_newest_stays() {
    let mut kept = Kept::default();
    for n in 0..MAX_KEPT + 5 {
        kept.push(line(n));
    }
    assert_eq!(kept.len(), MAX_KEPT);
    let last = kept.entries().next_back().expect("full");
    assert_eq!(
        last.subject,
        Subject::Card(AbilityRef::new(index::SOL_RING, (MAX_KEPT + 4) as u32))
    );
}

#[test]
fn an_older_clients_standing_answers_move_in_and_keep_their_meaning() {
    let ability = AbilityRef::new(index::HAGRA_DIABOLIST, 0);
    let mut old = vec![AbilityOrder {
        ability,
        pass: true,
        answer: Some(StandingAnswer::Yes),
    }];
    let mut kept = Kept::default();
    kept.adopt(&mut old);
    assert!(old.is_empty());
    let session = Session::default();
    let entry = session.current(&kept, 1, hagra()).expect("moved in");
    assert_eq!(entry.answer, Some(Answer::Yes));
    assert!(
        entry.pass && !entry.seen.opposed,
        "a response is asked about"
    );
    assert_eq!(session.passes(&kept, 1), [ability]);
}

#[test]
fn the_stack_panel_edits_the_same_entries_and_the_pause_lets_no_pass_through() {
    let mut session = Session::default();
    let mut kept = Kept::default();
    assert!(!session.edit(&mut kept, 1, hagra(), Edit::TogglePass));
    assert_eq!(session.passes(&kept, 1).len(), 1);
    assert!(session.edit(&mut kept, 1, hagra(), Edit::Span(Span::Always)));
    assert_eq!((kept.len(), session.passes(&kept, 1).len()), (1, 1));
    session.pause(1, true);
    assert!(session.passes(&kept, 1).is_empty());
    session.pause(1, false);
    session.edit(&mut kept, 1, hagra(), Edit::Answer(Some(Answer::No)));
    let entry = session.shown(&kept, 1, hagra());
    assert!(entry.pass && entry.answer == Some(Answer::No) && entry.span == Span::Always);
    // A span chosen before the answer is the span the answer gets.
    session.edit(&mut kept, 1, tuktuk(), Edit::Span(Span::Turn));
    session.edit(&mut kept, 1, tuktuk(), Edit::Answer(Some(Answer::Yes)));
    assert_eq!(session.shown(&kept, 1, tuktuk()).span, Span::Turn);
}

/// A seat stays in its game however long the player asks for.
#[test]
fn a_seat_is_never_moved_into_another_game() {
    let mut session = Session::default();
    let mut kept = Kept::default();
    session.learn(
        &mut kept,
        1,
        Entry {
            answer: Some(Answer::Aim(Aim::Seat(THEM))),
            ..Entry::empty(hagra(), Span::Turn)
        },
    );
    session.edit(&mut kept, 1, hagra(), Edit::Span(Span::Always));
    assert!(kept.is_empty());
    assert_eq!(session.shown(&kept, 1, hagra()).span, Span::Game);
}

#[test]
fn a_may_is_measured_by_what_its_yes_does() {
    let (mut view, _) = ask(index::HAGRA_DIABOLIST, 2, vec![]);
    view.targeting = None;
    // The first card of the pool whose yes draws a card.
    let (card, ability) = baylee_cards::all()
        .find_map(|card| {
            card.abilities.iter().enumerate().find_map(|(n, ability)| {
                let reading = crate::triggerorder::facts::Reading {
                    me: ME,
                    allies: &[],
                    opponents: &[THEM],
                    event_player: None,
                    event_amount: None,
                };
                crate::triggerorder::facts::of_yes(ability, &reading)?
                    .changes
                    .iter()
                    .any(|c| c.who == ME && c.what == crate::triggerorder::facts::Total::Draws(1))
                    .then_some(())
                    .filter(|()| !crate::triggerorder::facts::yes_is_uncounted(ability, &reading))
                    .map(|()| (card.index, u32::try_from(n).unwrap()))
            })
        })
        .expect("the pool has optional draws");
    let i = Interaction::new(
        Pending::YesNo {
            player: ME,
            prompt: YesNoPrompt::MayDo,
            source: Some(AbilityRef::new(card, ability)),
        },
        ME,
    );
    let count = allies(1);
    let mut memory = Default::default();
    view.seats[0].library_count = 5;
    teach(
        &mut memory,
        &Situation::new(&view, None, &count),
        &i,
        Given::Yes,
        Span::Always,
    );
    assert_eq!(
        says(&memory, &Situation::new(&view, None, &count), &i),
        Verdict::Give(Given::Yes)
    );
    view.seats[0].library_count = 0;
    assert_eq!(
        says(&memory, &Situation::new(&view, None, &count), &i),
        Verdict::Suggest {
            given: Some(Given::Yes),
            why: Why::CostsYou
        }
    );
}

#[test]
fn a_second_trigger_does_not_aim_at_what_the_first_already_destroys() {
    let ring = permanent(11, 1, index::SOL_RING);
    let (mut view, i) = ask(index::TUKTUK_SCRAPPER, 2, vec![ring.clone()]);
    let count = allies(1);
    let mut memory = Default::default();
    teach(
        &mut memory,
        &Situation::new(&view, None, &count),
        &i,
        Given::Target(Pick::Object(ring.id)),
        Span::Turn,
    );
    let mut first = token(40, 0, "trigger", 0, 0);
    first.stack_item = Some(StackItem::Ability {
        source: ObjectId::new(2, 0),
        ability: Some(AbilityRef::new(index::TUKTUK_SCRAPPER, 0)),
        text: None,
        rules: None,
        token: None,
    });
    first.targets = vec![crate::test_support::target(ring.id)];
    view.stack.push(first);
    assert_eq!(
        says(&memory, &Situation::new(&view, None, &count), &i),
        Verdict::Suggest {
            given: None,
            why: Why::Spent
        }
    );
}

#[test]
fn a_run_is_given_one_by_one_and_ends_where_it_no_longer_fits() {
    let (view, mut i) = ask(
        index::TUKTUK_SCRAPPER,
        2,
        vec![
            permanent(11, 1, index::SOL_RING),
            permanent(12, 1, index::MIND_STONE),
        ],
    );
    let asked = question(&view, &i);
    assert!(i.open_series(Series {
        waiting: 4,
        repeat: false
    }));
    for slot in [11, 12] {
        i.toggle(ObjectId::new(slot, 0));
    }
    let rest = i.rest_of_series().iter().map(|p| Given::Target(*p));
    let mut plan = Plan::new(tuktuk(), 3, rest.chain([Given::No])).expect("two more");
    let (other, unrelated) = ask(index::HAGRA_DIABOLIST, 2, vec![]);
    assert_eq!(
        plan.give(question(&other, &unrelated), &unrelated, 3),
        None,
        "another card's trigger between them is the player's"
    );
    let stone = Given::Target(Pick::Object(ObjectId::new(12, 0)));
    assert_eq!(plan.give(asked, &i, 3), Some(stone));
    assert!(!plan.is_over());
    assert_eq!(plan.give(asked, &i, 3), Some(Given::No));
    assert!(plan.is_over());

    let gone = Pick::Object(ObjectId::new(99, 0));
    let mut stale = Plan::new(tuktuk(), 3, [Given::Target(gone), stone]).unwrap();
    assert_eq!(stale.give(asked, &i, 3), None);
    assert!(stale.is_over(), "the player takes over from there");

    let priority = Interaction::new(
        Pending::Priority {
            player: ME,
            legal: Box::default(),
        },
        ME,
    );
    let mut plan = Plan::new(tuktuk(), 3, [stone]).unwrap();
    assert_eq!(plan.give(None, &priority, 3), None);
    assert!(plan.is_over(), "every trigger is on the stack");

    let mut plan = Plan::new(tuktuk(), 3, [stone]).unwrap();
    assert_eq!(plan.give(asked, &i, 4), None);
    assert!(plan.is_over(), "it was about the last turn");
}

/// What the player put last goes on the stack first, and the other card's
/// triggers between them do not count.
#[test]
fn the_answered_order_says_how_many_of_a_kind_still_wait() {
    let row = |handle: u32, card: CardIndex, asks_targets: bool| baylee_view::OrderedTrigger {
        handle: ObjectId::new(handle, 0),
        item: StackItem::Ability {
            source: ObjectId::new(100, 0),
            ability: Some(AbilityRef::new(card, 0)),
            text: None,
            rules: None,
            token: None,
        },
        name: "A card".into(),
        twin: handle,
        about_object: None,
        about_name: None,
        about_player: None,
        amount: None,
        asks_targets,
        modal: false,
    };
    let rows = [
        row(1, index::HAGRA_DIABOLIST, true),
        row(2, index::HAGRA_DIABOLIST, true),
        row(3, index::TUKTUK_SCRAPPER, true),
        row(4, index::HAGRA_DIABOLIST, true),
        row(5, index::ONDU_CLERIC, false),
    ];
    let top_first: Vec<ObjectId> = [1, 3, 2, 5, 4].map(|n| ObjectId::new(n, 0)).into();
    let mut order = Order::answered(&rows, &top_first, 3);
    let mut late = order.clone();
    assert_eq!(order.arrive(hagra(), 3), 3);
    assert_eq!(order.arrive(hagra(), 3), 2);
    assert_eq!(order.arrive(tuktuk(), 3), 1);
    assert_eq!(order.arrive(hagra(), 3), 1);
    assert_eq!(order.arrive(hagra(), 3), 1, "one nobody ordered is one");
    assert_eq!(late.arrive(hagra(), 4), 1, "the order was the last turn's");
}

fn line(n: usize) -> Entry {
    Entry {
        pass: true,
        ..Entry::empty(
            Subject::Card(AbilityRef::new(index::SOL_RING, n as u32)),
            Span::Always,
        )
    }
}

/// Full, the memory gives up what has gone longest without a use, and all of
/// it leaves the other preferences more than half of what a gateway takes.
#[test]
fn a_full_memory_gives_up_the_line_longest_unused() {
    let mut kept = Kept::default();
    for n in 0..MAX_KEPT {
        kept.push(line(n));
    }
    assert!(kept.used(&line(0)));
    assert!(
        !kept.used(&line(0)),
        "it is among the newest: no second save"
    );
    assert!(!kept.used(&line(MAX_KEPT + 1)), "it is not there");
    kept.push(line(MAX_KEPT));
    let has = |n| kept.entries().any(|e| e.subject == line(n).subject);
    assert_eq!(kept.len(), MAX_KEPT);
    assert!(has(0) && !has(1) && has(2) && has(MAX_KEPT));

    let mut long = Kept::default();
    for n in 0..MAX_KEPT {
        long.push(Entry {
            answer: Some(Answer::Aim(Aim::Card {
                card: CardIndex::new(65_535),
                mine: false,
            })),
            deck: Some("01234567-89ab-7def-8123-456789abcdef".into()),
            seen: Seen {
                kills: Kills::Yes,
                opposed: true,
                of: None,
            },
            span: Span::Deck,
            ..line(n)
        });
    }
    let bytes = serde_json::to_string(&long).unwrap().len();
    assert!(bytes <= 8 * 1024, "{bytes} bytes");
}

/// An artifact that went from one opponent to another is another target, and
/// so is one of the player's own that somebody took.
#[test]
fn a_target_with_another_controller_is_asked_about_whoever_it_is() {
    let (mut view, i) = ask(
        index::TUKTUK_SCRAPPER,
        3,
        vec![permanent(11, 1, index::SOL_RING)],
    );
    let count = allies(2);
    let it = Given::Target(Pick::Object(ObjectId::new(11, 0)));
    for (was, is) in [(THEM, PlayerId::new(2)), (ME, THEM)] {
        view.battlefield[0].controller = was;
        let mut memory = Default::default();
        teach(
            &mut memory,
            &Situation::new(&view, None, &count),
            &i,
            it,
            Span::Game,
        );
        assert_eq!(
            says(&memory, &Situation::new(&view, None, &count), &i),
            Verdict::Give(it)
        );
        view.battlefield[0].controller = is;
        assert_eq!(
            says(&memory, &Situation::new(&view, None, &count), &i),
            Verdict::Suggest {
                given: Some(it),
                why: Why::OtherController
            }
        );
    }
    assert!(Why::OtherController.teaches());
}

/// A response counts after it has resolved as well, for an answer said in
/// the stack panel like for every other.
#[test]
fn a_response_that_has_resolved_still_stops_it() {
    let (view, i) = ask(index::HAGRA_DIABOLIST, 2, vec![]);
    let count = allies(1);
    let mut taught = Default::default();
    let them = Given::Target(Pick::Seat(THEM));
    teach(
        &mut taught,
        &Situation::new(&view, None, &count),
        &i,
        them,
        Span::Game,
    );
    let mut said: (Session, Kept) = Default::default();
    said.0
        .edit(&mut said.1, 3, hagra(), Edit::Answer(Some(Answer::No)));
    for (memory, given) in [(taught, them), (said, Given::No)] {
        let now = Situation::new(&view, None, &count);
        assert_eq!(says(&memory, &now, &i), Verdict::Give(given));
        assert_eq!(
            says(&memory, &now.answered(true), &i),
            Verdict::Suggest {
                given: Some(given),
                why: Why::Responded
            }
        );
    }
}

#[test]
fn an_answer_is_what_an_opponent_puts_on_top_of_the_players_own() {
    let mut view = crate::test_support::ViewBuilder::new(2).build();
    let alone = |a, b| a == b;
    let mut heard = responses::Responses::default();
    // Their own spell, and the player's trigger on top of it.
    view.stack.push(token(50, 1, "their spell", 0, 0));
    view.stack.push(token(51, 0, "my trigger", 0, 0));
    heard.see(&view, alone);
    assert!(!heard.heard());
    view.stack.push(token(52, 1, "their response", 0, 0));
    heard.see(&view, alone);
    view.stack.clear();
    heard.see(&view, alone);
    assert!(heard.heard(), "it has resolved, and it was there");
    heard.settle();
    assert!(!heard.heard());

    view.stack = vec![token(53, 0, "mine", 0, 0), token(54, 1, "theirs", 0, 0)];
    heard.see(&view, alone);
    assert!(heard.heard());
    view.stack.clear();
    view.turn += 1;
    heard.see(&view, alone);
    assert!(!heard.heard(), "another turn");
}

/// What the client cannot read it cannot weigh: a yes and a no to it are the
/// player's.
#[test]
fn a_may_nobody_can_read_is_asked() {
    let (mut view, _) = ask(index::HAGRA_DIABOLIST, 2, vec![]);
    view.targeting = None;
    let i = Interaction::new(
        Pending::YesNo {
            player: ME,
            prompt: YesNoPrompt::MayDo,
            source: Some(AbilityRef::new(index::ELVISH_VISIONARY, 0)),
        },
        ME,
    );
    let count = allies(1);
    let now = Situation::new(&view, None, &count);
    for given in [Given::Yes, Given::No] {
        let mut memory = Default::default();
        teach(&mut memory, &now, &i, given, Span::Always);
        assert_eq!(
            says(&memory, &now, &i),
            Verdict::Suggest {
                given: Some(given),
                why: Why::Uncounted
            }
        );
    }
}

/// Most of the pool's "you may" can be read, or the memory would answer
/// next to none of them.
#[test]
fn most_mays_of_the_pool_can_be_weighed() {
    use crate::triggerorder::facts::{Deeds, Reading, of_ability, yes_is_uncounted};
    let reading = Reading {
        me: ME,
        allies: &[],
        opponents: &[THEM],
        event_player: None,
        event_amount: None,
    };
    let (mut asks, mut read) = (0_u32, 0_u32);
    for ability in baylee_cards::all().flat_map(|card| card.abilities) {
        if of_ability(ability, &reading).deeds.has(Deeds::MAY) {
            asks += 1;
            read += u32::from(!yes_is_uncounted(ability, &reading));
        }
    }
    assert!(read * 4 > asks * 3, "{read} of {asks}");
}
