//! The front page and the log: what is said of a gateway that is well and of
//! one that is not, where each notice leads, and reading back in the log.

use super::super::sheet::{Moment, Status, Tile, Timeline, Want, Way};
use super::*;
use crate::manage::log::Level;
use crate::manage::today::{Notice, Rule, Today};

const SINCE: i64 = NOW - 85_200;
const TODAY: Wanted = Wanted::Gateway(Question::Today { since: Some(SINCE) });

fn today() -> Today {
    match MadeUp::default().answer(&TODAY) {
        Ok(Answered::Today(today)) => *today,
        other => panic!("no day: {other:?}"),
    }
}

/// The front page once the gateway answered `today`.
fn front(today: Today) -> Vec<Block> {
    let mut desk = desk();
    desk.last_here(Some(SINCE));
    MadeUp::default().stand(&mut desk, CLOCK, 0.0);
    desk.take(&TODAY, Ok(Answered::Today(Box::new(today))), 0.0);
    desk.sheet(Lang::En, CLOCK, 0.0).blocks
}

fn status(blocks: &[Block]) -> &Status {
    match &blocks[0] {
        Block::Status(status) => status,
        other => panic!("the page does not begin with how it is: {other:?}"),
    }
}

fn wants(blocks: &[Block]) -> &[Want] {
    let wants = blocks.iter().find_map(|block| match block {
        Block::Wants(wants) => Some(wants.as_slice()),
        _ => None,
    });
    wants.unwrap_or_default()
}

fn timeline(blocks: &[Block]) -> &Timeline {
    let line = blocks.iter().find_map(|block| match block {
        Block::Timeline(timeline) => Some(timeline),
        _ => None,
    });
    line.expect("what happened")
}

fn tile<'a>(blocks: &'a [Block], label: &str) -> &'a Tile {
    let tiles = blocks.iter().find_map(|block| match block {
        Block::Tiles(tiles) => Some(tiles),
        _ => None,
    });
    let tile = tiles.and_then(|tiles| tiles.iter().find(|tile| tile.label == label));
    tile.unwrap_or_else(|| panic!("no {label}"))
}

#[test]
fn a_remedy_that_is_cut_in_its_line_is_whole_on_its_page() {
    let mut desk = desk();
    press(&mut desk, Act::Section(Section::Services));
    let row = |desk: &Desk| {
        let sheet = desk.sheet(Lang::En, CLOCK, 0.0);
        let parts = sheet.blocks.iter().find_map(|block| match block {
            Block::Table(table) if table.id == "parts" => Some(table.clone()),
            _ => None,
        });
        let rows = parts.expect("the parts").rows;
        rows.into_iter().find(|row| row.key == "ranked")
    };
    MadeUp::default().stand(&mut desk, CLOCK, 0.0);
    let opens = row(&desk).and_then(|row| row.opens).expect("it opens");
    press(&mut desk, opens);
    let blocks = desk.sheet(Lang::En, CLOCK, 0.0).blocks;
    let whole = blocks.iter().any(|block| match block {
        Block::Words { text, .. } => {
            text == "Players with a Baylee account cannot come in yet · BAYLEE_AUTH_MODE=mixed"
        }
        _ => false,
    });
    assert!(whole, "{blocks:?}");
}

#[test]
fn one_light_says_how_the_gateway_is() {
    let blocks = front(today());
    assert_eq!(status(&blocks).text, "4 things need your attention.");
    assert_eq!(status(&blocks).tone, Tone::Bad);
    let mild = Today {
        notices: today().notices.into_iter().filter(|n| !n.grave).collect(),
        ..today()
    };
    assert_eq!(status(&front(mild)).tone, Tone::Warn);
    let well = front(Today {
        notices: Vec::new(),
        ..today()
    });
    assert_eq!(status(&well).tone, Tone::Good);
    assert_eq!(status(&well).text, "All is well.");
    assert!(wants(&well).is_empty());
}

