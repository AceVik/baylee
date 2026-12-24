//! `/seed {"friends":500,"lines":400,"stack":60,"portraits":{"1000":"moving"}}`:
//! the large, repeatable data a fixed scenario stands on, without a gateway.
//! Every field is optional. `portraits` lays a profile picture into the discs
//! of each tag (`"still"` or `"moving"`) through the shipped path, from the
//! cache directory instead of Central (`portraits::seed`).
//!
//! The rows are made here and go in by the doors a host uses, so what draws
//! them is the shipped code: frames into the social machine, a view into the
//! duel. It is what `cargo tools pgo client` trains on and what a measurement
//! of a long list reads. The machine's answers go nowhere: a seed talks to
//! nobody.

use crate::Duel;
use crate::lobby::LobbyState;
use crate::social::SocialHost;
use baylee_client_core::social::{Body, RosterSeat, Social, TableContext};
use baylee_core::ids::ObjectId;
use baylee_protocol::social::{Down, Friend, Person, Presence, Sender, Shown, Snapshot};

mod chat;

/// Where `portraits` go: the pictures' work (`crate::portraits`).
#[cfg(not(any(target_os = "android", target_os = "ios")))]
pub(super) type Pictures = crate::portraits::PictureWork;

/// Phones draw no pictures yet: a resource no one inserts.
#[cfg(any(target_os = "android", target_os = "ios"))]
#[derive(bevy::prelude::Resource)]
pub(super) struct Pictures;

/// A fixed time, so two runs of a scenario draw the same rows.
const SEEDED_AT_MS: u64 = 1_790_000_000_000;

/// What was asked for.
#[derive(serde::Deserialize, Default)]
#[serde(default)]
struct Seed {
    friends: usize,
    lines: usize,
    /// A short, linked conversation in an offline, memory-only social session.
    chat_preview: bool,
    /// Who the player is in the seeded social session, `Seeded` unless named.
    me: String,
    /// A conversation in the lobby's chat, who and what in order:
    /// `[["Mira","Is anybody up for a long one?"],["Wanderer","Me!"]]`.
    said: Vec<(String, String)>,
    /// Messages that arrive while the chat is closed: each is filed unread
    /// with its toast, as a sealed one would be (no keys here to seal).
    arrivals: Vec<Arrival>,
    /// The table the social machine is told the player sits at, in a local
    /// game: `{"names":["Ole","Mira"]}`. Each seed of one is a new table.
    table: Option<SeededTable>,
    stack: usize,
    /// A seat marked away in the roster the table holds, so the house plays
    /// for it and the banner says so (`hud::lostbanner`).
    away: Option<u8>,
    /// What a filmed scene says happened before its position was dealt:
    /// `{"turns":7,"buried":["Phyrexian Arena"],"names":["","Liska"]}`.
    past: crate::staged::Past,
    /// Pictures by tag: `"still"` or `"moving"`.
    portraits: std::collections::BTreeMap<String, String>,
    /// Optional 3D table theme override: `"standard"` or `"ranked:<0..=11>"`.
    table_theme: Option<String>,
    /// `ranked_1v1`, `ffa_N`, `teams_N`, `seats:12132000` (0 = solo) or `clear`.
    arrival_preview: Option<String>,
    /// The lobby's painted home, laid out by hand.
    home: Option<SeededHome>,
    /// Optional seat names in order and team names indexed from team 1.
    arrival_names: Vec<String>,
    arrival_teams: Vec<String>,
}

/// The picture a seeded page shows: one of the client's own.
const PICTURE: &str = "scenes/baylee-guardian.png";

/// The colours of a league by its English name.
fn league(name: &str) -> Option<baylee_client_core::lobby::home::League> {
    let art = crate::rank_art::RankArt::badge(name, None, false, None)?;
    let bytes = |colour: bevy::color::Color| {
        use bevy::color::ColorToPacked as _;
        let [r, g, b, _] = colour.to_srgba().to_u8_array();
        [r, g, b]
    };
    Some(baylee_client_core::lobby::home::League {
        metal: bytes(art.metal()),
        gem: bytes(art.gem()),
    })
}

