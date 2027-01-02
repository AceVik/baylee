//! The page over made-up answers: what every section says, in every language,
//! with every answer, without one, and what an order asks before it is given.

use std::collections::BTreeSet;

use super::moments::Clock;
use super::orders::{Deed, Intent, Reach};
use super::own::Own;
use super::section::{Rights, Section, Side};
use super::sheet::{self, Block, Control, State, Tone, Weight};
use super::wanted::{Answered, Answers, AtCentral, Trouble, Wanted};
use super::{Act, Desk, Detail, Effect};
use crate::i18n::{Lang, Phrase};
use crate::manage::asks::{Order, Question, Sought};
use crate::manage::central::Answer;
use crate::manage::games::Played;
use crate::manage::made_up::stand::{MadeUp, NOW, pages};
use crate::manage::wanted_cards::Which;
use crate::manage::{Kind, Stage};

mod machine;
mod records;
mod seasons;
mod services;
mod today;

const CLOCK: Clock = Clock {
    now: NOW,
    offset: 3_600,
};
const BOTH: Rights = Rights {
    gateway: true,
    central: Some(true),
};

fn desk() -> Desk {
    let mut desk = Desk::default();
    desk.grant(BOTH);
    desk.opened(0.0);
    desk
}

fn press(desk: &mut Desk, act: Act) -> Vec<Effect> {
    desk.press(act, "", Lang::En, CLOCK, 0.0)
}

fn turned(section: Section, made_up: MadeUp) -> Desk {
    let mut desk = desk();
    press(&mut desk, Act::Section(section));
    made_up.stand(&mut desk, CLOCK, 0.0);
    desk
}

fn control_words(control: &Control, words: &mut Vec<String>) {
    match control {
        Control::Choice { label, options } => {
            words.extend(label.clone());
            words.extend(options.iter().map(|option| option.0.clone()));
        }
        Control::Press { text, off, .. } => {
            words.push(text.clone());
            words.extend(off.clone());
        }
        Control::Find(text) => words.push(text.clone()),
        Control::Step { label, value, .. } => words.extend([label.clone(), value.clone()]),
    }
}

fn block_words(block: &Block, lang: Lang, words: &mut Vec<String>) {
    match block {
        Block::Heading(text)
        | Block::Picture { alt: text, .. }
        | Block::Prose { text }
        | Block::Note(text, _)
        | Block::State(State::Empty(text) | State::Refused(text, _)) => words.push(text.clone()),
        Block::Tiles(tiles) => {
            for tile in tiles {
                words.extend([tile.label.clone(), tile.value.clone()]);
                words.extend(tile.note.clone());
                words.extend(tile.change.as_ref().map(|change| change.text.clone()));
            }
        }
        Block::Plot(plot) => {
            words.extend([plot.title.clone(), plot.along.clone()]);
            words.extend(plot.series.iter().map(|series| series.name.clone()));
            block_words(&Block::Table(plot.table(lang)), lang, words);
        }
        Block::Table(table) => {
            words.extend(table.title.clone());
            words.extend(table.note.clone());
            words.extend(table.columns.iter().map(|column| column.name.clone()));
            words.extend(table.empty.clone().filter(|_| table.rows.is_empty()));
            for row in &table.rows {
                words.extend(row.cells.iter().map(|cell| cell.text.clone()));
                for press in &row.presses {
                    control_words(press, words);
                }
                assert_eq!(row.cells.len(), table.columns.len(), "{}", table.id);
            }
            let keys: BTreeSet<&str> = table.rows.iter().map(|row| row.key.as_str()).collect();
            assert_eq!(keys.len(), table.rows.len(), "{} has a key twice", table.id);
        }
        Block::Halves(a, b) => {
            block_words(a, lang, words);
            block_words(b, lang, words);
        }
        Block::Controls(controls) | Block::Settings(controls) => {
            for control in controls {
                control_words(control, words);
            }
        }
        Block::Facts(facts) => {
            for fact in facts {
                words.extend([fact.name.clone(), fact.value.clone()]);
            }
        }
        Block::Words { label, text } => words.extend([label.clone(), text.clone()]),
        Block::Code { title, text, .. } => words.extend([title.clone(), text.clone()]),
        Block::State(State::Loading) => {}
        Block::Status(status) => {
            words.push(status.text.clone());
            words.extend(status.note.clone());
        }
        Block::Wants(wants) => {
            for want in wants {
                words.push(want.text.clone());
                words.extend(want.since.clone());
                if let Some(press) = &want.press {
                    control_words(press, words);
                }
            }
        }
        Block::Timeline(timeline) => {
            words.extend([timeline.title.clone(), timeline.empty.clone()]);
            for moment in &timeline.moments {
                words.extend([moment.at.clone(), moment.text.clone()]);
            }
        }
        Block::Gauges(gauges) => {
            for gauge in gauges {
                words.extend([gauge.label.clone(), gauge.value.clone()]);
                words.extend(gauge.note.clone());
            }
        }
        Block::Cores(cores) => {
            words.extend([cores.label.clone(), cores.value.clone()]);
            words.extend(cores.note.clone());
        }
    }
}

fn words(desk: &Desk, lang: Lang) -> Vec<String> {
    let sheet = desk.sheet(lang, CLOCK, 0.0);
    let mut words = Vec::new();
    for control in &sheet.controls {
        control_words(control, &mut words);
    }
    for block in &sheet.blocks {
        block_words(block, lang, &mut words);
    }
    words
}

fn states(blocks: &[Block]) -> Vec<&State> {
    let mut found = Vec::new();
    for block in blocks {
        match block {
            Block::State(state) => found.push(state),
            Block::Halves(a, b) => {
                found.extend(states(std::slice::from_ref(a)));
                found.extend(states(std::slice::from_ref(b)));
            }
            _ => {}
        }
    }
    found
}

fn table<'a>(blocks: &'a [Block], id: &str) -> &'a super::sheet::Table {
    fn find<'a>(block: &'a Block, id: &str) -> Option<&'a super::sheet::Table> {
        match block {
            Block::Table(table) if table.id == id => Some(table),
            Block::Halves(a, b) => find(a, id).or_else(|| find(b, id)),
            _ => None,
        }
    }
    blocks
        .iter()
        .find_map(|block| find(block, id))
        .unwrap_or_else(|| panic!("no table {id}"))
}

