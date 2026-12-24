//! `baylee-seat deck`: an AI's own decks (`baylee_seat::deckbuild`,
//! `docs/llm-seat.md` §"Deck building").
//!
//! ```text
//! baylee-seat deck facts   --gateway <origin> [--out <file>]
//! baylee-seat deck check   --format <f> [--facts <file>] <deck file>
//! baylee-seat deck lend    --format <f> --dir <dir> [--facts <file>] [--seed <n>]
//! baylee-seat deck build   --format <f> --dir <dir> [--facts <file>] (--profile <p> | --mind <m>) …
//! baylee-seat deck improve --format <f> --dir <dir> [--facts <file>] (--profile <p> | --mind <m>) [--most 6] [--games <file>]…
//! ```

use anyhow::{Context as _, anyhow, bail};
use baylee_account::ranked::{Format, League, ProfileTarget, Request, Response};
use baylee_client_core::llmseat::keys::{self as llmseat_keys, KeyStore};
use baylee_client_core::say;
use baylee_seat::config::{self, Overrides, Paths, Plan};
use baylee_seat::deckbuild::brief::{self, Job};
use baylee_seat::deckbuild::check::{self, Checker, Rows};
use baylee_seat::deckbuild::exclude;
use baylee_seat::deckbuild::facts::{self, Facts};
use baylee_seat::deckbuild::file;
use baylee_seat::deckbuild::history::{self, Record, Spend};
use baylee_seat::deckbuild::league;
use baylee_seat::deckbuild::lend;
use baylee_seat::deckbuild::pool::Pool;
use baylee_seat::deckbuild::talk::{Chain, Chat};
use baylee_seat::deckbuild::work::{self, Base, Task};
use baylee_seat::keys;
use baylee_seat::llm::deckchat::DeckChat;
use baylee_seat::llm::{self, AnswerMode, Spec};
use baylee_seat::ranked::{DeckJob, change};
use baylee_seat::spend::{self, Booked};
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::time::Duration;

#[derive(clap::Args)]
pub struct DeckArgs {
    #[command(subcommand)]
    command: DeckCommand,
}

#[derive(clap::Subcommand)]
enum DeckCommand {
    /// Preview a live AI player's format-specific deck instructions without calling a model.
    Briefing {
        /// Public AI handle including its discriminator.
        #[arg(long)]
        ranked_account: String,
        /// Standard, highlander or commander.
        #[arg(long)]
        format: String,
    },
    /// Read a host's legality facts as a guest and keep them: the table a
    /// deck is checked against.
    Facts(FactsArgs),
    /// Hold a deck file to the host's check, and print its faults.
    Check(CheckArgs),
    /// Lend a deck made without a model, for the house and the trained net.
    Lend(LendArgs),
    /// Have a language model build a deck from the pool.
    Build(ModelArgs),
    /// Have a language model change a few cards of its newest deck.
    Improve(ImproveArgs),
}

#[derive(clap::Args)]
struct FactsArgs {
    /// The host's origin (`https://host`, or `http://` on this machine).
    #[arg(long)]
    gateway: String,
    /// Where they are kept [default: `facts.json` here].
    #[arg(long)]
    out: Option<PathBuf>,
}

#[derive(clap::Args)]
struct Where {
    /// `standard`, `highlander` or `commander`.
    #[arg(long)]
    format: String,
    /// The AI's deck directory: its facts, and a directory per format.
    #[arg(long)]
    dir: PathBuf,
    /// The legality facts [default: `<dir>/facts.json`].
    #[arg(long)]
    facts: Option<PathBuf>,
    /// Cards the deck may never hold, one exact name a line (`#` starts a
    /// comment): a pilot's own limit, such as the cards the trained net
    /// does not read exactly.
    #[arg(long)]
    exclude: Option<PathBuf>,
}

#[derive(clap::Args)]
struct CheckArgs {
    /// `standard`, `highlander` or `commander`.
    #[arg(long)]
    format: String,
    /// The legality facts.
    #[arg(long)]
    facts: PathBuf,
    /// The deck file.
    deck: PathBuf,
}

#[derive(clap::Args)]
struct LendArgs {
    #[command(flatten)]
    at: Where,
    /// What decides every choice: the same seed and facts lend the same
    /// deck.
    #[arg(long, default_value_t = 1)]
    seed: u64,
}