/// The home for `/seed`: `{"name":"Wanderer","rank":"Gold II · 1712",
/// "tables":2,"tasks":"new","tower":"closed","news":"draft"}`. Every place is
/// open unless it is said to be `closed`, `sign-in`, `unreachable` or
/// `missing`. `"league":"gold","award":"silver","picture":true` dress the
/// guest book on the table. `"sheet":[["The long table","Commander · 2 of 4"]]` are the
/// lines on Play's step, and `"book"` the guest book's pages.
#[derive(serde::Deserialize, Default)]
#[serde(default)]
struct SeededHome {
    name: String,
    rank: Option<String>,
    tables: usize,
    /// `new`, `week` or `done`.
    tasks: String,
    ranked: String,
    tower: String,
    adventure: String,
    challenges: String,
    /// `game`, `table`, `draft`, `sign-in`, `connect`, `version` or a deck's
    /// name.
    news: String,
    /// The league the page is written in, by its English name.
    league: Option<String>,
    /// The metal of the best award: `bronze` to `obsidian`.
    award: Option<baylee_client_core::challenges::api::Tier>,
    /// Whether a picture hangs in the oval on the table.
    picture: bool,
    /// Lines of the sheet of open tables: a name and what is said of it.
    sheet: Option<Vec<(String, String)>>,
    /// The pages of the opened guest book.
    book: Option<SeededBook>,
}

/// The guest book's pages for `/seed`, beside what the home says already:
/// `{"tag":"#0042","deck":["Elves of the Glade","Commander"],
/// "record":[48,27,6],"seals":[12,3,2],"portrait":true}`. The three seals are
/// for daily and weekly challenges and for the Tower; `"offline":true` is the
/// book of somebody who is not connected.
#[derive(serde::Deserialize, Default)]
#[serde(default)]
struct SeededBook {
    offline: bool,
    tag: Option<String>,
    deck: Option<(String, String)>,
    record: Option<(u32, u32, u32)>,
    seals: Option<(u64, u64, u64)>,
    portrait: bool,
}

impl SeededBook {
    fn book(
        self,
        page: Option<&baylee_client_core::lobby::home::Page>,
    ) -> baylee_client_core::lobby::home::book::Book {
        use baylee_client_core::challenges::api::Tier;
        use baylee_client_core::lobby::home::News;
        use baylee_client_core::lobby::home::book::{Book, Deck, Honour, Line, Record, Seal};
        let news = page.and_then(|page| page.news.clone());
        let seal = |of, tier, count| Seal { of, tier, count };
        Book {
            connected: !self.offline,
            name: page.map_or_default(|page| page.name.clone()),
            tag: self.tag,
            rank: page.and_then(|page| page.rank.clone()),
            waits: news
                .clone()
                .filter(|news| matches!(news, News::Game | News::Table | News::Draft)),
            deck: self.deck.map(|(name, format)| Deck { name, format }),
            news: news
                .filter(|news| matches!(news, News::Version(_)))
                .map(|news| news.text(baylee_client_core::i18n::Lang::En)),
            seals: self.seals.map_or_else(Vec::new, |(day, week, tower)| {
                vec![
                    seal(Honour::Daily, Tier::Gold, day),
                    seal(Honour::Weekly, Tier::Silver, week),
                    seal(Honour::Tower, Tier::Obsidian, tower),
                ]
            }),
            record: self
                .record
                .map(|(games, won, streak)| Record { games, won, streak }),
            ways: if self.offline {
                vec![Line::Decks, Line::Connect]
            } else {
                vec![Line::Profile, Line::Games, Line::Decks, Line::Customize]
            },
        }
    }
}

