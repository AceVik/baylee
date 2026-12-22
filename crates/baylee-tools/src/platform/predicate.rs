//! What a `cfg` predicate says about each platform the client runs on.
use proc_macro2::{Delimiter, TokenStream, TokenTree};

/// The platforms, the three desktops first. iOS is listed although nothing
/// ships there yet: its conditions stand in the same lines as Android's.
pub const PLATFORMS: [&str; 6] = ["windows", "macos", "linux", "browser", "android", "ios"];
const DESKTOPS: std::ops::Range<usize> = 0..3;

/// One answer per platform; `None` where the build decides it (a feature,
/// `test`, the processor) and not the platform.
pub type Answers = [Option<bool>; PLATFORMS.len()];

/// A predicate, read.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Predicate {
    pub answers: Answers,
    /// It names the browser, Android or iOS.
    pub names: bool,
    /// It holds only in a test build.
    pub test: bool,
}

impl Predicate {
    /// Whether the condition separates the desktop from the browser or a
    /// phone: it says so by name, or it gives the three desktops one answer
    /// and somebody else another (`any(windows, target_os = "macos",
    /// target_os = "linux")` is "not on a phone" in other words). One
    /// desktop against the other two is no business of this tool's.
    pub fn separates(&self) -> bool {
        let desktop = self.answers[DESKTOPS.start];
        self.names
            || (desktop.is_some()
                && self.answers[DESKTOPS].iter().all(|a| *a == desktop)
                && self.answers[DESKTOPS.end..]
                    .iter()
                    .any(|a| a.is_some() && *a != desktop))
    }

    /// Whether no platform compiles both this code and `other`: the two
    /// halves of one decision.
    pub fn excludes(&self, other: &Self) -> bool {
        (0..PLATFORMS.len())
            .all(|i| self.answers[i] == Some(false) || other.answers[i] == Some(false))
    }

    /// Where the code stands, in words. What a feature decides counts as
    /// standing there, unless the predicate names a platform that has the
    /// code whatever the features say: then the rest is " or by feature".
    pub fn stands(&self) -> String {
        let sure = self.answers.contains(&Some(true));
        let on = |i: usize| match self.answers[i] {
            Some(answer) => answer,
            None => !sure,
        };
        let mut words = names_of(&on);
        if sure && self.answers.contains(&None) {
            words.push_str(" or by feature");
        }
        words
    }
}

fn names_of(on: &dyn Fn(usize) -> bool) -> String {
    let desktops = DESKTOPS.filter(|i| on(*i)).count();
    let rest: Vec<_> = (DESKTOPS.end..PLATFORMS.len()).map(on).collect();
    match (desktops, rest.as_slice()) {
        (3, [true, true, true]) => "everywhere".into(),
        (3, [false, true, true]) => "not browser".into(),
        (3, [true, false, false]) => "not phones".into(),
        (3, [false, false, false]) => "desktop".into(),
        (0, [true, true, true]) => "not desktop".into(),
        (0, [false, true, true]) => "phones".into(),
        _ => {
            let mut names = Vec::new();
            if desktops == 3 {
                names.push("desktop");
            } else {
                names.extend(DESKTOPS.filter(|i| on(*i)).map(|i| PLATFORMS[i]));
            }
            names.extend(
                (DESKTOPS.end..PLATFORMS.len())
                    .filter(|i| on(*i))
                    .map(|i| PLATFORMS[i]),
            );
            if names.is_empty() {
                "nowhere".into()
            } else {
                names.join("+")
            }
        }
    }
}

/// Reads the tokens between a `cfg`'s parentheses. `test` counts as off,
/// for a player never runs it, except where nothing else would be left.
pub fn read(tokens: &TokenStream) -> Predicate {
    let read = assuming(tokens, false);
    if read.test {
        assuming(tokens, true)
    } else {
        read
    }
}