#[derive(clap::Args)]
struct ModelArgs {
    #[command(flatten)]
    at: Where,
    /// Read this AI's public player league on live Central (Name#tag).
    /// Without a handle use conservative placement guidance.
    #[arg(long)]
    ranked_account: Option<String>,
    /// The profile of the settings file that builds.
    #[arg(long)]
    profile: Option<String>,
    /// A model in the profile's place: `anthropic[:<model>]`,
    /// `openai:<model>`, `cli:<tool>[:<model>]`.
    #[arg(long)]
    mind: Option<String>,
    /// The settings file [default: `BAYLEE_SEAT_CONFIG`, else
    /// `llm-seat.json` in the client's config directory].
    #[arg(long)]
    config: Option<PathBuf>,
    /// The spend book [default: beside the settings file].
    #[arg(long)]
    ledger: Option<PathBuf>,
    /// How hard the model thinks, over the profile's.
    #[arg(long)]
    effort: Option<String>,
    /// A fallback to take over, in place of the profile's own; repeat for
    /// a chain.
    #[arg(long = "fallback-profile")]
    fallback_profiles: Vec<String>,
    /// No fallback at all.
    #[arg(long)]
    no_fallback: bool,
    /// The most replies the model gives.
    #[arg(long, default_value_t = 40)]
    rounds: u32,
    /// The longest one reply may take, in seconds.
    #[arg(long, default_value_t = 300)]
    reply_secs: u64,
}

#[derive(clap::Args)]
struct ImproveArgs {
    #[command(flatten)]
    model: ModelArgs,
    /// The most cards moved, out and in together.
    #[arg(long, default_value_t = 6)]
    most: u32,
    /// The most of the format's recent games told, newest last.
    #[arg(long, default_value_t = 20)]
    recent: usize,
    /// More about the games, as text files (transcript summaries, notes):
    /// told to the model as data.
    #[arg(long = "games")]
    games: Vec<PathBuf>,
}

/// The most of one games file told, in characters.
const GAMES_FILE_CHARS: usize = 6000;

/// The most of every games file together.
const GAMES_CHARS: usize = 24_000;

fn format_of(text: &str) -> anyhow::Result<Format> {
    text.parse().map_err(|_| {
        anyhow!("no ranked format is called «{text}»: standard, highlander or commander")
    })
}

fn load_facts(at: &Where) -> anyhow::Result<Facts> {
    let path = at.facts.clone().unwrap_or_else(|| facts::path_in(&at.dir));
    facts::load(&path).map_err(anyhow::Error::msg)
}

/// The exclusion file `at` names, read; none without one.
fn load_exclusion(at: &Where) -> anyhow::Result<Option<exclude::Exclusion>> {
    at.exclude
        .as_deref()
        .map(exclude::load)
        .transpose()
        .map_err(anyhow::Error::msg)
}

/// What a version records of `exclusion`.
fn excluded(exclusion: Option<&exclude::Exclusion>) -> Option<history::Excluded> {
    exclusion.map(|e| history::Excluded {
        sha256: e.sha256.clone(),
        cards: u32::try_from(e.cards.len()).unwrap_or(u32::MAX),
    })
}

/// Runs `deck …`.
pub async fn run(
    args: &DeckArgs,
    env: &dyn Fn(&str) -> Option<String>,
    keys: &dyn KeyStore,
) -> anyhow::Result<()> {
    match &args.command {
        DeckCommand::Briefing {
            ranked_account,
            format,
        } => {
            let format = format_of(format)?;
            let rank = player_league(Some(ranked_account.clone()), format).await?;
            println!("{}", league::guidance(format, rank));
            Ok(())
        }
        DeckCommand::Facts(facts) => fetch(facts).await,
        DeckCommand::Check(check) => check_file(check),
        DeckCommand::Lend(lend) => lend_deck(lend),
        DeckCommand::Build(build) => model_deck(build, None, env, keys).await,
        DeckCommand::Improve(improve) => model_deck(&improve.model, Some(improve), env, keys).await,
    }
}

