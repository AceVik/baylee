use super::*;
use baylee_client_core::Interaction;
use baylee_client_core::prefs::Preferences;
use baylee_client_core::test_support::ViewBuilder;
use baylee_client_core::triggerorder::{Reason, TriggerKey};
use baylee_core::ids::{AbilityRef, PlayerId};
use baylee_engine::choice::{ArrangePile, ArrangePlace, ArrangePrompt, Pending, PlayerAction};
use baylee_view::{GameStatic, OrderedTrigger, SeatIdentity, StackItem};
use bevy::ecs::system::RunSystemOnce as _;

const ME: PlayerId = PlayerId::new(0);
const THEM: PlayerId = PlayerId::new(1);

fn card(name: &str) -> AbilityRef {
    let card = baylee_cards::all()
        .find(|card| card.faces[0].name == name)
        .expect("in the pool");
    AbilityRef::new(card.index, 0)
}

fn row(place: u32, name: &str, about: PlayerId) -> OrderedTrigger {
    OrderedTrigger {
        handle: ObjectId::queued_trigger(place),
        item: StackItem::Ability {
            source: ObjectId::new(place + 1, 0),
            ability: Some(card(name)),
            text: None,
            rules: None,
            token: None,
        },
        name: name.into(),
        twin: place,
        about_object: None,
        about_name: None,
        about_player: Some(about),
        amount: None,
        asks_targets: false,
        modal: false,
    }
}

/// The question, asked as the view and the pending bring it.
fn asked(rows: Vec<OrderedTrigger>) -> Duel {
    let mut view = ViewBuilder::new(2).build();
    let cards: Vec<ObjectId> = rows.iter().map(|row| row.handle).collect();
    view.trigger_order = rows;
    let count = u32::try_from(cards.len()).unwrap();
    let pending = Pending::Arrange {
        player: ME,
        cards,
        piles: vec![ArrangePile::all_of(ArrangePlace::Stack, count)],
        prompt: ArrangePrompt::TriggerOrder,
    };
    Duel {
        view: Some(view),
        interaction: Some(Interaction::new(pending, ME)),
        statics: Some(GameStatic {
            decision_secs: None,
            reconnect_secs: None,
            table_seed: 0,
            view_version: baylee_view::VIEW_VERSION,
            game_id: "g".into(),
            your_seat: ME,
            seats: [ME, THEM]
                .map(|player| SeatIdentity {
                    player,
                    display_name: "A player".into(),
                    is_ai: false,
                    away: false,
                    team: None,
                    guest: false,
                })
                .to_vec(),
            prints: vec![],
        }),
        ..Duel::default()
    }
}

pub(crate) fn world(duel: Duel, preferences: Preferences) -> World {
    let mut prefs = crate::prefs::Prefs::default();
    *prefs.edit() = preferences;
    let mut world = World::new();
    world.insert_resource(duel);
    world.insert_resource(prefs);
    world
}

fn pile(world: &World) -> Vec<ObjectId> {
    world
        .resource::<Duel>()
        .interaction
        .as_ref()
        .and_then(Interaction::arrangement)
        .expect("the question stands")
        .cards(Row::Pile(0))
        .to_vec()
}

fn egg_about(place: u32, who: PlayerId) -> OrderedTrigger {
    row(place, "Dingus Egg", who)
}

/// The offer hits the player first; the sheet opens with the opponent
/// hit first, the row a player sees before touching anything.
#[test]
fn the_suggestion_is_what_the_question_opens_on() {
    let mut world = world(
        asked(vec![egg_about(0, ME), egg_about(1, THEM)]),
        Preferences::default(),
    );
    world.run_system_once(keep_up).unwrap();
    assert_eq!(
        pile(&world),
        vec![ObjectId::queued_trigger(1), ObjectId::queued_trigger(0)]
    );
    let duel = world.resource::<Duel>();
    let sheet = duel.trigger_sheet.as_ref().expect("the sheet");
    assert_eq!(sheet.reason(), Reason::OpponentFirst);
}

/// A second frame leaves what the player is building alone.
#[test]
fn the_sheet_is_laid_out_once_and_keeps_what_the_player_moved() {
    let mut world = world(
        asked(vec![egg_about(0, ME), egg_about(1, THEM)]),
        Preferences::default(),
    );
    world.run_system_once(keep_up).unwrap();
    let mut duel = world.resource_mut::<Duel>();
    assert!(step(&mut duel, ObjectId::queued_trigger(1), true));
    world.run_system_once(keep_up).unwrap();
    assert_eq!(
        pile(&world),
        vec![ObjectId::queued_trigger(0), ObjectId::queued_trigger(1)]
    );
}

#[test]
fn the_quick_orders_change_the_draft_and_send_nothing() {
    let mut world = world(
        asked(vec![egg_about(0, ME), egg_about(1, THEM)]),
        Preferences::default(),
    );
    world.run_system_once(keep_up).unwrap();
    let order = pile(&world);
    assert!(go(&mut world.resource_mut::<Duel>(), Way::Reverse));
    assert_eq!(pile(&world), [order[1], order[0]]);
    world.run_system_once(keep_up).unwrap();
    assert!(undo(&mut world.resource_mut::<Duel>(), false));
    assert_eq!(pile(&world), order);
    world.run_system_once(keep_up).unwrap();
    assert!(undo(&mut world.resource_mut::<Duel>(), true));
    assert_eq!(pile(&world), [order[1], order[0]]);
    assert!(go(&mut world.resource_mut::<Duel>(), Way::Suggested));
    assert_eq!(pile(&world), order);
    assert!(world.resource::<Duel>().outbox().is_empty());
}

