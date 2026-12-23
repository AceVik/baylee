//! A token named after a card: "create a Giant Badger token".
//!
//! Such a token has the characteristics of the card with that name (CR
//! 111.11), its mana cost among them, so its definition is read from the
//! card's own script. A `CopyPermanent` line that names a card is written as
//! a `Token` line whose stem begins with [`PREFIX`]; from there on the ledger
//! and every rule about created tokens treat it as any other token.

use super::{SubtypeCatalogs, TokenBody, TokenLookup, read_face};
use crate::scriptgen::CardScript;
use baylee_cards_dsl::KeywordSet;
use std::fmt::Write as _;

/// What the stem of a card's script begins with; no token script has it.
pub const PREFIX: &str = "card__";

/// Where a [`CardScript`] line names an object of the game and no card.
const DEFINED: &[&str] = &[
    "Targeted",
    "ThisTargeted",
    "ParentTarget",
    "Triggered",
    "DelayTrigger",
    "Remembered",
    "Chosen",
    "Valid",
    "Imprinted",
    "Self",
    "Enchanted",
    "Equipped",
    "Original",
    "Effect",
    "ExiledWith",
    "TopOf",
];

/// The stem of the card a name belongs to.
fn stem_of(name: &str) -> String {
    let words = name.chars().filter_map(|c| match c {
        ' ' | '-' => Some('_'),
        c if c.is_ascii_alphanumeric() => Some(c.to_ascii_lowercase()),
        _ => None,
    });
    PREFIX.chars().chain(words).collect()
}

/// Rewrites every "create a … token" that names a card into the `Token` line
/// it is.
pub fn name_card_tokens(script: &mut CardScript) {
    let bodies = script
        .rules
        .iter_mut()
        .map(|(_, body)| body)
        .chain(script.svars.values_mut());
    for body in bodies {
        if let Some(line) = as_token_line(body) {
            *body = line;
        }
    }
}

fn as_token_line(body: &str) -> Option<String> {
    let mut parts: Vec<String> = body
        .split('|')
        .map(|part| part.trim().to_string())
        .collect();
    let (head, api) = parts.first()?.split_once('$')?;
    if api.trim() != "CopyPermanent" {
        return None;
    }
    let named = parts
        .iter()
        .find_map(|part| part.strip_prefix("DefinedName$"))?
        .trim()
        .to_string();
    if DEFINED.iter().any(|word| named.starts_with(word)) || !named.is_ascii() {
        return None;
    }
    let first = format!("{head}$ Token");
    for part in &mut parts {
        let Some((key, value)) = part.split_once('$') else {
            continue;
        };
        *part = match key {
            "DefinedName" => format!("TokenScript$ {}", stem_of(&named)),
            "NumCopies" => format!("TokenAmount${value}"),
            "Controller" => format!("TokenOwner${value}"),
            _ => continue,
        };
    }
    parts[0] = first;
    Some(parts.join(" | "))
}

impl TokenLookup {
    /// The script of the card a [`PREFIX`] stem names.
    pub(super) fn card_text(&self, stem: &str) -> Option<String> {
        let slug = stem.strip_prefix(PREFIX)?;
        let folder = self.cards.as_ref()?.join(slug.get(..1)?);
        std::fs::read_to_string(folder.join(format!("{slug}.txt"))).ok()
    }
}

/// How an ability is printed, which is how its sentence is told from the
/// others of the card.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Said {
    kind: Kind,
    /// The mana an activated ability costs, as it is printed.
    mana: String,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Kind {
    /// "When …", "Whenever …", "At …" (CR 603.1).
    Trigger,
    /// "Cost: effect" (CR 602.1).
    Activated,
    /// Any other sentence, and a keyword with a number or a quality.
    Static,
}

impl Said {
    pub(super) fn of(ability: &str) -> Self {
        let (head, rest) = ability.split_once('(').unwrap_or((ability, ""));
        let kind = match head {
            "triggered!" => Kind::Trigger,
            "activated!" | "mana_ability!" | "loyalty!" => Kind::Activated,
            _ => Kind::Static,
        };
        let mana = rest
            .strip_prefix("cost!(\"")
            .and_then(|cost| cost.split('"').next())
            .filter(|_| kind == Kind::Activated)
            .unwrap_or_default();
        Self {
            kind,
            mana: mana.to_string(),
        }
    }

    /// Whether this is the ability `sentence` says.
    fn fits(&self, sentence: &str) -> bool {
        if self.kind != Kind::Activated {
            return true;
        }
        let cost = sentence.split(": ").next().unwrap_or_default();
        let printed: String = cost
            .split_inclusive('}')
            .filter_map(|part| part.find('{').map(|at| &part[at..]))
            .filter(|symbol| !["{T}", "{Q}", "{E}"].contains(symbol))
            .collect();
        printed == self.mana
    }
}

