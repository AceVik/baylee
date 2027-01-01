//! A made-up gateway and a made-up Central for the harness's pictures and
//! measurements (`/seed {"manage":40}`): their answers go in by the door the
//! servers' do, and nothing is asked of anybody.

use super::{Act, Page};
use baylee_client_core::i18n::Lang;
use baylee_client_core::manage::desk::Desk;
use baylee_client_core::manage::desk::moments::Clock;
use baylee_client_core::manage::desk::orders::Asks;
use baylee_client_core::manage::desk::section::{Rights, Section};
use baylee_client_core::manage::desk::sheet::Block;
use baylee_client_core::manage::desk::wanted::{Answered, Trouble, Wanted};
use baylee_client_core::manage::made_up::stand::{MadeUp, NOW, Starts};

/// The time at the made-up servers: an evening in a German winter.
pub(super) const CLOCK: Clock = Clock {
    now: NOW,
    offset: 3600,
};

/// What `/seed` asks for here.
#[cfg(feature = "dev-control")]
#[derive(serde::Deserialize, Default)]
#[serde(default)]
struct Asked {
    /// So many players at a made-up gateway.
    manage: usize,
    /// What [`page`] takes as `spec`: `"statistics"`.
    manage_tab: String,
}

/// Stands the page as `/seed`'s `body` asks, if it does.
#[cfg(feature = "dev-control")]
pub(crate) fn administer(body: &str, standing: Option<&mut Page>, lang: Lang) {
    if let (Ok(asked), Some(standing)) = (serde_json::from_str::<Asked>(body), standing)
        && asked.manage > 0
    {
        page_in(standing, asked.manage.min(5_000), &asked.manage_tab, lang);
    }
}

/// How the made-up servers answer.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Mood {
    Answers,
    /// Not yet.
    Silent,
    /// An empty page or a section not offered by this version.
    Empty,
    Unsupported,
    /// Not this time.
    Fails(Trouble),
}

impl Mood {
    fn named(words: &[&str]) -> Self {
        let has = |word: &str| words.contains(&word);
        if has("empty") {
            Self::Empty
        } else if has("unsupported") {
            Self::Unsupported
        } else if has("loading") {
            Self::Silent
        } else if has("refused") || has("old") {
            Self::Fails(Trouble::Unreachable)
        } else {
            Self::Answers
        }
    }
}

/// Who answers in place of the servers.
pub(super) struct Stood {
    who: MadeUp,
    mood: Mood,
    sample: Option<(Section, Sample)>,
}

#[derive(Clone, Copy)]
enum Sample {
    Code,
    Scroll,
    Prose,
    Picture,
    Broken,
}

impl Sample {
    fn named(word: &str) -> Option<Self> {
        match word {
            "code" => Some(Self::Code),
            "long-code" => Some(Self::Scroll),
            "prose" => Some(Self::Prose),
            "picture" => Some(Self::Picture),
            "broken-picture" => Some(Self::Broken),
            _ => None,
        }
    }