fn answer(world: &mut World) {
    let mut duel = world.resource_mut::<Duel>();
    let action = duel
        .interaction
        .as_ref()
        .and_then(Interaction::confirm)
        .expect("a whole answer");
    assert!(matches!(action, PlayerAction::Arrange { .. }));
    duel.submit(action);
}

fn memory(world: &World) -> baylee_client_core::triggerorder::memory::TriggerMemory {
    world
        .resource::<crate::prefs::Prefs>()
        .all()
        .trigger_order
        .clone()
}

/// Two different cards, the order turned around: it is learned, and the
/// next question opens on it, marked.
#[test]
fn what_the_player_turned_around_is_learned_and_opens_the_next_question() {
    let rows = || vec![row(0, "Copper Tablet", ME), row(1, "Phyrexian Arena", ME)];
    let mut world = world(asked(rows()), Preferences::default());
    world.run_system_once(keep_up).unwrap();
    let first = pile(&world);
    let mut duel = world.resource_mut::<Duel>();
    assert!(step(&mut duel, first[1], false));
    answer(&mut world);
    world.run_system_once(keep_up).unwrap();
    let learned = memory(&world);
    assert_eq!(learned.len(), 1);
    let key = |name| TriggerKey::Card(card(name));
    assert_eq!(
        learned.knows(key("Phyrexian Arena"), key("Copper Tablet")),
        Some(first[1] == ObjectId::queued_trigger(1))
    );

    let preferences = Preferences {
        trigger_order: learned,
        ..Preferences::default()
    };
    let mut world = self::world(asked(rows()), preferences);
    world.run_system_once(keep_up).unwrap();
    let duel = world.resource::<Duel>();
    let sheet = duel.trigger_sheet.as_ref().expect("the sheet");
    assert_eq!(sheet.reason(), Reason::Remembered);
    assert!(sheet.is_remembered(ObjectId::queued_trigger(0)));
}

/// A plain confirmation writes nothing: the account is not touched by a
/// player who agreed.
#[test]
fn a_plain_confirmation_touches_no_preferences() {
    let mut world = world(
        asked(vec![
            row(0, "Copper Tablet", ME),
            row(1, "Phyrexian Arena", ME),
        ]),
        Preferences::default(),
    );
    world.run_system_once(keep_up).unwrap();
    answer(&mut world);
    world.run_system_once(keep_up).unwrap();
    assert!(memory(&world).is_empty());
    assert!(world.resource::<Duel>().trigger_answer.is_none());
}

/// Off by default, and with it on only a question fully known goes.
#[test]
fn a_known_question_goes_unasked_only_when_the_player_allowed_it() {
    let rows = || vec![row(0, "Copper Tablet", ME), row(1, "Phyrexian Arena", ME)];
    let key = |name| Some(TriggerKey::Card(card(name)));
    let mut preferences = Preferences::default();
    preferences.trigger_order.learn(
        &[key("Copper Tablet"), key("Phyrexian Arena")],
        &[key("Phyrexian Arena"), key("Copper Tablet")],
    );
    let mut world_off = world(asked(rows()), preferences.clone());
    world_off.run_system_once(keep_up).unwrap();
    assert!(
        world_off.resource::<Duel>().trigger_answer.is_none(),
        "asked as ever"
    );

    preferences.trigger_order.accept_known = true;
    let mut world_on = world(asked(rows()), preferences);
    world_on.run_system_once(keep_up).unwrap();
    assert!(
        world_on.resource::<Duel>().trigger_answer.is_some(),
        "sent by itself"
    );
}

/// The question stands until the host's next view: a rule answers it once
/// all the same, nothing is shown meanwhile, and a refusal is the
/// player's to look at.
#[test]
fn a_rule_answers_a_question_once() {
    let rows = || vec![row(0, "Copper Tablet", ME), row(1, "Phyrexian Arena", ME)];
    let mut world = world(asked(rows()), Preferences::default());
    world.run_system_once(keep_up).unwrap();
    let rule = {
        let duel = world.resource::<Duel>();
        let sheet = duel.trigger_sheet.as_ref().expect("the sheet");
        sheet.rule_for(sheet.suggested()).expect("a rule")
    };
    let mut preferences = Preferences::default();
    preferences.trigger_order.rules.lay(rule);
    let mut world = self::world(asked(rows()), preferences);
    for _ in 0..4 {
        world.run_system_once(keep_up).unwrap();
    }
    let duel = world.resource::<Duel>();
    assert_eq!(duel.outbox().len(), 1);
    assert_eq!(duel.triggers.note.as_ref().expect("a note").triggers, 2);
    assert!(duel.triggers.goes_unseen());

    world.resource_mut::<Duel>().last_error = Some(baylee_client_core::i18n::Refusal::Said(
        baylee_client_core::i18n::Phrase::PlanQuestionChanged,
    ));
    for _ in 0..3 {
        world.run_system_once(keep_up).unwrap();
    }
    let duel = world.resource::<Duel>();
    assert_eq!(duel.outbox().len(), 1, "nothing is sent a second time");
    assert!(!duel.triggers.goes_unseen() && duel.trigger_sheet.is_some());
}