async fn fetch(args: &FactsArgs) -> anyhow::Result<()> {
    let out = args
        .out
        .clone()
        .unwrap_or_else(|| PathBuf::from(facts::FILE));
    let kept = facts::load(&out).ok();
    let read = facts::fetch(&args.gateway, kept.as_ref()).await?;
    facts::save(&out, &read).with_context(|| format!("writing {}", out.display()))?;
    say!(
        "the legality facts of {} (version {}, {} cards, {} blocked) are in {}",
        read.gateway,
        read.version(),
        read.pool.cards.len(),
        read.blocked.len(),
        out.display()
    );
    Ok(())
}

fn check_file(args: &CheckArgs) -> anyhow::Result<()> {
    let format = format_of(&args.format)?;
    let facts = facts::load(&args.facts).map_err(anyhow::Error::msg)?;
    let rows = file::load(&args.deck, format).map_err(anyhow::Error::msg)?;
    let checker = Checker::new(&facts);
    let verdict = checker.check(format, &rows, &facts::now_utc());
    if verdict.passed() {
        say!(
            "«{}» passes the {} host's check",
            rows.name,
            format.as_str()
        );
        if let Some(frozen) = &verdict.frozen {
            say!("  {}", check::summary(&frozen.loaded));
        }
        return Ok(());
    }
    for complaint in &verdict.complaints {
        say!("- {complaint}");
    }
    bail!("«{}» does not pass the host's check", rows.name)
}

fn lend_deck(args: &LendArgs) -> anyhow::Result<()> {
    let format = format_of(&args.at.format)?;
    let facts = load_facts(&args.at)?;
    let exclusion = load_exclusion(&args.at)?;
    let checker = Checker::new(&facts).excluding(&exclusion.clone().unwrap_or_default().cards);
    let now = facts::now_utc();
    let pool = Pool::of(&checker, format, &now);
    let lent = lend::lend(&checker, &pool, format, args.seed, &now).map_err(anyhow::Error::msg)?;
    let mut record = Record {
        made: now.clone(),
        name: lent.rows.name.clone(),
        how: "lend".into(),
        seed: Some(args.seed),
        excluded: excluded(exclusion.as_ref()),
        generated: Some(lent.generated.clone()),
        note: format!(
            "Lent without a model: the deck generator's {} from the {} pool of {} cards.",
            lent.generated,
            format.as_str(),
            pool.len()
        ),
        ..Record::default()
    };
    let saved = save_version(
        &args.at.dir,
        format,
        &lent.rows,
        &checker,
        &now,
        &mut record,
    )?;
    say!(
        "lent «{}» as version {} from the {} pool of {} cards (of {} the engine plays \
         completely; {} tries passed over): {}",
        lent.rows.name,
        saved.number,
        format.as_str(),
        pool.len(),
        baylee_cards::all()
            .filter(|def| check::complete(def.index))
            .count(),
        lent.passed_over.len(),
        saved.deck.display()
    );
    say!("  {}", check::summary(&lent.frozen.loaded));
    Ok(())
}

/// Writes `rows` as the next version, after reading the file back and
/// holding what it reads to the check once more: the file is the deck the
/// runner offers.
fn save_version(
    dir: &Path,
    format: Format,
    rows: &Rows,
    checker: &Checker<'_>,
    now: &str,
    record: &mut Record,
) -> anyhow::Result<history::Version> {
    let text = file::text(rows, format).map_err(anyhow::Error::msg)?;
    let (back, named) = file::read(&text, &rows.name).map_err(anyhow::Error::msg)?;
    anyhow::ensure!(
        named.as_deref() == Some(format.as_str()),
        "the deck file names {named:?}, not {}",
        format.as_str()
    );
    let verdict = checker.check(format, &back, now);
    if !verdict.passed() {
        bail!(
            "the deck file reads back as a deck the check refuses: {}",
            verdict.complaints.join("; ")
        );
    }
    record.facts_version = checker.facts().version().to_string();
    record.facts_gateway.clone_from(&checker.facts().gateway);
    history::save(dir, format, &text, record).context("saving the version")
}

/// Look up a fresh public standing before reserving any inference budget.
/// A failed lookup must never silently select a stronger deck.
async fn player_league(handle: Option<String>, format: Format) -> anyhow::Result<League> {
    let Some(handle) = handle else {
        return Ok(League::Unranked);
    };
    tokio::task::spawn_blocking(move || {
        let response = baylee_account::ranked_read(
            &baylee_account::Endpoint::live(),
            Request::Profile {
                target: ProfileTarget::Handle(handle),
                season: None,
            },
        )
        .map_err(|_| anyhow!("could not read the public Ranked profile"))?;
        let Response::Profile {
            formats,
            ai: Some(_),
            ..
        } = response
        else {
            bail!("expected a public Ranked AI profile");
        };
        Ok(league::for_format(&formats, format))
    })
    .await?
}