fn plot<'a>(blocks: &'a [Block], id: &str) -> &'a super::sheet::Plot {
    fn find<'a>(block: &'a Block, id: &str) -> Option<&'a super::sheet::Plot> {
        match block {
            Block::Plot(plot) if plot.id == id => Some(plot),
            Block::Halves(a, b) => find(a, id).or_else(|| find(b, id)),
            _ => None,
        }
    }
    blocks
        .iter()
        .find_map(|block| find(block, id))
        .unwrap_or_else(|| panic!("no chart {id}"))
}

/// An answer that was on its way when an order was given may be from before it.
#[test]
fn an_order_outdates_what_is_on_its_way_too() {
    let mut answers = Answers::default();
    let wanted = Wanted::Live;
    let live = || Ok(Answered::Live(Box::default()));
    assert!(answers.due(&wanted, 100.0, 0.0));
    answers.sent(&wanted);
    answers.outdated(Side::Gateway);
    assert!(!answers.due(&wanted, 100.0, 0.0), "it is asked for already");
    answers.take(&wanted, 101.0, live());
    assert!(answers.due(&wanted, 101.0, 0.0), "and again");
    answers.sent(&wanted);
    answers.take(&wanted, 102.0, live());
    assert!(!answers.due(&wanted, 102.0, 0.0));
}

#[test]
fn every_page_says_something_in_every_language() {
    for (name, desk) in pages(CLOCK) {
        let sheet = desk.sheet(Lang::En, CLOCK, 0.0);
        assert!(!sheet.blocks.is_empty(), "{name} is blank");
        for state in states(&sheet.blocks) {
            assert!(
                matches!(state, State::Empty(_)),
                "{name}: {state:?} with every answer there"
            );
        }
        for lang in Lang::ALL {
            for word in words(&desk, lang) {
                assert!(!word.contains(['{', '}']), "{name} {lang:?}: {word}");
                assert!(!word.trim().is_empty(), "{name} {lang:?} has an empty word");
            }
        }
    }
}

#[test]
fn without_an_answer_a_page_is_loading_and_shows_no_number() {
    for section in Section::ALL {
        let mut desk = desk();
        press(&mut desk, Act::Section(section));
        let sheet = desk.sheet(Lang::En, CLOCK, 0.0);
        assert!(
            states(&sheet.blocks).contains(&&State::Loading)
                || section == Section::Cards && !states(&sheet.blocks).is_empty(),
            "{section:?} does not say that it is loading"
        );
        assert!(
            !sheet
                .blocks
                .iter()
                .any(|block| matches!(block, Block::Tiles(_))),
            "{section:?} shows tiles without an answer"
        );
    }
}

#[test]
fn a_refused_answer_is_said_and_can_be_asked_for_again() {
    let mut desk = desk();
    press(&mut desk, Act::Section(Section::Statistics));
    let wants = desk.sheet(Lang::En, CLOCK, 0.0).wants;
    for wanted in &wants {
        desk.sent(wanted);
        desk.take(wanted, Err(Trouble::Busy), 1.0);
    }
    let sheet = desk.sheet(Lang::En, CLOCK, 1.0);
    let states = states(&sheet.blocks);
    assert!(
        matches!(states[..], [State::Refused(_, true)]),
        "{states:?}"
    );
    assert!(desk.due(&wants, 2.0).is_empty(), "asked again at once");
    press(&mut desk, Act::Retry);
    assert_eq!(desk.due(&wants, 2.0), wants);
}

#[test]
fn an_old_answer_stays_and_says_its_age() {
    let mut desk = turned(Section::Statistics, MadeUp::default());
    let before = words(&desk, Lang::En);
    for wanted in desk.sheet(Lang::En, CLOCK, 0.0).wants {
        desk.sent(&wanted);
        desk.take(&wanted, Err(Trouble::Unreachable), 400.0);
    }
    assert_eq!(words(&desk, Lang::En), before);
    let sheet = desk.sheet(Lang::En, CLOCK, 420.0);
    let stale = sheet.stale.expect("it is old");
    assert!(stale.contains("7 min"), "{stale}");
    assert_eq!(sheet.as_of, Some(NOW - 420));
}

#[test]
fn an_account_sees_the_sections_of_its_rights() {
    let mut desk = Desk::default();
    desk.grant(Rights {
        gateway: true,
        central: Some(false),
    });
    assert!(desk.sections().iter().all(|s| s.side() == Side::Gateway));
    assert!(desk.sections().contains(&Section::Statistics));
    desk.grant(Rights {
        gateway: false,
        central: Some(true),
    });
    assert!(desk.sections().iter().all(|s| s.side() == Side::Central));
    assert_eq!(
        desk.section().side(),
        Side::Central,
        "it left the gateway's"
    );
    desk.grant(BOTH);
    assert_eq!(desk.sections().len(), Section::ALL.len());
}

#[test]
fn central_opens_its_sections_only_once_it_answered() {
    let mut desk = Desk::default();
    desk.grant(Rights {
        gateway: true,
        central: None,
    });
    assert!(!desk.sections().contains(&Section::Ladder));
    let wanted = Wanted::Central(AtCentral::Overview);
    desk.take(&wanted, MadeUp::default().answer(&wanted), 0.0);
    assert!(desk.sections().contains(&Section::Ladder));
    let mut other = Desk::default();
    other.grant(Rights {
        gateway: true,
        central: None,
    });
    other.take(&wanted, Err(Trouble::Missing), 0.0);
    assert!(!other.sections().contains(&Section::Ladder));
}

