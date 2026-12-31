//! While a question waits (`docs/client/zones.md` §"While a question
//! waits"): its dialog can be put aside in every way a player tries to
//! leave it, nothing is lost by it, nothing is answered or played over it,
//! and it comes back as it was. Every kind of question that opens the
//! dialog goes through every one of them, by the systems a key and a press
//! really reach.

#[allow(clippy::wildcard_imports)] // this module's own vocabulary
use super::*;
use baylee_client_core::guard::{Held, InDialog, in_dialog};
use baylee_client_core::i18n::Refusal;
use baylee_client_core::test_support::{Asked, ViewBuilder, every_question, printed};
use baylee_view::{ClockAnswer, LogEntry, LogEvent, LogTail, PlayerView};
use bevy::input::ButtonInput;
use bevy::input::keyboard::KeyboardInput;
use bevy::prelude::{App, KeyCode, Update};

/// The two cards every question here is about, and one in the hand.
const CARDS: [u32; 2] = [1, 2];
const IN_HAND: u32 = 30;

fn me() -> PlayerId {
    PlayerId::new(0)
}

/// A table on which `question` opens the dialog: its cards lie in the
/// graveyard, or are shown where it is about shown cards.
fn view_for(question: &Pending) -> PlayerView {
    let cards = || {
        CARDS
            .iter()
            .map(|slot| printed(*slot, 0, "Forest", 3))
            .collect()
    };
    let view = ViewBuilder::new(2).with_hand(vec![("Island", IN_HAND, 4)]);
    match in_dialog(question) {
        InDialog::AboutShownCards => view.with_looking_at(cards()),
        _ => view.with_graveyard(0, cards()),
    }
    .build()
}

/// Every question that opens the dialog, asked of this seat.
fn dialogs() -> Vec<Asked> {
    let asked: Vec<Asked> = every_question(me(), &CARDS.map(obj))
        .into_iter()
        .filter(|asked| in_dialog(&asked.question) != InDialog::Never)
        .collect();
    assert_eq!(asked.len(), 23, "a kind opens the dialog and is not asked");
    asked
}

fn duel_asked(question: &Pending) -> crate::Duel {
    let mut duel = crate::Duel::default();
    duel.receive_view(view_for(question));
    duel.receive_question(question.clone(), None);
    assert!(
        duel.browser.is_open() && duel.browser.answering(),
        "{question:?} opens no dialog"
    );
    duel
}

/// The question with something chosen, where a pick or a number is its
/// answer: what must not be lost.
fn half_built(question: &Pending) -> crate::Duel {
    let mut duel = duel_asked(question);
    if let Some(asked) = duel.building() {
        asked.toggle(obj(CARDS[0]));
        asked.set_number(1);
    }
    duel
}

fn table(duel: crate::Duel) -> App {
    let mut app = pointer_app(duel);
    app.init_resource::<ButtonInput<KeyCode>>()
        .add_message::<KeyboardInput>()
        .add_systems(Update, keyboard);
    app
}

fn duel(app: &App) -> &crate::Duel {
    app.world().resource::<crate::Duel>()
}

fn draft(app: &App) -> String {
    format!("{:?}", duel(app).interaction)
}

fn tap(app: &mut App, key: KeyCode) {
    let mut keys = app.world_mut().resource_mut::<ButtonInput<KeyCode>>();
    keys.press(key);
    app.world_mut().write_message(KeyboardInput {
        key_code: key,
        logical_key: printed_on(key),
        state: bevy::input::ButtonState::Pressed,
        text: None,
        repeat: false,
        window: bevy::prelude::Entity::PLACEHOLDER,
    });
    app.update();
    let mut keys = app.world_mut().resource_mut::<ButtonInput<KeyCode>>();
    keys.release(key);
    keys.clear();
    app.update();
}

fn finger() -> bevy::picking::pointer::PointerId {
    bevy::picking::pointer::PointerId::Touch(1)
}

/// Every way a player leaves the dialog, or tries to do something else.
const WAYS_OUT: [&str; 6] = [
    "Esc",
    "its button",
    "its button, by finger",
    "the shelf's door",
    "a press beside it",
    "a press on a card of the hand",
];

