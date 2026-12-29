//! `seat4 ranked`: Baylee AI's account in Ranked, the trained net flying
//! the ranked runner's seat (`baylee_seat::ranked`, `docs/trained-ai.md`
//! §"Baylee AI in Ranked (seat4 ranked)").
//!
//! The runner signs in with its runner token, offers the account's decks,
//! takes each match's admission and keeps its sessions as it does for the
//! house. [`NetPilot`] plays each match with one policy and depth selected
//! before the first offer. The net's recurrent memory is the game it saw from
//! its opening, so a socket that drops, an observation that fails, or a
//! first socket that opens mid-game (a runner that restarted) hands the seat
//! over ([`Piloted::HandOver`]), and the runner's house fallback plays the
//! rest, declared to the table as the house.
//!
//! The net itself declares nothing to the table: the wire has no kind for a
//! trained net (`v1::SeatMind`), and none is borrowed. People see Baylee AI
//! through Central's badge, kind `net`.
//!
//! **Where the net runs.** G3 measures the available devices on startup.
//! Older models default to CPU sessions per match. With `BAYLEE_EP` naming an
//! accelerator this build carries, the driver (`baylee_driver`) opens one net
//! for the whole process on it, strictly (a provider that does not start
//! stops the runner rather than playing on the CPU unseen), and every
//! match's player is built on that net ([`Engine::Driver`]).
//!
//! Nothing here is training data. The ranked path keeps no journal, no
//! decision audit and no report file; each match's transcript (the runner's,
//! under `--state`) gets one line of the net's counts, and standard output
//! one line a game, neither with a view, a card or a name in it.

pub mod flight;
mod roster;
#[cfg(test)]
mod tests;

use std::path::{Path, PathBuf};
use std::str::FromStr as _;
use std::sync::{Arc, Mutex, PoisonError};
use std::time::Duration;

use anyhow::{Context as _, ensure};
use baylee_account::ranked::ai::{AiKind, ranked_profile};
use baylee_core::ids::PlayerId;
use baylee_driver::{AcceleratorKind, GraphPrecision, HardwareConfig};
use baylee_protocol::v1::SeatMind;
use baylee_seat::bridge::Played;
use baylee_seat::link::Table as _;
use baylee_seat::ranked::cli::RankedArgs;
use baylee_seat::ranked::{Flight, Pilot, Piloted, Seat};
use baylee_seat::seat::{AnsweredCounts, Outcome};
use baylee_seat::{DeckList, Stats};
use baylee_train::cardstructure::{compat, digest};
use baylee_train::live4::{Brain4, LiveSeat4};
use baylee_train::netplay4::{BatchLimits4, BatchedNet4, CatalogPolicy4, NetPlayer4};
use clap::Parser as _;
use flight::Flown;

/// The account key's family for a trained net (Central's `AiKind::Net`).
pub const FAMILY: &str = "net";

/// The runner's key for the net as Central's administrator holds it for
/// the account: `net:<label>`, a key that names the account's mind and not
/// one export, so the account keeps its rating as the champion moves on.
///
/// # Errors
/// A label Central would not take.
pub fn profile_for(label: &str) -> anyhow::Result<String> {
    let profile = format!("{FAMILY}:{label}");
    ensure!(
        ranked_profile(&profile),
        "`{profile}` is no key Central takes: a lowercase label of letters, digits, `_`, `.` and `-`"
    );
    Ok(profile)
}

/// The trained net flying an AI account's seats.
pub struct NetPilot {
    /// The export directory, canonical.
    model: PathBuf,
    /// The export's name (its directory's), for the records.
    label: String,
    /// The digest of its `net.pt`.
    sha256: String,
    /// The runner's key ([`profile_for`]).
    profile: String,
    /// The same policy for startup, every match, and the ranked records.
    policy: super::Policy,
    member_head: Option<PathBuf>,
    /// This build's cards it does not read as it was trained.
    unread: compat::Unread,
    /// Why it cannot take a game, once a load failed.
    broken: Mutex<Option<String>>,
    /// Where its steps run.
    engine: Engine,
}

