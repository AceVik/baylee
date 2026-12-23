//! A league AI as a ranked pilot (`docs/llm-seat.md` §"The AIs of the upper
//! leagues"): Central names its model, how hard it thinks, the ways to it
//! and the models that may finish a match; the machine file (`--league`)
//! names the programs that are signed in here. Every match goes down
//! [`ways`]: the own model under its subscription, then by its key, then the
//! substitutes the same way, and last the house. A way that gives out in the
//! middle of a match is left where it stands, and the next one takes the
//! seat over on the same link, with the notes of the models before it.
//!
//! The AI offers only while its own model has a way. Under a subscription it
//! needs a place under the sign-in as well ([`Purse::lease`]), which the AIs
//! of the machine take in turns.

use super::ranked_llm::{Started, env, free_check, join_line, start, unbudgeted, unlimited};
use super::{Fallen, Join, Reachable, reach, standing_by};
use anyhow::{Context as _, anyhow, bail};
use baylee_account::ranked::ai::league::{
    Limits, Path as By, PathReport, PathState, Provider, Seat as LeagueSeat,
};
use baylee_account::ranked::ai::{AiKind, Settings};
use baylee_ai::AIProfile;
use baylee_client_core::llmseat::keys::{self as llmseat_keys, KeyStore};
use baylee_client_core::llmseat::ledger::{Book, Moment};
use baylee_client_core::llmseat::models::{self, Endpoint};
use baylee_client_core::llmseat::{
    AnswerMode, Caps, GivenPrice, Profile, Provider as Api, SeatSettings, store,
};
use baylee_client_core::say;
use baylee_protocol::v1::SeatMind;
use baylee_seat::bridge::{self, Limit, Standby, Swap};
use baylee_seat::llm::deckchat::DeckChat;
use baylee_seat::llm::prompt;
use baylee_seat::ranked::chain::house_at_the_end;
use baylee_seat::ranked::league::minds::{First, Leaving};
use baylee_seat::ranked::league::ways::stretches;
use baylee_seat::ranked::league::{Lease, Notes, Purse, Telling, Way, fault, ways};
use baylee_seat::ranked::mcp::{Cause, ENDED, Event, Last, McpPilot};
use baylee_seat::ranked::{Asking, Courier, Flight, Pilot, Piloted, Question, Seat};
use baylee_seat::seat::{BridgeConfig, Labelled};
use baylee_seat::{Disclosure, Mind, SeatCore, declare, keys, spend};
use serde::Deserialize;
use serde_json::json;
use std::collections::{BTreeMap, BTreeSet};
use std::ffi::OsString;
use std::path::PathBuf;
use std::process::Stdio;
use std::sync::{Arc, Mutex, PoisonError};
use std::time::{Duration, Instant};
use tokio::io::{AsyncReadExt as _, AsyncWriteExt as _};

#[cfg(test)]
mod tests;

/// How long an AI that offers keeps its place under a sign-in before the
/// others get a turn, and for how long it then takes none.
const TURN: Duration = Duration::from_mins(10);
const REST: Duration = Duration::from_mins(1);
/// How long a way that was found to work counts as working before it is asked
/// again, by its key and under its subscription.
const KEY_STANDS: i64 = 30 * 60;
const PLAN_STANDS: i64 = 10 * 60;
/// How long the key store's word on a key is kept.
const KEY_KNOWN: Duration = Duration::from_mins(1);
/// How long a question outside a match may take.
const ASK: Duration = Duration::from_mins(10);
/// The most of an answer that is read.
const ANSWER: u64 = 256 * 1024;

fn now() -> i64 {
    spend::now().unix
}

/// What this machine has for league AIs (`--league`): programs and places,
/// never a key or a sign-in, only where the program finds its own.
#[derive(Clone, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Machine {
    /// The directory all league AIs of the machine share ([`Purse`]).
    shared: PathBuf,
    /// The Ranked MCP seat worker.
    worker: PathBuf,
    /// The controller that starts the signed-in programs
    /// (`baylee-mcp-codex`).
    controller: PathBuf,
    /// The `PATH` those programs get.
    path: String,
    /// `tmux`, for a session a person can watch; none runs without one.
    #[serde(default)]
    tmux: Option<PathBuf>,
    /// The programs with a subscription.
    #[serde(default)]
    subscriptions: BTreeMap<Provider, SignedIn>,
    /// What a model costs that this build knows no price for, in US dollars
    /// per million tokens: without one its use is counted in tokens, and a
    /// limit in money cannot hold it.
    #[serde(default)]
    prices: BTreeMap<String, GivenPrice>,
}

/// A program that is signed in to a subscription.
#[derive(Clone, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct SignedIn {
    program: PathBuf,
    home: PathBuf,
    /// Claude Code's long-lived sign-in, in a file only the service reads.
    #[serde(default)]
    token: Option<PathBuf>,
}

impl Machine {
    /// Reads the file.
    pub fn load(path: &std::path::Path) -> anyhow::Result<Self> {
        let text = std::fs::read_to_string(path)
            .with_context(|| format!("the league file {} cannot be read", path.display()))?;
        let machine: Self = serde_json::from_str(&text)
            .with_context(|| format!("the league file {} is not valid", path.display()))?;
        let named = [&machine.shared, &machine.worker, &machine.controller];
        if named.iter().any(|path| !path.is_absolute()) {
            bail!("the paths of the league file are absolute");
        }
        Ok(machine)
    }
}