/// However many places a carried row passes, one step takes it back; and
/// asking to let go when nothing is held changes nothing.
#[test]
fn a_carry_is_taken_back_in_one_step() {
    let rows = vec![
        row(0, "Copper Tablet", ME),
        row(1, "Phyrexian Arena", ME),
        row(2, "Soul Warden", ME),
    ];
    let mut world = world(asked(rows), Preferences::default());
    world.run_system_once(keep_up).unwrap();
    let before = pile(&world);
    carry(&mut world.resource_mut::<Duel>(), Some(before[0]));
    for to in [1, 2] {
        assert!(place(&mut world.resource_mut::<Duel>(), before[0], to));
        world.run_system_once(keep_up).unwrap();
    }
    carry(&mut world.resource_mut::<Duel>(), None);
    world.run_system_once(keep_up).unwrap();
    let moved = pile(&world);
    assert_eq!(moved, [before[1], before[2], before[0]]);
    assert!(undo(&mut world.resource_mut::<Duel>(), false));
    let back = pile(&world);
    assert_eq!(back, before);
}

/// A question that ends unanswered by this client (the clock's) leaves
/// no sheet behind it to teach from.
#[test]
fn a_sheet_goes_with_its_question() {
    let mut world = world(
        asked(vec![egg_about(0, ME), egg_about(1, THEM)]),
        Preferences::default(),
    );
    world.run_system_once(keep_up).unwrap();
    world.resource_mut::<Duel>().interaction = None;
    world.run_system_once(keep_up).unwrap();
    assert!(world.resource::<Duel>().trigger_sheet.is_none());
}

/// A question of these cards' triggers, about the player, at these totals.
pub(crate) fn at_life(names: &[&str], mine: i32, theirs: i32) -> Duel {
    let rows = names.iter().zip(0..).map(|(name, at)| row(at, name, ME));
    let mut duel = asked(rows.collect());
    for seat in &mut duel.view.as_mut().expect("a view").seats {
        seat.life = if seat.player == ME { mine } else { theirs };
    }
    duel
}

fn sheet(world: &World) -> &Sheet {
    let duel = world.resource::<Duel>();
    duel.trigger_sheet.as_ref().expect("the sheet")
}

/// The rule that gives this order of the two cards again.
fn rule_of(first: &str, then: &str) -> Rule {
    let mut world = world(at_life(&[first, then], 40, 40), Preferences::default());
    world.run_system_once(keep_up).unwrap();
    let order = [ObjectId::queued_trigger(0), ObjectId::queued_trigger(1)];
    sheet(&world).rule_for(&order).expect("a rule")
}

/// Hits its controller for two, and the opponent for one.
const ANKH: &str = "Ankh of Mishra";
const GEOPEDE: &str = "Tunneling Geopede";

/// Plays the order out by the cards' own words: the Ankh hits its
/// controller for two, the Geopede the opponent for one, and the first at
/// nothing has lost. Answers whether the player wins, loses, or neither.
fn played(order: &[&str], mut mine: i32, mut theirs: i32) -> i32 {
    for name in order {
        if *name == ANKH {
            mine -= 2;
        } else {
            theirs -= 1;
        }
        if mine <= 0 {
            return -1;
        }
        if theirs <= 0 {
            return 1;
        }
    }
    0
}

/// Whatever the totals, what a rule sends never loses a game another
/// order keeps, nor misses a win; where it would, the sheet stands and
/// says that it was held back. Held against the cards played out by hand.
#[test]
fn a_rule_never_answers_with_an_order_that_gives_the_game_away() {
    let (mut sent, mut held) = (0, 0);
    for always in [true, false] {
        for order in [[ANKH, GEOPEDE], [GEOPEDE, ANKH]] {
            let rule = rule_of(order[0], order[1]);
            for (mine, theirs) in (1..=4).flat_map(|m| (1..=3).map(move |t| (m, t))) {
                let mut preferences = Preferences::default();
                let mut duel = at_life(&[ANKH, GEOPEDE], mine, theirs);
                if always {
                    preferences.trigger_order.rules.lay(rule.clone());
                } else {
                    let mut book = Book::default();
                    book.lay(&game(&duel).expect("a game"), rule.clone());
                    duel.triggers.book = Some(book);
                }
                let mut world = world(duel, preferences);
                world.run_system_once(keep_up).unwrap();
                let own = played(&order, mine, theirs);
                let other = played(&[order[1], order[0]], mine, theirs);
                let gives_away = own < other;
                let went = world.resource::<Duel>().trigger_answer.is_some();
                assert_eq!(went, !gives_away, "{order:?} at {mine}:{theirs}");
                if went {
                    sent += 1;
                    let first = ObjectId::queued_trigger(u32::from(order[0] == GEOPEDE));
                    assert_eq!(pile(&world)[0], first);
                } else {
                    held += 1;
                    assert!(matches!(sheet(&world).ruled(), Ruled::Held { .. }));
                }
            }
        }
    }
    assert!(sent > 0 && held > 0, "{sent} sent, {held} held");
}

/// The same where not everything is certain. At one life the Carrier
/// costs the game unless the Attendant is asked first and accepted, which
/// no number says: the rule never answers there, whichever way it goes.
#[test]
fn a_rule_never_answers_where_a_choice_could_save_the_game() {
    const CARRIER: &str = "Maggot Carrier";
    const ATTENDANT: &str = "Soul's Attendant";
    for (first, then) in [(CARRIER, ATTENDANT), (ATTENDANT, CARRIER)] {
        for (mine, goes) in [(1, false), (2, true), (20, true)] {
            let duel = at_life(&[CARRIER, ATTENDANT], mine, 20);
            let mut world = ruled(first, then, duel);
            runs_of(&mut world, 2);
            assert_eq!(sent(&world), usize::from(goes), "{first} at {mine}");
        }
    }
}