fn leave(app: &mut App, way: &str) {
    match way {
        "Esc" => tap(app, KeyCode::Escape),
        "its button" => {
            let button = app.world_mut().spawn(crate::hud::TrayMinimise).id();
            click(app, button);
        }
        "its button, by finger" => {
            let button = app.world_mut().spawn(crate::hud::TrayMinimise).id();
            click_with(app, button, finger());
        }
        "the shelf's door" => {
            let door = app.world_mut().spawn(crate::hud::TrayZones).id();
            click(app, door);
        }
        "a press beside it" => {
            let felt = app.world_mut().spawn_empty().id();
            click(app, felt);
        }
        "a press on a card of the hand" => {
            let card = app
                .world_mut()
                .spawn(crate::hud::HandCardVisual {
                    object: obj(IN_HAND),
                })
                .id();
            click(app, card);
        }
        other => panic!("{other} is no way out"),
    }
}

fn come_back(app: &mut App, way: &str) {
    match way {
        "Esc" => tap(app, KeyCode::Escape),
        "G" => tap(app, KeyCode::KeyG),
        "the bar" => {
            let bar = app.world_mut().spawn(crate::hud::tray::WaitingBar).id();
            click(app, bar);
        }
        "the bar, by finger" => {
            let bar = app.world_mut().spawn(crate::hud::tray::WaitingBar).id();
            click_with(app, bar, finger());
        }
        "the shelf's door" => {
            let door = app.world_mut().spawn(crate::hud::TrayZones).id();
            click(app, door);
        }
        other => panic!("{other} is no way back"),
    }
}

fn holds_a_card(app: &App) -> bool {
    let order = duel(app).interaction.as_ref().and_then(|i| i.arrangement());
    order.is_some_and(|order| order.held().is_some())
}

/// Every kind, every way out, every way back: aside and back again, with the
/// choice as it was and not a word to the game.
#[test]
fn every_way_out_puts_the_question_aside_and_loses_nothing() {
    for Asked { kind, question, .. } in dialogs() {
        for way in WAYS_OUT {
            for back in [
                "Esc",
                "G",
                "the bar",
                "the bar, by finger",
                "the shelf's door",
            ] {
                let mut app = table(half_built(&question));
                if way == "Esc" && holds_a_card(&app) {
                    // A card of an order taken up is put down first.
                    leave(&mut app, way);
                    assert!(duel(&app).browser.is_open(), "{kind}: Esc left it");
                    assert!(!holds_a_card(&app), "{kind}: still held");
                }
                let before = draft(&app);
                if way == "G" && duel(&app).writes_into_a_chooser() {
                    // A letter of the name being looked for.
                    leave(&mut app, way);
                    assert!(duel(&app).browser.is_open(), "{kind}: a letter left it");
                    continue;
                }
                leave(&mut app, way);
                assert!(duel(&app).question_is_aside(), "{kind}: {way} left it open");
                assert!(!duel(&app).browser.is_open(), "{kind}: {way}");
                assert_eq!(draft(&app), before, "{kind}: {way} changed the choice");

                come_back(&mut app, back);
                assert!(
                    duel(&app).browser.is_open() && !duel(&app).question_is_aside(),
                    "{kind}: {back} did not bring it back"
                );
                assert_eq!(draft(&app), before, "{kind}: {back} changed the choice");
                assert_eq!(duel(&app).outbox(), &[], "{kind}: {way}, {back}");
            }
        }
    }
}

/// Put aside, the question takes no key and no press, and nothing else is
/// begun: no card played or armed, no menu opened, no pass and no skip laid
/// down for later. The player is told once why.
#[test]
fn nothing_is_answered_or_begun_while_the_question_waits() {
    for Asked {
        kind,
        question,
        answer,
    } in dialogs()
    {
        let mut app = table(half_built(&question));
        leave(&mut app, "its button");
        let before = draft(&app);
        for key in [
            KeyCode::Space,
            KeyCode::Enter,
            KeyCode::KeyY,
            KeyCode::KeyN,
            KeyCode::KeyO,
            KeyCode::KeyK,
            KeyCode::ArrowUp,
            KeyCode::Digit1,
        ] {
            tap(&mut app, key);
            assert_eq!(duel(&app).outbox(), &[], "{kind}: {key:?} was sent");
            assert_eq!(draft(&app), before, "{kind}: {key:?} changed the choice");
        }
        leave(&mut app, "a press on a card of the hand");
        {
            let mut duel = app.world_mut().resource_mut::<crate::Duel>();
            crate::input::play_from_the_hand(&mut duel, obj(IN_HAND));
            crate::input::activate(&mut duel, obj(CARDS[0]), true);
            // A combat declaration may be skipped past: that declares nobody.
            if duel.standing().skipping().is_some() {
                duel.skip_turn();
                crate::hud::next_phase(&mut duel);
            }
            if let Some(answer) = answer {
                assert!(!duel.submit(answer), "{kind} was answered unseen");
            }
            for deed in [
                PlayerAction::PassPriority,
                PlayerAction::CastSpell { card: obj(IN_HAND) },
                PlayerAction::PlayLand { card: obj(IN_HAND) },
            ] {
                assert!(!duel.submit(deed.clone()), "{kind} let {deed:?} through");
            }
        }
        let now = duel(&app);
        assert_eq!(now.outbox(), &[], "{kind}");
        assert_eq!(draft(&app), before, "{kind}");
        assert!(now.question_is_aside(), "{kind} was opened by a refusal");
        assert!(now.autopilot.is_none(), "{kind}: a skip was laid down");
        assert!(now.armed.is_none() && now.mana_run.is_none(), "{kind}");
        assert!(
            now.cast_menu.is_none() && now.ability_menu.is_none(),
            "{kind}"
        );
        assert_eq!(
            now.last_error,
            Held::PutAside.sentence().map(Refusal::Said),
            "{kind}: the player was not told why"
        );
        assert!(now.aside.knocks > 0, "{kind}: the bar did not answer");
        // What the rules allow at any time stays possible.
        let mut duel = app.world_mut().resource_mut::<crate::Duel>();
        assert!(duel.submit(PlayerAction::Concede), "{kind}");
    }
}

