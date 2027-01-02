//! Compare every compiled card face with its pinned printing, without fetching.

use crate::printings::{cached_printing, cached_printing_by_id};
use baylee_cards::dsl::{Amount, CardDef, CounterKind, EnterModifier, FaceDef};
use baylee_core::mana::ManaCost;
use serde_json::Value;
use std::path::Path;

fn printing(root: &Path, card: &CardDef) -> Option<Value> {
    let name = card
        .faces
        .iter()
        .map(|f| f.name)
        .collect::<Vec<_>>()
        .join(" // ");
    cached_printing(root, &name)
        .filter(|data| data["id"] == card.scryfall_id)
        .or_else(|| {
            cached_printing(root, card.name()).filter(|data| data["id"] == card.scryfall_id)
        })
        .or_else(|| cached_printing_by_id(root, card.scryfall_id))
        .filter(|data| data["id"] == card.scryfall_id && data["oracle_id"] == card.oracle_id)
}

fn enters_with_x(face: &FaceDef) -> bool {
    face.enter_modifiers.iter().any(|modifier| {
        matches!(
            modifier,
            EnterModifier::WithCounters {
                kind: CounterKind::Loyalty,
                amount: Amount::X
            }
        )
    })
}

/// A star is defined by rules text. A missing numeric field on either
/// side of the comparison still matters, including on the back face.
fn differences(face: &'static FaceDef, printed: &Value) -> Vec<String> {
    let mut errors = Vec::new();
    for (field, actual) in [
        ("power", face.power.map(i32::from)),
        ("toughness", face.toughness.map(i32::from)),
        ("loyalty", face.loyalty.map(i32::from)),
        ("defense", face.defense.map(i32::from)),
    ] {
        let expected = printed[field].as_str();
        if expected.is_some_and(|s| s.contains('*')) && actual.is_some() {
            continue;
        }
        // Loyalty X is counters the permanent enters with (CR 306.5b), which
        // the face has to say; its number is 0 anywhere else (CR 107.3g).
        if field == "loyalty" && expected == Some("X") && actual == Some(0) && enters_with_x(face) {
            continue;
        }
        let value = actual.map(|n| n.to_string());
        if expected != value.as_deref() {
            errors.push(format!(
                "{field} printed {}, defined {}",
                expected.unwrap_or("absent"),
                value.as_deref().unwrap_or("absent")
            ));
        }
    }
    let cost = printed["mana_cost"].as_str().unwrap_or_default();
    if (!face.disturb || !cost.is_empty()) && ManaCost::try_parse(cost) != Ok(face.mana_cost) {
        errors.push(format!(
            "mana cost printed {cost:?}, defined {}",
            face.mana_cost
        ));
    }
    let types =
        crate::scryfall::current_type_line(printed["type_line"].as_str().unwrap_or_default());
    // The planar deck records only the card type (CR 311.2).
    let types = if face.types == baylee_core::types::TypeSet::PLANE {
        types.split(" — ").next().unwrap_or_default()
    } else {
        &types
    };
    let actual = baylee_cards::pool::type_line(face);
    if types.trim() != actual {
        errors.push(format!("type line printed {types:?}, defined {actual:?}"));
    }
    errors
}

pub(crate) fn run(root: &Path) -> anyhow::Result<()> {
    let mut checked = 0;
    let mut cards = 0;
    let mut missing = 0;
    let mut problems = 0;
    for card in baylee_cards::registered() {
        cards += 1;
        let Some(payload) = printing(root, card) else {
            println!(
                "{}: missing cached printing {}",
                card.name(),
                card.scryfall_id
            );
            missing += 1;
            continue;
        };
        let printed = payload["card_faces"]
            .as_array()
            .map_or_else(|| std::slice::from_ref(&payload), Vec::as_slice);
        // A prepared spell is a link to a face in another definition.
        let mut faces: Vec<_> = card.faces.iter().collect();
        if payload["layout"] == "prepare" && faces.len() == 1 {
            for ability in card.abilities {
                if let baylee_cards::dsl::AbilityDef::Prepared { card: index, face } = ability
                    && let Some(linked) =
                        baylee_cards::by_index(*index).and_then(|c| c.faces.get(usize::from(*face)))
                {
                    faces.push(linked);
                }
            }
        }
        if printed.len() != faces.len() {
            println!(
                "{}: {} printed faces, {} defined",
                card.name(),
                printed.len(),
                faces.len()
            );
            problems += 1;
        }
        for (face, data) in faces.into_iter().zip(printed) {
            checked += 1;
            for error in differences(face, data) {
                println!("{}: {error}", face.name);
                problems += 1;
            }
        }
    }
    println!(
        "check-faces: {cards} cards, {checked} faces, {missing} missing printings, {problems} differences"
    );
    anyhow::ensure!(
        checked > 0 && missing == 0 && problems == 0,
        "card face check incomplete or inconsistent"
    );
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use baylee_core::types::TypeSet;
    use serde_json::json;

    #[test]
    fn checks_numbers_in_both_directions_and_the_whole_type_line() {
        static FACE: FaceDef = FaceDef {
            types: TypeSet::CREATURE,
            power: Some(2),
            toughness: Some(3),
            ..FaceDef::DEFAULT
        };
        let mut printed =
            json!({"power":"2","toughness":"3","type_line":"Creature","mana_cost":""});
        assert!(differences(&FACE, &printed).is_empty());
        printed["mana_cost"] = json!("{0}");
        assert_eq!(differences(&FACE, &printed).len(), 1);
        let other = json!({"power":"4","loyalty":"3","defense":"5","type_line":"Creature — Human","mana_cost":"{U}"});
        let errors = differences(&FACE, &other);
        for field in [
            "power",
            "toughness",
            "loyalty",
            "defense",
            "type line",
            "mana cost",
        ] {
            assert!(errors.iter().any(|e| e.starts_with(field)), "{errors:?}");
        }
    }

    #[test]
    fn loyalty_three_is_distinct_from_four() {
        static FACE: FaceDef = FaceDef {
            types: TypeSet::PLANESWALKER,
            loyalty: Some(3),
            ..FaceDef::DEFAULT
        };
        let printed = json!({"type_line":"Planeswalker","loyalty":"4"});
        assert_eq!(
            differences(&FACE, &printed),
            ["loyalty printed 4, defined 3"]
        );
    }

    #[test]
    fn loyalty_x_needs_the_counters_it_stands_for() {
        static BARE: FaceDef = FaceDef {
            types: TypeSet::PLANESWALKER,
            loyalty: Some(0),
            ..FaceDef::DEFAULT
        };
        static WITH_X: FaceDef = FaceDef {
            enter_modifiers: &[EnterModifier::WithCounters {
                kind: CounterKind::Loyalty,
                amount: Amount::X,
            }],
            ..BARE
        };
        let printed = json!({"type_line":"Planeswalker","loyalty":"X"});
        assert!(differences(&WITH_X, &printed).is_empty());
        assert_eq!(
            differences(&BARE, &printed),
            ["loyalty printed X, defined 0"]
        );
    }
}
