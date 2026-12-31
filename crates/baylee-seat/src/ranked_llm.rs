//! A language model as a ranked pilot (`docs/llm-seat.md` §"The ranked
//! runner", §"A fallback profile"; the owner's decisions of 26.11.2026 in
//! `docs/history/2026-12-30-proposals/ai-players.md` §"Speed and
//! stand-ins inside the AI").
//!
//! A language-model AI account is one model at one effort, reached on a
//! chain of access paths: the settings file's profile (`--profile`) first,
//! then the profiles its `fallback` names, in order: the same model through
//! another API path. Every path must play the same
//! model at the same effort ([`same_model`]): a chain that would cross to
//! another model is refused before the runner offers anything, since the
//! account's name and rating are the model's.
//!
//! Before a game, the pilot is ready while some path is not held back: a
//! path that was rate limited stays out of new games until its limit lifts
//! (as the provider said, else [`LIMIT_HOLD`]), one that failed for
//! [`FAILED_HOLD`]; with every path held back, the account makes no offer.
//! A game starts on the first path not held back, and the rest stand by in
//! order; mid-game, the bridge hands the game down the chain at once on a
//! limit or a failure, each path declaring its model to the table before
//! its first answer. Past the last path the declared house plays the rest
//! of the game (a house fallback at the chain's end, declared as the house,
//! so the record says what played): a ranked seat never leaves its table
//! because its model is gone.
//!
//! The spend book counts every path's game as `join` does. Tonight's
//! owner's decision is no caps: the file's day and month caps are the
//! mechanism, absent by default, and a profile that names no per-game
//! budget plays without one ([`UNLIMITED_USD`], [`UNLIMITED_TOKENS`],
//! [`UNLIMITED_CALLS`]) instead of the bridge's defaults.

use super::{Fallen, Join, Reachable, fallback_join, reach, standing_by};
use anyhow::{Context as _, anyhow, bail};
use baylee_account::ranked::ai::AiKind;
use baylee_ai::AIProfile;
use baylee_client_core::llmseat::keys::KeyStore;
use baylee_client_core::llmseat::models::{self, Endpoint};
use baylee_client_core::say;
use baylee_protocol::v1::SeatMind;
use baylee_seat::bridge;
use baylee_seat::config::Paths;
use baylee_seat::llm;
use baylee_seat::llm::deckchat::DeckChat;
use baylee_seat::ranked::chain::{
    Claimed, FAILED_HOLD, Held, claimed, hold_back, holding, house_at_the_end, same_model,
};
use baylee_seat::ranked::{Asking, DeckJob, DeckWork, Flight, Pilot, Piloted, Question, Seat};
use baylee_seat::seat::{BridgeConfig, Labelled};
use baylee_seat::spend;
use baylee_seat::{Mind, SeatCore, declare};
use clap::Parser as _;
use serde_json::json;
use std::collections::BTreeMap;
use std::ffi::OsString;
use std::path::PathBuf;
use std::pin::Pin;
use std::sync::{Arc, Mutex, PoisonError};
use std::time::{Duration, Instant};

/// A game's budget in dollars where the profile names none.
pub const UNLIMITED_USD: f64 = 1_000_000.0;
/// A game's budget in tokens where the profile names none.
pub const UNLIMITED_TOKENS: u64 = 1_000_000_000_000;
/// A game's most calls where the profile names none.
pub const UNLIMITED_CALLS: u64 = 1_000_000_000;

/// Where the pilot's settings come from.
pub struct Setup {
    /// The settings file's profile the account plays: the chain's first
    /// path.
    pub profile: String,
    /// The settings file.
    pub config: Option<PathBuf>,
    /// The spend book.
    pub ledger: Option<PathBuf>,
    /// Where the model's reports file goes (beside the transcripts).
    pub transcripts: Option<PathBuf>,
    /// The house that plays past the chain's end, and answers what the
    /// model declines.
    pub house_level: String,
}

/// One access path: its profile, the command line it plays under, and the
/// model it declares.
struct Path {
    profile: String,
    join: Join,
    declared: SeatMind,
    /// What it claims to play, for the chain's check.
    claim: Claimed,
    /// Whether its profile names no per-game budget ([`unbudgeted`]).
    unbudgeted: bool,
}

/// How long a path's passed free check stands (owner, 27.11.2026): a check
/// can take a while, so it is not asked before every game, and never while
/// a match waits for its seat.
pub const CHECK_STANDS: Duration = Duration::from_mins(30);

