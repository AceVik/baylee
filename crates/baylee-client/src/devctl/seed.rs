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
use baylee_protocol::social::{Down, Friend, Person, Place, Presence, Sender, Shown, Snapshot};
use bevy::prelude::{Commands, World};

mod chat;
mod deck_board;

/// Where `portraits` go: the pictures' work (`crate::portraits`).
pub(super) type Pictures = crate::portraits::PictureWork;

/// A fixed time, so two runs of a scenario draw the same rows.
const SEEDED_AT_MS: u64 = 1_790_000_000_000;

/// What was asked for.
#[derive(serde::Deserialize, Default)]
#[serde(default)]
#[allow(clippy::struct_excessive_bools)] // Independent switches for the offline scene.
struct Seed {
    deck_board: Option<String>,
    /// Trial composition (1 to 40, zero restores the dealt world).
    plane_world: Option<usize>,
    plane_mats: Option<bool>,
    plane_layout: Option<String>,
    plane_open: Option<bool>,
    /// Advance the passage by one measured interval while the scene is paused.
    plane_step_ms: Option<u16>,
    /// Stop reading the offline table at the next wait for the house.
    hold_house_turn: Option<bool>,
    friends: usize,
    /// Six examples for the watch action in the contacts drawer.
    friends_watch: bool,
    /// The two switches in Settings → Privacy for the offline account.
    sharing: Option<baylee_client_core::prefs::TableSharing>,
    /// Name a human chair on an existing public spectator stream.
    watch_seat: Option<usize>,
    /// Show the ranked mark beside that friend.
    watch_ranked: bool,
    /// An invitation from a seeded friend to a waiting table on the local stack.
    table_invitation: Option<String>,
    /// Alternate presence snapshots for the offline contacts film.
    friend_away: bool,
    /// Named people for the offline contacts gallery.
    contacts_preview: bool,
    requests: bool,
    lines: usize,
    /// A short, linked conversation in an offline, memory-only social session.
    chat_preview: bool,
    /// Open a composer panel in the memory-only preview.
    chat_links: Option<String>,
    chat_media: Option<String>,
    #[serde(rename = "state")]
    link_state: Option<String>,
    /// A multilingual conversation and its participants, for the offline chat plates.
    chat_album: bool,
    /// What the gateway's administration says, as if a list had just brought
    /// it: so many seconds to a maintenance, with a note and a line to the
    /// table beside it.
    maintenance: Option<i64>,
    /// One private administration notice, outside chat.
    private_notice: bool,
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
    /// Optional 3D table theme override: `"standard"`, `"ranked:<0..=11>"`,
    /// `"advent:<door>"`, or `"adventure:town"`, `forest` or `vault`.
    table_theme: Option<String>,
    /// `ranked_1v1`, `ffa_N`, `teams_N`, `seats:12132000` (0 = solo) or `clear`.
    arrival_preview: Option<String>,
    /// The lobby's painted home, laid out by hand.
    home: Option<SeededHome>,
    /// The profile's book, laid out by hand: `own`, `visitor`, `new`,
    /// `guest`, `offline`, or `clear`.
    profile: Option<String>,
    /// The gateways at the front door, laid out by hand
    /// ([`crate::lobby::StagedGateway`]), and what stands open over them:
    /// `menu` or `add`.
    gateways: Option<Vec<crate::lobby::StagedGateway>>,
    gateways_open: String,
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
/// `missing`. `"league":"gold","award":"silver","medal":"weekly",
/// "picture":true` dress the guest book on the table. `"sheet":[["The long table","Commander · 2 of 4"]]` are the
/// lines on Play's step.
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
    /// What it was given for, by Central's word: `first_try`, `bug_hunter`.
    medal: Option<baylee_client_core::awards::MedalKind>,
    /// Whether a picture hangs in the oval on the table.
    picture: bool,
    /// Lines of the sheet of open tables: a name and what is said of it.
    sheet: Option<Vec<(String, String)>>,
}

