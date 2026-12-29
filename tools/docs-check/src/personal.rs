//! Nothing personal in a tracked file: no path into somebody's home and no
//! address at a private mail provider (`docs/dev-tools.md` §"Documentation").
//! It knows nobody's name; a finding says where and what kind, never what.

use std::path::Path;
use std::process::Command;

/// Accounts that are nobody's: CI's runners and the invented people of tests.
/// A single letter is nobody's either.
const NOBODY: [&str; 7] = ["ada", "admin", "example", "runner", "seat", "user", "you"];

/// Directories that hold one directory per person.
const HOMES: [&str; 2] = ["home", "Users"];

/// Providers where a person, not a project, has an address.
const PRIVATE_MAIL: [&str; 20] = [
    "aol.com",
    "freenet.de",
    "gmail.com",
    "gmx.at",
    "gmx.ch",
    "gmx.de",
    "gmx.net",
    "googlemail.com",
    "hotmail.com",
    "hotmail.de",
    "icloud.com",
    "mac.com",
    "mailbox.org",
    "me.com",
    "outlook.com",
    "posteo.de",
    "proton.me",
    "protonmail.com",
    "t-online.de",
    "web.de",
];

/// Whether `text` can be a part of an account's or a host's name.
fn part(text: char) -> bool {
    text.is_alphanumeric() || matches!(text, '.' | '_' | '-')
}

/// Whether the line holds `/home/<somebody>`, `/Users/<somebody>` or the
/// same with the backslashes of Windows.
fn home(line: &str) -> bool {
    HOMES.iter().any(|directory| {
        line.match_indices(directory).any(|(at, _)| {
            let Some(before) = line[..at].strip_suffix(['/', '\\']) else {
                return false;
            };
            // `src/home/page.rs`, `example.org/home/page` and `{root}/home/x` are no home.
            let lead = before.trim_end_matches('\\');
            if lead.ends_with(part) || lead.ends_with('}') {
                return false;
            }
            let after = &line[at + directory.len()..];
            let name = after.trim_start_matches(['/', '\\']);
            if name.len() == after.len() {
                return false;
            }
            let end = name.find(|c| !part(c)).unwrap_or(name.len());
            let name = name[..end].trim_end_matches(['.', '-']);
            name.chars().count() > 1 && !NOBODY.iter().any(|n| name.eq_ignore_ascii_case(n))
        })
    })
}

/// Whether the line holds an address at one of [`PRIVATE_MAIL`].
fn mail(line: &str) -> bool {
    line.match_indices('@').any(|(at, _)| {
        let domain = &line[at + 1..];
        let end = domain.find(|c| !part(c)).unwrap_or(domain.len());
        let domain = domain[..end].trim_end_matches(['.', '-']);
        line[..at].ends_with(part) && PRIVATE_MAIL.iter().any(|p| domain.eq_ignore_ascii_case(p))
    })
}

/// What the line holds that may not be public.
fn finding(line: &str) -> Option<&'static str> {
    if home(line) {
        Some("a path into a person's home directory; write ~/…")
    } else if mail(line) {
        Some("an address at a private mail provider")
    } else {
        None
    }
}

/// A file of somebody else's crate, or the change to it: published by them and
/// kept to the letter (`vendor/README.md`), so what it names is not ours.
fn theirs(name: &str) -> bool {
    name.starts_with("vendor/") && name != "vendor/README.md"
}

/// Every finding in the tracked text files of the checkout at `root` that are
/// ours, as `file:line: kind`.
///
/// # Errors
/// When Git cannot list the files.
pub fn check(root: &Path) -> Result<Vec<String>, String> {
    let listed = Command::new("git")
        .arg("-C")
        .arg(root)
        .args(["ls-files", "-z"])
        .output()
        .map_err(|fault| format!("git could not be started: {fault}"))?;
    if !listed.status.success() {
        return Err("git could not list the tracked files".to_owned());
    }
    let mut found = Vec::new();
    for name in String::from_utf8_lossy(&listed.stdout).split_terminator('\0') {
        if theirs(name) {
            continue;
        }
        // A link's target is tracked text of its own, or outside the tree.
        let path = root.join(name);
        if !path.symlink_metadata().is_ok_and(|meta| meta.is_file()) {
            continue;
        }
        let bytes = std::fs::read(&path).map_err(|fault| format!("{name}: {fault}"))?;
        // Git's own rule for a binary file.
        if bytes.iter().take(8000).any(|byte| *byte == 0) {
            continue;
        }
        for (number, line) in String::from_utf8_lossy(&bytes).lines().enumerate() {
            if let Some(kind) = finding(line) {
                found.push(format!("{name}:{}: {kind}", number + 1));
            }
        }
    }
    Ok(found)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_the_copies_of_other_peoples_crates_are_left_out() {
        assert!(theirs("vendor/opus-decoder/src/celt/mod.rs"));
        assert!(theirs("vendor/opus-decoder-ecb22cf6.patch"));
        assert!(!theirs("vendor/README.md"));
        assert!(!theirs("src/vendor/notes.rs"));
    }

    // The refused spellings are put together here, so that this file passes.
    #[test]
    fn homes_and_private_mail_are_found_and_the_rest_passes() {
        for (lead, rest) in [
            ("/ho", "me/somebody/data"),
            ("path=\"/Us", "ers/Somebody\""),
            ("file:///ho", "me/somebody"),
            ("C:\\Us", "ers\\somebody\\AppData"),
            ("C:\\\\Us", "ers\\\\somebody"),
            ("C:/Us", "ers/somebody/x"),
            ("write to some.body@", "gmail.com."),
            ("<somebody@", "GMX.de>"),
        ] {
            let line = format!("{lead}{rest}");
            assert!(finding(&line).is_some(), "{line}");
        }
        for line in [
            "~/data and /home/runner/work and /Users/ada/x",
            "/home/<name>/ and /Users/… and /home/$USER and /Users/p/x",
            "src/home/page.rs, https://example.org/home/page",
            "'{root}/home/.local/share'",
            "mail@acevik.de, mail@baylee.app, github.com/AceVik",
            "somebody@example.org, git@gmail.example, @gmail.com alone",
        ] {
            assert_eq!(finding(line), None, "{line}");
        }
    }
}