/// A new view, the same question sent again, a lost link: the dialog stays
/// where the player left it and the choice as it was.
#[test]
fn a_new_view_and_a_lost_link_keep_the_choice() {
    for Asked { kind, question, .. } in dialogs() {
        for aside in [false, true] {
            let mut duel = half_built(&question);
            duel.browser.set_filter("t:land");
            if aside {
                duel.put_the_sheet_down();
            }
            let before = format!("{:?}", duel.interaction);
            let same = |duel: &crate::Duel, when: &str| {
                let told = format!("{:?}", duel.interaction);
                assert_eq!(
                    told.replace("kept: true", "kept: false"),
                    before.replace("kept: true", "kept: false"),
                    "{kind}, {when}"
                );
                assert_eq!(duel.question_is_aside(), aside, "{kind}, {when}");
                assert_eq!(duel.browser.is_open(), !aside, "{kind}, {when}");
                assert_eq!(duel.browser.filter(), "t:land", "{kind}, {when}");
            };
            duel.receive_view(view_for(&question));
            same(&duel, "a new view");
            duel.receive_question(question.clone(), None);
            same(&duel, "the question again");

            duel.interrupt_answer();
            assert!(duel.interaction.is_none(), "{kind}");
            duel.receive_view(view_for(&question));
            duel.receive_question(question.clone(), None);
            same(&duel, "a lost link");
        }
    }
}

/// A card in the dialog that the question does not offer is no press beside
/// it: the dialog stays, the choice stays, and the player is told why.
#[test]
fn a_card_that_is_not_offered_leaves_the_dialog_standing() {
    for Asked { kind, question, .. } in dialogs() {
        let mut app = table(half_built(&question));
        let before = draft(&app);
        let stranger = ObjectId::new(4711, 0);
        let row = app
            .world_mut()
            .spawn(crate::hud::TrayCard { object: stranger })
            .id();
        click(&mut app, row);
        assert!(duel(&app).browser.is_open(), "{kind}: it was put aside");
        assert_eq!(draft(&app), before, "{kind}");
        assert!(duel(&app).last_error.is_some(), "{kind}: nobody said why");
        assert_eq!(duel(&app).outbox(), &[], "{kind}");
    }
}

/// An answer the game refuses comes back as the choice it was, to be put
/// right: nobody ticks five cards twice for one that would not do.
#[test]
fn a_refused_answer_is_the_choice_again() {
    for Asked {
        kind,
        question,
        answer,
    } in dialogs()
    {
        let mut duel = half_built(&question);
        let before = duel.interaction.as_ref().expect("asked").saved();
        assert!(duel.submit(answer.expect("every dialog has an answer")));
        // As `flush_outbox` lets the question go.
        duel.outbox.clear();
        duel.in_flight = duel.interaction.take();
        duel.take_back_the_answer();
        duel.receive_view(view_for(&question));
        duel.receive_question(question.clone(), None);
        let now = duel.interaction.as_ref().expect("asked again");
        assert_eq!(now.saved(), before, "{kind}");
        assert!(!now.is_sent(), "{kind} cannot be answered again");
        assert!(duel.browser.is_open(), "{kind}");
    }
}