/// The switch answers only what is known to the end: nothing to choose,
/// to aim or to decline, nobody who could fall, and only once it is on.
#[test]
fn the_switch_for_no_difference_never_answers_with_anything_open() {
    const WARDENS: [&str; 2] = ["Soul Warden", "Essence Warden"];
    let answered = |duel: Duel, on: bool| {
        let mut preferences = Preferences::default();
        preferences.trigger_order.skip_same = on;
        let mut world = world(duel, preferences);
        world.run_system_once(keep_up).unwrap();
        let sent = world.resource::<Duel>().trigger_answer.is_some();
        assert!(!sent || sheet(&world).makes_no_difference());
        sent
    };
    assert!(answered(at_life(&WARDENS, 20, 20), true));
    assert!(
        !answered(at_life(&WARDENS, 20, 20), false),
        "off by default"
    );
    for names in [
        // "You may", a target, a choice of cards, and a line that sets
        // another permanent off.
        ["Soul Warden", "Soul's Attendant"],
        ["Soul Warden", "Warstorm Surge"],
        ["Impact Tremors", "Terror of the Peaks"],
        ["Soul Warden", "Genesis Chamber"],
    ] {
        assert!(!answered(at_life(&names, 20, 20), true), "{names:?}");
    }
    let spoilt = |change: fn(&mut OrderedTrigger)| {
        let mut duel = at_life(&WARDENS, 20, 20);
        change(&mut duel.view.as_mut().expect("a view").trigger_order[1]);
        duel
    };
    assert!(!answered(spoilt(|t| t.asks_targets = true), true));
    assert!(!answered(spoilt(|t| t.modal = true), true));
    let nameless = spoilt(|t| {
        t.item = StackItem::Ability {
            source: ObjectId::new(9, 0),
            ability: None,
            text: None,
            rules: None,
            token: None,
        };
    });
    assert!(!answered(nameless, true), "what cannot be read is open");
    // Somebody could fall on the way.
    for (mine, theirs) in [(1, 20), (2, 20), (20, 1)] {
        assert!(!answered(at_life(&[ANKH, GEOPEDE], mine, theirs), true));
    }
    assert!(answered(at_life(&[ANKH, GEOPEDE], 20, 20), true));
}

/// An order that loses is not sent by the plain key, which lays out the
/// suggestion instead; sent all the same, it is kept nowhere.
#[test]
fn an_order_that_loses_is_sent_only_on_purpose_and_never_kept() {
    let mut world = world(at_life(&[ANKH, GEOPEDE], 2, 1), Preferences::default());
    world.run_system_once(keep_up).unwrap();
    let right = pile(&world);
    assert_eq!(pressing(world.resource::<Duel>()), Pressing::Sends);
    assert!(choose_reach(
        &mut world.resource_mut::<Duel>(),
        Reach::Always
    ));
    assert!(go(&mut world.resource_mut::<Duel>(), Way::Reverse));
    assert!(matches!(
        pressing(world.resource::<Duel>()),
        Pressing::Takes(_)
    ));
    assert!(takes_the_suggestion(&mut world.resource_mut::<Duel>()));
    assert_eq!(pile(&world), right);
    assert!(
        !takes_the_suggestion(&mut world.resource_mut::<Duel>()),
        "the next press sends"
    );
    assert!(world.resource::<Duel>().outbox().is_empty());

    assert!(go(&mut world.resource_mut::<Duel>(), Way::Reverse));
    answer(&mut world);
    world.run_system_once(keep_up).unwrap();
    assert!(memory(&world).is_empty());
    assert_eq!(rules_here(world.resource::<Duel>()), 0);
}

/// Where every order loses there is no better one to take, and the plain
/// key goes on sending.
#[test]
fn where_every_order_loses_the_plain_key_sends() {
    let mut world = world(at_life(&[ANKH, GEOPEDE], 2, 20), Preferences::default());
    world.run_system_once(keep_up).unwrap();
    for way in [Way::Reverse, Way::Reverse] {
        assert_eq!(pressing(world.resource::<Duel>()), Pressing::Sends);
        assert!(go(&mut world.resource_mut::<Duel>(), way));
    }
}

/// A rule for the game is in the device's book, so a client started anew
/// answers with it, in that game and in no other.
#[test]
fn a_rule_of_the_game_answers_after_a_restart() {
    let mut first = world(at_life(&[ANKH, GEOPEDE], 40, 40), Preferences::default());
    first.resource_mut::<Duel>().triggers.book = Some(Book::default());
    first.run_system_once(keep_up).unwrap();
    assert!(choose_reach(&mut first.resource_mut::<Duel>(), Reach::Game));
    answer(&mut first);
    first.run_system_once(keep_up).unwrap();
    let sent = pile(&first);
    assert_eq!(rules_here(first.resource::<Duel>()), 1);
    assert!(memory(&first).is_empty(), "the account keeps nothing of it");
    let kept = first
        .resource::<Duel>()
        .triggers
        .book()
        .expect("a book")
        .text();

    for (id, answers) in [("g", true), ("h", false)] {
        let mut duel = at_life(&[ANKH, GEOPEDE], 40, 40);
        duel.statics.as_mut().expect("a table").game_id = id.into();
        duel.triggers.book = Book::read(&kept);
        let mut again = world(duel, Preferences::default());
        again.run_system_once(keep_up).unwrap();
        let duel = again.resource::<Duel>();
        assert_eq!(duel.trigger_answer.is_some(), answers, "{id}");
        assert_eq!(pile(&again), sent);
    }
}