impl SeededHome {
    fn staged(mut self) -> crate::lobby::home::Staged {
        use baylee_client_core::lobby::home::step::{Leads, Waiting};
        let line = |(at, (name, facts))| Waiting {
            to: Leads::Table(at),
            name,
            facts,
            locked: false,
        };
        let sheet = self.sheet.take();
        let book = self.book.take();
        let picture = self.picture.then_some(PICTURE);
        let says = self.says();
        let picture = picture.filter(|_| says.page.is_some());
        crate::lobby::home::Staged {
            sheet: sheet.map(|lines| lines.into_iter().enumerate().map(line).collect()),
            face: book
                .as_ref()
                .is_some_and(|book| book.portrait)
                .then_some(PICTURE),
            picture,
            book: book.map(|book| book.book(says.page.as_ref())),
            says,
        }
    }

    fn says(self) -> baylee_client_core::lobby::home::Says {
        use baylee_client_core::lobby::home::{Left, News, Page, Place, Says, Stand, Tasks, Why};
        let stand = |word: &str| match word {
            "closed" => Stand::Closed,
            "sign-in" => Stand::Barred(Why::SignIn),
            "unreachable" => Stand::Barred(Why::Unreachable),
            "missing" => Stand::Missing,
            _ => Stand::Open,
        };
        let mut says = Says {
            stands: [Stand::Open; 6],
            kinds: [Stand::Open; 3],
            back: None,
            tables: self.tables,
            tasks: match self.tasks.as_str() {
                "new" => Some(Tasks::New(Left::Hours(9))),
                "week" => Some(Tasks::Week(Left::Days(3))),
                "done" => Some(Tasks::Done),
                _ => None,
            },
            page: (!self.name.is_empty()).then_some(Page {
                league: self.league.as_deref().and_then(league),
                award: self.award,
                pictured: self.picture,
                guest: matches!(self.news.as_str(), "sign-in") || self.name == "Guest",
                name: self.name,
                rank: self.rank,
                news: match self.news.as_str() {
                    "" => None,
                    "game" => Some(News::Game),
                    "table" => Some(News::Table),
                    "draft" => Some(News::Draft),
                    "sign-in" => Some(News::SignIn),
                    "connect" => Some(News::Connect),
                    "first" => Some(News::First),
                    "version" => Some(News::Version(baylee_build::VERSION.to_owned())),
                    deck => Some(News::Deck(deck.to_owned())),
                },
            }),
        };
        for (place, word) in [
            (Place::Ranked, &self.ranked),
            (Place::Tower, &self.tower),
            (Place::Adventure, &self.adventure),
            (Place::Tasks, &self.challenges),
        ] {
            says.stands[place as usize] = stand(word);
        }
        says
    }
}

/// Lays the lobby's home out as `/seed` says it.
pub(super) fn lay_the_home(body: &str) -> Option<crate::lobby::home::Staged> {
    serde_json::from_str::<Seed>(body)
        .ok()?
        .home
        .map(SeededHome::staged)
}

/// A table for `/seed`: who else sits there, and whether the player only
/// watches it.
#[derive(serde::Deserialize, Default)]
#[serde(default)]
struct SeededTable {
    names: Vec<String>,
    watching: bool,
}

impl SeededTable {
    /// The table as the lobby's seat would say it, the player in chair 0.
    fn context(&self, me: &str) -> TableContext {
        let seat = |seat: usize, handle: String| RosterSeat {
            seat: u8::try_from(seat).unwrap_or(u8::MAX),
            handle,
            team: None,
            guest: false,
        };
        TableContext {
            game: uuid::Uuid::now_v7().to_string(),
            playing: true,
            roster: std::iter::once(seat(0, me.to_owned()))
                .chain(
                    self.names
                        .iter()
                        .enumerate()
                        .map(|(i, name)| seat(i + 1, format!("{name}#{:04x}", 0x2000 + i))),
                )
                .collect(),
            me_seat: (!self.watching).then_some(0),
            my_team: None,
            watching: self.watching,
            format: None,
        }
    }
}

/// One arriving message for `/seed`: `kind` is `whisper`, `group`, `team`,
/// `table` (from the seeded table's first other chair) or `lobby` (the
/// public channel, which counts only when it mentions you).
#[derive(serde::Deserialize, Default)]
#[serde(default)]
struct Arrival {
    kind: String,
    text: String,
    mention: bool,
}

/// The next arrival's number, for ids that never repeat across requests.
static NEXT: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(50_000);