/// How a provider's own address is spoken to. The address and the key's name
/// are this build's: a setup cannot send a key anywhere else.
struct Address {
    api: Api,
    base: &'static str,
    key_env: &'static str,
    answer: Option<AnswerMode>,
}

const fn address(provider: Provider) -> Address {
    match provider {
        Provider::Anthropic => Address {
            api: Api::Anthropic,
            base: "https://api.anthropic.com",
            key_env: "ANTHROPIC_API_KEY",
            answer: None,
        },
        Provider::Openai => Address {
            api: Api::OpenAi,
            base: "https://api.openai.com/v1",
            key_env: "OPENAI_API_KEY",
            answer: Some(AnswerMode::JsonSchema),
        },
        Provider::Google => Address {
            api: Api::OpenAi,
            base: "https://generativelanguage.googleapis.com/v1beta/openai",
            key_env: "GEMINI_API_KEY",
            answer: None,
        },
        Provider::Deepseek => Address {
            api: Api::OpenAi,
            base: "https://api.deepseek.com/v1",
            key_env: "DEEPSEEK_API_KEY",
            answer: Some(AnswerMode::Json),
        },
    }
}

/// Where the pilot's settings come from.
pub struct Setup {
    pub machine: Machine,
    /// The account's own directory.
    pub state: PathBuf,
    pub transcripts: Option<PathBuf>,
    /// The house that finishes a match no model can.
    pub house_level: String,
}

/// A place under a sign-in, held while the AI offers.
struct Place {
    provider: Provider,
    lease: Lease,
    since: Instant,
}

/// What asks a way whether it works.
type Prober = Arc<dyn Fn(Probe) -> Asking + Send + Sync>;

/// A way to be asked.
enum Probe {
    /// A key: the model's entry, no call that costs.
    Key(Box<Join>, Arc<dyn KeyStore>),
    /// A subscription: the controller reads the plan's quota.
    Plan { controller: PathBuf, config: PathBuf },
}

/// The pilot.
pub struct LeaguePilot {
    machine: Machine,
    purse: Purse,
    state: PathBuf,
    transcripts: Option<PathBuf>,
    house_level: String,
    house: AIProfile,
    keys: Arc<dyn KeyStore>,
    seat: Mutex<Option<LeagueSeat>>,
    place: Mutex<Option<Place>>,
    /// Until when the AI takes no place, so that others get one.
    rests: Mutex<Option<Instant>>,
    playing: Arc<Mutex<u32>>,
    /// The ways being asked whether they work.
    probing: Arc<Mutex<BTreeSet<(Provider, By)>>>,
    prober: Prober,
    has_key: Mutex<BTreeMap<Provider, (bool, Instant)>>,
}

fn lock<T>(held: &Mutex<T>) -> std::sync::MutexGuard<'_, T> {
    held.lock().unwrap_or_else(PoisonError::into_inner)
}

/// Counts a match under way until it is dropped.
struct Counted(Arc<Mutex<u32>>);

impl Counted {
    fn new(playing: &Arc<Mutex<u32>>) -> Self {
        *lock(playing) += 1;
        Self(Arc::clone(playing))
    }
}

impl Drop for Counted {
    fn drop(&mut self) {
        *lock(&self.0) -= 1;
    }
}

/// A path by key, as the bridge reaches it.
struct ByKey {
    label: String,
    provider: Provider,
    join: Join,
    unbudgeted: bool,
}

impl LeaguePilot {
    /// The pilot of the account whose directory is `setup.state`.
    pub fn new(setup: Setup, keys: Arc<dyn KeyStore>) -> anyhow::Result<Self> {
        let house = baylee_seat::house::level(&setup.house_level).map_err(|why| anyhow!(why))?;
        let purse = Purse::open(&setup.machine.shared)
            .context("the league AIs' shared directory cannot be used")?;
        std::fs::create_dir_all(setup.state.join("league"))?;
        Ok(Self {
            purse,
            machine: setup.machine,
            state: setup.state,
            transcripts: setup.transcripts,
            house_level: setup.house_level,
            house,
            keys,
            seat: Mutex::default(),
            place: Mutex::default(),
            rests: Mutex::default(),
            playing: Arc::default(),
            probing: Arc::default(),
            prober: Arc::new(probe),
            has_key: Mutex::default(),
        })
    }

    fn seat(&self) -> Option<LeagueSeat> {
        lock(&self.seat).clone()
    }

    fn limits(seat: &LeagueSeat, provider: Provider) -> Limits {
        seat.limits
            .iter()
            .find(|limits| limits.provider == provider)
            .copied()
            .unwrap_or(Limits {
                provider,
                subscription_daily: None,
                subscription_at_once: 1,
                month_cents: None,
                day_cents: None,
            })
    }