    fn blocks(self, lang: Lang) -> Vec<Block> {
        use baylee_client_core::i18n::Phrase;
        use baylee_client_core::manage::desk::code::Language;
        let code = |lang, title: &str, text: &str| Block::Code {
            lang,
            title: title.to_owned(),
            text: text.to_owned(),
        };
        match self {
            Self::Picture | Self::Broken => {
                use baylee_client_core::manage::desk::sheet::PictureSource;
                let bytes: &[u8] = if matches!(self, Self::Picture) {
                    include_bytes!("../../../assets/awards/bug-hunter.webp")
                } else {
                    b"broken"
                };
                vec![Block::Picture {
                    source: PictureSource::Bytes(bytes.into()),
                    alt: Phrase::AwardBugHunter.text(lang).to_owned(),
                }]
            }
            Self::Prose => vec![
                Block::Heading(Phrase::ManageReportAuthor.text(lang).to_owned()),
                Block::Prose { text: "# A missing turn\n\nAfter **three turns**, the *second* player saw ~~two~~ one extra card in `hand`.\n\n> The table was still open.\n\n1. Open a table\n  - [x] Invite a friend\n  - [ ] Finish the game\n\nStep | Expected | Seen\n--- | --- | ---\nDraw | 1 | 2\nEnd | 7 | 8\n\n---\n\n[Steps to reproduce](https://example.org/steps) · ![Board position](https://example.org/board.png)\n\n```json\n{\n  \"turn\": 3,\n  \"cards\": [1, 2]\n}\n```".to_owned() },
            ],
            Self::Scroll => vec![Block::Code {
                lang: Language::Log,
                title: Phrase::ManageLogTitle.text(lang).to_owned(),
                text: "17:32:05 INFO gateway: table opened seats=2\n".repeat(20_000),
            }],
            Self::Code => vec![
                code(
                    Language::Json,
                    "JSON",
                    r#"{
  "table": "Autumn",
  "seats": [
    { "side": "north", "life": 16 },
    { "side": "south", "life": 20 }
  ],
  "turn": 4,
  "finished": false
}"#,
                ),
                code(
                    Language::Log,
                    Phrase::ManageLogTitle.text(lang),
                    "17:32:05 INFO gateway: table opened seats=2\n17:33:12 WARN engine: slow answer elapsed=721ms\n17:33:15 ERROR engine: connection lost seat=1",
                ),
                code(
                    Language::Diff,
                    "diff",
                    "@@ -1 +1 @@\n-timeout = 30\n+timeout = 45",
                ),
                code(
                    Language::Plain,
                    Phrase::ManageCodePrompt.text(lang),
                    "Choose a legal play. Keep one land in reserve.",
                ),
                code(Language::Toml, "TOML", "[table]\nseats = 2\nopen = true  # lobby"),
                code(Language::Sql, "SQL", "SELECT name, seats FROM tables\nWHERE open = true ORDER BY name;"),
                code(Language::Rust, "Rust", "fn seats_left(seats: u8, taken: u8) -> u8 {\n    seats.saturating_sub(taken)\n}"),
            ],
        }
    }
}

impl Stood {
    fn answer(&self, wanted: &Wanted) -> Option<Result<Answered, Trouble>> {
        match self.mood {
            Mood::Answers => Some(self.who.answer(wanted)),
            Mood::Silent | Mood::Empty | Mood::Unsupported => None,
            Mood::Fails(trouble) => Some(Err(trouble)),
        }
    }
}

/// Two states that real servers can only give for some of the sections.
/// Stand them in every frame, without removing a section from the rail.
pub(super) fn preview(stood: Option<&Stood>, mut sheet: super::Sheet, lang: Lang) -> super::Sheet {
    use baylee_client_core::i18n::Phrase;
    use baylee_client_core::manage::desk::section::Side;
    use baylee_client_core::manage::desk::sheet::State;
    if let Some((section, sample)) = stood.and_then(|s| s.sample)
        && section == sheet.section
    {
        sheet.blocks = sample.blocks(lang);
        sheet.controls.clear();
        return sheet;
    }
    let state = match stood.map(|stood| stood.mood) {
        Some(Mood::Empty) => State::Empty(Phrase::ManageNothingYet.text(lang).to_owned()),
        Some(Mood::Unsupported) => {
            let message = match sheet.section.side() {
                Side::Gateway => Phrase::ManageVersionUnavailable,
                Side::Central => Phrase::ManageNotThereYet,
            };
            State::Refused(message.text(lang).to_owned(), false)
        }
        _ => return sheet,
    };
    sheet.blocks = vec![Block::State(state)];
    sheet
}

impl Page {
    /// Lets the made-up servers answer what is due.
    pub(super) fn made_up_answers(&mut self, now: f64) {
        let Some(stood) = &self.made_up else { return };
        for _ in 0..8 {
            let wants = self.desk.sheet(Lang::En, CLOCK, now).wants;
            let due = self.desk.due(&wants, now);
            if due.is_empty() {
                return;
            }
            for wanted in due {
                match stood.answer(&wanted) {
                    Some(answer) => self.desk.take(&wanted, answer, now),
                    None => self.desk.sent(&wanted),
                }
            }
        }
    }
}

/// The made-up servers refuse everything from now on.
#[cfg(test)]
pub(super) fn refuse(page: &mut Page, trouble: Trouble) {
    if let Some(stood) = &mut page.made_up {
        stood.mood = Mood::Fails(trouble);
    }
}