/// The seeded group the arrivals of kind `group` come in.
const GROUP_ID: &str = "0190a1b2-c3d4-7e5f-8a9b-0c1d2e3f4a5b";

/// Applies optional dev-control visual theme / arrival-preview overrides from `/seed`.
pub(super) fn apply_visual_overrides(
    body: &str,
    theme: Option<&mut crate::feltmat::ActiveTableTheme>,
    journey: Option<&mut crate::arrival::Journey>,
    #[cfg(not(target_arch = "wasm32"))] dev_preview: Option<&mut crate::arrival::DevPreview>,
) {
    let Ok(seed) = serde_json::from_str::<Seed>(body) else {
        return;
    };
    if let (Some(spec), Some(theme)) = (seed.table_theme.as_deref(), theme) {
        if spec.eq_ignore_ascii_case("standard") {
            theme.0 = crate::feltmat::TableTheme::Standard;
        } else if let Some(rest) = spec.strip_prefix("ranked:")
            && let Ok(tier) = rest.parse::<u8>()
        {
            theme.0 = crate::feltmat::TableTheme::Ranked { tier: tier.min(11) };
        }
    }
    #[cfg(not(target_arch = "wasm32"))]
    if let (Some(spec), Some(journey), Some(preview)) =
        (seed.arrival_preview.as_deref(), journey, dev_preview)
    {
        preview.apply(journey, spec, seed.arrival_names, seed.arrival_teams);
    }
    #[cfg(target_arch = "wasm32")]
    let _ = journey;
}

/// Answers one `/seed`.
///
/// Friends and chat lines go into the social machine there is. Where the
/// shipped client has none, offline (contacts are for accounts since
/// 15.11.2026), the seed first stands up the harness's memory-only session
/// (`SocialHost::start_seeded`), which talks to nobody.
pub(super) fn answer(
    body: &str,
    host: Option<&mut SocialHost>,
    lobby: Option<&mut LobbyState>,
    mut duel: Option<&mut Duel>,
    pictures: Option<&mut Pictures>,
) -> String {
    let Ok(seed) = serde_json::from_str::<Seed>(body) else {
        return "{\"error\":\"not a seed\"}".to_string();
    };
    #[cfg(not(target_arch = "wasm32"))]
    if let Some(spec) = seed.arrival_preview.as_deref()
        && !matches!(spec, "clear" | "login:reveal")
        && crate::arrival::DevPreviewMode::parse(spec).is_none()
    {
        return r#"{"error":"expected login:0..3, login:reveal, ranked_1v1, ffa_N, teams_N, seats:012.. or clear"}"#.into();
    }
    let mut social = 0;
    if seed.chat_preview
        && !(lobby.as_deref().is_some_and(|lobby| lobby.lobby.offline())
            && host.as_deref().is_some_and(|host| {
                host.machine()
                    .is_none_or(|machine| machine.me().gateway.is_empty())
            }))
    {
        return "{\"error\":\"chat preview requires offline mode\"}".to_owned();
    }
    if seed.friends > 0
        || seed.lines > 0
        || !seed.said.is_empty()
        || seed.chat_preview
        || seed.table.is_some()
        || !seed.arrivals.is_empty()
    {
        let mut host = host;
        if let (Some(host), Some(lobby)) = (host.as_deref_mut(), lobby)
            && host.machine.is_none()
            && !lobby.can_use_contacts()
        {
            lobby.seeded_social = true;
            host.start_seeded();
        }
        let Some(host) = host else {
            return "{\"error\":\"no social session\"}".to_string();
        };
        let Some(machine) = host.machine.as_mut() else {
            return "{\"error\":\"no social session\"}".to_string();
        };
        social = seed_the_machine(machine, &seed);
        if let Some(table) = &seed.table {
            let table = table.context("Seeded#0001");
            let _ = machine.on_table(Some(table.clone()));
            host.staged_table = Some(table);
        }
        social += seed.arrivals.len();
        file_the_arrivals(host, &seed);
    }
    let away = if let Some(seat) = seed.away {
        let Some(duel) = duel.as_deref_mut() else {
            return "{\"error\":\"no duel\"}".to_string();
        };
        mark_away(duel, seat)
    } else {
        false
    };
    if !seed.past.is_empty() {
        let Some(duel) = duel.as_deref_mut() else {
            return "{\"error\":\"no duel\"}".to_string();
        };
        stage_the_past(duel, seed.past.clone());
    }
    let stack = if seed.stack > 0 {
        let Some(duel) = duel else {
            return "{\"error\":\"no duel\"}".to_string();
        };
        pile_the_stack(duel, seed.stack)
    } else {
        0
    };
    #[cfg(not(any(target_os = "android", target_os = "ios")))]
    let portraits = if seed.portraits.is_empty() {
        0
    } else {
        let Some(work) = pictures else {
            return "{\"error\":\"no pictures\"}".to_string();
        };
        let wanted: Vec<(u32, crate::portraits::Seeded)> = seed
            .portraits
            .iter()
            .filter_map(|(tag, kind)| {
                Some((baylee_client_core::portrait::tag_of(tag)?, seeded(kind)?))
            })
            .collect();
        match crate::portraits::seed(work, &wanted, &still(), MOVING) {
            Ok(laid) => laid,
            Err(why) => return format!("{{\"error\":\"{why}\"}}"),
        }
    };
    #[cfg(any(target_os = "android", target_os = "ios"))]
    let portraits = {
        let _ = pictures;
        0
    };
    format!(
        "{{\"ok\":true,\"frames\":{social},\"stack\":{stack},\"away\":{away},\"portraits\":{portraits}}}"
    )
}