    /// Who this AI is in a book that every AI of the machine writes: a few
    /// letters of its directory's name and nothing a person reads.
    fn who(&self) -> String {
        use sha2::{Digest as _, Sha256};
        Sha256::digest(self.state.as_os_str().as_encoded_bytes())[..3]
            .iter()
            .map(|byte| format!("{byte:02x}"))
            .collect()
    }

    /// Whether the key store has the provider's key.
    fn has_key(&self, provider: Provider) -> bool {
        let mut known = lock(&self.has_key);
        if let Some((has, at)) = known.get(&provider)
            && at.elapsed() < KEY_KNOWN
        {
            return *has;
        }
        let at = address(provider);
        let base = llmseat_keys::address(at.api, Some(at.base), None);
        let has = env(at.key_env).is_some_and(|key| !key.trim().is_empty())
            || keys::stored_key(&*self.keys, at.key_env, &base, &env).is_some();
        known.insert(provider, (has, Instant::now()));
        has
    }

    /// What the provider's key cost this month over every AI here, and this
    /// AI today, in cents.
    fn spent(&self, provider: Provider, at: Moment) -> (u32, u32) {
        let Ok(ledger) = Book::beside(&self.settings_file(provider))
            .at(self.purse.book(provider))
            .read()
        else {
            return (0, 0);
        };
        let who = format!("{}-", self.who());
        let today: f64 = ledger
            .games
            .iter()
            .filter(|game| {
                game.day == at.day()
                    && game.profile.as_deref().is_some_and(|p| p.starts_with(&who))
            })
            .map(baylee_client_core::llmseat::ledger::Entry::counted_usd)
            .sum();
        (cents(ledger.in_month(&at.month()).usd), cents(today))
    }

    /// How the way stands now, and until when where it does not work.
    fn stands(&self, seat: &LeagueSeat, provider: Provider, by: By) -> (PathState, Option<i64>) {
        let now = now();
        let limits = Self::limits(seat, provider);
        let midnight = Some((now.div_euclid(86_400) + 1) * 86_400);
        match by {
            By::Subscription => {
                let signed = self.machine.subscriptions.get(&provider);
                if !signed.is_some_and(|signed| {
                    signed.program.is_file()
                        && signed.home.is_dir()
                        && signed.token.as_ref().is_none_or(|token| token.is_file())
                }) {
                    return (PathState::Missing, None);
                }
                if let Some(until) = self.purse.nearly_used(provider, now) {
                    return (PathState::QuotaUsed, Some(until));
                }
                if limits
                    .subscription_daily
                    .is_some_and(|most| self.purse.games_today(provider, now) >= u32::from(most))
                {
                    return (PathState::SpendLimit, midnight);
                }
            }
            By::Key => {
                if !self.has_key(provider) {
                    return (PathState::Missing, None);
                }
                if limits.month_cents.is_some() || limits.day_cents.is_some() {
                    let (month, today) = self.spent(provider, spend::now());
                    if limits.month_cents.is_some_and(|most| month >= most)
                        || limits.day_cents.is_some_and(|most| today >= most)
                    {
                        return (PathState::SpendLimit, midnight);
                    }
                }
            }
        }
        self.purse
            .held(provider, by, now)
            .map_or((PathState::Working, None), |stand| (stand.state, stand.until))
    }

    /// Whether the way was found to work a short while ago.
    fn fresh(&self, provider: Provider, by: By) -> bool {
        let now = now();
        match by {
            By::Key => self.purse.last(provider, by).is_some_and(|stand| {
                stand.state == PathState::Working && now - stand.at < KEY_STANDS
            }),
            // Claude Code says how its plan stands only while it plays.
            By::Subscription if provider == Provider::Anthropic => true,
            By::Subscription => self
                .purse
                .quota(provider)
                .is_some_and(|quota| now - quota.at < PLAN_STANDS),
        }
    }

    /// Asks the way in the background whether it works, unless that is under
    /// way; what it says is every AI's here.
    fn probe(&self, way: &Way) {
        let (provider, by) = (way.mind.provider, way.path);
        let Ok(runtime) = tokio::runtime::Handle::try_current() else {
            return;
        };
        if !lock(&self.probing).insert((provider, by)) {
            return;
        }
        let asked = match by {
            By::Key => self
                .by_key(way)
                .map(|path| Probe::Key(Box::new(path.join), Arc::clone(&self.keys))),
            By::Subscription => self.controller_config(way).map(|config| Probe::Plan {
                controller: self.machine.controller.clone(),
                config,
            }),
        }
        .map(|probe| (self.prober)(probe));
        let (purse, probing) = (self.purse.clone(), Arc::clone(&self.probing));
        runtime.spawn(async move {
            let found = match asked {
                Ok(asked) => asked.await,
                Err(e) => Err(e),
            };
            let state = match &found {
                Ok(_) => PathState::Working,
                Err(e) => {
                    tracing::info!(provider = provider.as_str(), path = by.as_str(), error = %format!("{e:#}"), "a way to a model does not work");
                    refusal(&format!("{e:#}"))
                }
            };
            purse.found(provider, by, state, None, now());
            lock(&probing).remove(&(provider, by));
        });
    }