/// Who only looks on is asked nothing: no sheet, no answer, and nothing
/// is counted for them.
#[test]
fn a_watcher_gets_no_sheet_and_sends_nothing() {
    let mut preferences = Preferences::default();
    preferences.trigger_order.rules.lay(rule_of(ANKH, GEOPEDE));
    preferences.trigger_order.skip_same = true;
    preferences.trigger_order.accept_known = true;
    let mut duel = at_life(&[ANKH, GEOPEDE], 40, 40);
    duel.watching = true;
    let mut world = world(duel, preferences);
    for _ in 0..3 {
        world.run_system_once(keep_up).unwrap();
    }
    let duel = world.resource::<Duel>();
    assert!(duel.trigger_sheet.is_none() && duel.trigger_answer.is_none());
    assert!(duel.outbox().is_empty() && duel.triggers.note.is_none());
}

/// The switch in the sheet's foot is the account's: it is kept at once,
/// and what the note asks again for turns it off.
#[test]
fn asking_again_turns_the_switch_off() {
    let mut preferences = Preferences::default();
    preferences.trigger_order.skip_same = true;
    let mut world = world(
        at_life(&["Soul Warden", "Essence Warden"], 20, 20),
        preferences,
    );
    world.run_system_once(keep_up).unwrap();
    world.run_system_once(keep_up).unwrap();
    assert_eq!(
        world
            .resource::<Duel>()
            .triggers
            .note
            .as_ref()
            .expect("a note")
            .by,
        [Answered::Same]
    );
    world.resource_scope(|world, mut prefs: Mut<Prefs>| {
        ask_again(&mut world.resource_mut::<Duel>(), Some(&mut prefs));
    });
    assert!(!memory(&world).skip_same);
}

/// A world whose account keeps this order of the two cards for ever, with
/// an empty book, and the question asked.
fn ruled(first: &str, then: &str, duel: Duel) -> World {
    let mut preferences = Preferences::default();
    preferences.trigger_order.rules.lay(rule_of(first, then));
    let mut world = world(duel, preferences);
    world.resource_mut::<Duel>().triggers.book = Some(Book::default());
    world
}

fn runs_of(world: &mut World, frames: usize) {
    for _ in 0..frames {
        world.run_system_once(keep_up).unwrap();
    }
}

/// The host asks the same again, as it does with every later view.
fn asked_again(world: &mut World) {
    let mut duel = world.resource_mut::<Duel>();
    let asked = duel.interaction.take().expect("a question");
    duel.interaction = Some(Interaction::new_keeping(
        asked.pending().clone(),
        asked.subject(),
        Some(&asked),
    ));
}

fn sent(world: &World) -> usize {
    world.resource::<Duel>().outbox().len()
}

/// How many questions the book says a rule has answered.
fn answered(world: &World) -> u64 {
    let duel = world.resource::<Duel>();
    let game = game(duel).expect("a game");
    let book = duel.triggers.book().expect("a book");
    book.counted(&game, &[]).answered.1
}

/// The host sends the same question again with every later view: the rule
/// has answered it, and neither answers nor counts a second time.
#[test]
fn the_same_question_in_a_later_view_is_answered_already() {
    let mut world = ruled(ANKH, GEOPEDE, at_life(&[ANKH, GEOPEDE], 20, 20));
    runs_of(&mut world, 2);
    assert_eq!((sent(&world), answered(&world)), (1, 1));
    for _ in 0..3 {
        let mut duel = world.resource_mut::<Duel>();
        duel.view.as_mut().expect("a view").seq += 1;
        asked_again(&mut world);
        runs_of(&mut world, 2);
        assert_eq!((sent(&world), answered(&world)), (1, 1));
        assert!(world.resource::<Duel>().triggers.goes_unseen());
    }
    // Another one with the same handles is another question.
    let mut duel = world.resource_mut::<Duel>();
    let view = duel.view.as_mut().expect("a view");
    view.seq += 1;
    view.trigger_order[0].about_object = Some(ObjectId::new(77, 0));
    asked_again(&mut world);
    runs_of(&mut world, 2);
    assert_eq!((sent(&world), answered(&world)), (2, 2));
}

/// An answer that comes to nothing leaves the question to the player: it
/// is shown, and the rule stays out of it.
#[test]
fn a_question_that_stands_too_long_is_shown() {
    let mut world = ruled(ANKH, GEOPEDE, at_life(&[ANKH, GEOPEDE], 20, 20));
    world.init_resource::<Time>();
    runs_of(&mut world, 2);
    assert!(world.resource::<Duel>().triggers.goes_unseen());
    for (seconds, unseen) in [(ANSWER_SECS - 0.5, true), (1.0, false), (9.0, false)] {
        world
            .resource_mut::<Time>()
            .advance_by(std::time::Duration::from_secs_f32(seconds));
        world.run_system_once(keep_the_book).unwrap();
        runs_of(&mut world, 2);
        let duel = world.resource::<Duel>();
        assert_eq!(duel.triggers.goes_unseen(), unseen, "{seconds}");
        assert!(duel.trigger_sheet.is_some());
        assert_eq!((sent(&world), answered(&world)), (1, 1));
    }
    // The player's own answer goes out, and the question is counted once.
    asked_again(&mut world);
    answer(&mut world);
    runs_of(&mut world, 1);
    assert_eq!((sent(&world), answered(&world)), (2, 1));
}

