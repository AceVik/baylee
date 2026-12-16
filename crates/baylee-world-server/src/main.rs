//! Run the Adventure zone worker.

#![deny(unsafe_code)]

mod hosting;

use std::{env, path::Path, process::ExitCode, time::Duration};

use baylee_world_engine::{TICK_MILLIS, World};
use baylee_world_protocol::{VERSION, WorkerDown, WorkerUp, Zone};
use baylee_world_server::{Endpoint, Error, Link, shutdown};
use hosting::{Hosting, InvalidOrder};
use tokio::time::{Instant, MissedTickBehavior, interval_at, sleep, sleep_until};
use tracing_subscriber::{
    Layer as _, filter::Targets, layer::SubscriberExt, util::SubscriberInitExt,
};

const HELP: &str = "baylee-world-server [--check-content | --help]
Host Adventure regions over an outbound connection to the gateway.
  BAYLEE_WORLD_GATEWAY   gateway origin (default ws://127.0.0.1:28766)
  BAYLEE_WORLD_TOKEN     required bearer, from the environment only
  BAYLEE_WORLD_CONTENT   path to a version 1, 2 or 3 package (default bundled Sonnenhain)
  BAYLEE_WORLD_CAPACITY  simultaneous regions (default all)
  BAYLEE_WORLD_LOG       error, warn, info, debug or trace (default info)
--check-content validates the package and prints its digest without connecting.";

const PULSE: Duration = Duration::from_secs(2);
const MAX_SILENCE: Duration = Duration::from_secs(8);
const STEP: Duration = Duration::from_millis(TICK_MILLIS);

struct Settings {
    world: World,
    capacity: u8,
    gateway: Endpoint,
}

type Failure = Box<dyn std::error::Error>;

impl Settings {
    fn read(world: World) -> Result<Self, Failure> {
        let capacity = parse_capacity(&setting(
            "BAYLEE_WORLD_CAPACITY",
            &Zone::ALL.len().to_string(),
        )?)?;
        let origin = setting("BAYLEE_WORLD_GATEWAY", "ws://127.0.0.1:28766")?;
        let token = env::var("BAYLEE_WORLD_TOKEN").map_err(|_| "missing BAYLEE_WORLD_TOKEN")?;
        let gateway = Endpoint::new(&origin, &format!("/world/worker?version={VERSION}"), &token)?;
        Ok(Self {
            world,
            capacity,
            gateway,
        })
    }
}

fn parse_capacity(value: &str) -> Result<u8, Failure> {
    value
        .parse::<u8>()
        .ok()
        .filter(|&n| n > 0 && usize::from(n) <= Zone::ALL.len())
        .ok_or_else(|| format!("BAYLEE_WORLD_CAPACITY must be 1 to {}", Zone::ALL.len()).into())
}

fn setting(name: &str, fallback: &str) -> Result<String, Failure> {
    match env::var(name) {
        Ok(value) => Ok(value),
        Err(env::VarError::NotPresent) => Ok(fallback.to_owned()),
        Err(env::VarError::NotUnicode(_)) => Err(format!("{name} must be UTF-8").into()),
    }
}

#[derive(Debug, thiserror::Error)]
enum Interrupted {
    #[error("{0}")]
    Link(#[from] Error),
    #[error("{0}")]
    Invalid(#[from] InvalidOrder),
    #[error("realm heartbeat expired")]
    Silent,
}

async fn serve(config: &Settings, mut link: Link) -> Result<(), Interrupted> {
    let mut hosting = Hosting::new(&config.world, config.capacity);
    link.send(&WorkerUp::Hello {
        capacity: config.capacity,
        content: config.world.digest(),
    })
    .await?;
    tracing::info!(capacity = config.capacity, "worker online");
    let mut simulation = interval_at(Instant::now() + STEP, STEP);
    let mut beat = interval_at(Instant::now() + PULSE, PULSE);
    simulation.set_missed_tick_behavior(MissedTickBehavior::Delay);
    beat.set_missed_tick_behavior(MissedTickBehavior::Delay);
    let mut live_until = Instant::now() + MAX_SILENCE;
    loop {
        tokio::select! {
            biased;
            () = sleep_until(live_until) => return Err(Interrupted::Silent),
            _ = beat.tick() => link.send(&WorkerUp::Heartbeat).await?,
            _ = simulation.tick() => {
                for frame in hosting.tick() {
                    link.send(&frame).await?;
                }
            }
            received = link.recv::<WorkerDown>() => {
                if let Some(applied) = hosting.apply(&received?)? {
                    link.send(&applied).await?;
                }
                live_until = Instant::now() + MAX_SILENCE;
            }
        }
    }
}

async fn supervise(config: &Settings) -> Result<(), Interrupted> {
    let mut retry = Duration::from_secs(1);
    loop {
        let error = match config.gateway.connect().await {
            Ok(link) => {
                let start = Instant::now();
                let result = serve(config, link).await;
                if start.elapsed() >= MAX_SILENCE {
                    retry = Duration::from_secs(1);
                }
                match result {
                    Ok(()) => return Ok(()),
                    Err(error) => error,
                }
            }
            Err(error @ Error::Refused(400 | 401 | 403 | 426)) => return Err(error.into()),
            Err(error) => Interrupted::Link(error),
        };
        tracing::warn!(%error, delay_s = retry.as_secs(), "worker offline, releasing all assignments");
        sleep(retry).await;
        retry = (retry * 2).min(Duration::from_secs(30));
    }
}

async fn run() -> Result<(), Failure> {
    let mut args = env::args_os().skip(1);
    let check = match (args.next(), args.next()) {
        (None, None) => false,
        (Some(flag), None) if flag == "--help" || flag == "-h" => {
            println!("{HELP}");
            return Ok(());
        }
        (Some(flag), None) if flag == "--check-content" => true,
        _ => return Err(HELP.into()),
    };
    let world = if let Some(path) = env::var_os("BAYLEE_WORLD_CONTENT") {
        World::load(Path::new(&path))?
    } else {
        World::builtin()?
    };
    if check {
        print!("SHA-256 {}", world.digest());
        for &zone in world.regions() {
            let label = format!("{zone:?}").to_ascii_lowercase();
            print!(" | {label} {}", world.zone(zone).npcs.len());
        }
        println!(" | quests {}", world.quests().len());
        return Ok(());
    }
    let level: tracing::Level = setting("BAYLEE_WORLD_LOG", "info")?
        .parse()
        .map_err(|_| "invalid BAYLEE_WORLD_LOG level")?;
    // Avoid enabling low-level HTTP or WebSocket logs, even in trace mode.
    let filter = Targets::new().with_target("baylee_world_server", level);
    tracing_subscriber::registry()
        .with(
            tracing_subscriber::fmt::layer()
                .with_writer(std::io::stderr)
                .with_filter(filter),
        )
        .try_init()?;
    let config = Settings::read(world)?;
    tracing::info!(digest = %config.world.digest(), version = VERSION, "validated world content");
    tokio::select! {
        result = shutdown() => result?,
        result = supervise(&config) => result?,
    }
    Ok(())
}

#[tokio::main(flavor = "current_thread")]
async fn main() -> ExitCode {
    match run().await {
        Ok(()) => ExitCode::SUCCESS,
        Err(error) => {
            eprintln!("baylee-world-server: {error}");
            ExitCode::FAILURE
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn operator_can_offer_every_supported_capacity() {
        for n in 1..=Zone::ALL.len() {
            assert_eq!(usize::from(parse_capacity(&n.to_string()).unwrap()), n);
        }
        for invalid in ["", "-1", "0", "256", "4.5", "all"] {
            assert!(parse_capacity(invalid).is_err());
        }
        assert!(parse_capacity(&(Zone::ALL.len() + 1).to_string()).is_err());
    }
}