/// Stands `desk` on the page as it is, with the made-up servers behind it.
#[cfg(test)]
pub(super) fn stand(page: &mut Page, desk: Desk) {
    *page = Page {
        desk,
        made_up: Some(Stood {
            who: MadeUp::default(),
            mood: Mood::Answers,
            sample: None,
        }),
        ..Page::default()
    };
    page.open(0.0);
}

fn unplanned(desk: &mut Desk, who: &MadeUp) {
    let wanted = Wanted::Gateway(baylee_client_core::manage::asks::Question::Settings);
    if let Ok(Answered::Settings(mut settings)) = who.answer(&wanted) {
        settings.maintenance.planned = None;
        desk.take(&wanted, Ok(Answered::Settings(settings)), 0.0);
    }
}

/// Stands the page with `players` people at a third as many games. The words of
/// `spec`: a section by its key ([`Section::key`]) and what is made up about it.
///
/// - `gateway`: the account administers no more than this gateway
/// - `unwatched`: a gateway where no game is followed unseen
/// - `unplanned`: no maintenance scheduled
/// - `older`: a gateway from before these pages
/// - `behind`: a release that needs a newer program from its operator
/// - `goesback`, `systemd`, `nobody`: who starts its programs ([`Starts`]) where
///   it is not its own supervisor that has nothing to do
/// - `part1` through `part4`: another part of the section
/// - `gap`: the previous season has ended
/// - `receipt`: a made-up one-time reply on either token tab of Gateways
/// - `open`: the first thing it lists, looked at closely
/// - `loading`, `refused`, `ended`, `old`: no answer yet, none at all, a right
///   that is over, and answers from a while ago with none since
/// - `found`: the search with something typed into it
/// - `empty`, `unsupported`: no readings, or this version lacks the page
/// - `ask`: the question before the first thing it offers to do; `ask2` and so
///   on, before the ones after it
pub(super) fn page_in(page: &mut Page, players: usize, spec: &str, lang: Lang) {
    let words: Vec<&str> = spec.split_whitespace().collect();
    let has = |word: &str| words.contains(&word);
    let who = MadeUp {
        players,
        unwatched: has("unwatched"),
        central: !has("gateway"),
        older: has("older"),
        behind: has("behind"),
        between_seasons: has("gap"),
        starts: match () {
            () if has("goesback") => Starts::GoesBack,
            () if has("systemd") => Starts::Server,
            () if has("nobody") => Starts::Nobody,
            () => Starts::Itself,
        },
    };
    let mood = Mood::named(&words);
    let answered = mood == Mood::Answers || has("old");
    let when = if has("old") { -95.0 * 60.0 } else { 0.0 };
    let mut desk = Desk::default();
    // Whose administrator it is stands before any section of Central's.
    desk.grant(Rights {
        gateway: true,
        central: (!answered).then_some(who.central),
    });
    // They were here the evening before.
    desk.last_here(Some(CLOCK.now - 85_200));
    let press = |desk: &mut Desk, act: Act| {
        desk.press(act, "", lang, CLOCK, 0.0);
    };
    if answered {
        who.stand(&mut desk, CLOCK, when);
    }
    if let Some(section) = words.iter().find_map(|word| Section::of_key(word)) {
        press(&mut desk, Act::Section(section));
    }
    for (word, part) in [("part1", 1), ("part2", 2), ("part3", 3), ("part4", 4)] {
        if has(word) {
            press(&mut desk, Act::Part(part));
        }
    }
    if has("found") {
        desk.typed("shah", -1.0);
        desk.tick(0.0);
    }
    if answered {
        who.stand(&mut desk, CLOCK, when);
    }
    // The first table with a button may only offer to watch. The first
    // ordinary game also offers the question about ending it.
    if has("open") && has("tables") && words.iter().any(|word| word.starts_with("ask")) {
        let game = baylee_client_core::manage::desk::Detail::Table("game-0".into());
        press(&mut desk, Act::Open(game));
        who.stand(&mut desk, CLOCK, 0.0);
    } else if has("open")
        && let Some(act) = desk
            .sheet(lang, CLOCK, 0.0)
            .blocks
            .iter()
            .flat_map(tables)
            .flat_map(|table| &table.rows)
            .filter(|row| matches!(row.opens, Some(Act::Open(_))))
            // One that something can be done to, where there is one.
            .min_by_key(|row| row.presses.is_empty())
            .and_then(|row| row.opens.clone())
    {
        press(&mut desk, act);
        who.stand(&mut desk, CLOCK, 0.0);
    }
    if has("unplanned") {
        unplanned(&mut desk, &who);
    }
    for (word, panel) in [("portrait", 1), ("history", 2)] {
        if has(word) {
            press(&mut desk, Act::AccountPanel(panel));
            who.stand(&mut desk, CLOCK, 0.0);
        }
    }
    if has("ended") {
        desk.take(&Wanted::Overview, Err(Trouble::RightEnded), 0.0);
    }
    let sample = words
        .iter()
        .find_map(|word| Sample::named(word))
        .map(|sample| (desk.sheet(lang, CLOCK, 0.0).section, sample));
    *page = Page {
        desk,
        made_up: Some(Stood { who, mood, sample }),
        ..Page::default()
    };
    if has("receipt") && has("gateways") && (has("part1") || has("part2")) {
        receipt(&mut page.desk, lang);
    } else if let Some(act) = question(&page.desk, &words, lang) {
        press(&mut page.desk, act);
    }
    page.open(0.0);
}