/// What a seed's word for a picture asks: `"still"` or `"moving"` (a
/// fixture), or a real key's 32 hex digits, `":moving"` after them for one
/// that moves (fetched from the development Central's website).
#[cfg(not(any(target_os = "android", target_os = "ios")))]
fn seeded(kind: &str) -> Option<crate::portraits::Seeded> {
    use crate::portraits::Seeded;
    match kind {
        "still" => Some(Seeded::Fixture { moving: false }),
        "moving" => Some(Seeded::Fixture { moving: true }),
        _ => {
            let (hex, moving) = kind
                .strip_suffix(":moving")
                .map_or((kind, false), |hex| (hex, true));
            let key = baylee_client_core::portrait::parse_key(hex)?;
            Some(Seeded::Key { key, moving })
        }
    }
}

/// The moving picture a seed lays in: the client's test fixture (256 px,
/// six frames of `testsrc2`, nobody's picture).
#[cfg(not(any(target_os = "android", target_os = "ios")))]
const MOVING: &[u8] = include_bytes!("../../tests/data/picture-moving.avif");

/// The still a seed lays in: 256 px of rings in two of the felt's colours,
/// made here, as a PNG like Central's master.
#[cfg(not(any(target_os = "android", target_os = "ios")))]
fn still() -> Vec<u8> {
    let image = image::RgbaImage::from_fn(256, 256, |x, y| {
        let (dx, dy) = (i64::from(x) - 128, i64::from(y) - 96);
        let ring = ((dx * dx + dy * dy).isqrt() / 18) % 2 == 0;
        if ring {
            image::Rgba([214, 168, 74, 255])
        } else {
            image::Rgba([28, 92, 104, 255])
        }
    });
    let mut bytes = std::io::Cursor::new(Vec::new());
    let _ = image.write_to(&mut bytes, image::ImageFormat::Png);
    bytes.into_inner()
}

fn me_person(machine: &Social) -> Person {
    Person {
        tag: machine.me().tag.clone(),
        handle: "Seeded#0001".to_owned(),
        guest: false,
    }
}