impl Kind {
    fn of_sentence(sentence: &str) -> Self {
        // "Landfall — Whenever …": an ability word has no rules meaning.
        let body = sentence
            .split_once(" — ")
            .map_or(sentence, |(_, rest)| rest);
        if ["When ", "Whenever ", "At "]
            .iter()
            .any(|head| body.starts_with(head))
        {
            Self::Trigger
        } else if body
            .split_once(": ")
            .is_some_and(|(cost, _)| !cost.contains(['.', '"']))
        {
            Self::Activated
        } else {
            Self::Static
        }
    }
}

/// The sentence of a card's English text each ability was printed as, in the
/// order of the abilities; `None` when they cannot be told apart. A line of
/// keywords the token has as such is not among them, and of a mixed line
/// ("Flying, protection from red") only the rest is.
fn sentences_of(says: &[Said], english: &str) -> Option<Vec<String>> {
    let mut printed: Vec<(Kind, String)> = Vec::new();
    for line in baylee_core::oracle::sentences(english) {
        let line = line.trim();
        // "({T}: Add {C}.)": what a basic land says of itself.
        let line = line
            .strip_prefix('(')
            .and_then(|inner| inner.strip_suffix(')'))
            .unwrap_or(line);
        let bare = line.split(" (").next().unwrap_or(line);
        let plain = |word: &str| KeywordSet::from_printed(word).is_some();
        if !bare.contains(['.', ':', '"']) {
            let rest: Vec<&str> = bare.split(", ").filter(|word| !plain(word)).collect();
            let Some(first) = rest.first() else {
                continue;
            };
            if rest.len() < bare.split(", ").count() {
                let (head, tail) = first.split_at_checked(1)?;
                let mut said = head.to_uppercase() + tail;
                for more in &rest[1..] {
                    said.push_str(", ");
                    said.push_str(more);
                }
                printed.push((Kind::Static, said));
                continue;
            }
        }
        printed.push((Kind::of_sentence(line), line.to_string()));
    }
    let of = |kind: Kind| -> Vec<&String> {
        printed
            .iter()
            .filter(|(is, _)| *is == kind)
            .map(|(_, line)| line)
            .collect()
    };
    let mut taken = [0_usize; 3];
    let mut out = Vec::with_capacity(says.len());
    for ability in says {
        let kind = ability.kind;
        let lines = of(kind);
        let all = says.iter().filter(|other| other.kind == kind).count();
        let at = &mut taken[kind as usize];
        // One static sentence may be several abilities ("can't block and
        // can't be blocked"); every other one is one.
        let line = if kind == Kind::Static && lines.len() == 1 {
            lines[0]
        } else if lines.len() == all {
            lines[*at]
        } else {
            return None;
        };
        *at += 1;
        if !ability.fits(line) {
            return None;
        }
        out.push(line.clone());
    }
    [Kind::Trigger, Kind::Activated, Kind::Static]
        .into_iter()
        .all(|kind| of(kind).is_empty() || says.iter().any(|ability| ability.kind == kind))
        .then_some(out)
}

impl TokenBody {
    /// Writes what each ability says into the literal, from the card's
    /// English text. `None` when the text does not fit the abilities.
    #[must_use]
    pub fn say(mut self, english: &str) -> Option<Self> {
        let words = sentences_of(&self.says, english)?;
        if words.is_empty() {
            return Some(self);
        }
        let front = self.literal.strip_suffix(TAIL)?;
        self.literal = format!("{front}    words: &{words:?},\n{TAIL}");
        Some(self)
    }
}

/// How every `TokenDef` literal ends.
const TAIL: &str = "    ..TokenDef::DEFAULT\n}";

