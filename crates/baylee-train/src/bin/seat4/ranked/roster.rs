//! One immutable pilot can serve several accounts with the same policy.
//! Each ranked runner owns its sign-in, deck shelf and matches. Each match
//! constructs its own `NetPlayer4` and recurrent state in `NetPilot::fly`.
use super::{Pilot, RankedArgs};
use anyhow::{Context as _, ensure};
use baylee_seat::{ranked::cli, stop::Stoppers};
use std::{path::PathBuf, sync::Arc, time::Duration};
use tokio::task::JoinSet;

pub(super) fn accounts(primary: &RankedArgs, extra: &[String]) -> anyhow::Result<Vec<RankedArgs>> {
    let mut list = vec![primary.clone()];
    if extra.is_empty() {
        return Ok(list);
    }
    ensure!(
        extra.len().is_multiple_of(2) && extra.len() <= 30,
        "expected up to 15 additional handle and state pairs"
    );
    ensure!(
        primary.transcripts.is_none() && primary.decks.is_none() && primary.games.is_none(),
        "a shared runner uses per-account state defaults and no game limit"
    );
    for pair in extra.as_chunks::<2>().0 {
        let mut account = primary.clone();
        account.account.clone_from(&pair[0]);
        account.state = Some(PathBuf::from(&pair[1]));
        list.push(account);
    }
    // Reject aliases and parent-child overlap before any account signs in.
    let mut roots = Vec::new();
    let mut names = std::collections::BTreeSet::new();
    for account in &list {
        ensure!(
            !account.account.trim().is_empty() && names.insert(account.account.to_lowercase()),
            "duplicate or empty account"
        );
        let dir = account.state.as_ref().context("missing account state")?;
        let path = dir.canonicalize().context("resolve account state")?;
        ensure!(
            path.is_dir() && *dir == path,
            "use a canonical account directory"
        );
        for entry in path.read_dir()? {
            ensure!(!entry?.file_type()?.is_symlink(), "linked account state");
        }
        ensure!(
            roots
                .iter()
                .all(|other: &PathBuf| !path.starts_with(other) && !other.starts_with(&path)),
            "account directories overlap"
        );
        roots.push(path);
    }
    Ok(list)
}

async fn resolve_all(list: &mut [RankedArgs]) -> anyhow::Result<()> {
    let mut ids = std::collections::BTreeSet::new();
    for args in list {
        let kept = args.beneath(None, "account.json");
        let id =
            baylee_seat::ranked::resolve(&args.endpoint()?, &args.account, kept.as_deref()).await?;
        ensure!(
            ids.insert(id),
            "different names resolve to the same ranked account"
        );
        args.account = uuid::Uuid::from_bytes(id).to_string();
    }
    Ok(())
}

async fn serve(
    args: RankedArgs,
    pilot: Arc<dyn Pilot>,
    mut stop: Stoppers,
    mut shutdown: Stoppers,
) -> anyhow::Result<()> {
    // A broken shared credential can fail for every account. Never retry
    // the whole roster within Central's hourly refusal window.
    let delay = Duration::from_hours(1);
    loop {
        if cli::run_armed(&args, Arc::clone(&pilot), stop)
            .await
            .is_ok()
        {
            return Ok(());
        }
        pilot.ready().map_err(anyhow::Error::msg)?;
        eprintln!(
            "ranked runner for {} stopped with an error, retrying in {delay:?}",
            args.account
        );
        stop = Stoppers::arm();
        tokio::select! {
            biased;
            _ = shutdown.stopped() => return Ok(()),
            () = tokio::time::sleep(delay) => {}
        }
    }
}

pub(super) async fn run(mut list: Vec<RankedArgs>, pilot: Arc<dyn Pilot>) -> anyhow::Result<()> {
    if let [only] = list.as_slice() {
        return cli::run(only, pilot).await;
    }
    cli::set_up_process();
    let mut early = Stoppers::arm();
    let listeners: Vec<_> = list
        .iter()
        .map(|_| (Stoppers::arm(), Stoppers::arm()))
        .collect();
    tokio::select! {
        biased;
        _ = early.stopped() => return Ok(()),
        result = resolve_all(&mut list) => result?,
    }
    let mut tasks = JoinSet::new();
    for (account, (stop, shutdown)) in list.into_iter().zip(listeners) {
        tasks.spawn(serve(account, Arc::clone(&pilot), stop, shutdown));
    }
    let mut outcome = Ok(());
    while let Some(joined) = tasks.join_next().await {
        // A failing task must not abort a game on a different account.
        if let Err(error) = joined.context("ranked account task").and_then(|done| done) {
            eprintln!("ranked account task exited with an error");
            outcome = Err(error);
        }
    }
    outcome
}

#[cfg(test)]
mod tests {
    use super::{accounts, resolve_all};
    use crate::ranked::Args;
    use clap::Parser as _;

    #[test]
    fn aliases_of_one_uuid_fail_before_exchange() {
        let account = Args::try_parse_from([
            "ranked",
            "--account",
            "00000000-0000-7000-8000-000000000001",
            "--token-key",
            "unused",
            "--model",
            "unused",
        ])
        .unwrap()
        .ranked;
        let mut list = [account.clone(), account];
        list[1].account = list[1].account.replace('-', "");
        let runtime = tokio::runtime::Builder::new_current_thread()
            .build()
            .unwrap();
        let error = runtime.block_on(resolve_all(&mut list)).unwrap_err();
        assert!(error.to_string().contains("same ranked account"));
    }

    #[test]
    fn account_state_is_separate_and_settings_are_preserved() {
        let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
            .canonicalize()
            .unwrap();
        let first = root.join("src");
        let second = root.join("examples");
        let mut args = Args::try_parse_from([
            "ranked",
            "--account",
            "a",
            "--token-key",
            "test",
            "--model",
            "unused",
            "--no-carousel",
            "--state",
            first.to_str().unwrap(),
            "--share-account",
            "b",
            second.to_str().unwrap(),
        ])
        .unwrap();
        let list = accounts(&args.ranked, &args.share_account).unwrap();
        assert_eq!(list.len(), 2);
        assert_eq!(list[1].account, "b");
        assert_eq!(list[1].state, Some(second));
        assert!(list.iter().all(|account| account.no_carousel));
        args.share_account[0] = "A".to_owned();
        assert!(accounts(&args.ranked, &args.share_account).is_err());
        args.share_account[0] = "b".to_owned();
        args.share_account[1] = first.to_str().unwrap().to_owned();
        assert!(accounts(&args.ranked, &args.share_account).is_err());
        args.share_account[1] = root.to_str().unwrap().to_owned();
        assert!(accounts(&args.ranked, &args.share_account).is_err());
    }
}