/// Where the net's steps run.
enum Engine {
    /// A set of CPU sessions of its own for every match
    /// ([`NetPlayer4::load_with`]), loaded as the match begins.
    Cpu,
    /// One net for the whole process on the accelerator `BAYLEE_EP` names,
    /// opened by the driver; every match's player is built on it
    /// ([`NetPlayer4::shared`]) and their steps queue for its calls.
    Driver {
        net: Arc<BatchedNet4>,
        accelerator: AcceleratorKind,
        pool: Option<LivePool>,
    },
}

struct LivePool {
    memory: baylee_driver::SharedSessionPool4<baylee_train::netplay4::LiveMemory4>,
    permits: tokio::sync::Semaphore,
}

/// Rows one call of the shared net takes at most: the matches the runner
/// plays at once on the laptop (Central's `max_games` for the account).
const ROWS_PER_CALL: usize = 4;

impl Engine {
    /// G3 defaults to measuring both lanes before accepting games. Older
    /// models keep the per-match CPU default. Explicit providers stay pinned.
    fn from_env(
        selected: &super::model_selection::Selected,
        policy: &super::Policy,
    ) -> anyhow::Result<Self> {
        let model = selected.model.as_path();
        let swap = std::env::var_os("BAYLEE_LIVE_SWAP_DIR");
        let raw = match std::env::var("BAYLEE_EP") {
            Ok(raw) => raw,
            Err(std::env::VarError::NotPresent) => String::new(),
            Err(err) => return Err(err).context("BAYLEE_EP"),
        };
        let accelerator = if raw.trim().is_empty() && !selected.uses_g3_depths() {
            AcceleratorKind::Cpu
        } else {
            AcceleratorKind::from_str(&raw)?
        };
        if accelerator == AcceleratorKind::Auto && selected.uses_g3_depths() {
            ensure!(swap.is_none(), "live paging requires explicit MIGraphX");
            super::check_live_encoder(model)?;
            let winner = BatchedNet4::load_g3_auto(
                model,
                BatchLimits4::for_rows(ROWS_PER_CALL),
                policy.catalog,
                &HardwareConfig {
                    accelerator,
                    ..HardwareConfig::default()
                },
                1,
                policy.thinking_steps,
            )?;
            eprintln!(
                "G3 auto {:?}, measured {:?}, rejected {}",
                winner.target,
                winner.measured,
                winner.rejected.len()
            );
            return Ok(Self::Driver {
                net: winner.model,
                accelerator: winner.target.provider,
                pool: None,
            });
        }
        let accelerator = accelerator.resolve_auto();
        if let Some(dir) = &swap {
            ensure!(
                accelerator == AcceleratorKind::MiGraphX && std::path::Path::new(dir).is_absolute(),
                "live paging requires MIGraphX and an absolute private directory"
            );
        }
        if accelerator == AcceleratorKind::Cpu {
            return Ok(Self::Cpu);
        }
        super::check_live_encoder(model)?;
        let hardware = HardwareConfig {
            accelerator,
            // The FP32 graph, as on the CPU: on the laptop's 780M through WebGPU
            // it chose as the CPU did at every one of 590 decisions of real
            // games (`hw_bench --mode parity`, 03.12.2026); an `fp16`
            // export beside it is not measured.
            precision: GraphPrecision::Fp32,
            graceful_cpu_fallback: false,
            ..HardwareConfig::default()
        };
        let limits = BatchLimits4::for_rows(ROWS_PER_CALL);
        let net = if accelerator == AcceleratorKind::MiGraphX {
            BatchedNet4::load_migraphx_g3(model, policy.catalog, &hardware, policy.thinking_steps)?
        } else if selected.uses_g3_depths() {
            BatchedNet4::load_g3_with_hardware(
                model,
                limits,
                policy.catalog,
                &hardware,
                1,
                policy.thinking_steps,
            )?
        } else {
            let net = BatchedNet4::load_with_hardware(model, limits, policy.catalog, &hardware, 1)?;
            net.open_lanes([0, policy.thinking_steps])?;
            net
        };
        let pool = if let Some(dir) = swap {
            let mut cfg = baylee_driver::MuxConfig4::new(
                dir.into(),
                NetPlayer4::shared(&net).live_memory_width(),
            );
            cfg.max_total_sessions = 512;
            cfg.max_hot_sessions = 64;
            cfg.max_hot_ram_bytes = 16 * 1024 * 1024;
            cfg.max_swap_file_bytes = 384 * 1024;
            cfg.max_uncompressed_bytes = 384 * 1024;
            cfg.zeroize_on_evict = true;
            cfg.hardware = hardware;
            // Even the largest supported FP32 state fits sixteen times.
            // No socket waits or minimum think delays occupy a hot slot.
            Some(LivePool {
                memory: baylee_driver::SharedSessionPool4::new(cfg)?,
                permits: tokio::sync::Semaphore::new(16),
            })
        } else {
            None
        };
        Ok(Self::Driver {
            net,
            accelerator,
            pool,
        })
    }

