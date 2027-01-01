//! What a row says with incomplete answers.

use super::*;
use crate::manage::central::sums::AiResult;
use crate::manage::central::{AiPlayer, Event, Report, ReportPage, Runner, SetupRead};

fn central(desk: &mut Desk, ask: AtCentral, answer: Answer) {
    desk.take(
        &Wanted::Central(ask),
        Ok(Answered::Central(Box::new(answer))),
        0.0,
    );
}

#[test]
fn the_winning_seat_is_known_even_when_the_name_is_not() {
    let mut desk = desk();
    press(&mut desk, Act::Section(Section::Games));
    let ask = Question::Games(Sought::default());
    let answer = ask.answered(br#"{"games":[
      {"id":"1","end":"given_up","kind":"ranked","chairs":[{"seat":0,"sitter":"person"},{"seat":1,"sitter":"person","won":true}]},
      {"id":"2","end":"won","chairs":[{"seat":0,"won":true},{"seat":2,"won":true}]},
      {"id":"3","end":"won","chairs":[{"seat":0},{"seat":1}]}
    ]}"#).unwrap();
    desk.take(&Wanted::Gateway(ask), Ok(answer), 0.0);
    let sheet = desk.sheet(Lang::En, CLOCK, 0.0);
    let rows = &table(&sheet.blocks, "games").rows;
    assert_eq!(rows[0].cells[4].text, "Seat 2");
    assert_eq!(rows[1].cells[4].text, "Seat 1, Seat 3");
    assert_eq!(rows[2].cells[4], sheet::Cell::unknown(Lang::En));
}

#[test]
fn an_order_only_shows_the_values_it_came_with() {
    let mut desk = desk();
    press(&mut desk, Act::Section(Section::Orders));
    let ask = Question::Orders { before: None };
    let answer = ask
        .answered(
            br#"{"orders":[
        {"id":"1","value":"1200","action":"limit.set"},
        {"id":"2","before":{"on":true},"after":{"on":false}}
    ]}"#,
        )
        .unwrap();
    desk.take(&Wanted::Gateway(ask), Ok(answer), 0.0);
    for (id, expected) in [("1", vec!["1200"]), ("2", vec!["true", "false"])] {
        press(
            &mut desk,
            Act::Open(Detail::Line {
                section: Section::Orders,
                table: "orders",
                under: None,
                key: id.to_owned(),
            }),
        );
        let open = desk.sheet(Lang::En, CLOCK, 0.0);
        let code: Vec<_> = open
            .blocks
            .iter()
            .filter_map(|b| match b {
                Block::Code { text, .. } => Some(text),
                _ => None,
            })
            .collect();
        assert_eq!(code.len(), expected.len());
        for (text, value) in code.iter().zip(expected) {
            assert!(text.contains(value));
        }
        press(&mut desk, Act::Back);
    }
}

#[test]
fn an_ai_players_instructions_are_source_only_when_supplied() {
    let mut desk = desk();
    press(&mut desk, Act::Section(Section::AiPlayers));
    let player = AiPlayer {
        prompt: Some("**keep**".to_owned()),
        ..AiPlayer::default()
    };
    let id = player.account;
    central(
        &mut desk,
        AtCentral::AiPlayers,
        Answer::AiPlayers {
            players: vec![player],
            most_daily_games: None,
        },
    );
    press(&mut desk, Act::Open(Detail::Ai(id)));
    let open = desk.sheet(Lang::En, CLOCK, 0.0);
    assert!(
        open.blocks
            .iter()
            .any(|b| matches!(b, Block::Code { text, .. } if text == "**keep**"))
    );
}

