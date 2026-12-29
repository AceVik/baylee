//! The backup an administrator can order: the unit that makes it, and how that
//! one stands.
//!
//! Which unit it is, root says in `/etc/baylee/orders.env`; an order cannot name
//! one. The gateway starts no program, so it cannot ask systemd either: this
//! writes what systemd says of the unit beside the answers, once a minute
//! (`baylee-orders-state.timer`) and after each backup that was ordered.
use super::{Places, TAG, now, place};
use crate::{settings, sh};
use serde_json::{Value, json};
use std::{os::unix::fs::MetadataExt as _, path::Path, process::Command};

/// The unit where nobody names another.
const UNIT: &str = "baylee-backup.service";
/// What names it, in `orders.env`.
const NAMED: &str = "BAYLEE_ORDERS_BACKUP_UNIT";
/// What is remembered of the unit, since systemd forgets it with a restart of
/// the machine and with the next run.
const REMEMBERED: &str = "backup.json";

/// The unit that makes a backup; none where what stands in the file is no name
/// of one, or somebody else than root could have written it. Nothing is guessed
/// then.
pub(super) fn unit(etc: &Path) -> Option<String> {
    let path = etc.join("orders.env");
    let about = match std::fs::symlink_metadata(&path) {
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => return Some(UNIT.to_owned()),
        about => about.ok()?,
    };
    let own = about.uid() == rustix::process::geteuid().as_raw();
    if !about.is_file() || !own || about.mode() & 0o022 != 0 {
        sh::log(
            TAG,
            "orders.env is not a file of root's alone and is not read",
        );
        return None;
    }
    let named = settings::read(&path).into_iter().rev();
    let named = named.into_iter().find(|(key, _)| key == NAMED);
    let unit = named.map_or_else(|| UNIT.to_owned(), |(_, unit)| unit);
    if is_a_backup(&unit) {
        return Some(unit);
    }
    sh::log(TAG, &format!("{NAMED} names no baylee-backup unit"));
    None
}

/// `baylee-backup.service`, or `baylee-backup-<letters>.service`.
fn is_a_backup(unit: &str) -> bool {
    let name = unit
        .strip_suffix(".service")
        .and_then(|name| name.strip_prefix("baylee-backup"));
    name.is_some_and(|name| {
        name.is_empty()
            || name.strip_prefix('-').is_some_and(|kind| {
                !kind.is_empty() && kind.bytes().all(|b| b.is_ascii_lowercase())
            })
    })
}

/// How a unit stands, as systemd says it.
#[derive(Debug, PartialEq, Eq)]
pub(super) struct Stands {
    /// Since when it runs, in Unix seconds.
    pub(super) since: Option<u64>,
    /// When its last run began and ended, and whether that came to a good end.
    last: Option<(u64, u64, bool)>,
}

/// None where there is no such unit.
pub(super) fn stands(unit: &str) -> Option<Stands> {
    let said = sh::out_quiet(Command::new("systemctl").args([
        "show",
        unit,
        "--timestamp=unix",
        "--property=LoadState,ActiveState,Result,InactiveExitTimestamp,InactiveEnterTimestamp",
    ]))?;
    read(&said)
}

fn read(said: &str) -> Option<Stands> {
    let of = |key: &str| {
        said.lines()
            .find_map(|line| line.strip_prefix(key)?.strip_prefix('='))
            .unwrap_or_default()
    };
    if of("LoadState") != "loaded" {
        return None;
    }
    let moment = |key| of(key).strip_prefix('@')?.parse::<u64>().ok();
    let began = moment("InactiveExitTimestamp");
    let runs = matches!(
        of("ActiveState"),
        "activating" | "active" | "reloading" | "deactivating"
    );
    // While it runs nothing says how the run before it ended.
    let last = began
        .zip(moment("InactiveEnterTimestamp"))
        .filter(|(began, ended)| !runs && ended >= began)
        .map(|(began, ended)| (began, ended, of("Result") == "success"));
    Some(Stands {
        since: began.filter(|_| runs),
        last,
    })
}