    /// A place under the provider's sign-in for an AI that offers.
    fn take_place(&self, provider: Provider, places: u8) -> Result<(), String> {
        let busy = || "the sign-in is taken by another AI".to_owned();
        let mut place = lock(&self.place);
        if let Some(held) = &*place {
            if held.provider == provider && held.since.elapsed() < TURN {
                return Ok(());
            }
            *place = None;
            *lock(&self.rests) = Some(Instant::now() + REST);
            return Err("the sign-in is another AI's for a moment".to_owned());
        }
        if lock(&self.rests).is_some_and(|until| Instant::now() < until) {
            return Err(busy());
        }
        let lease = self.purse.lease(provider, places).ok_or_else(busy)?;
        *place = Some(Place {
            provider,
            lease,
            since: Instant::now(),
        });
        Ok(())
    }

    /// The place the AI offers with, or another free one.
    fn leased(&self, seat: &LeagueSeat, provider: Provider) -> Option<Lease> {
        let mut place = lock(&self.place);
        if let Some(held) = place.take_if(|held| held.provider == provider) {
            return Some(held.lease);
        }
        drop(place);
        self.purse
            .lease(provider, Self::limits(seat, provider).subscription_at_once)
    }

    fn settings_file(&self, provider: Provider) -> PathBuf {
        self.state
            .join("league")
            .join(format!("{}.json", provider.as_str()))
    }

    /// Writes the settings `way` plays under and the command line for them.
    fn by_key(&self, way: &Way) -> anyhow::Result<ByKey> {
        let (provider, model) = (way.mind.provider, &way.mind.model);
        let at = address(provider);
        let effort = way.mind.effort.as_str();
        let known = models::resolve(Endpoint::new(at.api, Some(at.base)), model, &[]);
        let own = Profile {
            provider: at.api,
            model: model.clone(),
            // A model whose efforts this build does not know plays at its own.
            effort: known.efforts.contains(&effort).then(|| effort.to_owned()),
            answer: at.answer,
            session_api: None,
            max_tokens: None,
            price: self.machine.prices.get(model).copied(),
            game_usd: None,
            game_tokens: None,
            game_calls: None,
            think_secs: None,
            key_env: Some(at.key_env.to_owned()),
            base_url: Some(at.base.to_owned()),
            lookup: None,
            fallback: Vec::new(),
        };
        let name = profile_name(&self.who(), model);
        let month = self
            .seat()
            .and_then(|seat| Self::limits(&seat, provider).month_cents)
            .map(|cents| f64::from(cents) / 100.0);
        let settings = SeatSettings {
            default: None,
            caps: Caps {
                month_usd: month,
                ..Caps::default()
            },
            profiles: std::iter::once((name.clone(), own.clone())).collect(),
            dropped: Vec::new(),
            dropped_default: None,
        };
        // One file a model: two of one provider may stand by in one match.
        let file = self
            .state
            .join("league")
            .join(format!("{}-{name}.json", provider.as_str()));
        store::save(&file, &settings).map_err(anyhow::Error::msg)?;
        let mut line: Vec<OsString> = vec![
            "ranked".into(),
            "ranked".into(),
            "--profile".into(),
            name.into(),
            "--config".into(),
            file.into(),
            "--ledger".into(),
            self.purse.book(provider).into(),
        ];
        if let Some(transcripts) = &self.transcripts {
            line.push("--transcripts".into());
            line.push(transcripts.clone().into());
        }
        Ok(ByKey {
            label: way.label(),
            provider,
            join: unlimited(join_line(&line)?, &own),
            unbudgeted: unbudgeted(&own),
        })
    }

    /// Writes the controller's configuration for `way`.
    fn controller_config(&self, way: &Way) -> anyhow::Result<PathBuf> {
        let provider = way.mind.provider;
        let signed = self
            .machine
            .subscriptions
            .get(&provider)
            .context("this machine is signed in to no such subscription")?;
        let mut config = json!({
            "model": way.mind.model,
            "effort": way.mind.effort.as_str(),
            "state_dir": self.state.join("mcp"),
            "path": self.machine.path,
            "tmux": self.machine.tmux,
            "keep_sessions": 5,
            "max_runs": 6,
            "max_minutes": 180,
            "instructions": null,
            "quota_file": self.purse.quota_file(provider),
        });
        let (program, home) = match provider {
            Provider::Openai => ("codex", "codex_home"),
            Provider::Anthropic => ("claude", "claude_home"),
            Provider::Google | Provider::Deepseek => {
                bail!("{} has no subscription a program may use", provider.as_str())
            }
        };
        config[program] = json!(signed.program);
        config[home] = json!(signed.home);
        if let Some(token) = &signed.token {
            config["claude_token"] = json!(token);
        }
        let file = self.state.join("league").join(format!(
            "controller-{}.json",
            profile_name(&self.who(), &way.mind.model)
        ));
        std::fs::write(&file, serde_json::to_vec(&config)?)?;
        Ok(file)
    }

    fn mcp(&self, way: &Way) -> anyhow::Result<McpPilot> {
        let config = self.controller_config(way)?;
        let tool = if way.mind.provider == Provider::Anthropic {
            "claude"
        } else {
            "codex"
        };
        McpPilot::new(
            self.machine.worker.clone(),
            self.machine.controller.clone(),
            vec![
                "play".to_owned(),
                "--config".to_owned(),
                config.to_string_lossy().into_owned(),
            ],
            way.mind.model.clone(),
        )?
        .declaring(tool, &way.mind.model, Some(way.mind.effort.as_str()))
    }