    /// The provider's name, for the start log and the records.
    const fn name(&self) -> &'static str {
        match self {
            Self::Cpu => "cpu",
            Self::Driver { accelerator, .. } => accelerator.as_str(),
        }
    }
}

impl NetPilot {
    /// Resolve and check the policy and graphs before the first offer.
    fn new(args: &Args) -> anyhow::Result<Self> {
        ensure!(
            args.strict_raw_policy || args.strict_member_head.is_none(),
            "member head requires strict raw policy"
        );
        let profile = profile_for(&args.net_label)?;
        let selected = super::model_selection::Selected::fixed(&args.model)?;
        let compared = compat::compare(&selected.model).context("compare the model's catalog")?;
        let catalog = if digest(&compared.model)? == digest(&compared.compiled)? {
            CatalogPolicy4::Exact
        } else if compared.report.holds() {
            CatalogPolicy4::Superset
        } else {
            CatalogPolicy4::Drift
        };
        let unread = compat::Unread::of(&compared);
        drop(compared);
        ensure!(
            !args.strict_raw_policy || catalog == CatalogPolicy4::Exact,
            "strict raw requires the exact compiled card catalog"
        );
        let policy = args.policy(catalog, selected.uses_g3_depths());
        let engine =
            Engine::from_env(&selected, &policy).context("open the net where BAYLEE_EP says")?;
        let first = match &engine {
            Engine::Cpu => {
                let mut brain =
                    super::load_brain(&policy, &selected.model).context("load the net")?;
                brain
                    .prepare_duel_graphs()
                    .context("open the ranked CPU graphs")?;
                brain
            }
            Engine::Driver { net, .. } => super::configure_brain(&policy, NetPlayer4::shared(net))?,
        };
        drop(seat_core(
            first,
            policy.raw,
            args.strict_member_head.as_deref(),
            DeckList::default(),
            PlayerId::new(0),
        )?);
        Ok(Self {
            model: selected.model,
            label: selected.label,
            sha256: selected.model_sha256,
            profile,
            policy,
            member_head: args.strict_member_head.clone(),
            unread,
            broken: Mutex::new(None),
            engine,
        })
    }