/// With the connection gone nothing is sent, and nothing is said to have
/// been: the rule answers once it is back.
#[test]
fn a_rule_waits_for_the_connection() {
    let mut world = ruled(ANKH, GEOPEDE, at_life(&[ANKH, GEOPEDE], 20, 20));
    world.resource_mut::<Duel>().link_note = Some(baylee_client_core::reconnect::link_note());
    runs_of(&mut world, 3);
    assert_eq!((sent(&world), answered(&world)), (0, 0));
    let duel = world.resource::<Duel>();
    assert!(duel.triggers.note.is_none() && !duel.triggers.goes_unseen());
    world.resource_mut::<Duel>().link_note = None;
    runs_of(&mut world, 3);
    assert_eq!((sent(&world), answered(&world)), (1, 1));
    assert!(world.resource::<Duel>().triggers.note.is_some());

    // What the player has moved meanwhile is theirs, and so is the answer.
    let mut world = ruled(ANKH, GEOPEDE, at_life(&[ANKH, GEOPEDE], 20, 20));
    world.resource_mut::<Duel>().link_note = Some(baylee_client_core::reconnect::link_note());
    runs_of(&mut world, 1);
    assert!(go(&mut world.resource_mut::<Duel>(), Way::Reverse));
    world.resource_mut::<Duel>().link_note = None;
    runs_of(&mut world, 2);
    assert_eq!(sent(&world), 0);
    answer(&mut world);
    runs_of(&mut world, 1);
    assert_eq!((sent(&world), answered(&world)), (1, 0));
    assert!(world.resource::<Duel>().triggers.note.is_none());
}

fn with_seconds_left(world: &mut World, seconds: f32) {
    #[allow(clippy::cast_possible_truncation, clippy::cast_sign_loss)]
    let left = (seconds * 1000.0) as u32;
    world.resource_mut::<Duel>().clock.sync(Some(left), true);
}

/// Just before the clock runs out the order on show goes, and not the one
/// the triggers came in. It teaches nothing and lays no rule, whatever
/// the reach stands on, and is nobody's order in the counts.
#[test]
fn the_order_on_show_is_sent_before_the_clock_runs_out() {
    let mut world = world(at_life(&[ANKH, GEOPEDE], 20, 20), Preferences::default());
    world.resource_mut::<Duel>().triggers.book = Some(Book::default());
    with_seconds_left(&mut world, 30.0);
    runs_of(&mut world, 1);
    assert!(go(&mut world.resource_mut::<Duel>(), Way::Came));
    assert!(go(&mut world.resource_mut::<Duel>(), Way::Reverse));
    assert!(choose_reach(
        &mut world.resource_mut::<Duel>(),
        Reach::Always
    ));
    let shown = pile(&world);
    runs_of(&mut world, 2);
    assert_eq!(sent(&world), 0, "there is time");
    assert_eq!(at_zero(world.resource::<Duel>()), Some(AtZero::Shown));
    with_seconds_left(&mut world, BEFORE_ZERO - 0.1);
    runs_of(&mut world, 4);
    assert_eq!(
        world.resource::<Duel>().outbox(),
        [PlayerAction::Arrange { piles: vec![shown] }]
    );
    assert!(memory(&world).is_empty());
    assert_eq!(rules_here(world.resource::<Duel>()), 0);
    assert_eq!(answered(&world), 0);
    assert!(world.resource::<Duel>().triggers.note.is_none());
}

/// What the clock could not send is not the clock's: with the connection
/// back the player's own answer is theirs, and is kept as they say.
#[test]
fn what_could_not_be_sent_leaves_the_answer_to_the_player() {
    let mut world = world(at_life(&[ANKH, GEOPEDE], 20, 20), Preferences::default());
    runs_of(&mut world, 1);
    world.resource_mut::<Duel>().link_note = Some(baylee_client_core::reconnect::link_note());
    with_seconds_left(&mut world, 0.4);
    runs_of(&mut world, 3);
    assert_eq!(sent(&world), 0);
    with_seconds_left(&mut world, 30.0);
    world.resource_mut::<Duel>().link_note = None;
    assert!(choose_reach(
        &mut world.resource_mut::<Duel>(),
        Reach::Always
    ));
    answer(&mut world);
    runs_of(&mut world, 2);
    assert_eq!(sent(&world), 1);
    assert!(!memory(&world).is_empty(), "the player's rule was not laid");
}

/// Where the order on show gives the game away the clock is let run out,
/// and the sheet says so; without a clock there is nothing to say.
#[test]
fn the_clock_never_sends_an_order_that_gives_the_game_away() {
    let mut world = world(at_life(&[GEOPEDE, ANKH], 2, 1), Preferences::default());
    runs_of(&mut world, 1);
    assert_eq!(at_zero(world.resource::<Duel>()), None);
    assert!(go(&mut world.resource_mut::<Duel>(), Way::Reverse));
    with_seconds_left(&mut world, 0.4);
    runs_of(&mut world, 3);
    assert_eq!(at_zero(world.resource::<Duel>()), Some(AtZero::Offered));
    assert_eq!(sent(&world), 0);
    assert!(go(&mut world.resource_mut::<Duel>(), Way::Suggested));
    runs_of(&mut world, 1);
    assert_eq!(sent(&world), 1);
}

/// Where the player loses with the order the triggers came in, that is what
/// happens at zero, and it is said: for certain only where it is.
#[test]
fn the_clock_says_that_the_order_they_came_in_loses() {
    let carrier = "Maggot Carrier";
    let attendant = "Soul's Attendant";
    for (names, (mine, theirs), says) in [
        (&[ANKH, GEOPEDE][..], (2, 1), AtZero::Loses),
        (&[carrier, "Soul Warden"], (1, 20), AtZero::Loses),
        (
            &[carrier, "Soul Warden", attendant],
            (1, 20),
            AtZero::MayLose,
        ),
    ] {
        let mut world = world(at_life(names, mine, theirs), Preferences::default());
        with_seconds_left(&mut world, 9.0);
        runs_of(&mut world, 1);
        assert!(go(&mut world.resource_mut::<Duel>(), Way::Came));
        assert_eq!(at_zero(world.resource::<Duel>()), Some(says), "{names:?}");
    }
}