impl SeededHome {
    fn staged(mut self) -> crate::lobby::home::Staged {
        use baylee_client_core::lobby::home::step::{Leads, Waiting};
        let line = |(at, (name, facts))| Waiting {
            to: Leads::Table(at),
            name,
            facts,
            locked: false,
            marks: None,
        };
        let sheet = self.sheet.take();
        let picture = self.picture.then_some(PICTURE);
        let says = self.says();
        let picture = picture.filter(|_| says.page.is_some());
        crate::lobby::home::Staged {
            sheet: sheet.map(|lines| lines.into_iter().enumerate().map(line).collect()),
            picture,
            says,
        }
    }

    fn says(self) -> baylee_client_core::lobby::home::Says {
        use baylee_client_core::awards::{Medal, MedalKind};
        use baylee_client_core::lobby::home::{Left, News, Page, Place, Says, Stand, Tasks, Why};
        let stand = |word: &str| match word {
            "closed" => Stand::Closed,
            "sign-in" => Stand::Barred(Why::SignIn),
            "unreachable" => Stand::Barred(Why::Unreachable),
            "missing" => Stand::Missing,
            _ => Stand::Open,
        };
        let award = self.medal.or(self.award.map(|_| MedalKind::Weekly));
        let award = award.map(|kind| Medal {
            kind,
            count: 1,
            tier: self.award,
            next: None,
        });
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
                award,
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

/// Lays out the book `/seed` names, or puts such a one away.
pub(super) fn lay_the_book(body: &str) -> Option<crate::lobby::profilebook::StagedFacts> {
    use crate::lobby::profilebook::{StagedFacts, samples};
    let name = serde_json::from_str::<Seed>(body).ok()?.profile?;
    Some(StagedFacts(samples::named(&name).map(Box::new)))
}

/// Opens a book laid out by hand, and lets the lobby know its player, so that
/// the portrait wears the frame of the rank on the page. The reader's own opens
/// as the lobby's page does, at the chapter that was read last.
pub(super) fn open_the_book(
    mut book: crate::lobby::profilebook::StagedFacts,
    commands: &mut Commands,
) {
    use crate::lobby::profilebook::facts::{Facts, Whose};
    commands.queue(move |world: &mut World| {
        let lang = world.get_resource::<LobbyState>().map(|s| s.lobby.lang());
        if let (Some(facts), Some(lang)) = (&mut book.0, lang) {
            crate::lobby::profilebook::samples::speak(facts, lang);
        }
        if let Some(facts) = &book.0
            && let Some(profile) = facts.person.profile.clone()
            && let Some(mut known) = world.get_resource_mut::<crate::lobby::ranked_profile::Book>()
        {
            known.seed_public(facts.handle.clone(), profile);
        }
        let own = |facts: &Facts| facts.whose != Whose::Other;
        if book.0.as_deref().is_some_and(own)
            && let Some(mut state) = world.get_resource_mut::<LobbyState>()
            && !state.book_open()
        {
            let chapter = state.book.chapter;
            state.read_book(chapter);
        }
        world.insert_resource(book);
    });
}

/// A table for `/seed`: who else sits there, and whether the player only
/// watches it.
#[derive(serde::Deserialize, Default)]
#[serde(default)]
struct SeededTable {
    names: Vec<String>,
    watching: bool,
    teams: bool,
}

impl SeededTable {
    /// The table as the lobby's seat would say it, the player in chair 0.
    fn context(&self, me: &str) -> TableContext {
        let seat = |seat: usize, handle: String| RosterSeat {
            seat: u8::try_from(seat).unwrap_or(u8::MAX),
            handle,
            team: self.teams.then_some(if seat < 2 { 1 } else { 2 }),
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
            my_team: self.teams.then_some(1),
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
    #[serde(default)]
    author: usize,
    kind: String,
    text: String,
    mention: bool,
}

/// The seeded group the arrivals of kind `group` come in.
const GROUP_ID: &str = "0190a1b2-c3d4-7e5f-8a9b-0c1d2e3f4a5b";

/// Applies optional dev-control visual theme / arrival-preview overrides from `/seed`.
pub(super) fn apply_visual_overrides(
    body: &str,
    theme: Option<&mut crate::feltmat::ActiveTableTheme>,
    journey: Option<&mut crate::arrival::Journey>,
    dev_preview: Option<&mut crate::arrival::DevPreview>,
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
        } else if let Some(rest) = spec.strip_prefix("advent:")
            && let Ok(door) = rest.parse::<u8>()
        {
            theme.0 = crate::feltmat::TableTheme::Advent { door: door.min(24) };
        } else if let Some(place) = spec.strip_prefix("adventure:") {
            use crate::feltmat::{Landscape, TableTheme};
            theme.0 = match place {
                "town" => TableTheme::Adventure(Landscape::Town),
                "forest" => TableTheme::Adventure(Landscape::Forest),
                "vault" => TableTheme::Adventure(Landscape::Vault),
                _ => theme.0,
            };
        }
    }
    if let (Some(spec), Some(journey), Some(preview)) =
        (seed.arrival_preview.as_deref(), journey, dev_preview)
    {
        preview.apply(journey, spec, seed.arrival_names, seed.arrival_teams);
    }
}

fn stage_scene(
    seed: &Seed,
    mut duel: Option<&mut Duel>,
    offline: bool,
) -> Result<(), &'static str> {
    if let Some(at) = seed.watch_seat {
        let table = duel
            .as_deref_mut()
            .filter(|d| d.watching && d.administrator.is_none())
            .ok_or("expected a spectator")?;
        let name = &table
            .statics
            .as_ref()
            .and_then(|s| s.seats.get(at))
            .filter(|s| !s.guest && !s.is_ai)
            .ok_or("expected a player")?
            .display_name;
        let tag = baylee_client_core::social::tag_of(name).ok_or("expected a player tag")?;
        table.watching_friend = Some(baylee_client_table::WatchingFriend {
            tag: tag.to_owned(),
            name: name.clone(),
            ranked: seed.watch_ranked,
        });
    }
    if let Some(hold) = seed.hold_house_turn {
        let table = duel
            .as_deref_mut()
            .filter(|_| offline)
            .ok_or("expected an offline table")?;
        table.hold_house_turn = hold;
    }
    if let Some(spec) = seed.arrival_preview.as_deref()
        && !matches!(spec, "clear" | "login:reveal")
        && crate::arrival::DevPreviewMode::parse(spec).is_none()
    {
        return Err(
            "expected login:0..3, login:reveal, ranked_1v1, ffa_N, teams_N, seats:012.. or clear",
        );
    }
    if seed.plane_world.is_none()
        && seed.plane_mats.is_none()
        && seed.plane_layout.is_none()
        && seed.plane_open.is_none()
        && seed.plane_step_ms.is_none()
    {
        return Ok(());
    }
    let table = duel.ok_or("no table")?;
    let layout = seed
        .plane_layout
        .as_ref()
        .map(|tag| {
            baylee_client_core::tableview::Arrangement::ALL
                .into_iter()
                .find(|a| a.tag() == tag)
                .ok_or("unknown arrangement")
        })
        .transpose()?;
    if !table.glass.preview(seed.plane_world, seed.plane_mats) {
        return Err("expected offline world 0..40");
    }
    if let Some(open) = seed.plane_open {
        table.planes.open = open;
    }
    if let Some(ms) = seed.plane_step_ms {
        table.glass.step(ms);
    }
    if let Some(layout) = layout {
        table.arrangement_game = Some(layout);
        table.arrangement_latch = None;
        table.visiting = None;
    }
    Ok(())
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
    mut lobby: Option<&mut LobbyState>,
    mut duel: Option<&mut Duel>,
    pictures: Option<&mut Pictures>,
) -> String {
    let Ok(mut seed) = serde_json::from_str::<Seed>(body) else {
        return "{\"error\":\"not a seed\"}".to_string();
    };
    seed.chat_preview |= seed.chat_links.is_some() || seed.chat_media.is_some();
    let offline = lobby.as_deref().is_some_and(|state| state.lobby.offline());
    if let Some(kind) = seed.deck_board.as_deref() {
        return deck_board::answer(lobby, kind);
    }
    if let Err(message) = stage_scene(&seed, duel.as_deref_mut(), offline) {
        return serde_json::json!({"error":message}).to_string();
    }
    tell(lobby.as_deref_mut(), &seed);
    if let (Some(gateways), Some(lobby)) = (&seed.gateways, lobby.as_deref_mut())
        && !lobby.stage_gateways(gateways, &seed.gateways_open)
    {
        return "{\"error\":\"gateways are laid out only where nobody is signed in\"}".to_owned();
    }
    let mut social = 0;
    if (seed.chat_preview || seed.chat_album || seed.friends_watch)
        && !(offline
            && host.as_deref().is_some_and(|host| {
                host.machine()
                    .is_none_or(|machine| machine.me().gateway.is_empty())
            }))
    {
        return "{\"error\":\"chat preview requires offline mode\"}".to_owned();
    }
    let invitation = seed.table_invitation.as_deref().and_then(|id| {
        lobby
            .as_deref()
            .and_then(|state| table_invitation(state, id))
    });
    if seed.table_invitation.is_some() && invitation.is_none() {
        return r#"{"error":"expected an open table on the local stack"}"#.to_owned();
    }
    if seed.friends_watch
        || seed.friends > 0
        || invitation.is_some()
        || seed.lines > 0
        || !seed.said.is_empty()
        || seed.chat_preview
        || seed.chat_album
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
        if invitation.is_some() && !machine.me().gateway.is_empty() {
            return r#"{"error":"expected the seeded social session"}"#.to_owned();
        }
        social = seed_the_machine(machine, &seed);
        if let Some(table) = &seed.table {
            let table = table.context(&machine.me().handle);
            let _ = machine.on_table(Some(table.clone()));
            host.staged_table = Some(table);
        }
        social += seed.arrivals.len() + usize::from(invitation.is_some());
        file_the_arrivals(host, &seed, invitation);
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
    let portraits = match seed_portraits(&seed, pictures) {
        Ok(count) => count,
        Err(error) => return serde_json::json!({"error":error}).to_string(),
    };
    format!(
        "{{\"ok\":true,\"frames\":{social},\"stack\":{stack},\"away\":{away},\"portraits\":{portraits}}}"
    )
}

fn seed_portraits(seed: &Seed, pictures: Option<&mut Pictures>) -> Result<usize, String> {
    if !seed.chat_album && seed.portraits.is_empty() {
        return Ok(0);
    }
    let work = pictures.ok_or("no pictures")?;
    if seed.chat_album {
        return chat::portraits(work);
    }
    let wanted: Vec<_> = seed
        .portraits
        .iter()
        .filter_map(|(tag, kind)| Some((baylee_client_core::portrait::tag_of(tag)?, seeded(kind)?)))
        .collect();
    if seed.contacts_preview {
        return wanted.iter().try_fold(0, |total, portrait| {
            let png = preview_portrait(portrait.0);
            crate::portraits::seed(work, std::slice::from_ref(portrait), &png, MOVING)
                .map(|n| total + n)
        });
    }
    crate::portraits::seed(work, &wanted, &still(), MOVING)
}

/// The notices in the lobby listing. A negative countdown clears it.
fn tell(lobby: Option<&mut LobbyState>, seed: &Seed) {
    use baylee_client_core::manage::desk::moments::written;
    use baylee_client_core::manage::notices::{Announcement, TableLine, Weight};
    let Some(lobby) = lobby else {
        return;
    };
    let (mut announced, mut lines) = (Vec::new(), Vec::new());
    if seed.private_notice {
        lines.push(TableLine {
            id: "private".into(),
            private: true,
            text: "Thanks for your report. We have restored your deck.".into(),
            ..TableLine::default()
        });
    } else if seed.maintenance.is_none() {
        return;
    }
    if let Some(left) = seed.maintenance.filter(|left| *left >= 0) {
        let starts = crate::wallclock::unix() + left;
        announced.push(Announcement {
            id: format!("maintenance-{starts}"),
            weight: Weight::Maintenance,
            text: "The gateway gets an update. Running games go on where they were.".into(),
            starts_at: written(starts),
            ..Announcement::default()
        });
        announced.push(Announcement {
            id: format!("note-{starts}"),
            text: "The Friday draft begins at eight.".into(),
            ..Announcement::default()
        });
        lines.push(TableLine {
            id: format!("line-{starts}"),
            text: "Your game is saved. Please finish the turn.".into(),
            ..TableLine::default()
        });
    }
    lobby.lobby.hear(announced, lines);
}

/// What a seed's word for a picture asks: `"still"` or `"moving"` (a
/// fixture), or a real key's 32 hex digits, `":moving"` after them for one
/// that moves (fetched from the development Central's website).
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
const MOVING: &[u8] = include_bytes!("../../tests/data/picture-moving.avif");

/// Give the contacts in a preview distinct artwork from the Tower.
fn preview_portrait(tag: u32) -> Vec<u8> {
    let name = match tag {
        0x1000 => "grove",
        0x1002 => "ember-lantern",
        0x1005 => "dawn-aegis",
        _ => "compass",
    };
    let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("assets/tower/portraits")
        .join(format!("{name}.png"));
    let Ok(image) = image::open(path) else {
        return still();
    };
    let mut bytes = std::io::Cursor::new(Vec::new());
    let _ = image
        .thumbnail(256, 256)
        .write_to(&mut bytes, image::ImageFormat::Png);
    bytes.into_inner()
}

/// The still a seed lays in: 256 px of rings in two of the felt's colours,
/// made here, as a PNG like Central's master.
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

fn table_invitation(state: &LobbyState, id: &str) -> Option<baylee_protocol::social::TableInvite> {
    use baylee_protocol::social::{InviteKind, TableBrief, TableInvite};
    let address = state.gateway.strip_prefix("http://")?.trim_end_matches('/');
    let socket = address.parse::<std::net::SocketAddr>().ok()?;
    if !socket.ip().is_loopback() {
        return None;
    }
    let game = state
        .lobby
        .games()
        .iter()
        .find(|game| game.id == id && game.state == "waiting" && !game.locked)?;
    Some(TableInvite {
        id: uuid::Uuid::now_v7().to_string(),
        from: friend(0).person,
        game: game.id.clone(),
        kind: InviteKind::Join,
        table: TableBrief {
            name: game.name.clone(),
            seats: game.seats.len().try_into().ok()?,
            taken: game
                .seats
                .iter()
                .filter(|s| s.taken)
                .count()
                .try_into()
                .ok()?,
            state: game.state.clone(),
            locked: game.locked,
        },
        expires_in: 120,
    })
}

fn me_person(machine: &Social) -> Person {
    Person {
        tag: machine.me().tag.clone(),
        handle: machine.me().handle.clone(),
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
        let from = seated(machine, &arrival.kind).unwrap_or_else(|| {
            if seed.chat_album {
                chat::cast(0).person
            } else if seed.chat_preview {
                machine.person("1000")
            } else {
                seed.contact(arrival.author.min(5)).person
            }
        });
        // An arrival is live even when the surrounding history has a fixed date.
        let at = crate::social::now_ms();
        let id = uuid::Uuid::now_v7().to_string();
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
                id,
                at,
                from: Sender {
                    handle: from.handle.clone(),
                    tag: from.tag.clone(),
                    device: "seed".to_owned(),
                    guest: false,
                },
                body: serde_json::to_string(&body).unwrap_or_default(),
            };
            effects.extend(machine.on_frame(down, at, &mut crate::social::OsEntropy));
            continue;
        }
        let conv = match arrival.kind.as_str() {
            "group" => Conv::Group {
                id: GROUP_ID.to_owned(),
            },
            "team" => machine
                .table()
                .and_then(TableContext::team_conv)
                .unwrap_or_else(|| Conv::Team {
                    game: "seed".to_owned(),
                    team: 1,
                }),
            "table" => {
                let Some(conv) = machine.table().and_then(TableContext::table_conv) else {
                    continue;
                };
                conv
            }
            _ => Conv::dm(&me.tag, &from.tag).expect("two tags"),
        };
        effects.extend(machine.file_seeded_line(&conv, &from, &text, arrival.mention, at, &id));
    }
    effects
}

