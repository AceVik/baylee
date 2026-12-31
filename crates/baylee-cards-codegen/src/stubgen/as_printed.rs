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

/// Read a creature whose only abilities are prowess and a single attack
/// trigger. A printing can precede its reference. Require both lines in
/// full, including the comparison and the limit for each opponent.
pub(super) fn prowess_and_goad(
    faces: &[FaceData],
    cats: &crate::catalog::SubtypeCatalogs,
) -> Option<crate::body::CardBody> {
    let [face] = faces else { return None };
    if !face
        .type_line
        .split('—')
        .next()?
        .split_whitespace()
        .any(|ty| ty == "Creature")
    {
        return None;
    }
    let mut lines = face.oracle_text.lines().map(crate::lines::without_reminder);
    let keywords = match lines.next()?.trim() {
        "Prowess" => vec!["Prowess".to_owned()],
        "Prowess, prowess" => vec!["Prowess".to_owned(); 2],
        _ => return None,
    };
    let trigger = lines.next()?;
    let subject = trigger.trim().strip_prefix("Whenever ")?.strip_suffix(
        " attacks, for each opponent, tap up to one target creature that player controls with lesser power and goad it."
    )?;
    if lines.next().is_some() || (subject != face.name && subject != "this creature") {
        return None;
    }
    let mut body = crate::scriptgen::transcode(
        &CardScript {
            keywords,
            type_line: face.type_line.clone(),
            ..CardScript::default()
        },
        cats,
        None,
    )?;
    let filter = body.filter_static(
        "TARGET",
        "Filter::And(&[Filter::CREATURE, Filter::PowerLessThanSourcePower])",
    );
    let target = format!("TargetSpec::ObjectOfEachOpponent(&{filter})");
    body.abilities.push(format!(
        "triggered!(Trigger::Attacks(&Filter::This), &[Effect::TapTarget, \
            Effect::Goad {{ target: {target} }}], targets = Some(TargetReq::up_to({target}, 255)))"
    ));
    Some(body)
}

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

/// A printed escape price can differ from both the script and its reminder
/// text. Keep the separately parsed exile cost and accept only a complete
/// sequence of mana symbols on the escape line.
fn escape_price(oracle: &str, keywords: &[String]) -> Option<(usize, String)> {
    let mut prices = oracle.lines().filter_map(|line| {
        line.strip_prefix("Escape—")?
            .split_once(',')
            .map(|(price, _)| price)
    });
    let price = prices.next()?;
    if prices.next().is_some() || !price.starts_with('{') || !price.ends_with('}') {
        return None;
    }
    let raw = price[1..price.len() - 1].replace("}{", " ");
    if crate::scriptgen::braced_mana_cost(&raw).as_deref()? != price {
        return None;
    }
    let (at, cost) = keywords
        .iter()
        .enumerate()
        .find_map(|(at, line)| Some((at, line.strip_prefix("Escape:")?)))?;
    let (mana, exile) = cost.split_once(" ExileFromGrave<")?;
    if crate::scriptgen::braced_mana_cost(mana)? == price {
        return None;
    }
    Some((at, format!("Escape:{raw} ExileFromGrave<{exile}")))
}

/// The auxiliary action sometimes omits a qualification that is present
/// in the printed sentence. Only the matching action can take it on.
fn printed_action(body: &str, printed: &str) -> Option<String> {
    if let Some(count) = body.strip_prefix("Count$ValidGraveyard Card.named") {
        let name = count.split('/').next()?;
        if !name.is_empty()
            && printed.contains(&format!("for each card named {name} in your graveyard"))
        {
            return Some(body.replacen(
                &format!("Card.named{name}"),
                &format!("Card.named{name}+YouOwn"),
                1,
            ));
        }
    }
    let has = |field: &str| body.split('|').any(|part| part.trim() == field);
    if has("DB$ Pump")
        && has("Defined$ Targeted")
        && !body.contains("Condition")
        && printed.contains("If it's a creature, it gets +1/+1 until end of turn.")
    {
        return Some(format!(
            "{body} | ConditionDefined$ Targeted | ConditionPresent$ Creature | ConditionCompare$ GE1"
        ));
    }
    if has("DB$ ChangeZone")
        && has("Defined$ Remembered")
        && (has("Origin$ Exile") || has("Origin$ All"))
        && has("Destination$ Battlefield")
        && has("GainControl$ True")
        && printed.contains("then return that card to the battlefield under its owner's control")
        && !printed.contains("under your control")
    {
        return Some(body.replace("GainControl$ True", "GainControl$ False"));
    }
    if has("DB$ Dig")
        && has("DigNum$ 1")
        && has("ChangeValid$ Card.Land")
        && has("DestinationZone$ Battlefield")
        && has("Optional$ True")
        && !body.contains("Tapped$")
        && printed.contains("If it's a land card, you may put it onto the battlefield tapped.")
    {
        return Some(format!("{body} | Tapped$ True"));
    }
    None
}