fn refused(world: &mut World) {
    use baylee_client_core::i18n::Phrase;
    let mut duel = world.resource_mut::<Duel>();
    duel.last_error = Some(baylee_client_core::i18n::Refusal::Said(
        Phrase::PlanLandGone,
    ));
    // The host asks again, and the draft is the player's as it was
    // (`Duel::take_back_the_answer`).
    duel.interaction
        .as_mut()
        .expect("a question")
        .take_back_sent();
}

/// An answer the table refused leaves the clock its turn: what the sheet says
/// about the end is what happens then, and it happens once.
#[test]
fn a_refused_answer_goes_once_more_at_zero_and_never_again() {
    let mut world = ruled(ANKH, GEOPEDE, at_life(&[ANKH, GEOPEDE], 20, 20));
    with_seconds_left(&mut world, 30.0);
    runs_of(&mut world, 2);
    assert_eq!(sent(&world), 1);
    refused(&mut world);
    runs_of(&mut world, 2);
    assert!(!world.resource::<Duel>().triggers.goes_unseen());
    assert!(go(&mut world.resource_mut::<Duel>(), Way::Reverse));
    let shown = pile(&world);
    runs_of(&mut world, 2);
    assert_eq!(sent(&world), 1, "there is time");
    assert_eq!(at_zero(world.resource::<Duel>()), Some(AtZero::Shown));

    with_seconds_left(&mut world, BEFORE_ZERO - 0.1);
    runs_of(&mut world, 3);
    assert_eq!(sent(&world), 2);
    assert_eq!(
        world.resource::<Duel>().outbox()[1],
        PlayerAction::Arrange { piles: vec![shown] }
    );
    assert_eq!(answered(&world), 1, "counted once");

    refused(&mut world);
    runs_of(&mut world, 3);
    assert_eq!(sent(&world), 2);
    assert_eq!(at_zero(world.resource::<Duel>()), Some(AtZero::Offered));
}

/// An answer that is only late may be there already: another would meet the
/// next question. None is sent, and the sheet does not say that one will be,
/// until the table has refused the first.
#[test]
fn a_late_answer_is_not_sent_twice_and_the_clock_says_so() {
    let mut world = ruled(ANKH, GEOPEDE, at_life(&[ANKH, GEOPEDE], 20, 20));
    world.init_resource::<Time>();
    with_seconds_left(&mut world, 30.0);
    runs_of(&mut world, 2);
    world
        .resource_mut::<Time>()
        .advance_by(std::time::Duration::from_secs_f32(ANSWER_SECS + 0.5));
    world.run_system_once(keep_the_book).unwrap();
    runs_of(&mut world, 2);
    assert!(!world.resource::<Duel>().triggers.goes_unseen());
    assert_eq!(at_zero(world.resource::<Duel>()), Some(AtZero::Offered));
    with_seconds_left(&mut world, BEFORE_ZERO - 0.1);
    runs_of(&mut world, 3);
    assert_eq!(sent(&world), 1);

    refused(&mut world);
    runs_of(&mut world, 3);
    assert_eq!(sent(&world), 2);
}

/// What triggered for the other head of a team is asked about every time and
/// kept nowhere, though the captain is asked as themselves (CR 805).
#[test]
fn a_captain_keeps_nothing_of_the_other_heads_triggers() {
    for (heads, own) in [([ME, ME], true), ([ME, THEM], false), ([THEM, THEM], false)] {
        let mut duel = at_life(&[ANKH, GEOPEDE], 20, 20);
        let view = duel.view.as_mut().expect("a view");
        view.awaiting = Some(ME);
        view.decision_player = Some(ME);
        view.active_partner = Some(THEM);
        for (at, head) in (1..).zip(heads) {
            view.battlefield
                .push(baylee_client_core::test_support::token(
                    at,
                    head.get(),
                    "Its source",
                    1,
                    1,
                ));
        }
        for seat in &mut duel.statics.as_mut().expect("the seats").seats {
            seat.team = Some(0);
        }
        let mut world = ruled(ANKH, GEOPEDE, duel);
        let before = memory(&world);
        runs_of(&mut world, 3);
        assert_eq!(sent(&world), 0, "{heads:?}");
        assert_eq!(sheet(&world).is_own(), own, "{heads:?}");
        assert!(go(&mut world.resource_mut::<Duel>(), Way::Reverse));
        let kept = choose_reach(&mut world.resource_mut::<Duel>(), Reach::Always);
        assert_eq!(kept, own, "{heads:?}");
        answer(&mut world);
        runs_of(&mut world, 1);
        assert_eq!(sent(&world), 1);
        assert_eq!(memory(&world) != before, own, "{heads:?}");
        let duel = world.resource::<Duel>();
        let game = game(duel).expect("a game");
        let keys = [ANKH, GEOPEDE].map(|name| Some(TriggerKey::Card(card(name))));
        let counted = duel.triggers.book().expect("a book").counted(&game, &keys);
        assert_eq!(counted.in_all, u32::from(own), "{heads:?}");
    }
}