/// A path's free check: whether one runs now, and when one last passed.
#[derive(Clone, Copy, Debug, Default)]
struct Check {
    running: bool,
    passed: Option<Instant>,
}

/// What a free check's future is.
pub(super) type CheckRun = Pin<Box<dyn Future<Output = Result<(), String>> + Send>>;

/// A path's free check, run apart from any game (a model's entry:
/// `Mind::check`, no game's call), from its settings line
/// and the key store.
type Checker = Arc<dyn Fn(Join, Arc<dyn KeyStore>) -> CheckRun + Send + Sync>;

/// The free check of the path `join` plays: its mind built as for a game,
/// nothing reserved, and asked [`Mind::check`].
pub(super) fn free_check(join: Join, keys: Arc<dyn KeyStore>) -> CheckRun {
    Box::pin(async move {
        let Reachable {
            plan, credentials, ..
        } = reach(&join, None, &[], &env, &*keys)
            .map_err(|e| format!("{e:#}"))?
            .ok_or_else(|| "the settings file names no such profile".to_owned())?;
        let built = llm::built(credentials, &plan);
        built.mind.check().await
    })
}

/// A language model flying an AI account's seats.
pub struct LlmPilot {
    paths: Vec<Path>,
    /// Every profile of the settings file Central can name.
    minds: Vec<String>,
    /// The settings file and the spend book its deck work uses too.
    config: Option<PathBuf>,
    ledger: Option<PathBuf>,
    house_level: String,
    house: AIProfile,
    keys: Arc<dyn KeyStore>,
    held: Held,
    /// Failures in a row before a game, per path.
    failures: Arc<Mutex<BTreeMap<String, u32>>>,
    /// Each path's free check ([`CHECK_STANDS`]).
    checks: Arc<Mutex<BTreeMap<String, Check>>>,
    /// What runs a free check ([`free_check`]; a stand-in in tests).
    checker: Checker,
}

impl std::fmt::Debug for LlmPilot {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("LlmPilot")
            .field(
                "paths",
                &self.paths.iter().map(|p| &p.profile).collect::<Vec<_>>(),
            )
            .finish_non_exhaustive()
    }
}

/// The environment the paths read their keys from.
pub(super) fn env(name: &str) -> Option<String> {
    std::env::var(name).ok()
}

/// `join`'s command line, as `baylee-seat join` would parse it: the paths
/// play exactly what that command plays, through the same code.
pub(super) fn join_line(args: &[OsString]) -> anyhow::Result<Join> {
    #[derive(clap::Parser)]
    struct Line {
        #[command(flatten)]
        join: Join,
    }
    Line::try_parse_from(args)
        .map(|line| line.join)
        .map_err(|e| anyhow!("{e}"))
}

