//! What a line may not say even where it does: an address, an e-mail, a key, a
//! place on a disk. A second net behind [`super::CUT`], and no licence to log
//! one.

use std::net::{Ipv4Addr, Ipv6Addr, SocketAddr};

/// What stands where something was blotted out.
pub(super) const BLOT: &str = "[…]";
/// The first piece of every address of this gateway's own: a word that begins so
/// is one of its routes, and any other that begins with a slash a place on a
/// disk.
const ROUTES: &str = " account admin agent art auth banlists bans cards catalog challenges client \
    decks engine games health images info lab lobby look-art manage mcp me players pool printings \
    ranked replays reports seat seathost settings social source terms tower v world ws-ticket ";

/// `text` in one line, without what looks like one of them, and without the
/// marks nobody sees, which turn the direction of what stands behind them or
/// part a word that would be found in one piece.
pub(crate) fn clean(text: &str) -> String {
    let text: String = text.chars().filter(|c| !unseen(*c)).collect();
    let parts = |c: char| c.is_whitespace() || c.is_control() || "()[]{}<>\"'`,;=|".contains(c);
    let mut clean = String::with_capacity(text.len());
    let mut rest = &*text;
    // Whether the word before was a place on a disk: a name in it may have had
    // a space. And whether it was one of the routes, which go on behind the name
    // in braces that stands for an id.
    let (mut place, mut route) = (false, false);
    let mut before = ' ';
    while !rest.is_empty() {
        let end = rest.find(parts).unwrap_or(rest.len());
        let (word, behind) = rest.split_at(end);
        if before != '{' && !word.is_empty() {
            let goes_on = before == '}' && word.starts_with('/');
            route = (goes_on && route) || (word.starts_with('/') && !on_a_disk(word));
            place = !route && (on_a_disk(word) || (place && word.contains(['/', '\\'])));
        }
        clean.push_str(if (place && !word.is_empty()) || private(word) {
            BLOT
        } else {
            word
        });
        let mut chars = behind.chars();
        if let Some(between) = chars.next() {
            before = between;
            clean.push(if between.is_whitespace() || between.is_control() {
                ' '
            } else {
                between
            });
        }
        rest = chars.as_str();
    }
    clean
}

/// [`clean`] for the fields behind a line's words, ` name=value` each. A value
/// that is a place on a disk is left out whole.
pub(super) fn clean_fields(fields: &str) -> String {
    let mut kept = String::with_capacity(fields.len());
    let mut hides = false;
    for (n, (_, word)) in words(fields).enumerate() {
        let value = field(word).map(|name| &word[name.len() + 1..]);
        if let Some(value) = value {
            hides = on_a_disk(value.trim_start_matches('"'));
        } else if hides {
            continue;
        }
        if n > 0 {
            kept.push(' ');
        }
        match value {
            Some(value) if hides => {
                kept.push_str(&word[..word.len() - value.len()]);
                kept.push_str(BLOT);
            }
            _ => kept.push_str(word),
        }
    }
    clean(&kept)
}

/// The name of the field `word` begins, if it does.
pub(super) fn field(word: &str) -> Option<&str> {
    let (name, _) = word.split_once('=')?;
    let named = !name.is_empty()
        && name
            .bytes()
            .all(|byte| byte.is_ascii_alphanumeric() || b"_.".contains(&byte));
    named.then_some(name)
}

/// Each word of `said` with where it begins.
pub(super) fn words(said: &str) -> impl Iterator<Item = (usize, &str)> {
    let mut at = 0;
    said.split(' ').map(move |word| {
        let begins = at;
        at += word.len() + 1;
        (begins, word)
    })
}

/// Whether `c` has no shape of its own: the marks that turn the direction of a
/// text, that join or part letters, and that only programs read.
fn unseen(c: char) -> bool {
    matches!(c,
        '\u{ad}' | '\u{34f}' | '\u{61c}' | '\u{115f}' | '\u{1160}' | '\u{17b4}' | '\u{17b5}'
        | '\u{180b}'..='\u{180f}' | '\u{200b}'..='\u{200f}' | '\u{202a}'..='\u{202e}'
        | '\u{2060}'..='\u{206f}' | '\u{3164}' | '\u{fe00}'..='\u{fe0f}' | '\u{feff}'
        | '\u{ffa0}' | '\u{fff0}'..='\u{fffb}' | '\u{e0000}'..='\u{e0fff}')
}

/// Whether `word` names a place on a disk: from its root, from somebody's home,
/// on a drive or a share. One within a program's source does not.
fn on_a_disk(word: &str) -> bool {
    let word = word.trim_start_matches([':', '.', '!', '?']);
    let bytes = word.as_bytes();
    let drive = bytes.len() > 2
        && bytes[0].is_ascii_alphabetic()
        && bytes[1] == b':'
        && matches!(bytes[2], b'/' | b'\\');
    let route = || {
        let first = word[1..].split(['/', '?', ':', '.']).next().unwrap_or("");
        word.trim_matches('/').is_empty()
            || (!first.is_empty() && ROUTES.split(' ').any(|route| route == first))
    };
    // Not the one that stands before a quotation mark.
    let bent = word.starts_with("\\\\") || word.trim_matches('\\').contains('\\');
    let glued = word.split(":/").skip(1).any(|of| of.contains('/'));
    drive || bent || glued || word.starts_with("~/") || (word.starts_with('/') && !route())
}

/// Whether there is an address, an e-mail or a key in `word`.
fn private(word: &str) -> bool {
    let bare = word.trim_matches(['.', ':', '!', '?', '/']);
    word.contains("://")
        || (bare.contains('@') && !bare.starts_with('@'))
        || word
            .split(['/', '\\', '@', '&', '?', '#', '%'])
            .any(address)
        || word.split(['/', '.', ':', '&', '?']).any(key)
}

/// Whether there is an address of the network in `word`, whatever stands beside
/// it.
fn address(word: &str) -> bool {
    let word = word.trim_matches(['.', '!', '?', '-', '_', '*']);
    let four = |run: &str| run.trim_matches('.').parse::<Ipv4Addr>().is_ok();
    if word.parse::<SocketAddr>().is_ok()
        || word
            .split(|c: char| !(c.is_ascii_digit() || c == '.'))
            .any(four)
    {
        return true;
    }
    // `db::fade` is one too, and a way through a program: one of the network's
    // has a digit.
    let six = |run: &str| {
        run.bytes().filter(|byte| *byte == b':').count() > 1
            && run.bytes().any(|byte| byte.is_ascii_digit())
            && run.trim_end_matches(':').parse::<Ipv6Addr>().is_ok()
    };
    six(word) || word.match_indices(':').any(|(at, _)| six(&word[at + 1..]))
}

/// Whether `run` is long and mixed as no word is: a key, a token or a digest.
/// An id is none.
fn key(run: &str) -> bool {
    let id = run.len() == 36 && uuid::Uuid::try_parse(run).is_ok();
    if run.len() < 32 || id {
        return false;
    }
    let any = |of: fn(&u8) -> bool| run.bytes().any(|byte| of(&byte));
    let plain = run
        .bytes()
        .all(|byte| byte.is_ascii_alphanumeric() || b"-_+%".contains(&byte));
    let hex = run.bytes().all(|byte| byte.is_ascii_hexdigit());
    let mixed =
        any(u8::is_ascii_lowercase) && any(u8::is_ascii_uppercase) && any(u8::is_ascii_digit);
    plain && (hex || mixed)
}