/// Triggers of a player this one decides for are asked about every time,
/// and nothing is kept or counted of them, whatever the account allows.
#[test]
fn anothers_triggers_are_always_asked_about_and_never_kept() {
    let mut duel = at_life(&[ANKH, GEOPEDE], 20, 20);
    let view = duel.view.as_mut().expect("a view");
    view.awaiting = Some(ME);
    view.decision_player = Some(THEM);
    let mut world = ruled(ANKH, GEOPEDE, duel);
    {
        let mut prefs = world.resource_mut::<crate::prefs::Prefs>();
        let mut all = prefs.edit();
        all.trigger_order.skip_same = true;
        all.trigger_order.accept_known = true;
    }
    let before = memory(&world);
    runs_of(&mut world, 3);
    assert_eq!(sent(&world), 0);
    for reach in [Reach::Suggest, Reach::Game, Reach::Always] {
        assert!(!choose_reach(&mut world.resource_mut::<Duel>(), reach));
    }
    assert!(go(&mut world.resource_mut::<Duel>(), Way::Reverse));
    answer(&mut world);
    runs_of(&mut world, 1);
    assert_eq!(memory(&world), before);
    let duel = world.resource::<Duel>();
    assert_eq!(rules_here(duel), 0);
    let game = game(duel).expect("a game");
    let keys = [ANKH, GEOPEDE].map(|name| Some(TriggerKey::Card(card(name))));
    let book = duel.triggers.book().expect("a book");
    assert_eq!(book.counted(&game, &keys).in_all, 0);
}

/// A sheet whose question is over moves nothing, and lets go of the row
/// in the player's hand all the same.
#[test]
fn nothing_moves_on_a_sheet_that_is_over() {
    let mut world = world(at_life(&[ANKH, GEOPEDE], 20, 20), Preferences::default());
    runs_of(&mut world, 1);
    let before = pile(&world);
    let mut duel = world.resource_mut::<Duel>();
    carry(&mut duel, Some(before[0]));
    duel.view.as_mut().expect("a view").trigger_order[0].twin = 9;
    assert!(!place(&mut duel, before[0], 1));
    assert!(!step(&mut duel, before[0], true));
    assert!(!walk(&mut duel, true) && !walk_to(&mut duel, 1));
    carry(&mut duel, None);
    let sheet = duel.trigger_sheet.as_ref().expect("the sheet");
    assert!(sheet.desk.carried.is_empty());
    carry(&mut duel, Some(before[0]));
    let sheet = duel.trigger_sheet.as_ref().expect("the sheet");
    assert!(sheet.desk.carried.is_empty(), "nothing is taken up either");
    assert_eq!(pile(&world), before);
}

/// Presses a key through the client's own reader of the keyboard.
fn types(world: &mut World, code: KeyCode, key: bevy::input::keyboard::Key) {
    use bevy::input::ButtonState;
    use bevy::input::keyboard::KeyboardInput;
    let mut pressed = ButtonInput::<KeyCode>::default();
    pressed.press(code);
    world.insert_resource(pressed);
    world.insert_resource(Messages::<KeyboardInput>::default());
    world.write_message(KeyboardInput {
        key_code: code,
        logical_key: key,
        state: ButtonState::Pressed,
        text: None,
        repeat: false,
        window: Entity::PLACEHOLDER,
    });
    world.run_system_once(crate::input::keyboard).unwrap();
}

/// Takes a row up as Space does, on the sheet the question opened.
fn take_up(world: &mut World, card: ObjectId) {
    let duel = &mut *world.resource_mut::<Duel>();
    let view = duel.view.as_ref().expect("a view");
    let interaction = duel.interaction.as_mut().unwrap();
    duel.browser.follow(view, Some(&*interaction));
    interaction.focus_arrangement_on(card);
    interaction.toggle(card);
    assert!(interaction.is_selected(card), "it is held");
}

/// Folded the order is out of sight, so no key changes it but the one
/// that brings the sheet back.
#[test]
fn a_folded_sheet_takes_no_key_but_the_way_back() {
    use bevy::input::keyboard::Key;
    let letter = |c: &str| Key::Character(c.into());
    let mut world = world(
        asked(vec![egg_about(0, ME), egg_about(1, THEM)]),
        Preferences::default(),
    );
    world.init_resource::<crate::table::CameraRig>();
    world.init_resource::<crate::settings::ClientSettings>();
    world.run_system_once(keep_up).unwrap();
    types(&mut world, KeyCode::KeyR, letter("r"));
    let turned = pile(&world);
    types(&mut world, KeyCode::KeyR, letter("r"));
    let shown = pile(&world);
    assert_ne!(shown, turned, "open, R reverses");
    take_up(&mut world, shown[0]);
    types(&mut world, KeyCode::ArrowDown, Key::ArrowDown);
    assert_eq!(pile(&world), turned, "open, the arrows move what is held");
    types(&mut world, KeyCode::ArrowUp, Key::ArrowUp);
    assert_eq!(pile(&world), shown);

    types(&mut world, KeyCode::KeyX, letter("x"));
    assert!(sheet(&world).desk.folded);
    for (code, key) in [
        (KeyCode::KeyR, letter("r")),
        (KeyCode::Digit2, letter("2")),
        (KeyCode::End, Key::End),
        (KeyCode::KeyM, letter("m")),
        (KeyCode::ArrowDown, Key::ArrowDown),
    ] {
        let reach = reach_of(sheet(&world), &shown);
        types(&mut world, code, key);
        assert_eq!(pile(&world), shown, "{code:?} moved a row out of sight");
        assert_eq!(reach_of(sheet(&world), &shown), reach, "{code:?}");
    }
    types(&mut world, KeyCode::KeyX, letter("x"));
    assert!(!sheet(&world).desk.folded);
}
