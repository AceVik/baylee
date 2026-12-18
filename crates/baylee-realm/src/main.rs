//! Single trusted Adventure coordinator. Both ends dial the gateway. This
//! process alone owns the progression database and grants simulation leases.
//! Deliberately single-writer: state transitions cannot interleave across awaits.
#![forbid(unsafe_code)]
mod assignment;
mod behaviour;
mod chat;
mod encounters;
mod friends;
mod groups;
mod guild;
mod player;
mod progression;
mod realm;
mod story;
mod trades;
mod zones;

use std::path::Path;
use std::time::Duration;

use baylee_realm_store::Store;
use baylee_world_engine::World;
use baylee_world_protocol::{GatewayIn, VERSION};
use baylee_world_server::{Endpoint, Link, shutdown};
use realm::Realm;
use tokio::time::{Instant, MissedTickBehavior};
use tracing::{error, info, warn};

#[derive(Debug, thiserror::Error)]
enum Fault {
    #[error("missing or invalid {0}")]
    Config(&'static str),
    #[error(transparent)]
    Transport(#[from] baylee_world_server::Error),
    #[error(transparent)]
    Storage(#[from] baylee_realm_store::Error),
}

fn env(name: &'static str) -> Result<String, Fault> {
    std::env::var(name).map_err(|_| Fault::Config(name))
}

#[tokio::main]
async fn main() -> std::process::ExitCode {
    // Whitelist service targets even under a verbose RUST_LOG. Socket and
    // database implementation traces can include sensitive frame contents.
    let log_level = std::env::var("BAYLEE_REALM_LOG").unwrap_or_else(|_| "info".into());
    let Ok(level) = log_level.parse::<tracing::Level>() else {
        eprintln!("invalid BAYLEE_REALM_LOG");
        return std::process::ExitCode::FAILURE;
    };
    tracing_subscriber::fmt()
        .with_env_filter(format!("off,baylee_realm={level}"))
        .with_writer(std::io::stderr)
        .init();
    match run().await {
        Ok(()) => std::process::ExitCode::SUCCESS,
        Err(e) => {
            error!(error=%e,"realm stopped");
            std::process::ExitCode::FAILURE
        }
    }
}

async fn run() -> Result<(), Fault> {
    let endpoint = Endpoint::new(
        &env("BAYLEE_WORLD_GATEWAY")?,
        &format!("/world/realm?version={VERSION}"),
        &env("BAYLEE_REALM_TOKEN")?,
    )?;
    let content = match std::env::var_os("BAYLEE_WORLD_CONTENT") {
        Some(path) => World::load(Path::new(&path)),
        None => World::builtin(),
    }
    .map_err(|e| {
        error!(error=%e,"invalid content pack");
        Fault::Config("BAYLEE_WORLD_CONTENT")
    })?;
    let db = Store::connect(&env("DATABASE_URL")?).await?;
    let mut writer = story::Writer::configured();
    let mut rallies = player::Rallies::default();
    info!(version=VERSION,digest=%content.digest(),"realm ready to connect");
    let stopping = shutdown();
    tokio::pin!(stopping);
    let mut pause = 1_u64;
    loop {
        let start = Instant::now();
        tokio::select! {
            result=&mut stopping=>return result.map_err(|_|Fault::Config("shutdown signal")),
            result=serve(&endpoint,&content,&db,&mut writer,&mut rallies)=> {
                if let Err(failure)=result {
                    warn!(error=%failure, "realm link lost, reconnecting from durable state");
                }
            }
        }
        if start.elapsed() > Duration::from_secs(30) {
            pause = 1;
        }
        tokio::select! {
            result=&mut stopping=>return result.map_err(|_|Fault::Config("shutdown signal")),
            ()=tokio::time::sleep(Duration::from_secs(pause))=>{}
        }
        pause = (pause * 2).min(16);
    }
}

async fn serve(
    endpoint: &Endpoint,
    world: &World,
    db: &Store,
    writer: &mut story::Writer,
    rallies: &mut player::Rallies,
) -> Result<(), Fault> {
    let mut link = endpoint.connect().await?;
    let mut realm = Realm::new(
        world,
        db,
        db.pending().await?,
        db.enemy_claims().await?,
        writer,
        rallies,
    )
    .await?;
    info!("coordinator connected to gateway");
    let mut tick = tokio::time::interval(Duration::from_millis(500));
    tick.set_missed_tick_behavior(MissedTickBehavior::Skip);
    loop {
        // Expiration precedes acceptance of any newly received worker frame.
        tokio::select! {
            biased;
            _=tick.tick()=>realm.tick(Instant::now()).await?,
            packet=link.recv::<GatewayIn>()=>realm.receive(packet?,Instant::now()).await?,
        }
        flush(&mut realm, &mut link).await?;
    }
}

async fn flush(realm: &mut Realm<'_>, link: &mut Link) -> Result<(), Fault> {
    for packet in realm.out.drain(..) {
        link.send(&packet).await?;
    }
    Ok(())
}
