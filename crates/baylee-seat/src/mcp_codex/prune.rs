//! Which old games' tmux sessions and directories go.

use std::path::Path;

/// Names beyond the newest `keep - 1` (names sort by their time stamp), so
/// that the game about to start makes `keep`.
pub(crate) fn beyond_newest(mut names: Vec<String>, keep: usize) -> Vec<String> {
    names.sort_unstable();
    names.dedup();
    let drop = names.len().saturating_sub(keep.saturating_sub(1));
    names.truncate(drop);
    names
}

/// A tmux session this controller made: `mcp-<stamp>-<port>`.
pub(crate) fn is_session_name(name: &str) -> bool {
    name.strip_prefix("mcp-").is_some_and(is_dir_name)
}

/// A session directory: `<stamp>-<port>`.
pub(crate) fn is_dir_name(name: &str) -> bool {
    let Some((stamp, port)) = name.split_once('-') else {
        return false;
    };
    stamp.len() == 16
        && stamp.ends_with('Z')
        && stamp.as_bytes()[8] == b'T'
        && stamp
            .bytes()
            .enumerate()
            .all(|(i, b)| i == 8 || i == 15 || b.is_ascii_digit())
        && !port.is_empty()
        && port.bytes().all(|b| b.is_ascii_digit())
}

/// The session directories under `sessions` that are named like ours.
pub(crate) fn directories(sessions: &Path) -> Vec<String> {
    std::fs::read_dir(sessions)
        .into_iter()
        .flatten()
        .flatten()
        .filter(|entry| entry.file_type().is_ok_and(|kind| kind.is_dir()))
        .filter_map(|entry| entry.file_name().into_string().ok())
        .filter(|name| is_dir_name(name))
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn names(list: &[&str]) -> Vec<String> {
        list.iter().map(|name| (*name).to_owned()).collect()
    }

    #[test]
    fn the_oldest_go_and_the_newest_keep_minus_one_stay() {
        let all = names(&[
            "20261210T120000Z-1",
            "20261208T090000Z-2",
            "20261209T090000Z-3",
            "20261211T090000Z-4",
        ]);
        assert_eq!(
            beyond_newest(all.clone(), 3),
            names(&["20261208T090000Z-2", "20261209T090000Z-3"])
        );
        assert!(beyond_newest(all.clone(), 5).is_empty());
        assert_eq!(beyond_newest(all, 1).len(), 4);
    }

    #[test]
    fn only_names_this_controller_made_qualify() {
        assert!(is_session_name("mcp-20261210T120000Z-41234"));
        assert!(is_dir_name("20261210T120000Z-41234"));
        for odd in [
            "mcp-x",
            "work",
            "mcp-20261210T120000Z-",
            "mcp-../x",
            "20261210T120000Z-4a",
        ] {
            assert!(!is_session_name(odd) && !is_dir_name(odd), "{odd}");
        }
    }
}