    /// The first own way that works, which the AI would play a match with.
    fn own_way(&self, seat: &LeagueSeat) -> Option<Way> {
        ways(seat).into_iter().filter(|way| way.own).find(|way| {
            self.stands(seat, way.mind.provider, way.path).0 == PathState::Working
        })
    }

    /// One match down its ways.
    async fn down(&self, seat: &mut Seat<'_>, league: &LeagueSeat) -> anyhow::Result<Piloted> {
        let notes = Notes::default();
        let mut why: Vec<String> = Vec::new();
        let all: Vec<Way> = ways(league)
            .into_iter()
            .filter(|way| {
                let (state, _) = self.stands(league, way.mind.provider, way.path);
                if state != PathState::Working {
                    why.push(format!("{}: {}", way.label(), state.as_str()));
                }
                state == PathState::Working
            })
            .collect();
        let parts = stretches(&all);
        for (at, part) in parts.iter().enumerate() {
            let gone = match part {
                [way] if way.path == By::Subscription => {
                    self.over_subscription(seat, league, way, &notes).await
                }
                by_key => {
                    let last = at + 1 == parts.len();
                    self.over_keys(seat, by_key, last, &notes).await?
                }
            };
            match gone {
                Ok(played) => return Ok(Piloted::Played(Box::new(played))),
                Err(ended) if ended == ENDED => {
                    why.push(ended);
                    break;
                }
                Err(gone) => {
                    tracing::warn!(why = %gone, "a way through the match has ended");
                    seat.transcript
                        .write_value(&json!({ "way_ended": { "why": gone } }));
                    why.push(gone);
                }
            }
        }
        Ok(Piloted::HandOver(if why.is_empty() {
            "Central names no way to a model".to_owned()
        } else {
            why.join("; ")
        }))
    }

    /// The match, or the rest of it, under the subscription of `way`.
    async fn over_subscription(
        &self,
        seat: &mut Seat<'_>,
        league: &LeagueSeat,
        way: &Way,
        notes: &Notes,
    ) -> Result<bridge::Played, String> {
        let provider = way.mind.provider;
        let label = way.label();
        // It may have been used up by the way before.
        let (state, _) = self.stands(league, provider, way.path);
        if state != PathState::Working {
            return Err(format!("{label}: {}", state.as_str()));
        }
        let _lease = self
            .leased(league, provider)
            .ok_or_else(|| format!("{label}: every place under the sign-in is taken"))?;
        let pilot = self.mcp(way).map_err(|e| format!("{label}: {e:#}"))?;
        self.purse.count_game(provider, now());
        let mut extra = String::new();
        if let Some(guidance) = &seat.guidance {
            extra.push_str(&prompt::guided(guidance));
        }
        if let Some(before) = notes.told() {
            extra.push_str(&prompt::handed_over(&before));
        }
        let (courier, own, model) = (seat.courier.clone(), way.own, way.mind.model.clone());
        let mut ear = |event: Event| match (event, &courier) {
            (Event::Playing { turn }, Some(courier)) if !own => {
                courier.substituted(turn, &model, By::Subscription);
            }
            (Event::Fault { claim }, Some(courier)) => {
                courier.fault(fault::of_claim(courier.match_id(), &claim, &model));
            }
            (Event::Note { turn, text }, _) => notes.keep(turn, &text),
            _ => {}
        };
        seat.transcript
            .write_value(&json!({ "way": { "label": label, "own": own } }));
        match pilot
            .attempt(seat.link, (!extra.is_empty()).then_some(extra), &mut ear)
            .await
        {
            Ok(played) => {
                self.purse
                    .found(provider, way.path, PathState::Working, None, now());
                Ok(played)
            }
            Err(gave) if gave.why == ENDED => Err(gave.why),
            Err(gave) => {
                self.purse
                    .found(provider, way.path, stopped(gave.cause), gave.until, now());
                Err(format!("{label}: {}", gave.why))
            }
        }
    }