    /// What the runner's start log says of the net.
    #[must_use]
    pub fn told(&self) -> String {
        if self.policy.raw {
            return format!(
                "seat4 {}: net {} (net.pt {}) strict raw greedy, exact catalog, depth {} on {}. Failures abort without runner house fallback",
                baylee_build::short(),
                self.label,
                &self.sha256[..12.min(self.sha256.len())],
                self.policy.thinking_steps,
                self.engine.name(),
            );
        }
        let reads = match self.policy.catalog {
            CatalogPolicy4::Exact => "this build's own catalog".to_owned(),
            CatalogPolicy4::Superset => format!(
                "an older export on a newer catalog (superset, {} cards appended)",
                self.unread.appended.len()
            ),
            CatalogPolicy4::Drift => format!(
                "an older export on a newer catalog (drift, {} cards withdrawn, {} appended)",
                self.unread.withdrawn.len(),
                self.unread.appended.len()
            ),
        };
        format!(
            "seat4 {}: the net {} (net.pt {}) at depth {} with the measured rule groups, greedy; {reads}; {}",
            baylee_build::short(),
            self.label,
            &self.sha256[..12.min(self.sha256.len())],
            self.policy.thinking_steps,
            match &self.engine {
                Engine::Cpu => "on the CPU, sessions of its own for every match".to_owned(),
                Engine::Driver { .. } => format!(
                    "on {} through the driver, one net for every match",
                    self.engine.name()
                ),
            },
        )
    }

    /// Cards of `deck` the net does not read as it was trained, by name.
    fn unread_in(&self, deck: &DeckList) -> Vec<String> {
        let mut names: Vec<String> = deck
            .main
            .iter()
            .chain(&deck.commanders)
            .chain(&deck.sideboard)
            .filter(|card| self.unread.contains(card.card.get()))
            .filter_map(|card| baylee_cards::by_index(card.card).map(|c| c.name().to_owned()))
            .collect();
        names.sort();
        names.dedup();
        names
    }

    fn break_with(&self, why: &str) {
        *self.broken.lock().unwrap_or_else(PoisonError::into_inner) = Some(why.to_owned());
    }

    /// What a match's records say of how the net played it.
    fn record<B: Brain4>(
        &self,
        core: &LiveSeat4<B>,
        rule_refs_left_out: u64,
        own_unread: &[String],
        flown: &str,
    ) -> serde_json::Value {
        serde_json::json!({
            "build": baylee_build::short(),
            "model": self.label,
            "model_sha256": self.sha256,
            "profile": self.profile,
            "thinking_steps": self.policy.thinking_steps,
            "rule_groups": self.policy.tactics_rules,
            "catalog": self.policy.catalog,
            "engine": self.engine.name(),
            "strict_raw": self.policy.raw,
            "member_head":core.member_counts().map(|(choices,ties)| serde_json::json!({
                "onnx_sha256":baylee_train::live4::MEMBER_GRAPH_SHA256,
                "choices":choices,"top_score_ties":ties,"tie_break":"last_maximum_in_menu_order"
            })),
            "flown": flown,
            "turns": core.turn(),
            "rule_refs_left_out": rule_refs_left_out,
            "own_cards_unread": own_unread,
            "report": core.report(),
        })
    }
}

/// The seat `brain` plays as at `seat` with `deck`: opening required, and
/// with `strict_raw` the raw net alone, its member head bound from
/// `member_head`.
fn seat_core(
    brain: NetPlayer4,
    strict_raw: bool,
    member_head: Option<&Path>,
    deck: DeckList,
    seat: PlayerId,
) -> anyhow::Result<LiveSeat4<NetPlayer4>> {
    let mut core = LiveSeat4::new(brain, deck, seat);
    core.require_opening();
    if strict_raw {
        core.require_strict_raw();
    }
    if let Some(path) = member_head {
        core.enable_strict_member_head(path)?;
    }
    Ok(core)
}

impl Pilot for NetPilot {
    /// Never sent: the wire has no kind for a trained net, and the seat
    /// declares nothing rather than something it is not.
    fn declared(&self) -> SeatMind {
        SeatMind::default()
    }

    fn kind(&self) -> AiKind {
        AiKind::Net
    }

    fn profile(&self) -> String {
        self.profile.clone()
    }