/// The arrivals, each filed as it would be: the public channel through the
/// real frame, the others as an opened sealed line. Answers the effects
/// (toasts, cues) for the host to carry out.
fn seed_the_arrivals(machine: &mut Social, seed: &Seed) -> Vec<baylee_client_core::social::Effect> {
    use baylee_protocol::social::Conv;
    let me = me_person(machine);
    let mut effects = Vec::new();
    // Ids never repeat across requests, or the machine drops a repeat.
    for arrival in &seed.arrivals {
        let n = NEXT.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
        let from = seated(machine, &arrival.kind).unwrap_or_else(|| friend(0).person);
        let text = if arrival.mention {
            format!("[@{}] {}", me.handle, arrival.text)
        } else {
            arrival.text.clone()
        };
        if arrival.kind == "lobby" {
            let mut body = Body {
                text,
                ..Body::default()
            };
            if arrival.mention {
                let end = me.handle.chars().count() + 3;
                body.mentions = vec![baylee_client_core::social::BodyMention {
                    at: [0, end],
                    tag: me.tag.clone(),
                }];
            }
            let down = Down::Global {
                id: line_id(n),
                at: SEEDED_AT_MS + n as u64,
                from: Sender {
                    handle: from.handle.clone(),
                    tag: from.tag.clone(),
                    device: "seed".to_owned(),
                    guest: false,
                },
                body: serde_json::to_string(&body).unwrap_or_default(),
            };
            effects.extend(machine.on_frame(down, SEEDED_AT_MS, &mut crate::social::OsEntropy));
            continue;
        }
        let conv = match arrival.kind.as_str() {
            "group" => Conv::Group {
                id: GROUP_ID.to_owned(),
            },
            "team" => Conv::Team {
                game: "seed".to_owned(),
                team: 1,
            },
            "table" => {
                let Some(conv) = machine.table().and_then(TableContext::table_conv) else {
                    continue;
                };
                conv
            }
            _ => Conv::dm(&me.tag, &from.tag).expect("two tags"),
        };
        effects.extend(machine.file_seeded_line(
            &conv,
            &from,
            &text,
            arrival.mention,
            SEEDED_AT_MS + n as u64,
            &line_id(n),
        ));
    }
    effects
}

/// Files the arrivals and carries out what they raise.
fn file_the_arrivals(host: &mut SocialHost, seed: &Seed) {
    if let Some(machine) = host.machine.as_mut() {
        let effects = seed_the_arrivals(machine, seed);
        host.carry_out(effects);
    }
}

/// Who a line of `kind` `table` comes from: the first other chair.
fn seated(machine: &Social, kind: &str) -> Option<Person> {
    let table = machine.table().filter(|_| kind == "table")?;
    let seat = table.people(&machine.me().tag).next()?;
    Some(Person {
        tag: seat.tag()?.to_owned(),
        handle: seat.handle.clone(),
        guest: seat.guest,
    })
}

fn seed_the_machine(machine: &mut Social, seed: &Seed) -> usize {
    let mut frames = Vec::with_capacity(seed.lines + 1);
    let me = if seed.me.is_empty() {
        "Seeded"
    } else {
        &seed.me
    };
    if seed.friends > 0 || seed.chat_preview || !seed.arrivals.is_empty() || !seed.said.is_empty() {
        // A guest has no search over its friends, and offline everyone is one.
        frames.push(Down::Welcome {
            tag: machine.me().tag.clone(),
            handle: format!("{me}#0001"),
            device: machine.device_id().to_owned(),
            guest: false,
        });
        frames.push(Down::Snapshot(Snapshot {
            friends: if seed.chat_preview {
                chat::friends()
            } else if seed.friends == 0 && !seed.arrivals.is_empty() {
                vec![friend(0)]
            } else {
                (0..seed.friends).map(friend).collect()
            },
            groups: if seed.arrivals.is_empty() {
                Vec::new()
            } else {
                vec![baylee_protocol::social::GroupInfo {
                    id: GROUP_ID.to_owned(),
                    name: "Night owls".to_owned(),
                    members: [friend(0).person, me_person(machine)]
                        .into_iter()
                        .enumerate()
                        .map(|(i, person)| baylee_protocol::social::Member {
                            person,
                            owner: i == 0,
                        })
                        .collect(),
                    invited: Vec::new(),
                }]
            },
            ..Snapshot::default()
        }));
    }
    frames.extend((0..seed.lines).map(line));
    frames.extend(said(&seed.said, me));
    if seed.chat_preview {
        frames.extend(chat::lines());
    }
    let taken = frames.len();
    for frame in frames {
        let _ = machine.on_frame(frame, SEEDED_AT_MS, &mut crate::social::OsEntropy);
    }
    taken
}