/// Files the arrivals and carries out what they raise.
fn file_the_arrivals(
    host: &mut SocialHost,
    seed: &Seed,
    invitation: Option<baylee_protocol::social::TableInvite>,
) {
    if let Some(machine) = host.machine.as_mut() {
        let mut effects = seed_the_arrivals(machine, seed);
        if seed.friends_watch
            && let Some(table) = machine.table().filter(|t| !t.watching)
        {
            let frame = Down::Watching {
                game: table.game.clone(),
                tag: "fa01".into(),
            };
            effects.extend(machine.on_frame(
                frame,
                crate::social::now_ms(),
                &mut crate::social::OsEntropy,
            ));
        }
        if let Some(invitation) = invitation {
            effects.extend(machine.on_frame(
                Down::Invite(invitation),
                crate::social::now_ms(),
                &mut crate::social::OsEntropy,
            ));
        }
        host.carry_out(effects);
    }
}

/// Who a line of `kind` `table` comes from: the first other chair.
fn seated(machine: &Social, kind: &str) -> Option<Person> {
    let table = machine
        .table()
        .filter(|_| matches!(kind, "table" | "team"))?;
    let seat = table.people(&machine.me().tag).next()?;
    Some(Person {
        tag: seat.tag()?.to_owned(),
        handle: seat.handle.clone(),
        guest: seat.guest,
    })
}

