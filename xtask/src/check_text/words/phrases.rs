//! The objects a printed clause speaks of, in the terms of a filter.

use super::definition::Vocabulary;
use super::filters::{Asked, opposite};

/// One noun phrase: "each other attacking creature you control".
#[derive(Clone, Debug)]
pub(crate) struct Phrase {
    /// The words of it.
    pub(crate) printed: String,
    /// What each of its alternatives asks for.
    pub(crate) alternatives: Vec<Asked>,
}

/// A clause in words. A mark is a word of its own.
pub(crate) fn words(says: &str) -> Vec<String> {
    let mut out: Vec<String> = Vec::new();
    let mut word = String::new();
    let mut braces = 0usize;
    for c in says.chars() {
        braces = match c {
            '{' => braces + 1,
            '}' => braces.saturating_sub(1),
            _ => braces,
        };
        if c.is_alphanumeric() || "+-/'\u{2212}~{}".contains(c) || braces > 0 {
            word.push(c);
            continue;
        }
        if !word.is_empty() {
            out.push(std::mem::take(&mut word));
        }
        if !c.is_whitespace() {
            out.push(c.to_string());
        }
    }
    if !word.is_empty() {
        out.push(word);
    }
    out
}

const TYPES: &[&str] = &[
    "creature",
    "artifact",
    "enchantment",
    "land",
    "planeswalker",
    "instant",
    "sorcery",
    "battle",
];

/// Words that are a subtype's name and mostly something else.
const RATHER: &[&str] = &[
    "will",
    "time",
    "attraction",
    "power",
    "mine",
    "tower",
    "gate",
    "class",
    "case",
    "room",
    "lesson",
    "background",
    "role",
    "rune",
    "cartouche",
    "curse",
    "saga",
    "shard",
    "gold",
    "arcane",
    "trap",
    "adventure",
    "omen",
    "chorus",
    "lord",
    "survivor",
    "scout",
    "guest",
    "employee",
    "performer",
    "citizen",
    "army",
    "assembly",
    "spawn",
    "processor",
    "egg",
    "drone",
    "devil",
    "advisor",
];

/// What a noun or an adjective asks for. `None` is no such word; an empty
/// answer is a noun that asks for nothing.
fn asks(word: &str, known: &Vocabulary) -> Option<Asked> {
    let one = |feature: String| Some(Asked::from([feature]));
    let singular = match word {
        "sorceries" => "sorcery",
        word => word.strip_suffix('s').unwrap_or(word),
    };
    if TYPES.contains(&singular) {
        return one(format!("type:{singular}"));
    }
    if ["permanent", "card", "spell"].contains(&singular) {
        return Some(Asked::new());
    }
    if singular == "token" {
        return one("is:token".to_string());
    }
    if let Some(inner) = word
        .strip_prefix("non-")
        .or_else(|| word.strip_prefix("non"))
    {
        let inner = asks(inner, known)?;
        let [feature] = &inner
            .into_iter()
            .filter(|f| !f.starts_with("type:") || inner_is_type(word))
            .collect::<Vec<_>>()[..]
        else {
            return None;
        };
        return one(opposite(feature));
    }
    match word {
        "white" | "blue" | "black" | "red" | "green" => return one(format!("color:{word}")),
        "colorless" => return one("color:none".to_string()),
        "legendary" | "basic" | "snow" => return one(format!("super:{word}")),
        "tapped" | "untapped" | "attacking" | "blocking" | "blocked" | "unblocked"
        | "enchanted" | "equipped" | "modified" | "historic" | "multicolored" | "monocolored" => {
            return one(format!("is:{word}"));
        }
        "commander" | "commanders" => return one("is:commander".to_string()),
        "other" | "another" => return one("another".to_string()),
        _ => {}
    }
    let (name, _) = known.subtype(word)?;
    if RATHER.contains(&word) {
        return None;
    }
    Some(Asked::from([format!("sub:{name}")]))
}

fn inner_is_type(word: &str) -> bool {
    let inner = word.trim_start_matches("non").trim_start_matches('-');
    TYPES.contains(&inner) || TYPES.contains(&inner.trim_end_matches('s'))
}

/// A word that names an object and does not only describe one.
fn is_noun(word: &str, known: &Vocabulary) -> bool {
    let singular = word.strip_suffix('s').unwrap_or(word);
    TYPES.contains(&singular)
        || word == "sorceries"
        || ["permanent", "card", "spell", "token", "commander"].contains(&singular)
        || !word.starts_with("non") && known.subtype(word).is_some() && asks(word, known).is_some()
}

/// Words before a phrase that make it speak of an object known already, or
/// of what one is and not of which are meant.
const NOT_A_CHOICE: &[&str] = &[
    "this",
    "that",
    "those",
    "the",
    "these",
    "its",
    "their",
    "named",
    "chosen",
    "exiled",
    "sacrificed",
    "revealed",
    "enchanted",
    "equipped",
    "fortified",
    "discarded",
    "copied",
    "as",
    "they're",
    "being",
    "returned",
    "haunted",
    "noted",
    "such",
];

