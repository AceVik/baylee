//! A token named after a card: "create a Giant Badger token".
//!
//! Such a token has the characteristics of the card with that name (CR
//! 111.11), its mana cost among them, so its definition is read from the
//! card's own script. A `CopyPermanent` line that names a card is written as
//! a `Token` line whose stem begins with [`PREFIX`]; from there on the ledger
//! and every rule about created tokens treat it as any other token.

use super::{SubtypeCatalogs, TokenBody, TokenLookup, read_face};
use crate::scriptgen::CardScript;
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

/// A card's script as the token it makes: everything a token prints is read
/// by the token reader, and the mana cost is added to what it wrote.
pub(super) fn read_card(
    text: &str,
    cats: &SubtypeCatalogs,
    tokens: Option<&TokenLookup>,
) -> Option<TokenBody> {
    let head = |line: &str, name: &str| line.strip_prefix(name).map(|v| v.trim().to_string());
    let mut cost = None;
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
        let tail = "    ..TokenDef::DEFAULT\n}";
        let front = token.literal.strip_suffix(tail)?;
        token.literal = format!("{front}    mana_cost: mana!(\"{braced}\"),\n{tail}");
        let _ = write!(token.doc, " Costs {braced}, as the card of that name.");
    }
    token.constant.push_str("_CARD");
    Some(token)
}