fn face_as_printed(script: &CardScript, face: &FaceData) -> Option<CardScript> {
    let printed = face.oracle_text.to_ascii_lowercase();
    let scripted = script.oracle.to_ascii_lowercase();
    if printed.is_empty() {
        return None;
    }
    let kindred = crate::scriptgen::printed_creature::as_printed(script, &face.oracle_text);
    let script = kindred.as_ref().unwrap_or(script);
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
    let escape = escape_price(&face.oracle_text, &script.keywords);
    let mut changes = script
        .svars
        .iter()
        .filter_map(|(name, body)| {
            printed_action(body, &face.oracle_text).map(|action| (name, action))
        })
        .peekable();
    if !extra_keyword
        && !opponent_only
        && !opponents_own
        && escape.is_none()
        && changes.peek().is_none()
    {
        return kindred;
    }
    let mut out = script.clone();
    for (name, action) in changes {
        out.svars.insert(name.clone(), action);
    }
    if let Some((at, corrected)) = escape {
        out.keywords[at] = corrected;
    }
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
    fn a_printed_subtype_can_include_a_kindred_permanent() {
        let reference =
            script("S:Mode$ Continuous | Affected$ Creature.Elf+Other+YouCtrl | AddPower$ 1");
        let elves = faces_as_printed(&reference, &[face("Other Elves you control get +1/+0.")]);
        assert!(elves.rules[0].1.contains("Card.Elf+Other+YouCtrl"));
        for text in [
            "Other Elf creatures you control get +1/+0.",
            "Other non-Elf creatures you control get +1/+0.",
            "Create an Elf creature token.",
        ] {
            let kept = faces_as_printed(&reference, &[face(text)]);
            assert_eq!(kept.rules, reference.rules);
        }
    }

    #[test]
    fn escape_takes_its_mana_from_the_printing_and_keeps_the_exile_cost() {
        let script = script("K:Escape:2 B ExileFromGrave<3/Card.Other>");
        let printed =
            face("Flying\nEscape—{2}{B}{B}, Exile three other cards from your graveyard.");
        let read = faces_as_printed(&script, &[printed]);
        assert_eq!(read.keywords, ["Escape:2 B B ExileFromGrave<3/Card.Other>"]);
        assert!(escape_price("Escape—Discard a card, exile a card.", &script.keywords).is_none());
    }

    #[test]
    fn a_named_count_scopes_only_the_printed_graveyard() {
        let count = "Count$ValidGraveyard Card.namedFixture/Times.2";
        let other = "Draw a card for each card named Other in your graveyard.";
        assert_eq!(printed_action(count, other), None);
        assert_eq!(
            printed_action(
                count,
                "Draw a card for each card named Fixture in your graveyard."
            )
            .as_deref(),
            Some("Count$ValidGraveyard Card.namedFixture+YouOwn/Times.2")
        );
        assert_eq!(
            printed_action(
                count,
                "Draw a card for each card named Fixture in all graveyards."
            ),
            None
        );
    }

    #[test]
    fn a_blink_returns_to_the_printed_controller() {
        let action = "DB$ ChangeZone | Defined$ Remembered | Origin$ Exile | Destination$ Battlefield | GainControl$ True";
        assert!(
            printed_action(
                action,
                "Exile it, then return that card to the battlefield under its owner's control."
            )
            .unwrap()
            .ends_with("GainControl$ False")
        );
        assert_eq!(
            printed_action(
                action,
                "Exile it, then return that card to the battlefield under your control."
            ),
            None
        );
    }

    #[test]
    fn a_land_can_be_put_into_play_tapped() {
        let action = "DB$ Dig | DigNum$ 1 | ChangeValid$ Card.Land | DestinationZone$ Battlefield | Optional$ True";
        let printed = "If it's a land card, you may put it onto the battlefield tapped.";
        let amended = printed_action(action, printed).unwrap();
        assert!(amended.ends_with("Tapped$ True"));
        assert_eq!(printed_action(&amended, printed), None);
        assert_eq!(
            printed_action(
                action,
                "If it's a land card, you may put it onto the battlefield."
            ),
            None
        );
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