/// Two questions one after another never share a choice, however alike they
/// read: an answer that has left takes its draft with it, and so does one
/// the house gave in this seat's place.
#[test]
fn two_questions_never_share_a_choice() {
    for Asked {
        kind,
        question,
        answer,
    } in dialogs()
    {
        let fresh = format!("{:?}", duel_asked(&question).interaction);

        let mut duel = half_built(&question);
        let answer = answer.expect("every dialog has an answer");
        assert!(duel.submit(answer.clone()), "{kind} takes no answer");
        assert!(!duel.submit(answer), "{kind} is answered twice");
        duel.receive_view(view_for(&question));
        duel.receive_question(question.clone(), None);
        assert_eq!(format!("{:?}", duel.interaction), fresh, "{kind}, answered");

        for (link_lost, event) in [
            (
                false,
                LogEvent::TimedOut {
                    player: me(),
                    answer: ClockAnswer::Passed,
                },
            ),
            (true, LogEvent::StandIn { player: me() }),
        ] {
            let mut duel = half_built(&question);
            duel.put_the_sheet_down();
            if link_lost {
                duel.interrupt_answer();
            }
            duel.hear_who_answered(&told(7, 1, event.clone()), me());
            duel.receive_view(view_for(&question));
            duel.receive_question(question.clone(), None);
            assert_eq!(
                format!("{:?}", duel.interaction),
                fresh,
                "{kind}, {event:?}"
            );
            assert!(duel.browser.is_open(), "{kind}: the next one is unseen");
        }
    }
}

fn told(from: u32, repeat: u32, event: LogEvent) -> LogTail {
    LogTail {
        from,
        entries: vec![LogEntry {
            turn: 3,
            repeat,
            at: 0,
            event,
            phase: None,
            step: None,
        }],
    }
}

/// The line that says so is counted by its place and how often it repeats:
/// the same log told again is no news, another seat's clock is not ours.
#[test]
fn the_house_is_heard_once_per_answer() {
    let question = &dialogs()[0].question;
    let mine = LogEvent::TimedOut {
        player: me(),
        answer: ClockAnswer::Passed,
    };
    let mut duel = half_built(question);
    duel.hear_who_answered(&told(7, 1, mine.clone()), me());
    duel.receive_question(question.clone(), None);
    let sent = |duel: &crate::Duel| duel.interaction.as_ref().expect("asked").is_sent();

    duel.hear_who_answered(&told(7, 1, mine.clone()), me());
    assert!(!sent(&duel), "a log told again answered the question");
    let theirs = LogEvent::TimedOut {
        player: PlayerId::new(1),
        answer: ClockAnswer::Passed,
    };
    duel.hear_who_answered(&told(8, 1, theirs), me());
    assert!(!sent(&duel), "another seat's clock answered the question");
    duel.hear_who_answered(&told(7, 2, mine), me());
    assert!(sent(&duel), "the second time in a row went unheard");
}

/// Two players waiting on each other: what is asked of the other seat opens
/// nothing here, holds nothing here and is not ours to answer.
#[test]
fn another_seats_question_holds_nothing_here() {
    let other = PlayerId::new(1);
    for Asked {
        kind,
        question,
        answer,
    } in every_question(other, &CARDS.map(obj))
        .into_iter()
        .filter(|asked| in_dialog(&asked.question) != InDialog::Never)
    {
        let mut duel = crate::Duel::default();
        duel.receive_view(ViewBuilder::new(2).with_awaiting(Some(1)).build());
        duel.receive_question(question.clone(), None);
        assert!(!duel.browser.is_open(), "{kind} opened somebody else's");
        assert!(!duel.question_is_aside(), "{kind}");
        assert_eq!(duel.standing().at_rest(), None, "{kind}");
        assert!(!duel.submit(answer.expect("an answer")), "{kind}");
        assert_eq!(duel.outbox(), &[], "{kind}");
        // A look round the piles is always free.
        duel.toggle_the_sheet();
        assert!(
            duel.browser.is_open() && !duel.browser.answering(),
            "{kind}"
        );
    }
}

