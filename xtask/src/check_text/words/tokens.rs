//! The tokens a card is printed with against the tokens its definition makes.

use super::definition::{Node, Vocabulary, parts, words_of};

/// The keywords a token is printed with, by their first word.
const KEYWORDS: &[&str] = &[
    "flying",
    "deathtouch",
    "haste",
    "trample",
    "vigilance",
    "reach",
    "lifelink",
    "menace",
    "defender",
    "hexproof",
    "indestructible",
    "first",
    "double",
    "prowess",
    "changeling",
    "infect",
    "shroud",
    "toxic",
];

/// What a printed token is.
#[derive(Debug, Default)]
struct Token {
    size: Option<(i64, i64)>,
    features: Vec<String>,
    printed: String,
}

fn printed_tokens(words: &[String], known: &Vocabulary) -> Vec<Token> {
    let mut out = Vec::new();
    let mut at = 0;
    while at < words.len() {
        if !["create", "creates", "created"].contains(&words[at].as_str()) {
            at += 1;
            continue;
        }
        let from = at;
        let rest = &words[at..];
        let Some(end) = rest
            .iter()
            .position(|w| w == "token" || w == "tokens" || w == ".")
        else {
            break;
        };
        at += end;
        if words[at] == "."
            || rest[..end]
                .iter()
                .any(|w| ["copy", "copies", "that's", "role"].contains(&w.as_str()))
        {
            continue;
        }
        let mut token = Token {
            printed: words[from..=at].join(" "),
            ..Token::default()
        };
        // "Create Scion of the Deep, a legendary 8/8 Octopus": what it is comes
        // behind its name.
        let named = rest[..end].windows(2).rposition(|pair| pair == [",", "a"]);
        for word in &rest[named.unwrap_or(0)..end] {
            let halves: Vec<i64> = word.split('/').filter_map(|n| n.parse().ok()).collect();
            if let [power, toughness] = halves[..] {
                token.size = Some((power, toughness));
            } else if ["white", "blue", "black", "red", "green"].contains(&word.as_str()) {
                token.features.push(format!("color:{word}"));
            } else if let Some((name, _)) = known.subtype(word) {
                token.features.push(format!("sub:{name}"));
            } else if ["creature", "artifact", "enchantment", "land"].contains(&word.as_str()) {
                token.features.push(format!("type:{word}"));
            }
        }
        // "token that's red, green, and white", "token named Kaldra that's all
        // colors".
        let sentence = words[at + 1..]
            .iter()
            .take_while(|w| *w != "." && *w != "\"");
        let mut behind = sentence.skip_while(|w| *w != "that's" && *w != "that");
        if behind.next().is_some() {
            for word in behind {
                if word == "colors" {
                    let all = ["white", "blue", "black", "red", "green"];
                    token.features.extend(all.map(|c| format!("color:{c}")));
                }
                if ["white", "blue", "black", "red", "green"].contains(&word.as_str()) {
                    token.features.push(format!("color:{word}"));
                }
            }
        }
        // "with flying and vigilance", up to a quotation or the end.
        if words.get(at + 1).is_some_and(|w| w == "with") {
            for word in words[at + 2..]
                .iter()
                .take_while(|w| !["\"", ".", "for"].contains(&w.as_str()) && !w.contains('/'))
            {
                if KEYWORDS.contains(&word.as_str()) {
                    token.features.push(format!("kw:{word}"));
                }
            }
        }
        if token.size.is_some() || token.features.iter().any(|f| f.starts_with("sub:")) {
            out.push(token);
        }
    }
    out
}

/// A token's size and its features.
pub(super) type Made = (Option<(i64, i64)>, Vec<String>);