#[test]
fn a_programs_settings_and_a_sign_in_are_different() {
    let mut desk = desk();
    press(&mut desk, Act::Section(Section::AiPlayers));
    let player = AiPlayer {
        enabled: true,
        games_today: 4,
        runner: Runner {
            last_sign_in: Some(NOW - 60),
            ..Runner::default()
        },
        ..AiPlayer::default()
    };
    central(
        &mut desk,
        AtCentral::AiPlayers,
        Answer::AiPlayers {
            players: vec![player],
            most_daily_games: None,
        },
    );
    let sheet = desk.sheet(Lang::En, CLOCK, 0.0);
    let cells = &table(&sheet.blocks, "ai-players").rows[0].cells;
    assert_eq!(cells[7].tone, Tone::Quiet);
    assert!(cells[7].text.contains("settings"));
    assert_eq!(cells[8].text, CLOCK.moment(Lang::En, NOW - 60));
}

#[test]
fn a_stopped_program_and_an_idle_account_have_separate_warnings() {
    let mut desk = desk();
    press(&mut desk, Act::Section(Section::AiPlayers));
    let old = Some(NOW - 4 * 86_400);
    let players = [
        (true, SetupRead::Never),
        (false, SetupRead::Never),
        (true, SetupRead::Current),
    ]
    .map(|(enabled, setup)| AiPlayer {
        enabled,
        runner: Runner {
            last_sign_in: old,
            setup,
            read_at: if setup == SetupRead::Current {
                old
            } else {
                None
            },
            ..Runner::default()
        },
        ..AiPlayer::default()
    });
    central(
        &mut desk,
        AtCentral::AiPlayers,
        Answer::AiPlayers {
            players: players.into(),
            most_daily_games: None,
        },
    );
    let ask = AtCentral::AiResults(desk.days);
    central(
        &mut desk,
        ask,
        Answer::AiResults {
            players: vec![AiResult::default()],
        },
    );
    let sheet = desk.sheet(Lang::En, CLOCK, 0.0);
    let rows = &table(&sheet.blocks, "ai-players").rows;
    assert_eq!(rows[0].cells[5].tone, Tone::Warn);
    assert_eq!(rows[0].cells[7].tone, Tone::Quiet);
    assert_ne!(rows[1].cells[5].tone, Tone::Warn);
    assert_eq!(rows[2].cells[7].tone, Tone::Warn);
}

const WARNING: &str = "Untrusted: a report written by a language model while it played P2 (model test, profile test). It is the model's own claim of a rules or engine error: check it against the Comprehensive Rules, the card's Oracle text and the game's record.";
const BODY: &str = "\n\nq5, turn 2: rules\n   Observed: <b>One extra card</b> [read](example)\n";

#[test]
fn only_the_exact_warning_can_be_set_apart() {
    let mut desk = desk();
    press(&mut desk, Act::Section(Section::Reports));
    let text = format!("{WARNING}{BODY}");
    let report = Report {
        excerpt: text.chars().take(300).collect(),
        ..Report::default()
    };
    let other = text.replace("own claim", "own guess");
    let mut human = Report {
        excerpt: other.clone(),
        ..Report::default()
    };
    human.id[15] = 1;
    central(
        &mut desk,
        AtCentral::Reports {
            state: None,
            text: String::new(),
            offset: 0,
        },
        Answer::Reports {
            reports: vec![report.clone(), human],
            total: 2,
        },
    );
    central(
        &mut desk,
        AtCentral::Report(report.id),
        Answer::Report {
            report: Box::new(ReportPage {
                report: report.clone(),
                text,
                crash_location: Some("example.rs:40".to_owned()),
                notes: vec![crate::manage::central::Note {
                    text: "**repeated**".to_owned(),
                    ..Default::default()
                }],
                ..ReportPage::default()
            }),
        },
    );
    let sheet = desk.sheet(Lang::En, CLOCK, 0.0);
    let rows = &table(&sheet.blocks, "reports").rows;
    assert!(rows[0].cells[3].text.starts_with("<b>One extra card</b>"));
    assert_eq!(rows[0].cells[3].caption.as_deref(), Some("Language model"));
    assert_eq!(rows[1].cells[3].text, other);
    press(&mut desk, Act::Open(Detail::Report(report.id)));
    let sheet = desk.sheet(Lang::En, CLOCK, 0.0);
    let parts: Vec<_> = sheet
        .blocks
        .iter()
        .filter_map(|block| match block {
            Block::Words { text, .. } => Some(("literal", text.as_str())),
            Block::Prose { text } => Some(("prose", text.as_str())),
            Block::Code { text, .. } => Some(("source", text.as_str())),
            _ => None,
        })
        .collect();
    assert_eq!(
        parts,
        [
            ("literal", WARNING),
            ("literal", BODY),
            ("source", "example.rs:40"),
            ("prose", "**repeated**"),
        ]
    );
    for pair in sheet.blocks.windows(2) {
        if matches!(pair[1], Block::Prose { .. }) {
            assert!(matches!(pair[0], Block::Heading(_)));
        }
    }
}

