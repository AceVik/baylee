//! What each printed word asks of a definition.

use super::clauses::Clause;
use super::definition::{Node, Vocabulary, words_of};
use super::filters::{self, Found};
use super::offers::{self, flag};
use super::phrases::{self, Phrase};
use super::tokens::{made_tokens, tokens};
use super::{Asked, Finding};

pub(super) fn judge(
    clause: &Clause,
    nodes: &[Node],
    // Whether these are the clause's own ability and no other's.
    own: bool,
    known: &Vocabulary,
    asked: &mut Asked,
    out: &mut Vec<Finding>,
) {
    let words = phrases::words(&clause.says);
    let has = words_of(nodes);
    let mut numbers = Vec::new();
    for node in nodes {
        node.numbers(&mut |n| numbers.push(n));
    }
    lists(nodes, &mut numbers);
    let (found, outside) = filters::filters(nodes);
    let mut report = |rule: &'static str, missing: String, phrase: String| {
        let finding = Finding {
            rule,
            missing,
            phrase,
            clause: clause.printed.clone(),
        };
        if !out.contains(&finding) {
            out.push(finding);
        }
    };
    for phrase in phrases::phrases(&words, known) {
        asked.phrases += 1;
        for missing in unanswered(&phrase, &found, &outside, known) {
            report("object", missing, phrase.printed.clone());
        }
    }
    let says = |text: &str| super::super::mentions_word(&clause.says, text);

    chance(clause, nodes, &has, known, &mut report);
    durations(clause, nodes, &has, own, known, &mut report);
    if says("other") && counts_from_the_source(nodes) {
        let extra = "other than the source, and not than the one that counts";
        report("object", extra.into(), String::new());
    }
    targets(clause, &words, &has, own, &mut report);
    offers::judge(clause, nodes, &has, own, known, &mut report);
    tokens(&words, nodes, known, &mut report);
    sizes(&words, nodes, numbers, &mut report);
}

fn has_any(has: &[String], parts: &[&str]) -> bool {
    let named = |word: &String| parts.iter().any(|part| word.contains(part));
    has.iter().any(named)
}