#[test]
fn a_notice_says_what_it_is_and_leads_there() {
    let of = |rule, object: Option<&str>, value, grave| {
        let blocks = front(Today {
            notices: vec![Notice {
                rule,
                object: object.map(str::to_owned),
                value,
                grave,
                since: None,
            }],
            ..today()
        });
        let want = &wants(&blocks)[0];
        let Some(Control::Press { act, .. }) = &want.press else {
            panic!("{rule:?} leads nowhere");
        };
        (want.text.clone(), act.clone())
    };
    let day = 86_400.0;
    for (rule, object, value, grave, text, to) in [
        (
            Rule::Disk,
            Some("art"),
            Some(0.873),
            false,
            "A disk is 87% full (Card images)",
            Section::Server,
        ),
        (
            Rule::Backup,
            None,
            None,
            true,
            "There is no good backup",
            Section::Database,
        ),
        (
            Rule::Certificate,
            None,
            Some(60.0 * day),
            false,
            "Nobody answers at the public address",
            Section::Server,
        ),
        (
            Rule::Certificate,
            None,
            Some(60.0 * day),
            true,
            "Clients refuse the certificate: nobody can connect",
            Section::Server,
        ),
        (
            Rule::UpdateProgram,
            Some("0.6.1"),
            None,
            false,
            "Version 0.6.1 needs a newer gateway program from you",
            Section::Services,
        ),
        (
            Rule::UpdateHeld,
            Some("0.6.1"),
            None,
            false,
            "Version 0.6.1 is held back by an administrator",
            Section::Services,
        ),
        (
            Rule::Errors,
            None,
            Some(1234.0),
            false,
            "Failed requests in the last hour, more than usual: 1,234",
            Section::Log,
        ),
        (
            Rule::Unknown,
            Some("x"),
            Some(1.0),
            false,
            "Something that this version does not know needs your attention",
            Section::Log,
        ),
    ] {
        let (said, act) = of(rule, object, value, grave);
        assert_eq!(said, text);
        assert_eq!(act, Act::Section(to), "{rule:?}");
    }
    let (_, act) = of(Rule::Engine, Some("game-9"), Some(2e9), false);
    assert_eq!(act, Act::Open(Detail::Table("game-9".into())));
}

#[test]
fn what_happened_is_told_in_its_order() {
    let blocks = front(today());
    let line = timeline(&blocks);
    assert!(
        line.title.starts_with("Since you were last here"),
        "{}",
        line.title
    );
    let told: Vec<&str> = line.moments.iter().map(|m| m.text.as_str()).collect();
    assert_eq!(told.len(), 5, "{told:?}");
    assert_eq!(told[0], "Most people here at once: 47");
    assert!(told[4].starts_with("2 orders"), "{told:?}");
    let opens = |moment: &&Moment| moment.opens == Some(Act::Section(Section::Log));
    assert_eq!(line.moments.iter().filter(opens).count(), 2, "the errors");
    let quiet = front(Today {
        starts: Vec::new(),
        orders: None,
        new_errors: Vec::new(),
        peak: None,
        ..today()
    });
    let line = timeline(&quiet);
    assert!(line.moments.is_empty() && !line.empty.is_empty());
}

#[test]
fn the_figures_stand_beside_those_of_yesterday() {
    let blocks = front(today());
    let people = tile(&blocks, "Here now");
    assert_eq!(people.value, "40");
    assert_eq!(people.change.as_ref().expect("a change").way, Way::Up);
    // The fullest is the disk, and what is left of it is said.
    let left = tile(&blocks, "Room left");
    assert_eq!((left.value.as_str(), left.tone), ("13%", Tone::Warn));
    assert_eq!(left.note.as_deref(), Some("Disk"));
    assert_eq!(tile(&blocks, "Last backup").tone, Tone::Plain);
    let untold = front(Today {
        backups: false,
        backup: None,
        ..today()
    });
    assert_eq!(tile(&untold, "Last backup").tone, Tone::Warn);
    // The server has only just started and its helper has not looked yet.
    let first = front(Today {
        backups: false,
        backup: None,
        backup_awaited: true,
        ..today()
    });
    let first = tile(&first, "Last backup");
    assert_eq!(first.note.as_deref(), Some("Not known yet"));
    assert_eq!(first.tone, Tone::Plain);
}