impl LlmPilot {
    /// The pilot of `setup.profile` and the chain its `fallback` names,
    /// each path reached now (its key or its program found), every one the
    /// same model at the same effort.
    ///
    /// # Errors
    /// No settings file or no such profile, a path that cannot be reached,
    /// a chain that crosses models or efforts, or a profile Central cannot
    /// name (`model:<profile>`).
    pub fn new(setup: &Setup, keys: Arc<dyn KeyStore>) -> anyhow::Result<Self> {
        let house = baylee_seat::house::level(&setup.house_level).map_err(|why| anyhow!(why))?;
        let mut line: Vec<OsString> = vec![
            "ranked".into(),
            "ranked".into(),
            "--profile".into(),
            setup.profile.clone().into(),
        ];
        for (flag, path) in [
            ("--config", &setup.config),
            ("--ledger", &setup.ledger),
            ("--transcripts", &setup.transcripts),
        ] {
            if let Some(path) = path {
                line.push(flag.into());
                line.push(path.clone().into());
            }
        }
        let base = join_line(&line)?;
        let file = Paths::resolve(base.config.as_deref(), base.ledger.as_deref(), &env)
            .load()
            .map_err(anyhow::Error::msg)?
            .context("a language model's account plays from a settings file (--config)")?;
        let profile = file.profiles.get(&setup.profile).with_context(|| {
            file.refusal(&setup.profile)
                .unwrap_or_else(|| format!("the settings file has no profile «{}»", setup.profile))
        })?;
        let key = format!("model:{}", setup.profile);
        if !baylee_account::ranked::ai::ranked_profile(&key) {
            bail!(
                "Central names a model's account `model:<profile>`, lowercase letters, digits, \
                 `_`, `.` and `-`: «{}» cannot be one",
                setup.profile
            );
        }
        let names: Vec<String> = std::iter::once(setup.profile.clone())
            .chain(profile.fallback.iter().cloned())
            .collect();
        let mut paths: Vec<Path> = Vec::with_capacity(names.len());
        let mut unreachable = Vec::new();
        for (at, name) in names.iter().enumerate() {
            let own = file.profiles.get(name).with_context(|| {
                file.refusal(name)
                    .unwrap_or_else(|| format!("the settings file has no profile «{name}»"))
            })?;
            let plain = if at == 0 {
                base.clone()
            } else {
                Join {
                    reports_dir: base.reports_dir.clone(),
                    ..fallback_join(&base, at - 1, name)
                }
            };
            let join = unlimited(plain, own);
            // What the path plays is read from the file alone; whether it can
            // be reached now (its key, its program) is asked apart, and a path
            // that cannot is held back, not refused.
            let plan = plan_of(&join)
                .with_context(|| format!("the access path «{name}»"))?
                .with_context(|| format!("the settings file names no profile «{name}»"))?;
            let declared = declare::llm(&plan.settings);
            if let Err(e) = reach(&join, None, &[], &env, &*keys) {
                unreachable.push((name.clone(), format!("{e:#}")));
            }
            // Each after the first claims the first's (`same_model`).
            let claim = claim_of(name, own, &declared)?;
            if let Some(first) = paths.first() {
                same_model(&first.claim, &claim).map_err(|why| {
                    anyhow!(
                        "the access path «{name}» plays another model than «{}»: {why}; an AI \
                         account's chain reaches one model at one effort",
                        first.profile
                    )
                })?;
            }
            if paths.iter().any(|p| p.profile == *name) {
                bail!("the access path «{name}» is named twice in the chain");
            }
            paths.push(Path {
                profile: name.clone(),
                join,
                declared,
                claim,
                unbudgeted: unbudgeted(own),
            });
        }
        say!("the model's access paths, in order: {}", names.join(" → "));
        let pilot = Self {
            paths,
            minds: minds_of(&file),
            config: setup.config.clone(),
            ledger: setup.ledger.clone(),
            house_level: setup.house_level.clone(),
            house,
            keys,
            held: Held::default(),
            failures: Arc::default(),
            checks: Arc::default(),
            checker: Arc::new(free_check),
        };
        for (name, why) in unreachable {
            pilot.failed(&name, &format!("it cannot be reached yet: {why}"));
        }
        Ok(pilot)
    }

    /// The paths not held back at `now`, in the chain's order; the holds
    /// that lifted are dropped.
    fn live(&self, now: Instant) -> Vec<&Path> {
        let mut held = self.held.lock().unwrap_or_else(PoisonError::into_inner);
        held.retain(|_, until| *until > now);
        self.paths
            .iter()
            .filter(|p| !held.contains_key(&p.profile))
            .collect()
    }

    /// Holds `profile` back from new games for `hold`.
    fn hold(&self, profile: &str, hold: Duration, why: &str) {
        hold_back(&self.held, profile, hold, why);
    }