/// What follows these says what something is or turns into.
const BEING: &[&str] = &[
    "is", "are", "isn't", "aren't", "becomes", "become", "it's", "was", "were", "be", "choose",
];

/// The phrases of a clause that say which objects are meant.
pub(crate) fn phrases(words: &[String], known: &Vocabulary) -> Vec<Phrase> {
    let mut out = Vec::new();
    let mut at = 0;
    while at < words.len() {
        let word = |i: usize| words.get(i).map_or("", String::as_str);
        if asks(word(at), known).is_none() {
            at += 1;
            continue;
        }
        let Some((mut alternatives, end)) = list(words, at, known) else {
            at += 1;
            continue;
        };
        let before = if at == 0 { "" } else { word(at - 1) };
        let earlier = if at < 2 { "" } else { word(at - 2) };
        // "An enchanted creature" is any, "enchanted creature" the one.
        let attached = ["enchanted", "equipped"].contains(&word(at))
            && !["an", "each", "all", "target", "other", "no", "that's"].contains(&before);
        // Who is paired with one is paired with another.
        let paired = earlier == "paired" && before == "with";
        let described = ["a", "an", "also"].contains(&before) && BEING.contains(&earlier);
        let created = words[..at]
            .iter()
            .rposition(|w| w == "create" || w == "creates" || w == ".")
            .is_some_and(|i| words[i] != ".")
            && words[at..end].iter().any(|w| w == "token" || w == "tokens");
        // "a 3/3 Elemental creature" says what something is.
        let sized = before.contains('/') && before.chars().any(|c| c.is_ascii_digit() || c == 'x');
        let more = [
            "type", "types", "'s", "color", "colors", "counter", "counters",
        ]
        .contains(&word(end));
        if !NOT_A_CHOICE.contains(&before)
            && !BEING.contains(&before)
            && !attached
            && !described
            && !paired
            && !created
            && !sized
            && !more
        {
            let from = if ["target", "each", "all", "a", "an", "any"].contains(&before) {
                at - 1
            } else {
                at
            };
            // "~ and each other goblin", "target creature and each other
            // creature": together they are all of them.
            let joined = [before, earlier]
                .iter()
                .any(|word| ["and", "or"].contains(word));
            let joined = joined && {
                let and = (0..at).rev().find(|&i| ["and", "or"].contains(&word(i)));
                and.is_some_and(|i| i > 0 && (word(i - 1) == "~" || is_noun(word(i - 1), known)))
            };
            if joined {
                for asks in &mut alternatives {
                    asks.remove("another");
                }
            }
            out.push(Phrase {
                printed: words[from..end].join(" ").replace(" ,", ","),
                alternatives,
            });
        }
        at = end;
    }
    out
}

/// One noun of such a list, with its adjectives.
struct Item {
    asks: Asked,
    noun: bool,
    /// How it is joined to the next one.
    and: bool,
}

/// The adjectives and the noun that begin here, and where they end.
fn item(words: &[String], start: usize, known: &Vocabulary) -> Option<(Item, usize)> {
    let word = |i: usize| words.get(i).map_or("", String::as_str);
    let mut item = Item {
        asks: Asked::new(),
        noun: false,
        and: false,
    };
    let mut at = start;
    loop {
        // "Three other target nonland permanents".
        if at > start && word(at) == "target" && ["other", "another"].contains(&word(at - 1)) {
            at += 1;
        }
        // "A land enchanted player controls": it is the player who is.
        if word(at) == "enchanted" && word(at + 1) == "player" {
            break;
        }
        let Some(asks) = asks(word(at), known) else {
            break;
        };
        // "Creature blocking it", "creature other than this".
        let behind = [
            "other",
            "another",
            "attacking",
            "blocking",
            "blocked",
            "tapped",
        ];
        if item.noun && behind.contains(&word(at)) {
            break;
        }
        // "Creature spells you control", but "creatures creatures" is two.
        item.asks.extend(asks);
        item.noun |= is_noun(word(at), known);
        at += 1;
        if item.noun && word(at - 1).ends_with('s') && !is_noun(word(at), known) {
            break;
        }
    }
    (at > start).then_some((item, at))
}

/// "Nonland, nontoken permanent" asks for both.
fn merged(items: Vec<Item>) -> Vec<Item> {
    let mut merged: Vec<Item> = Vec::new();
    for item in items {
        match merged.last_mut() {
            Some(last) if last.and => {
                last.asks.extend(item.asks);
                last.noun |= item.noun;
                last.and = item.and;
            }
            _ => merged.push(item),
        }
    }
    merged
}