/// "At random" and "in a random order".
fn chance(
    clause: &Clause,
    nodes: &[Node],
    has: &[String],
    known: &Vocabulary,
    report: &mut impl FnMut(&'static str, String, String),
) {
    let says = |text: &str| super::super::mentions_word(&clause.says, text);
    if says("at random") || says("random order") {
        let verb = |word: &String| known.described(word, "random") && !word.starts_with("LookAt");
        let random = has_any(has, &["Random"])
            || ["random", "at_random"].iter().any(|name| flag(nodes, name))
            || !has.iter().any(|word| word == "random") && has.iter().any(verb);
        if !random {
            report("random", "at random".into(), String::new());
        }
    }
}

/// How long an effect lasts.
fn durations(
    clause: &Clause,
    nodes: &[Node],
    has: &[String],
    own: bool,
    known: &Vocabulary,
    report: &mut impl FnMut(&'static str, String, String),
) {
    let says = |text: &str| super::super::mentions_word(&clause.says, text);
    for (said, answers) in [
        (
            "until end of turn",
            &[
                "EndOfTurn",
                "ThisTurn",
                "this_turn",
                "UntilEnd",
                "UntilEot",
                "end_of_turn",
                "until_eot",
            ][..],
        ),
        ("until your next turn", &["YourNextTurn", "NextTurn"][..]),
        ("until end of combat", &["Combat"][..]),
    ] {
        let ends =
            |word: &String| known.described(word, said) || known.described(word, "this turn");
        // The haste a token is made with ends with the turn.
        let haste = said == "until end of turn" && flag(nodes, "haste");
        if says(said) && !has_any(has, answers) && !has.iter().any(ends) && !haste {
            report("duration", said.into(), String::new());
        }
    }
    let ends = has_any(has, &["UntilEndOfTurn"])
        || flag(nodes, "haste_until_eot")
        || flag(nodes, "until_eot");
    // A spell is gone before the turn is, and what a die decides is printed
    // on lines of its own.
    let elsewhere = says("spell gains") || says("roll a d20");
    if own && ends && !clause.says.contains("turn") && !elsewhere {
        let extra = "an end of turn the text does not say";
        report("duration", extra.into(), String::new());
    }
}

/// A target asked for, and a target nobody asked for.
fn targets(
    clause: &Clause,
    words: &[String],
    has: &[String],
    own: bool,
    report: &mut impl FnMut(&'static str, String, String),
) {
    let targets = has_any(
        has,
        &[
            "TargetReq",
            "TargetSpec",
            "targets",
            "AnyTarget",
            "EQUIP_TARGET",
        ],
    );
    let asks_target = words.iter().enumerate().any(|(i, word)| {
        word == "target"
            && (i == 0
                || !["the", "that", "becomes", "a", "new", "can", "could"]
                    .contains(&words[i - 1].as_str()))
    });
    if asks_target && !targets {
        report("target", "target".into(), String::new());
    }
    // "Counter that spell", "earthbend 2" and "support 2" aim without the word.
    let requires = has_any(has, &["TargetReq"])
        && !has_any(has, &["Event", "Earthbend"])
        && !["bend", "support", "attached"]
            .iter()
            .any(|word| clause.says.contains(word));
    if requires && own && !clause.says.contains("target") {
        report(
            "target",
            "a target the text does not ask for".into(),
            String::new(),
        );
    }
}

/// The numbers, and among them the size a token has in its name.
fn sizes(
    words: &[String],
    nodes: &[Node],
    mut numbers: Vec<i64>,
    report: &mut impl FnMut(&'static str, String, String),
) {
    let mut made = Vec::new();
    made_tokens(nodes, &mut made);
    let by_name = made
        .iter()
        .filter(|(_, features)| features.iter().any(|f| f == "by:name"));
    let mut named = false;
    for (size, _) in by_name {
        named = true;
        numbers.extend(
            size.iter()
                .flat_map(|(power, toughness)| [power, toughness]),
        );
    }
    // What such a token can do is in quotation marks, and not here yet.
    let unquoted: Vec<String> = words
        .split(|word| word == "\"")
        .step_by(2)
        .flatten()
        .cloned()
        .collect();
    amounts(if named { &unquoted } else { words }, &numbers, report);
}

/// "Each legendary creature gets +1/+1 for each other": a count reads "other"
/// against the permanent that has the ability and not against each creature
/// that grows.
fn counts_from_the_source(nodes: &[Node]) -> bool {
    let own = nodes.windows(3).any(|call| {
        let [Node::Word(name), Node::Mark('!'), Node::Group(_, inner)] = call else {
            return false;
        };
        let [affected, rest @ ..] = &super::definition::parts(inner)[..] else {
            return false;
        };
        let itself = words_of(affected).iter().any(|word| word == "This");
        let counts = |found: &Found| {
            let from = found.around.iter().any(|word| word.contains("Count"));
            // "Other than the creature it is attached to" says which one, a count
            // of a shared type is taken from the creature that grows, and of
            // enchantments the Aura is one itself.
            let plain = |has: &filters::Asked| {
                let said = ["not:is:attachedtobysource", "type:enchantment"];
                let shared = has.iter().any(|f| f.starts_with("is:shares"));
                has.contains("another") && !shared && !said.iter().any(|f| has.contains(*f))
            };
            from && found.alternatives.iter().any(plain)
        };
        name == "static_ability"
            && !itself
            && rest
                .iter()
                .any(|part| filters::filters(part).0.iter().any(counts))
    });
    let inside =
        |node: &Node| matches!(node, Node::Group(_, inner) if counts_from_the_source(inner));
    own || nodes.iter().any(inside)
}

/// A number can be said by saying a thing that often: how many parts each
/// list has, and how many of them are of one kind.
fn lists(nodes: &[Node], numbers: &mut Vec<i64>) {
    for node in nodes {
        let Node::Group(bracket, inner) = node else {
            continue;
        };
        if *bracket != ' ' {
            let parts = super::definition::parts(inner);
            let heads: Vec<_> = parts.iter().map(|part| kind_of(part)).collect();
            for head in &heads {
                let alike = heads.iter().filter(|other| *other == head).count();
                numbers.extend(i64::try_from(alike).ok());
            }
            numbers.extend(i64::try_from(parts.len()).ok());
        }
        lists(inner, numbers);
    }
}

fn kind_of(part: &[Node]) -> Vec<&str> {
    let words = part.iter().map_while(|node| match node {
        Node::Word(word) => Some(word.as_str()),
        Node::Mark(':' | '&') => Some(""),
        _ => None,
    });
    words.filter(|word| !word.is_empty()).collect()
}

/// The words of a phrase the filter closest to it leaves out.
fn unanswered(
    phrase: &Phrase,
    found: &[Found],
    outside: &[String],
    known: &Vocabulary,
) -> Vec<String> {
    let mut out = Vec::new();
    for asks in &phrase.alternatives {
        if asks.is_empty() {
            continue;
        }
        let aimed = phrase.printed.starts_with("target");
        let missing = found.iter().flat_map(|found| {
            let aims = found.around.iter().any(|word| word.starts_with("Target"));
            found.alternatives.iter().map(move |has| {
                let missing: Vec<&String> = asks
                    .iter()
                    .filter(|f| !answered(f, has, &found.around, known) && !told(f, outside, known))
                    .collect();
                (missing, aimed && !aims)
            })
        });
        // Of two that leave as much open, the target's own is meant.
        let Some((least, _)) = missing.min_by_key(|(missing, other)| (missing.len(), *other))
        else {
            continue;
        };
        // Nothing in common: the clause says it in another way.
        if least.is_empty() || least.len() == asks.len() {
            continue;
        }
        out.extend(least.into_iter().cloned());
    }
    out.sort();
    out.dedup();
    out
}

/// Whether a construct beside the filters is named for this feature:
/// `CantBeBlockedByBlack`, `TypeSet::ARTIFACT`.
fn told(feature: &str, outside: &[String], known: &Vocabulary) -> bool {
    let named = |parts: &[&str]| {
        let has = |word: &String| parts.iter().any(|part| word.contains(part));
        outside.iter().any(has)
    };
    // "Attack you or planeswalkers you control" is one thing to forbid.
    let attacked =
        |word: &String| known.described(word, "attack") && known.described(word, "planeswalker");
    if ["ctrl:you", "type:planeswalker"].contains(&feature) && outside.iter().any(attacked) {
        return true;
    }
    if feature == "ctrl:you" {
        return named(&["YouControl", "YourPlaneswalker", "YourCreatures", "Domain"]);
    }
    if feature == "another" {
        // Two targets of one requirement are two objects.
        return named(&[
            "SaturatingSub",
            "SpellsCast",
            "EnterModifier",
            "DistinctFrom",
            "exactly",
            "counted",
            "min_others",
        ]);
    }
    // Whose it is and which one is not to be had from any word nearby.
    if feature.starts_with("ctrl:") || feature.starts_with("not:") {
        return false;
    }
    let value = feature
        .rsplit(':')
        .next()
        .unwrap_or_default()
        .replace('_', "");
    let plain = |word: &String| word.to_lowercase().replace('_', "");
    let says = ["kw:", "is:", "color:"]
        .iter()
        .any(|kind| feature.starts_with(kind));
    outside
        .iter()
        .any(|word| plain(word).contains(&value) || says && known.described(word, &value))
        || feature == "type:land" && named(&["Domain"])
}

fn answered(feature: &str, has: &filters::Asked, around: &[String], known: &Vocabulary) -> bool {
    if has.contains(feature) {
        return true;
    }
    let near = |words: &[&str]| {
        let named = |word: &String| words.iter().any(|part| word.contains(part));
        around.iter().any(named)
    };
    // "Except by creatures with flying" names the ones that are not meant.
    if near(&["CantBeBlockedBy", "CantBlock", "CantBeAttachedTo"])
        && has.contains(&filters::opposite(feature))
    {
        return true;
    }
    let described = |says: &str| around.iter().any(|word| known.described(word, says));
    match feature {
        "ctrl:you" => {
            const YOURS: &[&str] = &[
                "Control",
                "Sacrifice",
                "TapUntapped",
                "controlled_by",
                "controller",
                "Return",
            ];
            has.contains("this")
                || has.iter().any(|f| f.contains("yourplaneswalker"))
                || near(YOURS)
                || described("you control")
                || described("controller controls")
        }
        "ctrl:opponent" => near(&["Opponent"]),
        "another" => near(&[
            "Another",
            "Other",
            "exclude",
            "Except",
            "TappedUnless",
            "ControlCount",
            "must_change",
            "ControlledCount",
            "BattlefieldCount",
        ]),
        // Only creatures do these, and only to creatures is it anything.
        "type:creature" => near(&["Dies", "Attack", "Block", "Pump", "ModifyPT"]),
        "type:planeswalker" => has.iter().any(|feature| feature.contains("planeswalker")),
        "is:token" => near(&["Token"]),
        "is:tapped" => near(&["tapped", "Tapped"]),
        "is:untapped" => near(&["TapUntapped", "Tap"]),
        _ => false,
    }
}

const NUMBERS: &[&str] = &[
    "zero",
    "one",
    "two",
    "three",
    "four",
    "five",
    "six",
    "seven",
    "eight",
    "nine",
    "ten",
    "eleven",
    "twelve",
    "thirteen",
    "fourteen",
    "fifteen",
    "sixteen",
    "seventeen",
    "eighteen",
    "nineteen",
    "twenty",
];

/// Numbers from two on have to be in the definition, or one less for "three
/// or more".
fn amounts(
    words: &[String],
    numbers: &[i64],
    report: &mut impl FnMut(&'static str, String, String),
) {
    for (at, word) in words.iter().enumerate() {
        if word.starts_with('{') || word.contains('{') {
            continue;
        }
        let spelled = NUMBERS
            .iter()
            .position(|own| own == word)
            .and_then(|n| i64::try_from(n).ok());
        let values: Vec<i64> = spelled.map_or_else(
            || {
                let digits = word.trim_start_matches(['+', '-', '\u{2212}']);
                digits
                    .split('/')
                    .filter_map(|part| part.trim_start_matches(['+', '-', '\u{2212}']).parse().ok())
                    .collect()
            },
            |n| vec![n],
        );
        for value in values {
            if value >= 2
                && !numbers.contains(&value)
                && !numbers.contains(&(value - 1))
                && !numbers.contains(&(value + 1))
            {
                let to = (at + 3).min(words.len());
                report("number", value.to_string(), words[at..to].join(" "));
            }
        }
    }
}