    fn ready(&self) -> Result<(), String> {
        self.broken
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .as_ref()
            .map_or(Ok(()), |why| Err(why.clone()))
    }

    fn fly<'a>(&'a self, seat: Seat<'a>) -> Flight<'a> {
        Box::pin(async move {
            let match_id = uuid::Uuid::from_bytes(seat.link.assignment().match_id);
            let strict_raw = self.policy.raw;
            let member_head = self.member_head.clone();
            let me = PlayerId::new(seat.link.assignment().seat);
            let deck = seat.deck.bridge.list.clone();
            let own_unread = self.unread_in(&deck);
            let loaded = match &self.engine {
                Engine::Cpu => {
                    let model = self.model.clone();
                    let policy = self.policy.clone();
                    tokio::task::spawn_blocking(move || {
                        seat_core(
                            super::load_brain(&policy, &model)?,
                            strict_raw,
                            member_head.as_deref(),
                            deck,
                            me,
                        )
                    })
                    .await
                }
                Engine::Driver { net, .. } => Ok(super::configure_brain(
                    &self.policy,
                    NetPlayer4::shared(net),
                )
                .and_then(|brain| seat_core(brain, strict_raw, member_head.as_deref(), deck, me))),
            };
            let Ok(Ok(mut core)) = loaded else {
                let why = "the net's model could not be loaded";
                self.break_with(why);
                seat.transcript.write_value(
                    &serde_json::json!({ "net": { "model": self.label, "failure": why,
                        "thinking_steps": self.policy.thinking_steps } }),
                );
                return failure(strict_raw, why.to_owned());
            };
            if !own_unread.is_empty() {
                eprintln!(
                    "match {match_id}: {} cards of the deck are read by their summary alone, \
                     not as the net was trained: {}",
                    own_unread.len(),
                    own_unread.join(", ")
                );
            }
            let pace = flight::Pace {
                min_think: seat.play.min_think,
                room_check: seat.play.room_check,
            };
            let flown = if let Engine::Driver {
                pool: Some(pool), ..
            } = &self.engine
            {
                let mut paging = baylee_train::live4::LivePaging4::new(pool.memory.clone());
                flight::fly_with(
                    &mut *seat.link,
                    &mut core,
                    pace,
                    &mut *seat.transcript,
                    Some(&pool.permits),
                    |core, bytes| tokio::task::block_in_place(|| paging.hear(core, bytes)),
                )
                .await
            } else {
                flight::fly(&mut *seat.link, &mut core, pace, &mut *seat.transcript).await
            };
            let how = match &flown {
                Ok(Flown::Ended) => "ended",
                Ok(Flown::Closed) => "closed",
                Ok(Flown::HandOver(_)) => "handed_over",
                Err(_) => "no_seat",
            };
            let left_out = core.brain().rule_refs_left_out();
            let record = self.record(&core, left_out, &own_unread, how);
            seat.transcript
                .write_value(&serde_json::json!({ "net": &record }));
            println!(
                "{}",
                serde_json::json!({ "phase": "ranked-game", "match": match_id, "net": record })
            );
            Ok(match flown? {
                Flown::Ended | Flown::Closed => {
                    Piloted::Played(Box::new(played(&core, me, seat.link.dials())))
                }
                Flown::HandOver(why) => return failure(strict_raw, why),
            })
        })
    }
}

fn failure(strict_raw: bool, why: String) -> anyhow::Result<Piloted> {
    if strict_raw {
        anyhow::bail!("strict raw ranked seat stopped without house handover: {why}");
    }
    Ok(Piloted::HandOver(why))
}