#[test]
fn an_older_gateway_shows_what_it_has_and_no_error() {
    let old = MadeUp {
        older: true,
        central: false,
        ..MadeUp::default()
    };
    let mut desk = Desk::default();
    desk.grant(Rights {
        gateway: true,
        central: Some(false),
    });
    press(&mut desk, Act::Section(Section::Tables));
    old.stand(&mut desk, CLOCK, 0.0);
    let sections = desk.sections();
    assert_eq!(
        sections,
        Section::ALL
            .into_iter()
            .filter(|section| section.of_old())
            .collect::<Vec<_>>()
    );
    assert!(sections.contains(&Section::Overview) && sections.contains(&Section::Server));
    for section in sections {
        press(&mut desk, Act::Section(section));
        old.stand(&mut desk, CLOCK, 0.0);
        let sheet = desk.sheet(Lang::En, CLOCK, 0.0);
        assert!(
            states(&sheet.blocks)
                .iter()
                .all(|state| matches!(state, State::Empty(_))),
            "{section:?}: {:?}",
            states(&sheet.blocks)
        );
        assert!(
            // Its tables tell that it is still the older one.
            !sheet
                .wants
                .iter()
                .any(|w| matches!(w, Wanted::Gateway(question) if *question != Question::Tables)),
            "{section:?} asks an older gateway what it does not have"
        );
    }
}

/// The gateway has a pseudonym for a ranked chair, and Central the name.
#[test]
fn who_plays_a_ranked_game_is_told_by_central() {
    let turn = |desk: &mut Desk, act: &Act| {
        press(desk, act.clone());
        if *act == Act::Section(Section::Players) {
            press(desk, Act::Part(1));
        }
    };
    let ranked = |act: &Act| {
        let mut desk = desk();
        turn(&mut desk, act);
        desk
    };
    let game = MadeUp::default()
        .answer(&Wanted::Gateway(Question::Games(Sought::default())))
        .map(|answered| match answered {
            Answered::Games(page) => page.games,
            _ => Vec::new(),
        })
        .expect("games")
        .into_iter()
        .find(|game| game.kind == Played::Ranked)
        .expect("a ranked one");
    let running = "019b0000-0000-7000-8000-000000000001".to_owned();
    for act in [
        Act::Section(Section::Tables),
        Act::Section(Section::Players),
        Act::Section(Section::Games),
        Act::Open(Detail::Table(running)),
        Act::Open(Detail::Game(Box::new(game))),
    ] {
        let mut desk = ranked(&act);
        MadeUp::default().stand(&mut desk, CLOCK, 0.0);
        let told = words(&desk, Lang::En).join("|");
        assert!(told.contains("Ada#1000"), "{act:?}: {told}");
        assert!(
            told.contains("Merlin#1001"),
            "an AI player: {act:?}: {told}"
        );

        // A Central from before the question leaves the pseudonyms, and the
        // page as it is.
        let mut desk = ranked(&act);
        for _ in 0..8 {
            let wants = desk.sheet(Lang::En, CLOCK, 0.0).wants;
            for wanted in desk.due(&wants, 0.0) {
                let answer = match wanted {
                    Wanted::Central(AtCentral::Seated(_)) => Err(Trouble::Missing),
                    _ => MadeUp::default().answer(&wanted),
                };
                desk.take(&wanted, answer, 0.0);
            }
        }
        let sheet = desk.sheet(Lang::En, CLOCK, 0.0);
        assert!(states(&sheet.blocks).is_empty(), "{act:?}");
        let told = words(&desk, Lang::En).join("|");
        assert!(
            told.contains("Ranked player") || told.contains("No name yet"),
            "{act:?}: {told}"
        );

        // One whose operator has not switched the names on says so, and the page
        // repeats it.
        let mut desk = ranked(&act);
        for _ in 0..8 {
            let wants = desk.sheet(Lang::En, CLOCK, 0.0).wants;
            for wanted in desk.due(&wants, 0.0) {
                let answer = match wanted {
                    Wanted::Central(AtCentral::Seated(_)) => {
                        Ok(Answered::Central(Box::new(Answer::Seated {
                            games: Vec::new(),
                            switched_off: true,
                        })))
                    }
                    _ => MadeUp::default().answer(&wanted),
                };
                desk.take(&wanted, answer, 0.0);
            }
        }
        let told = words(&desk, Lang::En).join("|");
        let why = Phrase::ManageRankedNamesOff.text(Lang::En);
        assert!(told.contains(why), "{act:?}: {told}");
        assert!(!told.contains("Merlin#1001"), "{act:?}: {told}");

        // Who is an administrator of the gateway alone does not ask.
        let mut desk = Desk::default();
        desk.grant(Rights {
            gateway: true,
            central: Some(false),
        });
        desk.opened(0.0);
        turn(&mut desk, &act);
        for _ in 0..8 {
            let wants = desk.sheet(Lang::En, CLOCK, 0.0).wants;
            assert!(!wants.iter().any(|w| matches!(w, Wanted::Central(_))));
            for wanted in desk.due(&wants, 0.0) {
                desk.take(&wanted, MadeUp::default().answer(&wanted), 0.0);
            }
        }
    }
}

/// An older gateway has no decks, and a game's record is not kept for ever: the
/// rest of the page stands.
#[test]
fn a_game_and_a_player_without_decks_still_have_a_page() {
    let game = match MadeUp::default().answer(&Wanted::Gateway(Question::Games(Sought::default())))
    {
        Ok(Answered::Games(page)) => page.games[0].clone(),
        other => panic!("{other:?}"),
    };
    let player = game.chairs[0].account_id.clone().expect("a person");
    for (act, stands, decks) in [
        (
            Act::Open(Detail::Game(Box::new(game))),
            "game-chairs",
            "deck-1",
        ),
        (
            Act::Open(Detail::Player(player)),
            "person-games",
            "person-decks",
        ),
    ] {
        for has in [true, false] {
            let mut desk = desk();
            press(&mut desk, act.clone());
            for _ in 0..8 {
                let wants = desk.sheet(Lang::En, CLOCK, 0.0).wants;
                for wanted in desk.due(&wants, 0.0) {
                    let answer = match wanted {
                        Wanted::Gateway(
                            Question::GameDecks { .. } | Question::PlayerDecks { .. },
                        ) if !has => Err(Trouble::Missing),
                        _ => MadeUp::default().answer(&wanted),
                    };
                    desk.take(&wanted, answer, 0.0);
                }
            }
            let sheet = desk.sheet(Lang::En, CLOCK, 0.0);
            assert!(!table(&sheet.blocks, stands).rows.is_empty(), "{act:?}");
            let shown = words(&desk, Lang::En).join("|").contains("Forest");
            let listed = sheet.blocks.iter().any(|block| match block {
                Block::Table(table) => table.id == decks,
                Block::Halves(a, b) => [a, b]
                    .iter()
                    .any(|half| matches!(&***half, Block::Table(table) if table.id == decks)),
                _ => false,
            });
            assert_eq!(listed, has, "{act:?}");
            assert!(has || !shown);
            assert!(desk.sections().contains(&Section::Games));
            assert!(desk.sections().contains(&Section::Players));
        }
    }
}