    /// The chain's first live path whose free check passed, reached and
    /// reserved for a game: the mind, its booking, what it declares and how
    /// long it may think. No check runs here, while the match waits: a
    /// path whose check passed within [`CHECK_STANDS`] is taken first, else
    /// one whose check passed before that (rather than the house), never one
    /// never checked. A path that cannot be reached or reserved is held back
    /// and the next tried ([`Self::failed`]). With the rest of the live
    /// paths behind it.
    fn first<'a>(
        &self,
        live: &'a [&'a Path],
        guidance: Option<&Arc<str>>,
    ) -> Option<(Started, &'a [&'a Path])> {
        let now = Instant::now();
        let passed: Vec<Option<Instant>> = live.iter().map(|p| self.passed(&p.profile)).collect();
        let fresh =
            |at: usize| passed[at].is_some_and(|when| now.duration_since(when) < CHECK_STANDS);
        let order = (0..live.len())
            .filter(|&at| fresh(at))
            .chain((0..live.len()).filter(|&at| passed[at].is_some() && !fresh(at)));
        for at in order {
            let path = live[at];
            match start(
                &path.profile,
                &path.join,
                path.unbudgeted,
                &*self.keys,
                guidance,
                None,
            ) {
                Ok(started) => return Some((started, &live[at + 1..])),
                Err(why) => self.failed(&live[at].profile, &why),
            }
        }
        None
    }

    /// When `profile`'s free check last passed.
    fn passed(&self, profile: &str) -> Option<Instant> {
        self.checks
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .get(profile)
            .and_then(|check| check.passed)
    }

    /// Starts, in the background, the free check of each of `live` whose
    /// last pass is older than [`CHECK_STANDS`] and that none runs for:
    /// before the account offers, never in a game. One that passes stands
    /// for [`CHECK_STANDS`]; one that fails or gives no answer in time holds the path back as
    /// [`Self::failed`] does. Outside a runtime (a test's plain thread)
    /// nothing is started.
    fn check_stale(&self, live: &[&Path], now: Instant) {
        let Ok(runtime) = tokio::runtime::Handle::try_current() else {
            return;
        };
        let mut checks = self.checks.lock().unwrap_or_else(PoisonError::into_inner);
        for path in live {
            let check = checks.entry(path.profile.clone()).or_default();
            if check.running
                || check
                    .passed
                    .is_some_and(|at| now.duration_since(at) < CHECK_STANDS)
            {
                continue;
            }
            check.running = true;
            let run = (self.checker)(path.join.clone(), Arc::clone(&self.keys));
            let (profile, checks, held, failures) = (
                path.profile.clone(),
                Arc::clone(&self.checks),
                Arc::clone(&self.held),
                Arc::clone(&self.failures),
            );
            runtime.spawn(async move {
                let result = run.await;
                let mut checks = checks.lock().unwrap_or_else(PoisonError::into_inner);
                let check = checks.entry(profile.clone()).or_default();
                check.running = false;
                match result {
                    Ok(()) => {
                        check.passed = Some(Instant::now());
                        drop(checks);
                        failures
                            .lock()
                            .unwrap_or_else(PoisonError::into_inner)
                            .remove(&profile);
                    }
                    Err(why) => {
                        drop(checks);
                        fail(&held, &failures, &profile, &why);
                    }
                }
            });
        }
    }

    /// `profile` failed before a game: held back for [`FAILED_HOLD`],
    /// doubled for each failure in a row, at most [`MOST_HOLD`], so a path
    /// that stays dead is asked rarely.
    fn failed(&self, profile: &str, why: &str) {
        fail(&self.held, &self.failures, profile, why);
    }
}

/// [`LlmPilot::failed`], from the maps it keeps.
fn fail(held: &Held, failures: &Mutex<BTreeMap<String, u32>>, profile: &str, why: &str) {
    let times = {
        let mut failures = failures.lock().unwrap_or_else(PoisonError::into_inner);
        let times = failures.entry(profile.to_owned()).or_insert(0);
        *times = times.saturating_add(1);
        *times
    };
    let hold = FAILED_HOLD
        .saturating_mul(1 << (times - 1).min(5))
        .min(MOST_HOLD);
    hold_back(held, profile, hold, why);
}

/// The longest a path that keeps failing before its games is held back.
pub const MOST_HOLD: Duration = Duration::from_hours(4);

/// What the path `name` (its profile `own`, declaring `declared`) claims to
/// play. The account's name and rating claim one model at one effort:
/// every path names both, a lone one too, as the profile itself writes them
/// (a provider's default is no named effort).
fn claim_of(
    name: &str,
    own: &baylee_client_core::llmseat::Profile,
    declared: &SeatMind,
) -> anyhow::Result<Claimed> {
    let endpoint = Endpoint::new(own.provider, own.base_url.as_deref());
    let known = !models::resolve(endpoint, &own.model, &[])
        .efforts
        .is_empty();
    claimed(declared, own.effort.as_deref(), known).map_err(|why| {
        anyhow!(
            "the access path «{name}»: {why} in the settings file: the account's name and rating \
             claim one model at one effort"
        )
    })
}

/// `join`'s plan from the settings file alone: what it plays, its key not
/// looked for.
pub(super) fn plan_of(join: &Join) -> anyhow::Result<Option<baylee_seat::config::Plan>> {
    let paths = Paths::resolve(join.config.as_deref(), join.ledger.as_deref(), &env);
    let file = paths.load().map_err(anyhow::Error::msg)?;
    baylee_seat::config::plan(
        None,
        file.as_ref(),
        &paths,
        join.profile.as_deref(),
        &join.overrides(),
    )
    .map_err(anyhow::Error::msg)
}

