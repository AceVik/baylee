//! A reference script brought up to the card's current wording.
//!
//! The script is read for its structure, the printed text is the rule
//! (CR 108.1). Where a script was written against an older wording, or gives
//! the card a keyword no printing has, the difference is taken from the text
//! and not carried into the card.

use super::{FaceData, faces_of};
use crate::scriptgen::CardScript;
use crate::scryfall::ScryfallCard;
use std::borrow::Cow;

/// The keywords a card prints as nothing but their own name, as `K:` lines
/// spell them.
const BARE_KEYWORDS: [&str; 18] = [
    "deathtouch",
    "defender",
    "double strike",
    "fear",
    "first strike",
    "flash",
    "flying",
    "haste",
    "hexproof",
    "indestructible",
    "intimidate",
    "lifelink",
    "menace",
    "reach",
    "shadow",
    "shroud",
    "trample",
    "vigilance",
];

/// Whether the card says `new` everywhere the script's own copy of the text
/// says `old`, and neither says both.
fn reworded(printed: &str, scripted: &str, old: &str, new: &str) -> bool {
    printed.contains(new)
        && !printed.contains(old)
        && scripted.contains(old)
        && !scripted.contains(new)
}

fn face_as_printed(script: &CardScript, face: &FaceData) -> Option<CardScript> {
    let printed = face.oracle_text.to_ascii_lowercase();
    let scripted = script.oracle.to_ascii_lowercase();
    if printed.is_empty() {
        return None;
    }
    let unprinted = |line: &String| {
        let word = line.trim().to_ascii_lowercase();
        BARE_KEYWORDS.contains(&word.as_str()) && !printed.contains(&word)
    };
    let extra_keyword = script.keywords.iter().any(unprinted);
    // The reader asks the script's text which of the two a target is.
    let opponent_only = reworded(&printed, &scripted, "target player", "target opponent");
    // The same player in a duel, and a teammate's creature in a team game.
    let opponents_own = reworded(
        &printed,
        &scripted,
        "you don't control",
        "an opponent controls",
    );
    if !extra_keyword && !opponent_only && !opponents_own {
        return None;
    }
    let mut out = script.clone();
    out.keywords.retain(|line| !unprinted(line));
    if opponent_only {
        out.oracle = out.oracle.replace("arget player", "arget opponent");
    }
    if opponents_own {
        let bodies = out
            .rules
            .iter_mut()
            .map(|(_, body)| body)
            .chain(out.svars.values_mut());
        for body in bodies {
            *body = body.replace("YouDontCtrl", "OppCtrl");
        }
    }
    Some(out)
}

pub(super) fn faces_as_printed<'a>(
    script: &'a CardScript,
    faces: &[FaceData],
) -> Cow<'a, CardScript> {
    let Some(front) = faces.first() else {
        return Cow::Borrowed(script);
    };
    let mut out = face_as_printed(script, front).map_or(Cow::Borrowed(script), Cow::Owned);
    if let Some(back) = script.alternate.as_deref()
        && let Some(face) = faces.get(1)
        && let Some(corrected) = face_as_printed(back, face)
    {
        out.to_mut().alternate = Some(Box::new(corrected));
    }
    out
}

/// The script of `card` as its current text has it: what the generator reads.
#[must_use]
pub fn as_printed<'a>(card: &ScryfallCard, script: &'a CardScript) -> Cow<'a, CardScript> {
    faces_as_printed(script, &faces_of(card))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn face(oracle_text: &str) -> FaceData {
        FaceData {
            name: "Fixture".to_string(),
            mana_cost: "{1}".to_string(),
            type_line: "Sorcery".to_string(),
            oracle_text: oracle_text.to_string(),
            power: None,
            toughness: None,
            loyalty: None,
            defense: None,
            colors: None,
        }
    }

    fn script(lines: &str) -> CardScript {
        crate::scriptgen::parse(&format!("Name:Fixture\nManaCost:1\n{lines}"))
    }

    #[test]
    fn a_keyword_no_printing_has_is_not_read() {
        let script = script("K:Trample\nK:First Strike\nK:Ward:2\nOracle:First strike");
        let read = faces_as_printed(&script, &[face("First strike\nWard {2}")]);
        assert_eq!(read.keywords, ["First Strike", "Ward:2"]);
        let whole = faces_as_printed(&script, &[face("First strike, trample\nWard {2}")]);
        assert!(matches!(whole, Cow::Borrowed(_)));
    }

    #[test]
    fn a_target_is_the_player_the_card_names_today() {
        let script = script(
            "A:SP$ Discard | ValidTgts$ Player | NumCards$ 2 | Mode$ TgtChoose\n\
             Oracle:Target player discards two cards.",
        );
        let read = faces_as_printed(&script, &[face("Target opponent discards two cards.")]);
        assert_eq!(read.oracle, "Target opponent discards two cards.");
        // A card that says both has a target of each kind.
        let both = face("Target opponent discards two cards. Target player draws a card.");
        assert!(matches!(
            faces_as_printed(&script, &[both]),
            Cow::Borrowed(_)
        ));
    }

    #[test]
    fn a_creature_an_opponent_controls_is_not_a_teammates() {
        let script = script(
            "A:SP$ Pump | ValidTgts$ Creature.YouCtrl | SubAbility$ DBFight\n\
             SVar:DBFight:DB$ Fight | Defined$ ParentTarget | ValidTgts$ Creature.YouDontCtrl\n\
             Oracle:Target creature you control fights target creature you don't control.",
        );
        let today =
            face("Target creature you control fights target creature an opponent controls.");
        assert!(
            faces_as_printed(&script, &[today]).svars["DBFight"]
                .ends_with("ValidTgts$ Creature.OppCtrl")
        );
        let as_scripted =
            face("Target creature you control fights target creature you don't control.");
        assert!(matches!(
            faces_as_printed(&script, &[as_scripted]),
            Cow::Borrowed(_)
        ));
    }

    #[test]
    fn each_face_is_held_against_its_own_text() {
        let script = script("K:Flying\nOracle:Flying\n\nALTERNATE\n\nName:Back\nK:Flying\nK:Haste");
        let read = faces_as_printed(&script, &[face("Flying"), face("Haste")]);
        assert_eq!(read.keywords, ["Flying"]);
        assert_eq!(
            read.alternate.as_ref().expect("a back face").keywords,
            ["Haste"]
        );
    }
}