/// Where the operator lets nobody see cards, where the asker sits with whoever
/// plays them, and while a game is still played, the page of a game and of a
/// player say so and list none.
#[test]
fn decks_that_are_kept_back_are_said_to_be_kept_back() {
    let game = match MadeUp::default().answer(&Wanted::Gateway(Question::Games(Sought::default())))
    {
        Ok(Answered::Games(page)) => page.games[0].clone(),
        other => panic!("{other:?}"),
    };
    let player = game.chairs[0].account_id.clone().expect("a person");
    let off: Result<&[u8], Trouble> = Ok(br#"{"switched_off":true,"decks":[]}"#);
    let seated: Result<&[u8], Trouble> = Ok(br#"{"seated":true,"decks":[]}"#);
    let (game, player) = (Detail::Game(Box::new(game)), Detail::Player(player));
    for (detail, told, says) in [
        (&game, off, Phrase::AdminSwitchedOff),
        (&player, off, Phrase::AdminSwitchedOff),
        (&game, seated, Phrase::ManageDecksSeated),
        (&player, seated, Phrase::ManageDecksSeated),
        (&game, Err(Trouble::StillPlayed), Phrase::ManageStillPlayed),
        (&game, Err(Trouble::Missing), Phrase::ManageNoDecksKept),
    ] {
        let mut desk = desk();
        press(&mut desk, Act::Open(detail.clone()));
        for _ in 0..8 {
            let wants = desk.sheet(Lang::En, CLOCK, 0.0).wants;
            for wanted in desk.due(&wants, 0.0) {
                let answer = match &wanted {
                    Wanted::Gateway(
                        question @ (Question::GameDecks { .. } | Question::PlayerDecks { .. }),
                    ) => told.and_then(|told| question.answered(told).ok_or(Trouble::Unfit)),
                    _ => MadeUp::default().answer(&wanted),
                };
                desk.take(&wanted, answer, 0.0);
            }
        }
        let shown = words(&desk, Lang::En).join("|");
        for why in [
            Phrase::AdminSwitchedOff,
            Phrase::ManageDecksSeated,
            Phrase::ManageStillPlayed,
            Phrase::ManageNoDecksKept,
        ] {
            let said = shown.contains(why.text(Lang::En));
            assert_eq!(said, why == says, "{why:?} at {detail:?}: {shown}");
        }
        assert!(!shown.contains("Forest"), "{detail:?}");
    }
}

#[test]
fn a_section_its_server_does_not_have_leaves_the_list() {
    let mut desk = desk();
    press(&mut desk, Act::Section(Section::Balance));
    let wanted = Wanted::Gateway(Question::Balance {
        days: 30,
        people_only: false,
    });
    assert!(desk.sheet(Lang::En, CLOCK, 0.0).wants.contains(&wanted));
    desk.take(&wanted, Err(Trouble::Missing), 0.0);
    let sheet = desk.sheet(Lang::En, CLOCK, 0.0);
    assert!(matches!(
        states(&sheet.blocks)[..],
        [State::Refused(_, false)]
    ));
    press(&mut desk, Act::Section(Section::Overview));
    assert!(!desk.sections().contains(&Section::Balance));
    assert!(desk.sections().contains(&Section::Statistics));
}

#[test]
fn nothing_is_shown_once_the_right_is_over() {
    for section in Section::ALL {
        if section.side() == Side::Central {
            continue;
        }
        let mut desk = turned(section, MadeUp::default());
        desk.take(&Wanted::Overview, Err(Trouble::RightEnded), 1.0);
        let sheet = desk.sheet(Lang::En, CLOCK, 1.0);
        assert!(
            sheet.blocks.iter().all(|block| matches!(
                block,
                Block::State(State::Refused(_, _) | State::Loading | State::Empty(_))
            )),
            "{section:?} still shows {:?}",
            sheet.blocks
        );
        assert!(desk.gateway_name().is_none());
        // Every answer says so, and none starts the others again.
        for wanted in &sheet.wants {
            if wanted.side() == Side::Gateway {
                desk.take(wanted, Err(Trouble::RightEnded), 1.0);
            }
        }
        let sheet = desk.sheet(Lang::En, CLOCK, 1.0);
        let due = desk.due(&sheet.wants, 1.5);
        assert!(
            due.iter().all(|wanted| wanted.side() == Side::Central),
            "{section:?} asks for {due:?} again"
        );
    }
}

#[test]
fn an_order_asks_once_and_is_given_once() {
    let mut desk = turned(Section::Tables, MadeUp::default());
    let close = Intent::Close {
        game: "game-0".into(),
        name: "Forest night".into(),
        kind: Kind::Room,
        stage: Stage::Playing,
    };
    assert!(press(&mut desk, Act::Ask(close.clone())).is_empty());
    let said = desk.asked().expect("it asks").said(Lang::En);
    assert!(said.title.contains("Forest night"), "{}", said.title);
    assert_eq!(said.weight, Weight::Danger);
    // It wants a reason, and does nothing without one.
    assert!(press(&mut desk, Act::Go).is_empty());
    let done = desk.press(Act::Go, " Update ", Lang::En, CLOCK, 0.0);
    assert_eq!(
        done,
        [Effect::Do(Deed::Close {
            game: "game-0".into(),
            reason: "Update".into()
        })]
    );
    assert!(
        desk.press(Act::Go, "Update", Lang::En, CLOCK, 0.0)
            .is_empty()
    );
    // Closed and opened again, it is still on its way.
    press(&mut desk, Act::Cancel);
    press(&mut desk, Act::Ask(close));
    assert!(desk.asked().is_some_and(|asked| asked.sent));
    desk.carried(Ok(()), Lang::En, 1.0);
    assert!(desk.asked().is_none());
    let line = desk.said().expect("it says so");
    assert_eq!(line.tone, Tone::Good);
    assert!(line.text.contains("Forest night"), "{}", line.text);
    // What the order changed is asked for again.
    let wants = desk.sheet(Lang::En, CLOCK, 1.0).wants;
    assert!(desk.due(&wants, 1.0).contains(&Wanted::Live));
}

#[test]
fn a_refused_order_keeps_its_question_and_says_why() {
    let mut desk = desk();
    let ban = Intent::Ban {
        account: "019a0000-0000-7000-8000-000000000001".into(),
        name: "Bram#1001".into(),
    };
    press(&mut desk, Act::Ask(ban));
    press(&mut desk, Act::Choose { pick: 0, option: 4 });
    let done = desk.press(Act::Go, "Spam", Lang::En, CLOCK, 0.0);
    let [Effect::Do(Deed::Gateway(Order::Ban { until, .. }))] = &done[..] else {
        panic!("{done:?}");
    };
    assert_eq!(*until, None, "until lifted");
    desk.carried(Err(Trouble::Refused), Lang::En, 1.0);
    let asked = desk.asked().expect("the question stands");
    assert!(!asked.sent);
    assert_eq!(asked.trouble, Some(Trouble::Refused));
    // The thing is gone: the question goes too.
    desk.press(Act::Go, "Spam", Lang::En, CLOCK, 2.0);
    desk.carried(Err(Trouble::NotNow), Lang::En, 3.0);
    assert!(desk.asked().is_none());
    assert_eq!(desk.said().map(|line| line.tone), Some(Tone::Bad));
}

#[test]
fn what_cannot_be_undone_stands_apart_from_what_can() {
    for (name, desk) in pages(CLOCK) {
        let sheet = desk.sheet(Lang::En, CLOCK, 0.0);
        let mut rows = vec![sheet.controls.clone()];
        for block in &sheet.blocks {
            if let Block::Controls(controls) = block {
                rows.push(controls.clone());
            }
        }
        for row in rows {
            let danger = |control: &Control| {
                matches!(
                    control,
                    Control::Press {
                        weight: Weight::Danger,
                        ..
                    }
                )
            };
            let first = row.iter().position(danger).unwrap_or(row.len());
            assert!(
                row[first..].iter().all(danger) || name.starts_with("ai-players"),
                "{name}: a harmless control follows a dangerous one"
            );
        }
    }
}

/// Whether the gateway carries `own` out. One more has to be named here, and
/// `true` only once `carry` has a line for it.
fn carries(own: &Own) -> bool {
    match own {
        Own::SignOut { .. }
        | Own::Tell { .. }
        | Own::Stop { .. }
        | Own::Delete { .. }
        | Own::Plan { .. }
        | Own::DropPlan(_)
        | Own::SignIn(_)
        | Own::Maintenance { .. }
        | Own::EndMaintenance
        | Own::Limit { .. }
        | Own::Switch { .. }
        | Own::Model { .. }
        | Own::Upkeep { .. }
        | Own::Log { .. }
        | Own::Look
        | Own::Install { .. }
        | Own::Hold { .. }
        | Own::Stay { .. }
        | Own::Back { .. }
        | Own::Restart { .. }
        | Own::Backup { .. } => true,
    }
}

/// The gateway answers every other order about itself with `404`
/// (`baylee-gateway/src/manage/own.rs`, `carry`): a page that offers one more
/// comes with what carries it out.
#[test]
fn only_what_the_gateway_carries_out_is_offered_about_itself() {
    fn control(control: &Control) -> Vec<&Act> {
        match control {
            Control::Press { act, .. } => vec![act],
            Control::Step { less, more, .. } => less.iter().chain(more).collect(),
            _ => Vec::new(),
        }
    }
    let mut offered = 0;
    let behind = MadeUp {
        behind: true,
        ..MadeUp::default()
    };
    let more = ("behind".to_owned(), turned(Section::Services, behind));
    for (name, desk) in pages(CLOCK).into_iter().chain([more]) {
        let sheet = desk.sheet(Lang::En, CLOCK, 0.0);
        let mut acts: Vec<&Act> = sheet.controls.iter().flat_map(control).collect();
        for block in &sheet.blocks {
            match block {
                Block::Controls(controls) | Block::Settings(controls) => {
                    acts.extend(controls.iter().flat_map(control));
                }
                Block::Table(table) => {
                    let presses = table.rows.iter().flat_map(|row| &row.presses);
                    acts.extend(presses.flat_map(control));
                }
                _ => {}
            }
        }
        for act in acts {
            if let Act::Ask(intent) = act
                && intent.reach() == Reach::Gateway
            {
                let carried = match intent {
                    Intent::Updates { .. } | Intent::UpdateYes { .. } => true,
                    Intent::Own(own) => carries(own),
                    _ => false,
                };
                assert!(carried, "{name} offers {intent:?}");
                offered += 1;
            }
        }
    }
    assert!(offered >= 2, "no page offers anything about the gateway");
}

#[test]
fn a_copied_table_is_what_was_found_in_its_order() {
    let mut desk = turned(Section::Statistics, MadeUp::default());
    let effects = press(&mut desk, Act::Copy("commanders"));
    let [Effect::Copy(text)] = &effects[..] else {
        panic!("{effects:?}");
    };
    let lines: Vec<&str> = text.lines().collect();
    let sheet = desk.sheet(Lang::En, CLOCK, 0.0);
    let table = table(&sheet.blocks, "commanders");
    assert_eq!(lines.len(), table.found + 1);
    let columns = lines[0].split('\t').count();
    assert!(lines.iter().all(|line| line.split('\t').count() == columns));
    // A chart's numbers too.
    let effects = press(&mut desk, Act::Copy("games-by-day"));
    assert!(matches!(&effects[..], [Effect::Copy(text)] if text.lines().count() > 20));
}

/// The copy of the wanted cards is what `cargo run -p xtask -- wanted` reads: it
/// counts on these columns, whatever language they are named in.
#[test]
fn the_wanted_cards_are_copied_as_a_list_of_work() {
    let mut desk = turned(Section::WantedCards, MadeUp::default());
    let listed = |desk: &mut Desk| -> Vec<Vec<String>> {
        let effects = press(desk, Act::Copy("wanted-cards"));
        let [Effect::Copy(text)] = &effects[..] else {
            panic!("{effects:?}");
        };
        let lines = text.lines().skip(1);
        lines
            .map(|line| line.split('\t').map(str::to_owned).collect())
            .collect()
    };
    let rows = listed(&mut desk);
    assert!(rows.len() > 10 && rows.iter().all(|row| row.len() == 7));
    assert_eq!(rows[0][0].len(), 36, "an Oracle id first");
    assert_eq!(
        rows[0][1..],
        [
            "Ob Nixilis Reignited",
            "BFZ",
            "unimplemented",
            "33",
            "23",
            "commander:11 modern:5 vintage:3"
        ]
    );
    assert!(rows.iter().all(|row| row[1] != "Chaos Orb"), "it stays out");
    press(&mut desk, Act::Waiting(Which::Never));
    let rows = listed(&mut desk);
    assert!(
        rows.iter()
            .any(|row| row[1] == "Chaos Orb" && row[3] == "dexterity")
    );
    // A format has its own sums and its own order.
    press(&mut desk, Act::Waiting(Which::Open));
    press(&mut desk, Act::Format(Some("commander".into())));
    let rows = listed(&mut desk);
    assert_eq!(rows[0][1], "Polukranos, World Eater");
    assert_eq!(rows[0][4..6], ["13", "16"]);
}

#[test]
fn a_sum_nobody_counted_yet_is_left_out() {
    let mut desk = desk();
    press(&mut desk, Act::Section(Section::Statistics));
    let wanted = Wanted::Gateway(Question::Statistics { days: 30 });
    let Ok(Answered::Statistics(mut sums)) = MadeUp::default().answer(&wanted) else {
        panic!("no statistics");
    };
    let rows = |desk: &Desk| {
        table(&desk.sheet(Lang::En, CLOCK, 0.0).blocks, "ends")
            .rows
            .iter()
            .map(|row| row.key.clone())
            .collect::<Vec<_>>()
    };
    sums.ends.given_up = Some(0);
    desk.take(&wanted, Ok(Answered::Statistics(sums.clone())), 0.0);
    assert!(rows(&desk).contains(&"Given up".to_owned()));
    sums.ends.given_up = None;
    sums.before = None;
    desk.take(&wanted, Ok(Answered::Statistics(sums)), 0.0);
    assert!(!rows(&desk).contains(&"Given up".to_owned()));
    // Without the period before there is no change, not one of nothing.
    let sheet = desk.sheet(Lang::En, CLOCK, 0.0);
    let Block::Tiles(tiles) = &sheet.blocks[0] else {
        panic!("no tiles");
    };
    assert!(tiles.iter().all(|tile| tile.change.is_none()));
}

/// The administrator is sent for another program only where the gateway knows
/// that Baylee signed the release. Anybody can publish one that nobody known
/// signed, and that asks nothing of them.
#[test]
fn only_a_release_of_baylee_s_asks_for_another_program() {
    use crate::manage::server::Updates;
    let wanted = Wanted::Gateway(Question::Server { hours: 24 });
    let said = |lang, trouble: serde_json::Value| {
        let mut desk = turned(Section::Services, MadeUp::default());
        let Ok(Answered::Server(mut server)) = MadeUp::default().answer(&wanted) else {
            panic!("no server");
        };
        let updates = serde_json::json!({
            "mode": "install", "package": true, "installed": "0.6.0", "available": "0.6.1",
            "stage": "idle", "trouble": trouble
        });
        server.updates = Some(serde_json::from_value::<Updates>(updates).unwrap());
        desk.take(&wanted, Ok(Answered::Server(server)), 0.0);
        let sheet = desk.sheet(lang, CLOCK, 0.0);
        let out = Phrase::ManageUpdateOut.fill(lang, &["0.6.1"]);
        let is_out = sheet.blocks.iter().any(|block| match block {
            Block::Tiles(tiles) => tiles.iter().any(|tile| tile.note.as_ref() == Some(&out)),
            _ => false,
        });
        let note = sheet.blocks.iter().find_map(|block| match block {
            // The charts have a note of their own.
            Block::Note(note, tone) if note.contains("0.6.1") => Some((note.clone(), *tone)),
            _ => None,
        });
        (is_out, note)
    };
    for lang in Lang::ALL {
        let source = "github.com/AceVik/baylee";
        let (is_out, note) = said(lang, "program".into());
        let (note, tone) = note.expect("it asks");
        assert!(is_out && note.contains(source) && note.contains("0.6.1"));
        assert_eq!(tone, Tone::Warn);
        let (is_out, note) = said(lang, "unsigned".into());
        let (note, tone) = note.expect("it says so");
        assert!(!is_out && note.contains(source) && note.contains("0.6.1"));
        assert_ne!(
            note,
            Phrase::ManageUpdateNeedsProgram.fill(lang, &["0.6.1"])
        );
        assert_eq!(tone, Tone::Quiet);
        for other in [serde_json::Value::Null, "of a later release".into()] {
            assert_eq!(said(lang, other), (true, None));
        }
    }
}

/// An empty card table stops ranked games and deck checks without another
/// sign, so the tile says what it means and who fills it.
#[test]
fn an_empty_card_table_is_said_with_whose_task_it_is() {
    use crate::manage::server::CardTable;
    let wanted = Wanted::Gateway(Question::Server { hours: 24 });
    let tile = |table: Option<CardTable>| {
        let mut desk = turned(Section::Services, MadeUp::default());
        let Ok(Answered::Server(mut server)) = MadeUp::default().answer(&wanted) else {
            panic!("no server");
        };
        server.card_table = table;
        desk.take(&wanted, Ok(Answered::Server(server)), 0.0);
        let sheet = desk.sheet(Lang::En, CLOCK, 0.0);
        sheet.blocks.iter().find_map(|block| match block {
            Block::Tiles(tiles) => tiles.iter().find(|t| t.label == "Card table").cloned(),
            _ => None,
        })
    };
    assert!(tile(None).is_none(), "an older gateway does not say");
    let empty = CardTable {
        kept: true,
        ..CardTable::default()
    };
    let filling = tile(Some(empty)).unwrap();
    assert_eq!(filling.tone, Tone::Bad);
    assert!(filling.note.unwrap().contains("filling"));
    let by_hand = tile(Some(CardTable::default())).unwrap();
    assert!(by_hand.note.unwrap().contains("baylee-catalog"));
    let failed = CardTable {
        cards: 31_000,
        age_secs: Some(90_000),
        retry_secs: Some(900),
        ..empty
    };
    let failed = tile(Some(failed)).unwrap();
    assert_eq!(failed.tone, Tone::Warn);
    assert!(failed.note.unwrap().contains("15 min"));
}

#[test]
fn a_wait_nobody_kept_is_not_a_wait_of_nothing() {
    use crate::manage::central::Answer;
    let wanted = Wanted::Central(AtCentral::Ladder(30));
    let mut desk = turned(Section::Ladder, MadeUp::default());
    let tiles = |desk: &Desk| {
        let sheet = desk.sheet(Lang::En, CLOCK, 0.0);
        let Block::Tiles(tiles) = &sheet.blocks[0] else {
            panic!("no tiles");
        };
        tiles.iter().map(|t| t.label.clone()).collect::<Vec<_>>()
    };
    assert!(tiles(&desk).contains(&"Median wait".to_owned()));
    let Ok(Answered::Central(mut answer)) = MadeUp::default().answer(&wanted) else {
        panic!("no ladder");
    };
    if let Answer::Ladder { ladder } = &mut *answer {
        ladder.now.waits = 0;
    }
    desk.take(&wanted, Ok(Answered::Central(answer)), 0.0);
    assert!(!tiles(&desk).contains(&"Median wait".to_owned()));
}

#[test]
fn central_counts_both_periods_from_one_answer() {
    let desk = turned(Section::Central, MadeUp::default());
    let sheet = desk.sheet(Lang::En, CLOCK, 0.0);
    assert!(
        sheet
            .wants
            .contains(&Wanted::Central(AtCentral::Statistics(60)))
    );
    let Block::Tiles(tiles) = &sheet.blocks[0] else {
        panic!("no tiles");
    };
    let new = tiles
        .iter()
        .find(|tile| tile.label == "New accounts")
        .expect("a tile of the new accounts");
    assert_eq!(new.change.as_ref().map(|c| c.tone), Some(Tone::Good));
    let days = plot(&sheet.blocks, "ranked-by-day");
    assert_eq!(days.places.len(), 30);
    let first = days.series.iter().find_map(|s| s.values.last().copied());
    assert!(first.flatten().is_some());
}

#[test]
fn the_week_is_told_in_the_readers_time() {
    let desk = turned(Section::Hours, MadeUp::default());
    let sum = |offset: i32| -> f64 {
        let clock = Clock { now: NOW, offset };
        let sheet = desk.sheet(Lang::En, clock, 0.0);
        plot(&sheet.blocks, "week")
            .series
            .iter()
            .flat_map(|series| series.values.iter().flatten())
            .sum()
    };
    let at = |offset: i32| {
        let clock = Clock { now: NOW, offset };
        let sheet = desk.sheet(Lang::En, clock, 0.0);
        plot(&sheet.blocks, "week").series[0].values.clone()
    };
    assert!(
        (sum(0) - sum(3_600)).abs() < f64::EPSILON,
        "a game was lost"
    );
    assert_eq!(at(0)[10], at(3_600)[11]);
}

#[test]
fn a_day_of_the_chart_opens_its_games() {
    let mut desk = turned(Section::Statistics, MadeUp::default());
    let sheet = desk.sheet(Lang::En, CLOCK, 0.0);
    let act = plot(&sheet.blocks, "games-by-day").opens[3].clone();
    let Act::GamesOf(day) = act else {
        panic!("{act:?}");
    };
    press(&mut desk, act);
    assert_eq!(desk.section(), Section::Games);
    let wants = desk.sheet(Lang::En, CLOCK, 0.0).wants;
    let sought = wants.iter().find_map(|wanted| match wanted {
        Wanted::Gateway(Question::Games(sought)) => Some(sought),
        _ => None,
    });
    let day = super::moments::written_day(day);
    assert_eq!(sought.map(|sought| &sought.day), Some(&day));
}

#[test]
fn what_is_typed_is_searched_for_after_a_moment() {
    let mut desk = turned(Section::Players, MadeUp::default());
    let asked = |desk: &Desk| {
        desk.sheet(Lang::En, CLOCK, 0.0)
            .wants
            .into_iter()
            .find_map(|wanted| match wanted {
                Wanted::Gateway(Question::Players { text, .. }) => Some(text),
                _ => None,
            })
    };
    desk.typed("ad", 10.0);
    desk.tick(10.1);
    assert_eq!(asked(&desk).as_deref(), Some(""), "each letter asks");
    desk.typed("ada", 10.2);
    desk.tick(10.5);
    assert_eq!(asked(&desk).as_deref(), Some(""));
    desk.tick(10.7);
    assert_eq!(asked(&desk).as_deref(), Some("ada"));
}

#[test]
fn a_page_asks_only_for_what_it_shows() {
    for (name, desk) in pages(CLOCK) {
        let sheet = desk.sheet(Lang::En, CLOCK, 0.0);
        assert!(sheet.wants.len() <= 7, "{name} asks {:?}", sheet.wants);
        let mut asking = desk.clone();
        assert!(asking.due(&sheet.wants, 1.0).is_empty(), "{name}");
    }
}

#[test]
fn the_settings_of_the_ai_players_are_changed_together() {
    let mut desk = turned(Section::AiPlayers, MadeUp::default());
    press(&mut desk, Act::Part(1));
    MadeUp::default().stand(&mut desk, CLOCK, 0.0);
    let steps = |desk: &Desk| {
        desk.sheet(Lang::En, CLOCK, 0.0)
            .blocks
            .into_iter()
            .find_map(|block| match block {
                Block::Settings(controls) => Some(controls),
                _ => None,
            })
            .unwrap_or_default()
    };
    let before = steps(&desk);
    assert_eq!(before.len(), 7);
    let Control::Step {
        more: Some(more), ..
    } = before[1].clone()
    else {
        panic!("{:?}", before[1]);
    };
    press(&mut desk, more);
    assert_ne!(steps(&desk)[1], before[1]);
    let sheet = desk.sheet(Lang::En, CLOCK, 0.0);
    let save = sheet.controls.iter().find_map(|control| match control {
        Control::Press {
            act: act @ Act::Ask(Intent::AiSettings { .. }),
            off: None,
            ..
        } => Some(act.clone()),
        _ => None,
    });
    press(&mut desk, save.expect("it can be saved"));
    // The question names what changes, and nothing else.
    let said = desk.asked().expect("it asks").said(Lang::En);
    assert_eq!(said.body.len(), 1, "{:?}", said.body);
    let done = desk.press(Act::Go, "", Lang::En, CLOCK, 0.0);
    assert!(matches!(done[..], [Effect::Do(Deed::Central(_))]));
    desk.carried(Ok(()), Lang::En, 0.0);
    press(&mut desk, Act::Unsettled);
    assert_eq!(steps(&desk), before);
}

#[test]
fn a_question_of_its_own_words_for_every_order() {
    let id = [7; 16];
    let intents = [
        Intent::Say {
            game: "g".into(),
            name: "Table".into(),
        },
        Intent::Announce,
        Intent::StopAllAi,
        Intent::ReportNote { report: id },
        Intent::GatewayApproval {
            gateway: id,
            name: "Quiet Corner".into(),
            enabled: false,
        },
        Intent::GatewayApproval {
            gateway: id,
            name: "Quiet Corner".into(),
            enabled: true,
        },
        Intent::BlockCard {
            card: 1,
            name: "Island".into(),
        },
        Intent::LiftBlock {
            block: "b".into(),
            name: "Island".into(),
        },
    ];
    let mut titles = BTreeSet::new();
    for intent in intents {
        for lang in Lang::ALL {
            let said = super::orders::Asked::new(intent.clone()).said(lang);
            for text in [&said.title, &said.go].into_iter().chain(&said.body) {
                assert!(!text.contains(['{', '}']), "{lang:?}: {text}");
            }
            if lang == Lang::En {
                assert!(titles.insert(said.title));
            }
        }
    }
}

/// Every button that asks to do something, with why it cannot be pressed.
fn questions(desk: &Desk) -> Vec<(Intent, Option<String>)> {
    fn of(block: &Block, found: &mut Vec<(Intent, Option<String>)>) {
        let mut take = |control: &Control| {
            if let Control::Press {
                act: Act::Ask(intent),
                off,
                ..
            } = control
            {
                found.push((intent.clone(), off.clone()));
            }
        };
        match block {
            Block::Controls(controls) | Block::Settings(controls) => {
                controls.iter().for_each(take);
            }
            Block::Table(table) => table
                .rows
                .iter()
                .flat_map(|row| row.presses.iter().chain(&row.leads))
                .for_each(take),
            Block::Wants(wants) => wants
                .iter()
                .filter_map(|want| want.press.as_ref())
                .for_each(&mut take),
            Block::Halves(a, b) => {
                of(a, found);
                of(b, found);
            }
            _ => {}
        }
    }
    let mut found = Vec::new();
    let sheet = desk.sheet(Lang::En, CLOCK, 0.0);
    of(&Block::Controls(sheet.controls.clone()), &mut found);
    for block in &sheet.blocks {
        of(block, &mut found);
    }
    found
}

/// What the operator does not let be ordered from here can be seen and not
/// pressed, on whichever page it stands. A gateway that says nothing of it has
/// only the orders about play.
#[test]
fn what_an_operator_leaves_out_cannot_be_pressed() {
    use crate::manage::Overview;
    use crate::manage::answers::Cap;
    let capped = Phrase::ManageOrdersCapped.text(Lang::En);
    let mut met = BTreeSet::new();
    for section in Section::ALL {
        let mut desk = turned(section, MadeUp::default());
        for cap in [Cap::All, Cap::Play, Cap::Off] {
            let overview = Overview {
                orders: cap,
                ..Overview::default()
            };
            desk.take(
                &Wanted::Overview,
                Ok(Answered::Overview(Box::new(overview))),
                0.0,
            );
            for (intent, off) in questions(&desk) {
                assert_eq!(
                    off.as_deref() == Some(capped),
                    !intent.within(cap),
                    "{section:?} {cap:?} {intent:?}"
                );
                met.insert(format!("{:?}", intent.reach()));
            }
        }
    }
    assert_eq!(met.len(), 3, "a page with an order of each kind: {met:?}");
    assert_eq!(Overview::default().orders, Cap::Play);
}

/// A chart keeps its table, with the period before in columns of its own.
#[test]
fn the_period_before_stands_beside_the_one_in_front() {
    use super::sheet::{Plot, Series};
    let series = |name: &str, values: &[u64]| Series::counts(name, sheet::Hue::One, values);
    let mut plot = Plot {
        along: "Hour".into(),
        places: vec![("1".into(), "1".into()), ("2".into(), "2".into())],
        before: vec![series("People, yesterday", &[3, 4])],
        ..Plot::default()
    };
    assert!(plot.is_empty(), "yesterday alone is no chart of today");
    plot.series = vec![series("People", &[5, 6])];
    assert!(!plot.is_empty());
    let table = plot.table(Lang::En);
    let heads: Vec<&str> = table.columns.iter().map(|c| c.name.as_str()).collect();
    assert_eq!(heads, ["Hour", "People", "People, yesterday"]);
    assert_eq!(table.rows[1].cells[2].text, "4");
}