#[test]
fn a_gateway_from_before_it_keeps_its_front_page() {
    let mut desk = desk();
    MadeUp::default().stand(&mut desk, CLOCK, 0.0);
    let asked = Wanted::Gateway(Question::Today { since: None });
    desk.take(&asked, Err(Trouble::Missing), 0.0);
    MadeUp::default().stand(&mut desk, CLOCK, 0.0);
    let blocks = desk.sheet(Lang::En, CLOCK, 0.0).blocks;
    assert!(states(&blocks).is_empty(), "{:?}", states(&blocks));
    assert_eq!(tile(&blocks, "Online").value, "40");
}

/// What the page asks of the log.
fn asked(desk: &Desk) -> Vec<(Level, String, Option<i64>)> {
    let wants = desk.sheet(Lang::En, CLOCK, 0.0).wants.into_iter();
    wants
        .filter_map(|wanted| match wanted {
            Wanted::Gateway(Question::Log {
                level,
                text,
                before,
            }) => Some((level, text, before)),
            _ => None,
        })
        .collect()
}

#[test]
fn a_kind_of_error_opens_its_lines() {
    let mut desk = turned(Section::Log, MadeUp::default());
    let blocks = desk.sheet(Lang::En, CLOCK, 0.0).blocks;
    let errors = table(&blocks, "errors");
    let leads = |says: &str| {
        let mut rows = errors.rows.iter();
        let row = rows.find(|row| row.cells[1].text.contains(says));
        row.unwrap_or_else(|| panic!("no {says}")).leads.clone()
    };
    assert!(leads("no engine is free").is_empty(), "the log has none");
    let slow = leads("ms to answer");
    let [Control::Press { act, .. }] = slow.as_slice() else {
        panic!("one press: {slow:?}");
    };
    press(&mut desk, Act::Level(Level::Error));
    let done = press(&mut desk, act.clone());
    assert_eq!(done, [Effect::Typed("ms to answer".into())]);
    assert_eq!(desk.find(), "ms to answer");
    assert_eq!(asked(&desk), [(Level::Info, "ms to answer".into(), None)]);
}

#[test]
fn the_log_stands_still_while_somebody_reads_back() {
    let mut desk = desk();
    press(&mut desk, Act::Section(Section::Log));
    press(&mut desk, Act::Part(1));
    MadeUp::default().stand(&mut desk, CLOCK, 0.0);
    let first = Wanted::Gateway(Question::Log {
        level: Level::Info,
        text: String::new(),
        before: None,
    });
    let due = |desk: &Desk, now| {
        let wants = desk.sheet(Lang::En, CLOCK, now).wants;
        desk.clone().due(&wants, now).contains(&first)
    };
    assert!(due(&desk, 20.0), "new lines come by themselves");
    press(&mut desk, Act::Further("log"));
    assert_eq!(asked(&desk).len(), 2);
    assert!(!due(&desk, 20.0));
    // Opened again, it begins with the newest.
    press(&mut desk, Act::Section(Section::Tables));
    press(&mut desk, Act::Section(Section::Log));
    assert_eq!(asked(&desk).len(), 1);
    assert!(due(&desk, 40.0));
    let lines = desk.sheet(Lang::En, CLOCK, 0.0).blocks;
    let line = table(&lines, "log").rows[3].opens.clone();
    press(&mut desk, line.expect("a line opens"));
    let open = desk.sheet(Lang::En, CLOCK, 0.0);
    assert!(open.blocks.iter().any(|block| matches!(block, Block::Code {
        lang: crate::manage::desk::code::Language::Log, text, ..
    } if text.contains(&table(&lines, "log").rows[3].cells[3].text))));
    assert!(!due(&desk, 60.0), "the line in front would go");
}