/// The tokens a definition makes: the fields of each, or for one that is not
/// in this checkout yet the words of its constant.
pub(super) fn made_tokens(nodes: &[Node], out: &mut Vec<Made>) {
    let mut at = 0;
    while at < nodes.len() {
        match &nodes[at] {
            Node::Word(word) if word == "TokenDef" => {
                if let Some(Node::Group('{', fields)) = nodes.get(at + 1) {
                    out.push(token_of(fields));
                    made_tokens(fields, out);
                    at += 2;
                    continue;
                }
            }
            Node::Word(word) if word == "generated_tokens" || word == "tokens" => {
                let named = nodes.get(at + 3);
                let value = matches!(nodes.get(at + 4), Some(Node::Group(' ', _)));
                if let (Some(Node::Word(name)), false) = (named, value) {
                    let words: Vec<String> =
                        name.to_lowercase().split('_').map(str::to_string).collect();
                    let sizes: Vec<i64> = words.iter().filter_map(|w| w.parse().ok()).collect();
                    let size = match sizes[..] {
                        [power, toughness, ..] => Some((power, toughness)),
                        _ => None,
                    };
                    let mut features = Vec::new();
                    for word in &words {
                        for kind in ["color", "sub", "type", "kw"] {
                            features.push(format!("{kind}:{word}"));
                        }
                    }
                    for pair in words.windows(2) {
                        features.push(format!("sub:{}_{}", pair[0], pair[1]));
                    }
                    features.push("by:name".to_string());
                    out.push((size, features));
                }
            }
            Node::Group(_, inner) => made_tokens(inner, out),
            _ => {}
        }
        at += 1;
    }
}

fn token_of(fields: &[Node]) -> Made {
    let mut features = Vec::new();
    let mut size = (None, None);
    for field in parts(fields) {
        let [Node::Word(name), Node::Mark(':'), value @ ..] = field else {
            continue;
        };
        let mut words = words_of(value).into_iter().map(|word| word.to_lowercase());
        let mut number = None;
        for node in value {
            node.numbers(&mut |n| number = Some(n));
        }
        let kind = match name.as_str() {
            "colors" => "color",
            "types" => "type",
            "subtypes" => "sub",
            "keywords" => "kw",
            "power" => {
                size.0 = number;
                continue;
            }
            "toughness" => {
                size.1 = number;
                continue;
            }
            "abilities" => {
                let toxic = words.any(|word| word == "toxic");
                features.extend(toxic.then(|| "kw:toxic".to_string()));
                continue;
            }
            _ => continue,
        };
        for word in words {
            features.push(format!("{kind}:{word}"));
            if kind == "kw" {
                features.extend(word.split('_').map(|part| format!("kw:{part}")));
            }
        }
    }
    let size = match size {
        (Some(power), Some(toughness)) => Some((power, toughness)),
        _ => None,
    };
    (size, features)
}

pub(super) fn tokens(
    words: &[String],
    nodes: &[Node],
    known: &Vocabulary,
    report: &mut impl FnMut(&'static str, String, String),
) {
    let printed = printed_tokens(words, known);
    if printed.is_empty() {
        return;
    }
    let mut made = Vec::new();
    made_tokens(nodes, &mut made);
    for token in printed {
        // "Create Boo, a legendary Hamster" and "a Dragon named Smaug".
        let called = token.printed.contains(" , a ") || words.iter().any(|word| word == "named");
        // A Heartwood token is red and green by what a Heartwood is.
        let known_kind = token.size.is_none();
        // `..TokenDef::DEFAULT` is none of them.
        let made = made.iter().filter(|(_, features)| !features.is_empty());
        let least = made
            .map(|(size, features)| {
                // A constant's name leaves out its types, and one with a name of its
                // own its subtypes too.
                let named = features.iter().any(|f| f == "by:name");
                let mut missing: Vec<String> = token
                    .features
                    .iter()
                    .filter(|f| {
                        !features.contains(f)
                            && !(named
                                && (f.starts_with("type:") || called && f.starts_with("sub:")))
                    })
                    .cloned()
                    .collect();
                if let Some((power, toughness)) = token.size
                    && *size != Some((power, toughness))
                {
                    missing.push(format!("{power}/{toughness}"));
                }
                let more = features
                    .iter()
                    .filter(|f| f.starts_with("color:") && !token.features.contains(f));
                if !named && !known_kind {
                    missing.extend(
                        more.filter(|f| {
                            ["white", "blue", "black", "red", "green"]
                                .contains(&f.trim_start_matches("color:"))
                        })
                        .map(|f| format!("{f} is not printed")),
                    );
                }
                missing
            })
            .min_by_key(Vec::len);
        for missing in least.into_iter().flatten() {
            report("token", missing, token.printed.clone());
        }
    }
}