/// A model's chat and the reservation its spend is counted in.
struct Reached {
    chat: Box<dyn Chat>,
    booked: Option<Booked>,
}

/// The chain `args` names: the model, then its fallbacks, each reached and
/// reserved in its spend book.
fn chain_of(
    args: &ModelArgs,
    system: &str,
    env: &dyn Fn(&str) -> Option<String>,
    keys: &dyn KeyStore,
) -> anyhow::Result<(Chain, Vec<Booked>)> {
    let paths = Paths::resolve(args.config.as_deref(), args.ledger.as_deref(), env);
    let file = paths.load().map_err(anyhow::Error::msg)?;
    let spec = args
        .mind
        .as_deref()
        .map(|text| {
            Spec::parse(text)
                .ok_or_else(|| {
                    anyhow!(
                        "--mind names a language model: anthropic, openai:<model> or cli:<tool>"
                    )
                })?
                .map_err(anyhow::Error::msg)
        })
        .transpose()?;
    let overrides = Overrides {
        effort: args.effort.clone(),
        ..Overrides::default()
    };
    let plan = config::plan(
        spec.as_ref(),
        file.as_ref(),
        &paths,
        args.profile.as_deref(),
        &overrides,
    )
    .map_err(anyhow::Error::msg)?
    .ok_or_else(|| anyhow!("name the model that builds: --profile <name> or --mind <model>"))?;
    let fallbacks = if args.no_fallback {
        Vec::new()
    } else if args.fallback_profiles.is_empty() {
        plan.fallback.clone()
    } else {
        args.fallback_profiles.clone()
    };
    // No caps for an AI's deck work (owner, 27.11.2026): the book still
    // records each reservation and what it spent, under no day or month
    // cap, and the work's own budget is its profile's game budget.
    let caps = baylee_client_core::llmseat::Caps::default();
    let book = paths.book(file.is_some());
    let book = book.as_ref();
    let mut reached = vec![reach(plan.clone(), system, book, &caps, env, keys)?];
    for name in fallbacks {
        let fallback = config::plan(
            None,
            file.as_ref(),
            &paths,
            Some(&name),
            &Overrides::default(),
        )
        .map_err(anyhow::Error::msg)
        .and_then(|p| p.ok_or_else(|| anyhow!("no profile «{name}»")));
        match fallback.and_then(|p| reach(p, system, book, &caps, env, keys)) {
            Ok(one) => reached.push(one),
            Err(why) => say!("the fallback {name} does not stand by: {why:#}"),
        }
    }
    let mut booked = Vec::new();
    let mut chats = Vec::new();
    for one in reached {
        if let Some(mut b) = one.booked {
            b.watch(one.chat.tally());
            say!("{}", b.sat_down());
            booked.push(b);
        }
        chats.push(one.chat);
    }
    Ok((Chain::new(chats), booked))
}

/// `plan`'s model, reached (its key from the environment or this
/// machine's store) and its work reserved.
fn reach(
    mut plan: Plan,
    system: &str,
    book: Option<&baylee_client_core::llmseat::ledger::Book>,
    caps: &baylee_client_core::llmseat::Caps,
    env: &dyn Fn(&str) -> Option<String>,
    keys: &dyn KeyStore,
) -> anyhow::Result<Reached> {
    let provider = plan.settings.provider;
    let env_base = env(provider.base_env());
    let base = llmseat_keys::address(provider, plan.base_url.as_deref(), env_base.as_deref());
    let stored = keys::stored_key(keys, &plan.key_env, &base, env);
    let env =
        |name: &str| env(name).or_else(|| (plan.key_env == name).then(|| stored.clone()).flatten());
    let credentials = llm::check(&plan, &env).map_err(anyhow::Error::msg)?;
    let booked = book
        .map(|book| {
            spend::reserve(
                book,
                caps,
                &mut plan.settings,
                plan.profile.as_deref(),
                spend::now(),
            )
        })
        .transpose()
        .map_err(anyhow::Error::msg)?;
    let schema = brief::schema();
    let answer = match plan.settings.answer {
        AnswerMode::Tools => "\n\nAnswer every reply by calling the tool `act` with that object.",
        AnswerMode::Json | AnswerMode::JsonSchema => {
            "\n\nAnswer every reply with that one JSON object and nothing else."
        }
    };
    let chat: Box<dyn Chat> = Box::new(DeckChat::new(
        plan.settings.clone(),
        credentials,
        format!("{system}{answer}"),
        schema,
    ));
    Ok(Reached { chat, booked })
}