    /// The match, or the rest of it, by the keys of `part`, one after the
    /// other in one game of the bridge. `last` puts the house at the end;
    /// else the seat is left when they are all gone.
    async fn over_keys(
        &self,
        seat: &mut Seat<'_>,
        part: &[Way],
        last: bool,
        notes: &Notes,
    ) -> anyhow::Result<Result<bridge::Played, String>> {
        let mut why = Vec::new();
        let mut rest = part.iter();
        let (first, path, started) = loop {
            let Some(way) = rest.next() else {
                return Ok(Err(why.join("; ")));
            };
            let started = self.by_key(way).map_err(|e| format!("{e:#}")).and_then(|path| {
                start(
                    &path.label,
                    &path.join,
                    path.unbudgeted,
                    &*self.keys,
                    seat.guidance.as_ref(),
                    notes.told(),
                )
                .map(|started| (path, started))
            });
            match started {
                Ok((path, started)) => break (way, path, started),
                Err(e) => {
                    self.purse
                        .found(way.mind.provider, By::Key, refusal(&e), None, now());
                    why.push(format!("{}: {e}", way.label()));
                }
            }
        };
        let Started {
            mind,
            booked,
            declared,
            think,
            ..
        } = started;
        seat.transcript
            .write_value(&json!({ "way": { "label": path.label, "own": first.own } }));
        let fallen: Fallen = Arc::default();
        let mut hand = Hand {
            purse: self.purse.clone(),
            notes: notes.clone(),
            first: path.label.clone(),
            providers: BTreeMap::from([(path.label.clone(), path.provider)]),
        };
        let mut chain = Vec::new();
        for way in rest {
            let reached = self
                .by_key(way)
                .and_then(|path| Ok((reach(&path.join, None, &[], &env, &*self.keys)?, path)));
            match reached {
                Ok((Some(mut reached), path)) => {
                    reached.plan.settings.guidance.clone_from(&seat.guidance);
                    hand.providers.insert(path.label.clone(), path.provider);
                    let before = notes.clone();
                    chain.push((
                        standing_by(&path.label, reached, &fallen, path.unbudgeted, move || {
                            before.told()
                        }),
                        substituted(seat.courier.as_ref(), way),
                    ));
                }
                Ok((None, _)) => {}
                Err(e) => say!("{} does not stand by: {e:#}", way.label()),
            }
        }
        let left = Arc::new(tokio::sync::Notify::new());
        chain.push(if last {
            let level = self.house_level.clone();
            let courier = seat.courier.clone();
            (
                house_at_the_end(level.clone(), self.house),
                courier.map(|courier| -> First {
                    Box::new(move |_| courier.house_took(&format!("house:{level}")))
                }),
            )
        } else {
            (leaving(&left, mind.disclosure()), None)
        });
        let chain: Vec<Standby> = chain
            .into_iter()
            .map(|(standby, first)| hand.over(standby, first))
            .collect();
        let core = SeatCore::new(
            BridgeConfig {
                think,
                house: self.house,
                labelled: Labelled::Account,
                ..BridgeConfig::default()
            },
            seat.deck.bridge.list.clone(),
            mind.disclosure(),
        )
        .with_mind(declared);
        let mind = Telling::new(
            mind,
            notes.clone(),
            substituted(seat.courier.as_ref(), first),
        );
        let played = tokio::select! {
            biased;
            () = left.notified() => None,
            played = bridge::play_swapping(
                seat.link,
                core,
                mind,
                seat.transcript,
                seat.play,
                None,
                chain,
            ) => Some(played),
        };
        if let Some(mut booked) = booked
            && let Err(why) = booked.settle(spend::now())
        {
            say!("the match's reservation stays counted in full: {why}");
        }
        drop(fallen);
        let Some(played) = played else {
            return Ok(Err("every model by key in this stretch has given out".to_owned()));
        };
        let played = played?;
        if played.fallbacks.is_empty() {
            self.purse
                .found(path.provider, By::Key, PathState::Working, None, now());
        } else {
            seat.transcript
                .write_value(&json!({ "fell_back": played.fallbacks }));
        }
        Ok(Ok(played))
    }
}

/// What every standby of a match's stretch shares.
struct Hand {
    purse: Purse,
    notes: Notes,
    first: String,
    providers: BTreeMap<String, Provider>,
}

impl Hand {
    /// `standby`, which on taking over writes down how the way before it
    /// stands, and whose mind keeps its notes and tells of its `first`
    /// question.
    fn over(&self, standby: Standby, first: Option<First>) -> Standby {
        let (purse, notes, before, providers) = (
            self.purse.clone(),
            self.notes.clone(),
            self.first.clone(),
            self.providers.clone(),
        );
        let arm = standby.arm;
        Standby {
            label: standby.label,
            arm: Box::new(move |limit: &Limit| {
                let who = limit.by.as_ref().unwrap_or(&before);
                if let Some(provider) = providers.get(who) {
                    let state = if limit.failed {
                        refusal(&limit.why)
                    } else {
                        PathState::QuotaUsed
                    };
                    let until = limit
                        .lifts_in
                        .and_then(|lifts| i64::try_from(lifts.as_secs()).ok())
                        .map(|lifts| now() + lifts);
                    purse.found(*provider, By::Key, state, until, now());
                }
                let mut swap = arm(limit)?;
                swap.mind = Telling::new(swap.mind, notes, first);
                Ok(swap)
            }),
        }
    }
}

/// Central is told once the substitute `way` gets its first question.
fn substituted(courier: Option<&Courier>, way: &Way) -> Option<First> {
    if way.own {
        return None;
    }
    let (courier, model, by) = (courier?.clone(), way.mind.model.clone(), way.path);
    Some(Box::new(move |turn| courier.substituted(turn, &model, by)))
}

/// The end of a stretch of keys that a subscription follows: it answers
/// nothing and says that the seat is to be handed on.
fn leaving(left: &Arc<tokio::sync::Notify>, disclosure: Disclosure) -> Standby {
    let left = Arc::clone(left);
    Standby {
        label: "the next way".to_owned(),
        arm: Box::new(move |_: &Limit| {
            left.notify_one();
            Ok(Swap {
                mind: Arc::new(Leaving(disclosure)) as Arc<dyn Mind>,
                think: None,
                taken: None,
                declared: None,
            })
        }),
    }
}