/// Writes how the backup stands for the gateway to read.
pub(super) fn tell(places: &Places) {
    // The timer and an order may come at once: one of them is enough.
    let lock = places.state.join("backup.lock");
    let _ = std::fs::File::create_new(&lock);
    let Ok(_alone) = crate::reboot::hold(&lock) else {
        return;
    };
    let unit = unit(&places.etc);
    let stands = unit.as_deref().and_then(stands);
    let remembered = places.state.join(REMEMBERED);
    let before: Value = std::fs::read(&remembered)
        .ok()
        .and_then(|bytes| serde_json::from_slice(&bytes).ok())
        // Of the unit that is named now, or of none.
        .filter(|before: &Value| unit.is_some() && before["unit"].as_str() == unit.as_deref())
        .unwrap_or_else(|| json!({"unit": unit}));
    let mut last = before.clone();
    if let Some((began, ended, ok)) = stands.as_ref().and_then(|stands| stands.last) {
        last["ended"] = json!(ended);
        last["ok"] = json!(ok);
        last["secs"] = json!(ended - began);
        if ok {
            last["good"] = json!(ended);
        }
    }
    if last != before
        && let Err(e) = place(&remembered, &last, 0o600)
    {
        sh::log(TAG, &format!("the last backup cannot be remembered: {e}"));
    }
    let told = json!({
        "at": now(),
        "unit": stands.is_some(),
        "since": stands.and_then(|stands| stands.since),
        "ended": last["ended"],
        "ok": last["ok"],
        "secs": last["secs"],
        "good": last["good"],
    });
    if let Err(e) = place(&places.answers.join("backup.json"), &told, 0o644) {
        sh::log(TAG, &format!("nobody is told how the backup stands: {e}"));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The name is root's to give, and even so it is one of a backup.
    #[test]
    fn only_a_backup_s_unit_can_be_named() {
        for good in [
            "baylee-backup.service",
            "baylee-backup-voll.service",
            "baylee-backup-x.service",
        ] {
            assert!(is_a_backup(good), "{good}");
        }
        for bad in [
            "",
            "baylee-backup",
            "baylee-backup.timer",
            "baylee-backup-.service",
            "baylee-backup-Voll.service",
            "baylee-backup-voll-2.service",
            "baylee-backup-a.b.service",
            "baylee-backup@x.service",
            "baylee-backupper.service",
            "baylee-gateway.service",
            "ssh.service",
            "../baylee-backup.service",
            "baylee-backup.service ssh.service",
            "--now",
        ] {
            assert!(!is_a_backup(bad), "{bad}");
        }
    }

    #[test]
    fn a_file_somebody_else_may_write_names_nothing() {
        use std::os::unix::fs::PermissionsExt as _;
        let dir = tempfile::tempdir().unwrap();
        assert_eq!(unit(dir.path()).as_deref(), Some(UNIT));
        let path = dir.path().join("orders.env");
        let say = |text: &str, mode| {
            let _ = std::fs::remove_file(&path);
            std::fs::write(&path, text).unwrap();
            std::fs::set_permissions(&path, std::fs::Permissions::from_mode(mode)).unwrap();
            unit(dir.path())
        };
        let named = "BAYLEE_ORDERS_BACKUP_UNIT=baylee-backup-voll.service\n";
        assert_eq!(
            say(named, 0o644).as_deref(),
            Some("baylee-backup-voll.service")
        );
        assert_eq!(say(named, 0o664), None);
        assert_eq!(say(named, 0o646), None);
        assert_eq!(say("# nothing yet\n", 0o600).as_deref(), Some(UNIT));
        assert_eq!(say("BAYLEE_ORDERS_BACKUP_UNIT=ssh.service\n", 0o600), None);
        assert_eq!(say("BAYLEE_ORDERS_BACKUP_UNIT=\n", 0o600), None);
        std::fs::remove_file(&path).unwrap();
        std::os::unix::fs::symlink("/etc/hostname", &path).unwrap();
        assert_eq!(unit(dir.path()), None);
    }

    #[test]
    fn what_systemd_says_is_read_and_no_more() {
        let said = |active: &str, result: &str, began: &str, ended: &str| {
            read(&format!(
                "LoadState=loaded\nActiveState={active}\nResult={result}\n\
                 InactiveExitTimestamp={began}\nInactiveEnterTimestamp={ended}\n"
            ))
            .expect("a unit")
        };
        let runs = said("activating", "success", "@1798137000", "@1798133000");
        assert_eq!((runs.since, runs.last), (Some(1_798_137_000), None));
        let good = said("inactive", "success", "@1798137000", "@1798137060");
        assert_eq!(good.since, None);
        assert_eq!(good.last, Some((1_798_137_000, 1_798_137_060, true)));
        let bad = said("failed", "exit-code", "@1798137000", "@1798137060");
        assert_eq!(bad.last, Some((1_798_137_000, 1_798_137_060, false)));
        // It has not run since the machine started.
        let never = said("inactive", "success", "", "");
        assert_eq!((never.since, never.last), (None, None));
        for none in [
            "LoadState=not-found\nActiveState=inactive\n",
            "",
            "LoadState=masked",
        ] {
            assert_eq!(read(none), None, "{none:?}");
        }
    }
}