/// What `format`'s games in `dir` said, and the files named, as text for
/// the model.
fn games_text(
    dir: &Path,
    format: Format,
    recent: usize,
    files: &[PathBuf],
) -> anyhow::Result<String> {
    use std::fmt::Write as _;
    let games = history::games(dir, format);
    let from = games.len().saturating_sub(recent);
    let mut out = String::new();
    if games.is_empty() {
        out.push_str("No game of this format is recorded yet.\n");
    }
    for game in &games[from..] {
        let _ = writeln!(out, "{}", game.told());
    }
    let mut told = 0;
    for path in files {
        let text =
            std::fs::read_to_string(path).with_context(|| format!("reading {}", path.display()))?;
        let take: String = text
            .chars()
            .take(GAMES_FILE_CHARS.min(GAMES_CHARS - told))
            .collect();
        told += take.chars().count();
        let name = path
            .file_name()
            .map_or_default(|n| n.to_string_lossy().into_owned());
        let _ = write!(out, "\n{name}:\n{}\n", take.replace("```", "'''"));
        if told >= GAMES_CHARS {
            break;
        }
    }
    Ok(out)
}

/// The newest version of `format`'s deck in `dir` to improve: its rows,
/// its note and its games, and its number.
fn base_of(dir: &Path, format: Format, improve: &ImproveArgs) -> anyhow::Result<(Base, u32)> {
    let version = history::versions(dir, format).pop().ok_or_else(|| {
        anyhow!(
            "there is no {} deck in {} to improve",
            format.as_str(),
            dir.display()
        )
    })?;
    let rows = file::load(&version.deck, format).map_err(anyhow::Error::msg)?;
    let record = version.read_record().map_err(anyhow::Error::msg)?;
    let games = games_text(dir, format, improve.recent, &improve.games)?;
    Ok((
        Base {
            rows,
            note: record.note,
            games,
        },
        version.number,
    ))
}

/// What every model of `chain` spent.
fn spent(chain: &Chain) -> Spend {
    let mut all = Spend::default();
    for tally in chain.tallies() {
        let tally = tally
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner)
            .clone();
        all.calls += tally.calls;
        all.tokens += tally.spend_tokens();
        if let Some(usd) = tally.spend_usd() {
            *all.usd.get_or_insert(0.0) += usd;
        }
    }
    all
}

/// Settles every reservation now; one the book cannot take stays counted
/// in full.
fn settle(booked: &mut [Booked]) {
    for book in booked {
        if let Err(why) = book.settle(spend::now()) {
            say!("the reservation stays counted in full: {why}");
        }
    }
}

fn report_handoffs(chain: &Chain) {
    let handed = chain
        .said
        .lock()
        .unwrap_or_else(std::sync::PoisonError::into_inner)
        .clone();
    for line in handed {
        say!("{line}");
    }
}

/// The replies a ranked AI's model has for one look at its deck.
const LOOK_ROUNDS: u32 = 24;

