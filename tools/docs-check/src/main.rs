//! `docs-check <checkout> <task> …`: Baylee Central's documentation check on
//! this repository. References to Central's pages are looked up in the
//! revision of Central the check itself comes from.
#![forbid(unsafe_code)]

mod personal;

use std::path::Path;
use std::process::ExitCode;

/// This program's own manifest, for the revision it is pinned to.
const MANIFEST: &str = include_str!("../Cargo.toml");

/// The revision of Central a manifest pins `name` to.
fn revision<'a>(manifest: &'a str, name: &str) -> Option<&'a str> {
    let line = manifest.lines().find(|line| {
        line.strip_prefix(name)
            .is_some_and(|rest| rest.trim_start().starts_with('='))
    })?;
    line.split_once("rev = \"")?.1.split('"').next()
}

fn main() -> ExitCode {
    let mut args = std::env::args().skip(1);
    let Some(root) = args.next() else {
        eprintln!("usage: docs-check <checkout> <task> …");
        return ExitCode::from(2);
    };
    let args: Vec<String> = args.collect();
    let root = Path::new(&root);
    let central = central_docs_check::central();
    let pinned = std::fs::read_to_string(root.join("Cargo.toml")).unwrap_or_default();
    let (own, baylee) = (
        revision(MANIFEST, "central-docs-check"),
        revision(&pinned, "central-api"),
    );
    if own != baylee {
        println!(
            "Central's pages are read at {}, and Baylee is pinned to {}: tools/docs-check/Cargo.toml \
             and Cargo.toml should name the same revision",
            own.unwrap_or("an unknown revision"),
            baylee.unwrap_or("an unknown one"),
        );
    }
    let call = central_docs_check::Call {
        command: "cargo tools docs",
        root,
        other: central.as_deref(),
        args: &args,
    };
    let mut code = ExitCode::SUCCESS;
    if let Err(fault) = central_docs_check::run(&call) {
        eprintln!("{fault}");
        code = ExitCode::FAILURE;
    }
    if args.first().is_some_and(|task| task == "check") {
        match personal::check(root) {
            Ok(found) => {
                for finding in &found {
                    eprintln!("{finding}");
                    code = ExitCode::FAILURE;
                }
            }
            Err(fault) => {
                eprintln!("{fault}");
                code = ExitCode::FAILURE;
            }
        }
    }
    code
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn both_manifests_say_which_central_they_mean() {
        let own = revision(MANIFEST, "central-docs-check").expect("the check's revision");
        assert_eq!(own.len(), 40);
        let pinned = revision(include_str!("../../../Cargo.toml"), "central-api");
        assert_eq!(pinned.map(str::len), Some(40));
        assert_eq!(
            revision("central-api-x = { rev = \"1\" }", "central-api"),
            None
        );
    }
}