fn pressed(desk: &mut Desk, act: Act, lang: Lang) {
    desk.press(act, "", lang, CLOCK, 0.0);
}

/// Use the form's normal reply path, without a worker or a live credential.
fn receipt(desk: &mut Desk, lang: Lang) {
    let Some(issue) = question(desk, &["ask"], lang) else {
        return;
    };
    pressed(desk, issue, lang);
    let lines = desk.asked().map_or_default(|asked| asked.said(lang).lines);
    for (at, line) in lines.iter().enumerate() {
        match &line.asks {
            Asks::Written { short, .. } => {
                desk.write(at, if *short { "7" } else { "Evening league" });
            }
            Asks::Chosen { .. } => pressed(
                desk,
                Act::Choose {
                    pick: at,
                    option: 0,
                },
                lang,
            ),
        }
    }
    pressed(desk, Act::Go, lang);
    desk.received(
        serde_json::json!({
            "answer":"token_created", "token":vec![0; 32], "expires_at":CLOCK.now + 7 * 86_400,
        }),
        lang,
        CLOCK,
        0.0,
    );
}

fn question(desk: &Desk, words: &[&str], lang: Lang) -> Option<Act> {
    let asked = words.iter().find_map(|word| {
        let which = word.strip_prefix("ask")?;
        if which.is_empty() {
            return Some(0);
        }
        which.parse::<usize>().ok()?.checked_sub(1)
    });
    asked.and_then(|which| questions(desk, lang).into_iter().nth(which))
}

fn tables(block: &Block) -> Vec<&baylee_client_core::manage::desk::sheet::Table> {
    match block {
        Block::Table(table) => vec![table],
        Block::Halves(a, b) => tables(a).into_iter().chain(tables(b)).collect(),
        _ => Vec::new(),
    }
}

/// Every question the page can ask as it stands, the head's first.
fn questions(desk: &Desk, lang: Lang) -> Vec<Act> {
    use baylee_client_core::manage::desk::sheet::Control;
    let sheet = desk.sheet(lang, CLOCK, 0.0);
    let asks = |control: &Control| match control {
        Control::Press {
            act: act @ Act::Ask(_),
            off: None,
            ..
        } => Some(act.clone()),
        _ => None,
    };
    let in_rows = sheet
        .blocks
        .iter()
        .flat_map(tables)
        .flat_map(|table| &table.rows)
        .flat_map(|row| &row.presses);
    let in_blocks = sheet.blocks.iter().flat_map(|block| match block {
        Block::Controls(controls) => controls.as_slice(),
        _ => &[],
    });
    sheet
        .controls
        .iter()
        .chain(in_blocks)
        .chain(in_rows)
        .filter_map(asks)
        .collect()
}

/// [`page_in`] in English.
#[cfg(test)]
pub(super) fn page(page: &mut Page, players: usize, spec: &str) {
    page_in(page, players, spec, Lang::En);
}