/// Has the model behind `profile` look at one of its account's decks at
/// Central ([`DeckJob`]): the job of `deck improve`, over the cards the
/// account's administrator lets it put in, with the administrator's
/// guidelines after the task's own rules.
///
/// # Errors
/// No model that can be reached, or no deck that passes.
pub async fn look(
    profile: String,
    config: Option<PathBuf>,
    ledger: Option<PathBuf>,
    job: DeckJob,
    keys: Arc<dyn KeyStore>,
) -> anyhow::Result<work::Made> {
    let improve = Job::Improve(u32::from(job.most) * 2);
    let mut system = brief::system(job.format, improve, LOOK_ROUNDS, job.league);
    system.push_str("\n\n");
    system.push_str(&change::told(&job.rules, job.most));
    if let Some(text) = &job.guidance {
        system.push_str(&baylee_seat::llm::prompt::guided(text));
    }
    let args = ModelArgs {
        at: Where {
            format: job.format.as_str().to_owned(),
            dir: PathBuf::new(),
            facts: None,
            exclude: None,
        },
        ranked_account: None,
        profile: Some(profile),
        mind: None,
        config,
        ledger,
        effort: None,
        fallback_profiles: Vec::new(),
        no_fallback: false,
        rounds: LOOK_ROUNDS,
        reply_secs: 300,
    };
    let (chain, mut booked) = chain_of(&args, &system, &|name| std::env::var(name).ok(), &*keys)?;
    let checker = Checker::new(&job.facts).excluding(&change::forbidden(&job.rules));
    let now = facts::now_utc();
    let pool = change::pool_within(&job.rules, &checker, job.format, &now);
    let task = Task {
        format: job.format,
        job: improve,
        rounds: LOOK_ROUNDS,
        reply: Duration::from_secs(args.reply_secs),
        base: Some(job.base),
        now,
    };
    let mut log = |line: &str| tracing::info!("{line}");
    let made = work::run(&chain, &checker, &pool, &task, &mut log).await;
    report_handoffs(&chain);
    settle(&mut booked);
    made.map_err(anyhow::Error::msg)
}

async fn model_deck(
    args: &ModelArgs,
    improve: Option<&ImproveArgs>,
    env: &dyn Fn(&str) -> Option<String>,
    keys: &dyn KeyStore,
) -> anyhow::Result<()> {
    let format = format_of(&args.at.format)?;
    let facts = load_facts(&args.at)?;
    let exclusion = load_exclusion(&args.at)?;
    let checker = Checker::new(&facts).excluding(&exclusion.clone().unwrap_or_default().cards);
    let now = facts::now_utc();
    let pool = Pool::of(&checker, format, &now);
    anyhow::ensure!(
        !pool.is_empty(),
        "the {} pool is empty under the facts from {}",
        format.as_str(),
        facts.gateway
    );
    let (job, base, parent) = match improve {
        None => (Job::Build, None, None),
        Some(improve) => {
            let (base, number) = base_of(&args.at.dir, format, improve)?;
            (Job::Improve(improve.most), Some(base), Some(number))
        }
    };
    let rank = player_league(args.ranked_account.clone(), format).await?;
    let system = brief::system(format, job, args.rounds, rank);
    let (chain, mut booked) = chain_of(args, &system, env, keys)?;
    let task = Task {
        format,
        job,
        rounds: args.rounds,
        reply: Duration::from_secs(args.reply_secs.max(1)),
        base,
        now: now.clone(),
    };
    let mut log = |line: &str| say!("{line}");
    let made = work::run(&chain, &checker, &pool, &task, &mut log).await;
    report_handoffs(&chain);
    let made = match made {
        Ok(made) => made,
        Err(why) => {
            settle(&mut booked);
            bail!(why);
        }
    };
    if improve.is_some() && made.removed.is_empty() && made.added.is_empty() {
        settle(&mut booked);
        say!("kept the current deck");
        return Ok(());
    }
    let who = chain.current().map_or_default(Chat::who);
    let mut record = Record {
        made: now.clone(),
        name: made.rows.name.clone(),
        how: if improve.is_some() {
            "improve"
        } else {
            "build"
        }
        .into(),
        model: Some(who.model),
        profile: who.profile,
        effort: who.effort,
        parent,
        removed: made.removed.clone(),
        added: made.added.clone(),
        excluded: excluded(exclusion.as_ref()),
        note: made.note.clone(),
        spend: Some(Spend {
            rounds: made.rounds,
            ..spent(&chain)
        }),
        ..Record::default()
    };
    let saved = save_version(
        &args.at.dir,
        format,
        &made.rows,
        &checker,
        &now,
        &mut record,
    );
    settle(&mut booked);
    let saved = saved?;
    say!(
        "«{}» is version {} of the {} deck, after {} replies: {}",
        made.rows.name,
        saved.number,
        format.as_str(),
        made.rounds,
        saved.deck.display()
    );
    if !made.removed.is_empty() || !made.added.is_empty() {
        say!(
            "out: {}; in: {}",
            made.removed.join(", "),
            made.added.join(", ")
        );
    }
    say!("its note: {}", made.note);
    Ok(())
}