/// How a way stands whose controller gave up for `cause`.
const fn stopped(cause: Option<Cause>) -> PathState {
    match cause {
        Some(Cause::Quota) => PathState::QuotaUsed,
        Some(Cause::SignIn) => PathState::SignInRefused,
        None => PathState::Other,
    }
}

/// How a way stands that failed with `why`.
fn refusal(why: &str) -> PathState {
    let why = why.to_lowercase();
    let any = |words: &[&str]| words.iter().any(|word| why.contains(word));
    if any(&["401", "403", "sign_in", "unauthorized", "invalid api key"]) {
        PathState::SignInRefused
    } else if any(&["this month", "today's cap", "month cap", "day cap"]) {
        PathState::SpendLimit
    } else {
        PathState::NotReachable
    }
}

#[allow(clippy::cast_possible_truncation, clippy::cast_sign_loss)]
fn cents(usd: f64) -> u32 {
    (usd * 100.0).ceil().clamp(0.0, 1e9) as u32
}

/// A settings profile's name for `model`: at most 32 letters, digits and
/// `-`, `who` first.
fn profile_name(who: &str, model: &str) -> String {
    let model: String = model
        .chars()
        .map(|c| if c.is_ascii_alphanumeric() { c } else { '-' })
        .collect();
    let mut name = format!("{who}-{model}");
    name.truncate(32);
    name
}

fn probe(probe: Probe) -> Asking {
    Box::pin(async move {
        match probe {
            Probe::Key(join, keys) => free_check(*join, keys)
                .await
                .map(|()| String::new())
                .map_err(anyhow::Error::msg),
            Probe::Plan { controller, config } => {
                run_controller(&controller, "quota", &config, None).await
            }
        }
    })
}

/// Runs the controller for something that is no match, in an environment of
/// its own, and answers with what it printed.
async fn run_controller(
    controller: &std::path::Path,
    what: &str,
    config: &std::path::Path,
    question: Option<&Question>,
) -> anyhow::Result<String> {
    let mut child = tokio::process::Command::new(controller)
        .arg(what)
        .arg("--config")
        .arg(config)
        .env_clear()
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::null())
        .kill_on_drop(true)
        .spawn()
        .context("the controller could not be started")?;
    let mut input = child.stdin.take().context("the controller has no input")?;
    if let Some(question) = question {
        let mut line = serde_json::to_vec(question)?;
        line.push(b'\n');
        input.write_all(&line).await?;
    }
    drop(input);
    let output = child.stdout.take().context("the controller has no output")?;
    let mut said = String::new();
    let ended = tokio::time::timeout(ASK, async {
        output.take(ANSWER).read_to_string(&mut said).await?;
        child.wait().await
    })
    .await
    .context("the controller gave no answer in time")??;
    if ended.success() {
        return Ok(said);
    }
    let last: Option<Last> = said.lines().find_map(|line| serde_json::from_str(line).ok());
    Err(match last.map(|last| last.stopped) {
        Some(Cause::Quota) => anyhow!("quota"),
        Some(Cause::SignIn) => anyhow!("sign_in"),
        None => anyhow!("the program gave no answer"),
    })
}

/// What an answer outside a match looks like: every question of
/// [`baylee_seat::ranked::league::words`] reads its part of it.
fn answer_schema() -> serde_json::Value {
    let names = json!({"type": "array", "items": {"type": "string"}});
    json!({
        "type": "object",
        "description": "Your answer. A list you were not asked for stays empty.",
        "properties": {
            "names": names, "out": names, "in": names, "note": {"type": "string"},
        },
        "required": ["names", "out", "in", "note"],
        "additionalProperties": false,
    })
}

/// `question` answered by the model `path` reaches, its cost in the book.
async fn ask_by_key(
    path: ByKey,
    keys: Arc<dyn KeyStore>,
    question: Question,
) -> anyhow::Result<String> {
    let Reachable {
        mut plan,
        credentials,
        book,
        caps,
    } = reach(&path.join, None, &[], &env, &*keys)?
        .context("the settings file names no such profile")?;
    let mut booked = book
        .map(|book| {
            spend::reserve_or_count(
                &book,
                &caps,
                &mut plan.settings,
                plan.profile.as_deref(),
                spend::now(),
                path.unbudgeted,
            )
        })
        .transpose()
        .map_err(anyhow::Error::msg)?;
    let chat = DeckChat::new(plan.settings, credentials, question.system, answer_schema());
    if let Some(booked) = &mut booked {
        booked.watch(chat.tally());
    }
    let said = chat
        .send("", &question.text, ASK)
        .await
        .map_err(|e| anyhow!("{e}"));
    if let Some(booked) = &mut booked
        && let Err(why) = booked.settle(spend::now())
    {
        say!("the question's reservation stays counted in full: {why}");
    }
    let said = said?;
    Ok(said.value.map_or(said.text, |value| value.to_string()))
}