/// A question of a player this seat controls (CR 724.5) is this seat's: it
/// waits, it is put aside and it holds the rest like one of its own.
#[test]
fn a_controlled_players_question_waits_like_ones_own() {
    let theirs = PlayerId::new(1);
    let question = every_question(theirs, &CARDS.map(obj))
        .into_iter()
        .find(|asked| asked.kind == "ChooseCards")
        .expect("a card question")
        .question;
    let view = || {
        ViewBuilder::new(2)
            .with_graveyard(
                1,
                CARDS
                    .iter()
                    .map(|slot| printed(*slot, 1, "Forest", 3))
                    .collect(),
            )
            .controlling(1, vec![("Island", IN_HAND, 4)])
            .build()
    };
    let mut duel = crate::Duel::default();
    duel.receive_view(view());
    duel.receive_question(question.clone(), None);
    assert!(duel.browser.answering(), "it opened no dialog");
    duel.building().expect("ours").toggle(obj(CARDS[0]));
    duel.put_the_sheet_down();
    assert!(duel.question_is_aside());
    assert!(!duel.submit(PlayerAction::PassPriority));
    assert_eq!(duel.standing().at_rest(), Some(Held::PutAside));

    duel.receive_view(view());
    duel.receive_question(question, None);
    assert!(duel.question_is_aside());
    duel.bring_the_question_back();
    assert!(
        duel.interaction
            .as_ref()
            .unwrap()
            .is_selected(obj(CARDS[0]))
    );

    // The control ends while it waits: nothing of theirs stays behind.
    duel.put_the_sheet_down();
    duel.receive_view(ViewBuilder::new(2).build());
    assert!(
        !duel.question_is_aside(),
        "a bar stands for nobody's question"
    );
}

/// The clock runs out on a question put aside: it opens by itself ten
/// seconds before, once, and stays aside when the player means it.
#[test]
fn the_last_seconds_open_the_question_once() {
    let question = &dialogs()[0].question;
    let mut duel = half_built(question);
    let asked = |duel: &mut crate::Duel, left_ms| duel.clock.sync(Some(left_ms), true);
    let mut app = App::new();
    asked(&mut duel, 60_000);
    duel.put_the_sheet_down();
    app.insert_resource(duel)
        .add_systems(Update, crate::aside::reopen_in_time);
    let set = |app: &mut App, left_ms| {
        asked(&mut app.world_mut().resource_mut::<crate::Duel>(), left_ms);
        app.update();
    };
    set(&mut app, 10_500);
    assert!(
        self::duel(&app).question_is_aside(),
        "it came back too soon"
    );
    set(&mut app, 9_900);
    assert!(self::duel(&app).browser.is_open(), "it ran out unseen");
    app.world_mut()
        .resource_mut::<crate::Duel>()
        .put_the_sheet_down();
    set(&mut app, 5_000);
    assert!(
        self::duel(&app).question_is_aside(),
        "it was opened against the player's word"
    );
}

/// "None of them" asks back once in the dialog where there was a card to
/// take, a pick in between takes the question back, and only the second
/// press is the answer.
#[test]
fn none_of_them_is_asked_back_once() {
    let mut app = table(duel_searching(0));
    let none = app.world_mut().spawn(crate::hud::TrayNone).id();
    click(&mut app, none);
    assert_eq!(duel(&app).outbox(), &[], "one press gave the cards away");
    assert!(duel(&app).none_is_asked());
    app.world_mut()
        .resource_mut::<crate::Duel>()
        .building()
        .expect("asked")
        .toggle(obj(1));
    click(&mut app, none);
    assert_eq!(duel(&app).outbox(), &[], "the pick did not take it back");
    let back = app.world_mut().spawn(crate::hud::tray::TrayNoneBack).id();
    click(&mut app, back);
    assert!(!duel(&app).none_is_asked(), "the way back is a way back");
    click(&mut app, none);
    assert_eq!(duel(&app).outbox(), &[], "and it is asked anew");
    click(&mut app, none);
    assert_eq!(
        duel(&app).outbox(),
        &[PlayerAction::ChooseObjects { objects: vec![] }]
    );
}

/// What the player presses reaches an answer through one door
/// ([`crate::Duel::building`]), which is shut while the question is aside.
#[test]
fn the_input_changes_an_answer_through_one_door() {
    let folder = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("src/input");
    let mut read = 0;
    for entry in std::fs::read_dir(folder).expect("the input's folder") {
        let path = entry.expect("an entry of it").path();
        if path.extension().is_none_or(|kind| kind != "rs") {
            continue;
        }
        let text = std::fs::read_to_string(&path).expect("a source file");
        let code: String = text.split_whitespace().collect();
        assert!(
            !code.contains("interaction.as_mut()"),
            "{} changes an answer past `Duel::building`",
            path.display()
        );
        read += 1;
    }
    assert!(read > 12, "only {read} files read");
}