fn assuming(tokens: &TokenStream, test: bool) -> Predicate {
    let tokens: Vec<_> = tokens.clone().into_iter().collect();
    match tokens.as_slice() {
        [TokenTree::Ident(word), TokenTree::Group(group), ..]
            if group.delimiter() == Delimiter::Parenthesis =>
        {
            combine(&word.to_string(), &arguments(&group.stream()), test)
        }
        [
            TokenTree::Ident(key),
            TokenTree::Punct(equals),
            TokenTree::Literal(value),
            ..,
        ] if equals.as_char() == '=' => key_value(
            &key.to_string(),
            value
                .to_string()
                .trim_matches(|c| c == '"' || c == 'r' || c == '#'),
        ),
        [TokenTree::Ident(word), ..] if word == "test" => Predicate {
            answers: [Some(test); PLATFORMS.len()],
            names: false,
            test: true,
        },
        [TokenTree::Ident(word), ..] => bare(&word.to_string()),
        _ => unknown(),
    }
}

/// Splits at the commas of this level.
pub fn arguments(tokens: &TokenStream) -> Vec<TokenStream> {
    let mut parts = vec![TokenStream::new()];
    for token in tokens.clone() {
        if matches!(&token, TokenTree::Punct(p) if p.as_char() == ',') {
            parts.push(TokenStream::new());
        } else {
            parts.last_mut().expect("starts with one").extend([token]);
        }
    }
    parts.retain(|part| !part.is_empty());
    parts
}

fn unknown() -> Predicate {
    Predicate {
        answers: [None; PLATFORMS.len()],
        names: false,
        test: false,
    }
}

fn on(platforms: &[&str], names: bool) -> Predicate {
    Predicate {
        answers: PLATFORMS.map(|p| Some(platforms.contains(&p))),
        names,
        test: false,
    }
}

fn bare(word: &str) -> Predicate {
    match word {
        "windows" => on(&["windows"], false),
        "unix" => on(&["macos", "linux", "android", "ios"], false),
        "true" => on(&PLATFORMS, false),
        "false" => on(&[], false),
        _ => unknown(),
    }
}

fn key_value(key: &str, value: &str) -> Predicate {
    match (key, value) {
        ("target_os", "windows") => on(&["windows"], false),
        ("target_os", "macos") => on(&["macos"], false),
        ("target_os", "linux") => on(&["linux"], false),
        ("target_os", "android") => on(&["android"], true),
        ("target_os", "ios") => on(&["ios"], true),
        ("target_os", "unknown" | "none")
        | ("target_arch", "wasm32" | "wasm64")
        | ("target_family", "wasm")
        | ("target_pointer_width", "32") => on(&["browser"], true),
        ("target_family", "unix") => bare("unix"),
        ("target_family", "windows") => bare("windows"),
        ("target_pointer_width", "64") => {
            on(&["windows", "macos", "linux", "android", "ios"], true)
        }
        ("target_vendor", "apple") => on(&["macos", "ios"], false),
        _ => unknown(),
    }
}

fn combine(word: &str, parts: &[TokenStream], test: bool) -> Predicate {
    let parts: Vec<_> = parts.iter().map(|part| assuming(part, test)).collect();
    let mut answers = [None; PLATFORMS.len()];
    for (i, answer) in answers.iter_mut().enumerate() {
        let each = || parts.iter().map(|p| p.answers[i]);
        *answer = match word {
            "not" => parts.first().and_then(|p| p.answers[i]).map(|a| !a),
            "any" if each().any(|a| a == Some(true)) => Some(true),
            "any" if each().all(|a| a == Some(false)) => Some(false),
            "all" if each().any(|a| a == Some(false)) => Some(false),
            "all" if each().all(|a| a == Some(true)) => Some(true),
            _ => None,
        };
    }
    Predicate {
        answers,
        names: parts.iter().any(|p| p.names),
        test: match word {
            "all" => parts.iter().any(|p| p.test),
            "any" => !parts.is_empty() && parts.iter().all(|p| p.test),
            _ => false,
        },
    }
}