impl Pilot for LeaguePilot {
    fn declared(&self) -> SeatMind {
        self.seat().map_or_else(
            || declare::house(&self.house_level),
            |seat| SeatMind {
                kind: baylee_protocol::v1::seat_mind::Kind::LlmApi.into(),
                provider: seat.mind.provider.as_str().to_owned(),
                model: seat.mind.model,
                effort: seat.mind.effort.as_str().to_owned(),
                level: String::new(),
            },
        )
    }

    fn kind(&self) -> AiKind {
        AiKind::Model
    }

    fn profile(&self) -> String {
        format!(
            "model:{}",
            self.seat()
                .map_or_else(|| "none".to_owned(), |seat| seat.mind.model)
        )
    }

    /// Whatever model Central names, as long as it names one.
    fn flies(&self, settings: &Settings) -> bool {
        settings.badge.kind == AiKind::Model && lock(&self.seat).is_some()
    }

    fn follow(&self, seat: Option<&LeagueSeat>) {
        let mut held = lock(&self.seat);
        if held.as_ref() != seat {
            *held = seat.filter(|seat| seat.valid()).cloned();
            if let Some(seat) = &*held {
                let ways: Vec<String> = ways(seat).iter().map(Way::label).collect();
                say!(
                    "the ways of this AI ({}, {}): {}",
                    seat.league.as_str(),
                    seat.mind.effort.as_str(),
                    ways.join(" → ")
                );
            }
        }
    }

    fn minds(&self) -> Vec<String> {
        Vec::new()
    }

    fn paths(&self) -> Vec<PathReport> {
        let Some(seat) = self.seat() else {
            return Vec::new();
        };
        let provider = seat.mind.provider;
        seat.mind
            .paths
            .iter()
            .map(|by| {
                let (state, until) = self.stands(&seat, provider, *by);
                PathReport {
                    path: *by,
                    state,
                    until,
                    games_today: (*by == By::Subscription)
                        .then(|| self.purse.games_today(provider, now())),
                    month_cents: (*by == By::Key).then(|| self.spent(provider, spend::now()).0),
                }
            })
            .collect()
    }

    /// Ready while the own model has a way that works: the first of them
    /// decides, so a sign-in that is only busy never sends a match to the
    /// key.
    fn ready(&self) -> Result<(), String> {
        let Some(seat) = self.seat() else {
            return Err("Central names no model for this account".to_owned());
        };
        if *lock(&self.playing) > 0 {
            return Ok(());
        }
        let mut why = Vec::new();
        for way in ways(&seat).iter().filter(|way| way.own) {
            let provider = way.mind.provider;
            let (state, _) = self.stands(&seat, provider, way.path);
            if state != PathState::Working {
                why.push(format!("{}: {}", way.label(), state.as_str()));
                continue;
            }
            if !self.fresh(provider, way.path) {
                self.probe(way);
                return Err(format!("{} is being asked whether it works", way.label()));
            }
            return match way.path {
                By::Key => Ok(()),
                By::Subscription => self.take_place(
                    provider,
                    Self::limits(&seat, provider).subscription_at_once,
                ),
            };
        }
        // Nothing to offer: the place is another's.
        *lock(&self.place) = None;
        Err(why.join("; "))
    }

    fn asks(&self) -> bool {
        let Some(seat) = self.seat() else {
            return false;
        };
        self.own_way(&seat).is_some_and(|way| {
            let provider = way.mind.provider;
            way.path == By::Key
                || lock(&self.place)
                    .as_ref()
                    .is_some_and(|place| place.provider == provider)
                || self
                    .purse
                    .lease(provider, Self::limits(&seat, provider).subscription_at_once)
                    .is_some()
        })
    }

    fn ask(&self, question: Question) -> Option<Asking> {
        let seat = self.seat()?;
        let way = self.own_way(&seat)?;
        let (provider, by) = (way.mind.provider, way.path);
        let purse = self.purse.clone();
        let asked: Asking = match by {
            By::Key => {
                let path = self.by_key(&way).ok()?;
                Box::pin(ask_by_key(path, Arc::clone(&self.keys), question))
            }
            By::Subscription => {
                let lease = self.leased(&seat, provider)?;
                let config = self.controller_config(&way).ok()?;
                let controller = self.machine.controller.clone();
                Box::pin(async move {
                    let _lease = lease;
                    run_controller(&controller, "ask", &config, Some(&question)).await
                })
            }
        };
        Some(Box::pin(async move {
            let said = asked.await;
            if let Err(e) = &said {
                let why = format!("{e:#}");
                let state = match why.as_str() {
                    "quota" => Some(PathState::QuotaUsed),
                    "sign_in" => Some(PathState::SignInRefused),
                    _ => None,
                };
                if let Some(state) = state {
                    purse.found(provider, by, state, None, now());
                }
            }
            said
        }))
    }

    fn fly<'a>(&'a self, mut seat: Seat<'a>) -> Flight<'a> {
        Box::pin(async move {
            let _counted = Counted::new(&self.playing);
            let Some(league) = self.seat() else {
                return Ok(Piloted::HandOver(
                    "Central names no model for this account".to_owned(),
                ));
            };
            self.down(&mut seat, &league).await
        })
    }
}