/// A card's script as the token it makes: everything a token prints is read
/// by the token reader, and the mana cost is added to what it wrote.
pub(super) fn read_card(
    text: &str,
    cats: &SubtypeCatalogs,
    tokens: Option<&TokenLookup>,
) -> Option<TokenBody> {
    let head = |line: &str, name: &str| line.strip_prefix(name).map(|v| v.trim().to_string());
    let mut cost = None;
    let mut card = None;
    let mut english = String::new();
    let mut coloured = false;
    let mut kept = Vec::new();
    for line in text.lines().map(str::trim_end) {
        if let Some(raw) = head(line, "ManaCost:") {
            if cost.replace(raw).is_some() {
                return None;
            }
            continue;
        }
        coloured |= line.starts_with("Colors:");
        card = card.or_else(|| head(line, "Name:"));
        if let Some(text) = head(line, "Oracle:") {
            english = text.replace("\\n", "\n");
        }
        // Hints for a deck builder, and nothing a permanent has.
        if ["DeckHas:", "DeckHints:", "DeckNeeds:", "AI:"]
            .iter()
            .any(|hint| line.starts_with(hint))
        {
            continue;
        }
        // "1+*" is how a card prints what a token script writes as "*+1".
        if let Some((power, toughness)) = line.split_once('/')
            && power.starts_with("PT:")
            && let Some(plus) = toughness.strip_suffix("+*")
        {
            kept.push(format!("{power}/*+{plus}"));
            continue;
        }
        kept.push(line.to_string());
    }
    let cost = cost?;
    let braced = if cost.eq_ignore_ascii_case("no cost") {
        None
    } else {
        Some(crate::scriptgen::braced_mana_cost(&cost)?)
    };
    if !coloured && let Some(braced) = &braced {
        let colors = baylee_core::mana::ManaCost::try_parse(braced)
            .ok()?
            .colors();
        let words: Vec<&str> = [
            (baylee_core::color::Color::White, "white"),
            (baylee_core::color::Color::Blue, "blue"),
            (baylee_core::color::Color::Black, "black"),
            (baylee_core::color::Color::Red, "red"),
            (baylee_core::color::Color::Green, "green"),
        ]
        .into_iter()
        .filter(|(color, _)| colors.contains(*color))
        .map(|(_, word)| word)
        .collect();
        if !words.is_empty() {
            kept.push(format!("Colors:{}", words.join(",")));
        }
    }
    let mut token = read_face(&kept.join("\n"), cats, tokens, false, None)?;
    if let Some(braced) = braced {
        let front = token.literal.strip_suffix(TAIL)?;
        token.literal = format!("{front}    mana_cost: mana!(\"{braced}\"),\n{TAIL}");
        let _ = write!(token.doc, " Costs {braced}, as the card of that name.");
    }
    token.constant.push_str("_CARD");
    token.card = Some(card?);
    // The words themselves are written from the printing the generator has;
    // a card whose sentences cannot be told apart is not read at all.
    sentences_of(&token.says, &english)?;
    Some(token)
}

#[cfg(test)]
mod tests {
    use super::*;

    const TRIGGER: &str = "triggered!(Trigger::ETB, &[])";
    const STATIC: &str = "static_ability!(Filter::This, Modifier::CantBlock)";
    const TAP: &str = "mana_ability!(&[])";
    const PAID: &str = "activated!(cost!(\"{1}\", TapSelf), &[])";

    fn words(abilities: &[&str], english: &str) -> Option<Vec<String>> {
        let says: Vec<Said> = abilities.iter().map(|ability| Said::of(ability)).collect();
        sentences_of(&says, english)
    }

    #[test]
    fn each_ability_has_its_sentence() {
        let bog = "Flying (It flies.)\nWhen Bog dies, draw a card.\nOther Slugs have \"{T}: Add {B}.\"\n{1}, {T}: Add {B}.";
        assert_eq!(
            words(&[STATIC, PAID, TRIGGER], bog).expect("three of three"),
            [
                "Other Slugs have \"{T}: Add {B}.\"",
                "{1}, {T}: Add {B}.",
                "When Bog dies, draw a card.",
            ]
        );
        // Two of a kind stand in the printed order.
        let two = "Landfall — Whenever a land enters, scry 1.\nAt the beginning of your upkeep, sacrifice Bog.";
        assert_eq!(
            words(&[TRIGGER, TRIGGER], two).expect("both"),
            two.split('\n').collect::<Vec<_>>()
        );
        // One sentence of several static abilities says each of them.
        assert_eq!(
            words(&[STATIC, STATIC], "Bog can't block and can't be blocked.").map(|w| w.len()),
            Some(2)
        );
    }

    #[test]
    fn a_keyword_the_token_has_is_no_ability_of_it() {
        assert_eq!(words(&[], "Flying, haste"), Some(Vec::new()));
        assert_eq!(
            words(
                &[STATIC, STATIC],
                "Flying, protection from red and from green"
            )
            .expect("the rest of the line"),
            ["Protection from red and from green"; 2]
        );
        // What a basic land's reminder text says is its mana ability.
        assert_eq!(
            words(&[TAP], "({T}: Add {C}.)").expect("without its parentheses"),
            ["{T}: Add {C}."]
        );
    }

    #[test]
    fn a_text_that_does_not_fit_is_refused() {
        assert_eq!(words(&[TRIGGER], "{T}: Add {G}."), None);
        // Two activated abilities in another order than the printed one.
        let two = "{T}: Add {G}.\n{1}, {T}: Draw a card.";
        assert!(words(&[TAP, PAID], two).is_some());
        assert_eq!(words(&[PAID, TAP], two), None);
        // A sentence nothing was read of, and an ability nothing says.
        assert_eq!(words(&[], "Bog can't block."), None);
        assert_eq!(words(&[TAP, TAP], "{T}: Add {G}."), None);
        assert_eq!(words(&[TAP], "{T}: Add {G}.\n{1}: Untap Bog."), None);
    }
}