/// One friend in four is online, so both sections are long.
fn friend(n: usize) -> Friend {
    let tag = format!("{:04x}", 0x1000 + n);
    Friend {
        person: Person {
            handle: format!("Friend {n}#{tag}"),
            tag,
            guest: false,
        },
        since: SEEDED_AT_MS,
        presence: Presence {
            status: if n.is_multiple_of(4) {
                Shown::Online
            } else {
                Shown::Offline
            },
            place: None,
        },
    }
}

/// A seeded line's id: a v7 UUID of the seed's own time, the same on every
/// run. The machine drops a lobby line whose id is no v7 UUID
/// (`sealing::uuid_ms`), which is what `seed-00000000` was: every seeded
/// line was dropped unseen.
fn line_id(n: usize) -> String {
    let mut rest = [0u8; 10];
    rest[2..].copy_from_slice(&(n as u64).to_be_bytes());
    uuid::Builder::from_unix_timestamp_millis(SEEDED_AT_MS + n as u64, &rest)
        .into_uuid()
        .to_string()
}

/// A line of the lobby's chat, the one conversation not sealed end to end.
fn line(n: usize) -> Down {
    let tag = format!("{:04x}", 0x1000 + n % 7);
    let text = format!("Line {n}: a sentence long enough to wrap once in the chat's window.");
    Down::Global {
        id: line_id(n),
        at: SEEDED_AT_MS + n as u64,
        from: Sender {
            handle: format!("Speaker#{tag}"),
            tag,
            device: "seed".to_string(),
            guest: false,
        },
        body: serde_json::to_string(&Body {
            text,
            ..Body::default()
        })
        .unwrap_or_default(),
    }
}

/// The seed's own words in the lobby's chat, half a minute apart.
fn said<'a>(lines: &'a [(String, String)], me: &'a str) -> impl Iterator<Item = Down> + 'a {
    lines.iter().enumerate().map(move |(n, (who, text))| {
        let first = lines.iter().position(|(name, _)| name == who).unwrap_or(n);
        let tag = if who == me {
            "0001".to_owned()
        } else {
            format!("{:04x}", 0x3000 + first)
        };
        Down::Global {
            id: line_id(50_000 + n),
            at: SEEDED_AT_MS + n as u64 * 30_000,
            from: Sender {
                handle: format!("{who}#{tag}"),
                tag,
                device: "seed".to_owned(),
                guest: false,
            },
            body: serde_json::to_string(&Body {
                text: text.clone(),
                ..Body::default()
            })
            .unwrap_or_default(),
        }
    })
}

/// Marks `seat` away in the roster the table holds and shows: the house
/// plays for it from here, as a gateway says of a chair whose player left.
/// The engine knows nothing of it. Answers whether the seat was there.
fn mark_away(duel: &mut Duel, seat: u8) -> bool {
    let player = baylee_core::ids::PlayerId::new(seat);
    let mut found = false;
    // The raw roster: a local game has no projected one over it.
    for identity in duel
        .statics
        .iter_mut()
        .flat_map(|statics| statics.seats.iter_mut())
        .filter(|s| s.player == player)
    {
        identity.away = true;
        found = true;
    }
    found
}

/// Lays a past over the roster and the view the table holds, and keeps it
/// for every one the host sends from here.
fn stage_the_past(duel: &mut Duel, past: crate::staged::Past) {
    if let Some(statics) = duel.statics.as_mut() {
        past.lay_over_roster(statics);
    }
    if let Some(view) = duel.view.as_mut() {
        past.lay_over_view(view);
    }
    duel.past = past;
}