/// `join` under the owner's no-caps decision: each per-game budget the
/// profile `own` does not name is lifted, so the bridge's defaults stop no
/// game. That budget is never reserved ([`unbudgeted`]). A model without a
/// price takes no dollar budget, so that one is tried, and dropped where
/// the plan refuses it.
pub(super) fn unlimited(join: Join, own: &baylee_client_core::llmseat::Profile) -> Join {
    let open = Join {
        spend_tokens: join
            .spend_tokens
            .or(own.game_tokens.is_none().then_some(UNLIMITED_TOKENS)),
        spend_calls: join
            .spend_calls
            .or(own.game_calls.is_none().then_some(UNLIMITED_CALLS)),
        ..join
    };
    let dollars = Join {
        spend_usd: open
            .spend_usd
            .or(own.game_usd.is_none().then_some(UNLIMITED_USD)),
        ..open.clone()
    };
    match plan_of(&dollars) {
        Ok(_) => dollars,
        Err(_) => open,
    }
}

/// Every profile of the settings file by the name Central can give a model's
/// account, for the administrator's choice.
fn minds_of(file: &baylee_client_core::llmseat::SeatSettings) -> Vec<String> {
    file.profiles
        .keys()
        .map(|name| format!("model:{name}"))
        .filter(|mind| baylee_account::ranked::ai::ranked_profile(mind))
        .take(baylee_account::ranked::ai::setup::MAX_MINDS)
        .collect()
}

/// Whether the profile `own` names no per-game budget: its game is then
/// counted in the spend book and never reserved against a budget it does
/// not have (a reservation counts in full until it settles, so a lifted
/// budget would sit in the book as spent after a kill).
pub(super) fn unbudgeted(own: &baylee_client_core::llmseat::Profile) -> bool {
    own.game_usd.is_none() && own.game_tokens.is_none()
}

/// A path's game, started: its mind, reservation and declaration.
pub(super) struct Started {
    profile: String,
    pub(super) mind: Arc<dyn Mind>,
    pub(super) booked: Option<spend::Booked>,
    pub(super) declared: SeatMind,
    pub(super) think: Duration,
}

/// Reaches the profile `join` names and reserves its game in its book, its
/// model told what the account's administrator asks of it and what the
/// models `before` it noted.
pub(super) fn start(
    profile: &str,
    join: &Join,
    unbudgeted: bool,
    keys: &dyn KeyStore,
    guidance: Option<&Arc<str>>,
    before: Option<Arc<str>>,
) -> Result<Started, String> {
    let Reachable {
        mut plan,
        credentials,
        book,
        caps,
    } = reach(join, None, &[], &env, keys)
        .map_err(|e| format!("{e:#}"))?
        .ok_or_else(|| format!("the settings file names no profile «{profile}»"))?;
    plan.settings.guidance = guidance.cloned();
    plan.settings.before = before;
    let mut booked = book
        .map(|book| {
            spend::reserve_or_count(
                &book,
                &caps,
                &mut plan.settings,
                plan.profile.as_deref(),
                spend::now(),
                unbudgeted,
            )
        })
        .transpose()?;
    if let Some(booked) = &booked {
        say!("{}", booked.sat_down());
    }
    let declared = declare::llm(&plan.settings);
    let built = llm::built(credentials, &plan);
    if let Some(booked) = &mut booked {
        booked.watch(Arc::clone(&built.tally));
    }
    Ok(Started {
        profile: profile.to_owned(),
        mind: built.mind,
        booked,
        declared,
        think: Duration::from_secs(plan.think_secs),
    })
}

/// How long a question outside a match may take.
const ASK: Duration = Duration::from_mins(10);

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

