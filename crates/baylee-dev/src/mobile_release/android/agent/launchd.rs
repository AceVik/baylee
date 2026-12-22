//! The per-user launchd job, for `plutil` to convert and the owner to load.
use serde_json::Value;
use std::{
    ffi::OsStr,
    path::{Path, PathBuf},
};

const LABEL: &str = "app.baylee.android-release";

pub(super) fn log(home: &Path) -> PathBuf {
    home.join("Library/Logs").join(format!("{LABEL}.log"))
}

/// Runs `command` in `checkout`. `settings` are what the setup was checked
/// with, since launchd reads no shell profile.
pub(super) fn plist<'a>(
    home: &Path,
    checkout: &Path,
    command: &[&OsStr],
    settings: impl Iterator<Item = (&'a str, String)>,
) -> Value {
    let path = format!(
        "{}/.cargo/bin:/opt/homebrew/bin:/usr/local/bin:/usr/bin:/bin:/usr/sbin:/sbin",
        home.display()
    );
    let environment: serde_json::Map<String, Value> = settings
        .chain([("PATH", path)])
        .map(|(key, value)| (key.to_owned(), value.into()))
        .collect();
    let command: Vec<_> = command.iter().map(|word| word.to_string_lossy()).collect();
    serde_json::json!({
        "Label": LABEL,
        "WorkingDirectory": checkout,
        "ProgramArguments": command,
        "EnvironmentVariables": environment,
        "StartInterval": 900,
        "RunAtLoad": true,
        "Nice": 10,
        "LowPriorityIO": true,
        "StandardErrorPath": log(home),
        "StandardOutPath": log(home),
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_job_runs_the_given_command_politely() {
        let command = ["/bin/agent", "android-follow", "--avd", "Release"].map(OsStr::new);
        let settings = [("JAVA_HOME", "/jdk".to_owned())];
        let job = plist(
            Path::new("/Users/o"),
            Path::new("/src/baylee"),
            &command,
            settings.into_iter(),
        );
        assert_eq!(job["ProgramArguments"][3], "Release");
        assert_eq!(job["WorkingDirectory"], "/src/baylee");
        assert_eq!(job["StartInterval"], 900);
        assert_eq!(job["Nice"], 10);
        assert_eq!(job["LowPriorityIO"], true);
        assert_eq!(job["EnvironmentVariables"]["JAVA_HOME"], "/jdk");
        let path = job["EnvironmentVariables"]["PATH"].as_str().unwrap();
        assert!(path.starts_with("/Users/o/.cargo/bin:"));
        let log = "/Users/o/Library/Logs/app.baylee.android-release.log";
        assert_eq!(job["StandardErrorPath"], log);
        assert_eq!(job["StandardOutPath"], log);
    }
}