fn seed_the_machine(machine: &mut Social, seed: &Seed) -> usize {
    if seed.chat_album {
        return chat::album(machine);
    }
    let mut frames = Vec::with_capacity(seed.lines + 1);
    let me = if seed.me.is_empty() {
        "Seeded"
    } else {
        &seed.me
    };
    if seed.friends_watch
        || seed.friends > 0
        || seed.chat_preview
        || !seed.arrivals.is_empty()
        || !seed.said.is_empty()
    {
        // A guest has no search over its friends, and offline everyone is one.
        frames.push(Down::Welcome {
            tag: machine.me().tag.clone(),
            handle: format!("{me}#0001"),
            device: machine.device_id().to_owned(),
            guest: false,
        });
        frames.push(Down::Snapshot(Snapshot {
            incoming: seed
                .requests
                .then(|| seed.contact(50).person)
                .into_iter()
                .collect(),
            outgoing: seed
                .requests
                .then(|| seed.contact(51).person)
                .into_iter()
                .collect(),
            friends: if seed.friends_watch {
                watch_friends()
            } else if seed.chat_preview {
                chat::friends()
            } else if seed.friends == 0 && !seed.arrivals.is_empty() {
                vec![seed.contact(0)]
            } else {
                (0..seed.friends)
                    .map(|i| {
                        let mut person = seed.contact(i);
                        if i == 0 && seed.friend_away {
                            person.presence.status = Shown::Offline;
                        }
                        person
                    })
                    .collect()
            },
            groups: if seed.arrivals.is_empty() {
                Vec::new()
            } else {
                vec![baylee_protocol::social::GroupInfo {
                    id: GROUP_ID.to_owned(),
                    name: "Night owls".to_owned(),
                    members: [seed.contact(0).person, me_person(machine)]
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
            settings: seed.sharing.map_or_default(|sharing| {
                baylee_protocol::social::SocialSettings {
                    share_table: sharing.share_table,
                    friend_watch: sharing.friend_watch,
                    ..Default::default()
                }
            }),
            ..Snapshot::default()
        }));
    }
    frames.extend((0..seed.lines).map(line));
    frames.extend(said(&seed.said, me));
    if seed.chat_preview {
        frames.extend(chat::lines());
        if let (Some(kind), Some(state)) = (&seed.chat_links, &seed.link_state)
            && let Some(message) = chat::attachment(kind, state)
        {
            frames.push(message);
        }
    }
    let taken = frames.len();
    for frame in frames {
        let _ = machine.on_frame(frame, SEEDED_AT_MS, &mut crate::social::OsEntropy);
    }
    taken
}

impl Seed {
    fn contact(&self, n: usize) -> Friend {
        let mut f = friend(n);
        if self.contacts_preview {
            let name = match n {
                0 => "Juniper",
                1 => "Laurel",
                2 => "Mistral",
                3 => "Akeleiwind",
                4 => "Нина",
                5 => "夜明け",
                50 => "Linnea",
                51 => "Iris",
                _ => "Salbei",
            };
            f.person.handle = format!("{name}#{}", f.person.tag);
            let place = match n {
                1 => Some(Place::Playing {
                    name: "Commander".into(),
                    game: Some("seeded-game".into()),
                    seats: 4,
                    running_secs: 600,
                }),
                2 => Some(Place::Room {
                    game: Some("seeded-room".into()),
                    name: "Silvesterrunde".into(),
                    seats: 4,
                    taken: 2,
                    locked: false,
                }),
                5 => Some(Place::Watching {
                    game: None,
                    name: "Modern".into(),
                }),
                _ => None,
            };
            if place.is_some() {
                f.presence.status = Shown::Online;
                f.presence.place = place;
            }
        }
        f
    }
}

fn watch_friends() -> Vec<Friend> {
    use baylee_protocol::social::Place;
    ["Juniper", "Laurel", "Mistral", "Salbei", "Iris", "Cedar"]
        .into_iter()
        .enumerate()
        .map(|(i, name)| {
            let mut f = friend(i);
            f.person.tag = format!("fa{:02}", i + 1);
            f.person.handle = format!("{name}#{}", f.person.tag);
            f.presence.status = if i == 5 {
                Shown::Offline
            } else {
                Shown::Online
            };
            f.presence.place = match i {
                2 => Some(Place::Room {
                    game: Some("waiting".into()),
                    name: "Orchard".into(),
                    seats: 4,
                    taken: 2,
                    locked: false,
                }),
                5 => None,
                _ => Some(Place::Playing {
                    game: (i < 2).then(|| format!("watch-{i}")),
                    name: [
                        baylee_protocol::social::ranked_table("standard").unwrap(),
                        "Mana AI",
                        "",
                        "Garden",
                        "",
                        "",
                    ][i]
                        .into(),
                    seats: if i == 4 { 0 } else { 2 },
                    running_secs: 0,
                }),
            };
            f
        })
        .collect()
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

    #[test]
    fn friend_watch_seed_offers_a_ranked_duel_two_public_games_and_a_waiting_room() {
        use crate::social::friend_table::{Action, Visit};
        let mut state = LobbyState::new();
        let _ = state.lobby.play_offline();
        state
            .lobby
            .apply(baylee_client_core::lobby::LobbyEvent::Games(
                baylee_client_core::lobby::GameListing::default(),
            ));
        let mut host = SocialHost::default();
        let said = answer(
            r#"{"friends_watch":true,"sharing":{"share_table":true,"friend_watch":false}}"#,
            Some(&mut host),
            Some(&mut state),
            None,
            None,
        );
        assert!(said.starts_with(r#"{"ok":true"#), "{said}");
        let machine = host.machine().unwrap();
        assert!(machine.contacts().settings.share_table);
        assert!(!machine.contacts().settings.friend_watch);
        assert!(matches!(
            &machine.contacts().friend("fa01").unwrap().presence.place,
            Some(Place::Playing { name, .. })
                if baylee_protocol::social::ranked_format(name) == Some("standard")
        ));
        for (tag, expected) in [
            ("fa01", Some(Action::Watch)),
            ("fa02", Some(Action::Watch)),
            ("fa03", Some(Action::Join)),
            ("fa04", Some(Action::WatchElsewhere)),
            ("fa05", None),
            ("fa06", None),
        ] {
            assert!(machine.contacts().friend(tag).is_some());
            assert_eq!(
                Visit::offered(machine, tag, Some(&state), false).map(|v| v.action()),
                expected,
                "{tag}"
            );
            assert!(Visit::offered(machine, tag, Some(&state), true).is_none());
        }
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