/// `question` answered by the model `join` reaches, its cost in the book.
pub(super) async fn ask_by_key(
    join: Join,
    unbudgeted: bool,
    keys: Arc<dyn KeyStore>,
    question: Question,
) -> anyhow::Result<String> {
    let Reachable {
        mut plan,
        credentials,
        book,
        caps,
    } = reach(&join, None, &[], &env, &*keys)?
        .context("the settings file names no such profile")?;
    let mut booked = book
        .map(|book| {
            spend::reserve_or_count(
                &book,
                &caps,
                &mut plan.settings,
                plan.profile.as_deref(),
                spend::now(),
                unbudgeted,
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

impl Pilot for LlmPilot {
    fn declared(&self) -> SeatMind {
        self.paths[0].declared.clone()
    }

    fn kind(&self) -> AiKind {
        AiKind::Model
    }

    fn profile(&self) -> String {
        format!("model:{}", self.paths[0].profile)
    }

    fn minds(&self) -> Vec<String> {
        self.minds.clone()
    }

    fn change_deck(&self, job: DeckJob) -> Option<DeckWork> {
        Some(Box::pin(crate::deckbuild_cli::look(
            self.paths.first()?.profile.clone(),
            self.config.clone(),
            self.ledger.clone(),
            job,
            Arc::clone(&self.keys),
        )))
    }

    fn asks(&self) -> bool {
        !self.live(Instant::now()).is_empty()
    }

    fn ask(&self, question: Question) -> Option<Asking> {
        let live = self.live(Instant::now());
        let path = live.first()?;
        Some(Box::pin(ask_by_key(
            path.join.clone(),
            path.unbudgeted,
            Arc::clone(&self.keys),
            question,
        )))
    }

    /// Ready while a live path's free check passed within [`CHECK_STANDS`];
    /// each live path whose check is older is checked again meanwhile, in
    /// the background ([`LlmPilot::check_stale`]).
    fn ready(&self) -> Result<(), String> {
        let now = Instant::now();
        let live = self.live(now);
        if !live.is_empty() {
            self.check_stale(&live, now);
            let fresh = live.iter().any(|p| {
                self.passed(&p.profile)
                    .is_some_and(|at| now.duration_since(at) < CHECK_STANDS)
            });
            return if fresh {
                Ok(())
            } else {
                Err(
                    "no access path's free check has passed in the last 30 min: it is running \
                     before the account offers"
                        .to_owned(),
                )
            };
        }
        let held = self.held.lock().unwrap_or_else(PoisonError::into_inner);
        let list: Vec<String> = held
            .iter()
            .map(|(p, until)| {
                format!(
                    "{p} for {} min",
                    until.saturating_duration_since(now).as_secs().div_ceil(60)
                )
            })
            .collect();
        Err(format!(
            "every access path of the model is held back ({})",
            list.join(", ")
        ))
    }

    fn fly<'a>(&'a self, seat: Seat<'a>) -> Flight<'a> {
        Box::pin(async move {
            let live = self.live(Instant::now());
            let Some((started, rest)) = self.first(&live, seat.guidance.as_ref()) else {
                return Ok(Piloted::HandOver(
                    "no access path of the model could take the game".into(),
                ));
            };
            let Started {
                profile: first,
                mind,
                booked,
                declared,
                think,
            } = started;
            let fallen: Fallen = Arc::default();
            let mut chain = Vec::with_capacity(rest.len() + 1);
            for path in rest {
                match reach(&path.join, None, &[], &env, &*self.keys) {
                    Ok(Some(mut reached)) => {
                        reached.plan.settings.guidance.clone_from(&seat.guidance);
                        chain.push(holding(
                            standing_by(&path.profile, reached, &fallen, path.unbudgeted, || None),
                            first.clone(),
                            Arc::clone(&self.held),
                        ));
                    }
                    Ok(None) => {}
                    Err(e) => self.hold(&path.profile, FAILED_HOLD, &format!("{e:#}")),
                }
            }
            chain.push(holding(
                house_at_the_end(self.house_level.clone(), self.house),
                first.clone(),
                Arc::clone(&self.held),
            ));
            let config = BridgeConfig {
                think,
                house: self.house,
                labelled: Labelled::Account,
                ..BridgeConfig::default()
            };
            let core = SeatCore::new(config, seat.deck.bridge.list.clone(), mind.disclosure())
                .with_mind(declared);
            let played = bridge::play_swapping(
                seat.link,
                core,
                mind,
                seat.transcript,
                seat.play,
                None,
                chain,
            )
            .await;
            if let Ok(played) = &played
                && !played.fallbacks.is_empty()
            {
                seat.transcript
                    .write_value(&serde_json::json!({ "fell_back": played.fallbacks }));
            }
            // Each reservation settles with what it spent, the first path's
            // and every fallback's that took over.
            if let Some(mut booked) = booked
                && let Err(why) = booked.settle(spend::now())
            {
                say!("the game's reservation stays counted in full: {why}");
            }
            drop(fallen);
            played.map(|played| Piloted::Played(Box::new(played)))
        })
    }
}

#[cfg(test)]
mod tests;