/// "artifact, creature, or enchantment you control" and where it ends.
fn list(words: &[String], from: usize, known: &Vocabulary) -> Option<(Vec<Asked>, usize)> {
    let word = |i: usize| words.get(i).map_or("", String::as_str);
    let mut items: Vec<Item> = Vec::new();
    let mut at = from;
    let mut end;
    loop {
        let (item, behind) = item(words, at, known)?;
        at = behind;
        end = at;
        items.push(item);
        let mut next = at;
        let mut comma = false;
        if word(next) == "," {
            comma = true;
            next += 1;
        }
        let joined = ["or", "and", "and/or"].contains(&word(next));
        if joined {
            next += 1;
        }
        if !(comma || joined) || asks(word(next), known).is_none() {
            break;
        }
        // "sacrifice a creature, then" goes on; "tapped creature, land" too.
        if let Some(last) = items.last_mut() {
            // "A blue, black, or red spell" is one of the three.
            let mut more = words[next..].iter();
            let more = more.find(|w| asks(w, known).is_none() && *w != ",");
            let either = more.is_some_and(|w| w == "or" || w == "and/or");
            last.and = comma && !joined && !last.noun && !either;
        }
        // Two nouns side by side after a bare comma are two phrases unless an
        // "or" follows further on.
        if comma && !joined && items.last().is_some_and(|item| item.noun) {
            let more = words[next..]
                .iter()
                .take_while(|w| asks(w, known).is_some() || *w == "," || *w == "or" || *w == "and");
            if !more.clone().any(|w| w == "or" || w == "and") {
                break;
            }
        }
        at = next;
    }
    if !items.iter().any(|item| item.noun) {
        return None;
    }
    let mut merged = merged(items);
    // "attacking or blocking creature": the noun belongs to both.
    let nouns: Asked = asks(word(end - 1), known)
        .into_iter()
        .flatten()
        .filter(|f| f.starts_with("type:") || f.starts_with("sub:"))
        .collect();
    for item in &mut merged {
        if !item.noun {
            item.asks.extend(nouns.iter().cloned());
        }
    }
    let shared = merged[0].asks.contains("another");
    let (after, end) = behind(words, end, known);
    let mut alternatives = Vec::new();
    let last = merged.len() - 1;
    for (i, item) in merged.into_iter().enumerate() {
        for more in &after {
            let mut asks = item.asks.clone();
            // "Artifact or creature with flying": the creature flies.
            let own = more
                .iter()
                .filter(|f| i == last || f.contains("ctrl:") || f.contains("owner:"));
            asks.extend(own.cloned());
            if shared {
                asks.insert("another".to_string());
            }
            alternatives.push(asks);
        }
    }
    Some((alternatives, end))
}

/// What stands behind the nouns: "you control", "with flying".
fn behind(words: &[String], from: usize, known: &Vocabulary) -> (Vec<Asked>, usize) {
    const CONTROL: &[(&[&str], &str)] = &[
        (&["you", "control"], "ctrl:you"),
        (&["you", "don't", "control"], "not:ctrl:you"),
        (&["an", "opponent", "controls"], "ctrl:opponent"),
        (&["your", "opponents", "control"], "ctrl:opponent"),
        (&["you", "own"], "owner:you"),
    ];
    const KEYWORDS: &[&str] = &[
        "flying",
        "defender",
        "deathtouch",
        "haste",
        "trample",
        "vigilance",
        "reach",
        "lifelink",
        "menace",
        "hexproof",
        "indestructible",
        "shadow",
        "infect",
        "horsemanship",
    ];
    let word = |i: usize| words.get(i).map_or("", String::as_str);
    let mut out = vec![Asked::new()];
    let mut at = from;
    let all = |out: &mut Vec<Asked>, feature: String| {
        for asks in out.iter_mut() {
            asks.insert(feature.clone());
        }
    };
    loop {
        if let Some((said, feature)) = CONTROL
            .iter()
            .find(|(said, _)| said.iter().enumerate().all(|(i, w)| word(at + i) == *w))
        {
            all(&mut out, (*feature).to_string());
            at += said.len();
            continue;
        }
        if ["with", "without"].contains(&word(at)) && KEYWORDS.contains(&word(at + 1)) {
            let feature = format!("kw:{}", word(at + 1));
            all(
                &mut out,
                if word(at) == "with" {
                    feature
                } else {
                    opposite(&feature)
                },
            );
            at += 2;
            continue;
        }
        // "that's a Zombie or Mutant", "that are attacking".
        if word(at) == "that's" || word(at) == "that" && word(at + 1) == "are" {
            let mut next = at + if word(at) == "that's" { 1 } else { 2 };
            if ["a", "an"].contains(&word(next)) {
                next += 1;
            }
            let mut any = Vec::new();
            while let Some(asks) = asks(word(next), known) {
                any.push(asks);
                next += 1;
                if word(next) == "," {
                    next += 1;
                }
                if ["or", "and/or"].contains(&word(next)) {
                    next += 1;
                    if ["a", "an"].contains(&word(next)) {
                        next += 1;
                    }
                }
            }
            if !any.is_empty() {
                out = out
                    .iter()
                    .flat_map(|one| any.iter().map(move |two| one | two))
                    .collect();
                at = next;
                continue;
            }
        }
        return (out, at);
    }
}