/// The runner's account of a game the net played to its end.
fn played<B: Brain4>(core: &LiveSeat4<B>, me: PlayerId, dials: u32) -> Played {
    let report = core.report();
    let count = |n: u64| u32::try_from(n).unwrap_or(u32::MAX);
    let stats = Stats {
        questions: count(report.answers),
        answered: AnsweredCounts {
            // The net's policy, raw or under its tactical layer.
            mind: count(report.neural_answers + report.search_answers + report.tactical_answers),
            // The runtime's own fallbacks and the live draw rule.
            house: count(
                report
                    .fallback_answers
                    .saturating_sub(report.tactical_answers),
            ),
            standing: count(report.forced_answers),
            least: 0,
        },
        turns: core.turn(),
        outcome: core.game_result().map(|result| match result.winner {
            None => Outcome::Draw,
            Some(winner) if winner.includes(me, None) => Outcome::Won,
            Some(_) => Outcome::Lost,
        }),
        ..Stats::default()
    };
    Played {
        stats,
        result: core.game_result().copied(),
        dials,
        fallbacks: Vec::new(),
        reports: None,
    }
}

#[derive(clap::Parser)]
#[command(
    name = "seat4 ranked",
    bin_name = "seat4 ranked",
    about = "Baylee AI's account in Ranked: the trained net flies the ranked runner's seats"
)]
struct Args {
    #[command(flatten)]
    ranked: RankedArgs,
    /// Share a `MIGraphX` net and runner credential with another ranked account.
    /// Repeat with a distinct existing state directory for each account.
    #[arg(long, num_args=2, value_names=["HANDLE","STATE"], action=clap::ArgAction::Append)]
    share_account: Vec<String>,
    /// The exported checkpoint the net plays, read only (its `model*.onnx`,
    /// `model.onnx.json`, `card_structure.json` and `net.pt`).
    #[arg(long)]
    model: PathBuf,
    /// G3 supports 3 (default), 5, 7 or 11 steps. Older models default to
    /// the measured depth and support 1..=8.
    #[arg(long, value_parser = clap::value_parser!(u8).range(1..=11))]
    thinking_steps: Option<u8>,
    /// The account key's label: Central holds the account as
    /// `net:<label>`. A key for the account, not for one export, so the
    /// account keeps its rating as the champion moves on; the export's own
    /// name goes into every match's record.
    #[arg(long, default_value = "baylee")]
    net_label: String,
    /// Use only the raw net and proven unique rule actions; abort on failures.
    #[arg(long)]
    strict_raw_policy: bool,
    /// Directory containing the catalog-bound E10 member manifest and graph.
    #[arg(long, requires = "strict_raw_policy")]
    strict_member_head: Option<PathBuf>,
}

impl Args {
    fn policy(&self, catalog: CatalogPolicy4, g3: bool) -> super::Policy {
        let mut policy = super::Policy {
            catalog,
            raw: self.strict_raw_policy,
            ..super::Policy::measured()
        };
        // The model validates explicit choices when opening the net.
        policy.thinking_steps =
            self.thinking_steps
                .unwrap_or(if g3 { 3 } else { policy.thinking_steps });
        if policy.raw {
            policy.tactics_rules.clear();
        }
        policy
    }
}

/// `seat4 ranked …`: the net loaded and checked first, then the ranked
/// runner, which arms the stop signals and does the rest
/// ([`baylee_seat::ranked::cli::run`]).
pub fn main() -> anyhow::Result<()> {
    let args = Args::parse_from(std::env::args_os().skip(1));
    let accounts = roster::accounts(&args.ranked, &args.share_account)?;
    if accounts.len() > 1 {
        ensure!(
            std::env::var("BAYLEE_EP").as_deref() == Ok("migraphx"),
            "--share-account requires BAYLEE_EP=migraphx"
        );
    }
    // The net plays where `BAYLEE_EP` says (`Engine::from_env`).
    let pilot = NetPilot::new(&args)?;
    eprintln!("{}", pilot.told());
    let runtime = tokio::runtime::Builder::new_multi_thread()
        .enable_all()
        .build()?;
    let done = runtime.block_on(roster::run(accounts, Arc::new(pilot)));
    runtime.shutdown_timeout(Duration::from_secs(5));
    done
}