/// Stands `count` copies of a permanent on the stack, in the view the table
/// already holds. The engine knows nothing of them; its next view takes them
/// away. Answers how many stood.
fn pile_the_stack(duel: &mut Duel, count: usize) -> usize {
    let Some(mut view) = duel.view.clone() else {
        return 0;
    };
    let Some(object) = view.battlefield.first().cloned() else {
        return 0;
    };
    view.stack = (0..count)
        .map(|n| {
            let mut copy = object.clone();
            copy.id = ObjectId::queued_trigger(u32::try_from(n).unwrap_or(0));
            copy
        })
        .collect();
    duel.receive_view(view);
    count
}

#[cfg(test)]
mod tests {
    use super::*;
    use baylee_client_core::social::{ChatPrefs, Me};
    use baylee_protocol::social::Conv;

    /// What a seed asks for is what the chat then holds: the machine keeps
    /// every seeded line (it drops one whose id is no v7 UUID), and the
    /// seeded friends stand in the list.
    #[test]
    fn a_seeded_line_and_friend_are_kept_by_the_machine() {
        let (mut machine, _) = Social::start(
            Me {
                tag: "0001".into(),
                handle: "Seeded#0001".into(),
                guest: true,
                gateway: "http://127.0.0.1:1".into(),
            },
            None,
            None,
            ChatPrefs::default(),
            SEEDED_AT_MS,
            &mut crate::social::OsEntropy,
        );
        let seed = Seed {
            friends: 5,
            lines: 9,
            ..Seed::default()
        };
        assert_eq!(seed_the_machine(&mut machine, &seed), 11);
        let lobby = machine
            .conversation(&Conv::Global)
            .expect("the lobby's conversation");
        assert_eq!(lobby.lines.len(), 9);
        for n in 0..5 {
            let tag = format!("{:04x}", 0x1000 + n);
            assert!(machine.contacts().friend(&tag).is_some(), "{tag}");
        }
        assert_ne!(line_id(1), line_id(2));
        assert_eq!(line_id(3), line_id(3));
    }

    /// Offline the shipped client has no social machine; a seed of friends
    /// stands up the harness's own, whose welcome makes it an account's, so
    /// the contacts open (the training's long lists). Without a seed, offline
    /// stays without contacts.
    #[test]
    fn an_offline_seed_stands_up_the_harness_session_and_opens_the_contacts() {
        let mut lobby = LobbyState::new();
        let _ = lobby.lobby.play_offline();
        let mut host = SocialHost::default();
        assert!(lobby.lobby.offline());
        assert!(!lobby.can_use_contacts(), "offline has no contacts");
        let said = answer(
            r#"{"friends":5,"lines":3}"#,
            Some(&mut host),
            Some(&mut lobby),
            None,
            None,
        );
        assert!(said.starts_with(r#"{"ok":true,"frames":5,"#), "{said}");
        assert!(lobby.seeded_social && lobby.can_use_contacts());
        let machine = host.machine().expect("the seeded session's machine");
        assert!(
            !machine.me().guest,
            "the seed's welcome makes it an account's"
        );
        assert!(machine.contacts().friend("1004").is_some());
    }

    /// Arrivals file unread as sealed lines would: a whisper and a group line
    /// count and toast, the public channel counts only when it mentions you.
    #[test]
    fn arrivals_count_unread_by_where_they_came_in() {
        use baylee_client_core::social::{ChatTab, TabFilter};
        let mut lobby = LobbyState::new();
        let _ = lobby.lobby.play_offline();
        let mut host = SocialHost::default();
        let body = r#"{"arrivals":[
            {"kind":"lobby","text":"hello all"},
            {"kind":"lobby","text":"you there","mention":true},
            {"kind":"whisper","text":"psst"},
            {"kind":"group","text":"who plays"}]}"#;
        let said = answer(body, Some(&mut host), Some(&mut lobby), None, None);
        assert!(said.starts_with(r#"{"ok":true"#), "{said}");
        let machine = host.machine().expect("the seeded session's machine");
        let (unread, _) = machine.unread_where(&TabFilter::standard(ChatTab::All));
        assert_eq!(unread, 3, "the mention, the whisper and the group line");
        assert!(
            host.toasts.len() >= 3,
            "each of the three toasts: {}",
            host.toasts.len()
        );
    }
}