#[test]
fn the_audit_names_the_action_and_an_automated_actor() {
    let mut desk = desk();
    press(&mut desk, Act::Section(Section::Audit));
    let events = ["ai.runner_token_created", "future.event"].map(|action| Event {
        action: action.to_owned(),
        ..Event::default()
    });
    central(
        &mut desk,
        AtCentral::Audit {
            account: None,
            before: None,
        },
        Answer::Audit {
            events: events.into(),
            more: false,
        },
    );
    let sheet = desk.sheet(Lang::En, CLOCK, 0.0);
    let rows = &table(&sheet.blocks, "audit").rows;
    assert_eq!(rows[0].cells[1].text, "By the server or a tool");
    assert_ne!(rows[0].cells[2].text, "ai.runner_token_created");
    assert_eq!(rows[1].cells[2].text, "Other action");
    assert_eq!(rows[1].cells[2].hint.as_deref(), Some("future.event"));
    assert_eq!(rows[1].cells[2].caption.as_deref(), Some("future.event"));
}

#[test]
fn a_short_excerpt_needs_the_visible_reports_only() {
    let mut desk = desk();
    press(&mut desk, Act::Section(Section::Reports));
    let text = format!(
        "{WARNING}\nThe seat's own game log, as the table told it, is in client.log (12 lines): this seat is \"You\" there. Each report says after which line it was made.{BODY}"
    );
    let excerpt: String = text.chars().take(300).collect();
    let mut reports = (0..20)
        .map(|i| {
            let mut r = Report {
                excerpt: excerpt.clone(),
                ..Report::default()
            };
            r.id[15] = i;
            r
        })
        .collect::<Vec<_>>();
    // The second excerpt cuts the observation after its first character.
    let start = format!("{WARNING}\n\nq1, turn 2: ");
    let end = "\n   Observed: A";
    reports[1].excerpt = format!("{start}{}{end}", "x".repeat(300 - start.len() - end.len()));
    let report = reports[0].clone();
    central(
        &mut desk,
        AtCentral::Reports {
            state: None,
            text: String::new(),
            offset: 0,
        },
        Answer::Reports { reports, total: 20 },
    );
    let sheet = desk.sheet(Lang::En, CLOCK, 0.0);
    assert_eq!(
        sheet
            .wants
            .iter()
            .filter(|w| matches!(w, Wanted::Central(AtCentral::Report(_))))
            .count(),
        15
    );
    assert_eq!(
        table(&sheet.blocks, "reports").rows[0].cells[3].text,
        excerpt
    );
    central(
        &mut desk,
        AtCentral::Report(report.id),
        Answer::Report {
            report: Box::new(ReportPage {
                report,
                text,
                ..ReportPage::default()
            }),
        },
    );
    let sheet = desk.sheet(Lang::En, CLOCK, 0.0);
    assert!(
        table(&sheet.blocks, "reports").rows[0].cells[3]
            .text
            .starts_with("<b>One extra card</b>")
    );
}
