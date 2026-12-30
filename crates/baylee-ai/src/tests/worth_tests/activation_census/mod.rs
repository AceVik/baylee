//! Exact activation-reader census over the compiled card pool.

mod pins;
mod wishlist;

use super::*;

fn count_pool_activations(v: &PlayerView, origin: Origin) -> (usize, usize) {
    let (mut read, mut of) = (0usize, 0usize);
    for def in baylee_cards::all() {
        for face in 0..def.faces.len() {
            for ability in def.abilities_for_face(face) {
                let effects = match ability {
                    AbilityDef::ModalActivated {
                        mana_ability: false,
                        ..
                    } => {
                        // Activation valuation refuses unbound mode semantics.
                        of += 1;
                        continue;
                    }
                    AbilityDef::Activated {
                        effects,
                        mana_ability: false,
                        ..
                    }
                    | AbilityDef::ActivatedConditional {
                        effects,
                        mana_ability: false,
                        ..
                    }
                    | AbilityDef::Loyalty { effects, .. } => *effects,
                    _ => continue,
                };
                of += 1;
                if agent()
                    .effects_worth(v, origin, effects, Aim::Source, 0)
                    .is_some()
                {
                    read += 1;
                }
            }
        }
    }
    (read, of)
}

/// How many of the pool's activated and loyalty abilities the table reads,
/// as `(read, of)`, on an empty board.
///
/// An unread ability is one the house leaves alone (a deep profile's
/// loyalty falls back to `effect_value`). The floor catches a row lost; the
/// ceiling catches a wildcard that would read everything as worth
/// something, which is the one change that would make every unread ability
/// a guess.
#[test]
fn the_table_reads_most_of_what_the_pool_activates() {
    let v = view(0, &[20, 20], vec![]);
    let origin = Origin {
        id: obj(1),
        object: None,
    };
    let (read, of) = count_pool_activations(&v, origin);
    // Exact `(read, of)` pin loaded from `pins/baseline.tsv` + sorted
    // `pins/deltas/*.tsv` so additions and reader regressions stay reviewed
    // without merge conflicts on this file.
    let expected = pins::load();
    assert_eq!(
        (read, of),
        (expected.read, expected.of),
        "activated/loyalty reader census"
    );

    // Pin the new readable rows to their cards rather than only to the census.
    for (name, label) in [
        ("Withered Wretch", "graveyard exile"),
        ("Dwarven Armorer", "both counter kinds on one activation"),
        ("Ouphe Vandals", "destroy the targeted ability's source"),
        ("Vessel of Nascency", "take one of the revealed cards"),
        (
            "Shigeki, Jukai Visionary",
            "put one revealed land onto the battlefield",
        ),
        ("Goblin Tinkerer", "damage from the destroyed artifact"),
        ("Basking Rootwalla", "self-pump"),
    ] {
        let card = baylee_cards::decks::by_name(name).unwrap();
        let Some(AbilityDef::Activated { effects, .. }) = baylee_cards::by_index(card)
            .unwrap()
            .abilities_for_face(0)
            .first()
        else {
            panic!("{name}'s first ability is activated");
        };
        assert!(
            agent()
                .effects_worth(&v, origin, effects, Aim::Source, 0)
                .is_some(),
            "{name}'s {label} stays readable"
        );
    }

    // And one sentence it has no row for stays unread: Aminatou's −6
    // exchanges every nontoken permanent's controller around the table,
    // which is worth what the table looks like after, and nothing here
    // works that out.
    let aminatou = baylee_cards::decks::by_name("Aminatou, the Fateshifter").unwrap();
    let Some(AbilityDef::Loyalty { effects, .. }) = baylee_cards::by_index(aminatou)
        .unwrap()
        .abilities_for_face(0)
        .get(2)
    else {
        panic!("Aminatou's third ability is her −6");
    };
    assert_eq!(
        agent().effects_worth(&v, origin, effects, Aim::Source, 0),
        None
    );

    // A modifier now reads on its target, but it must not make a linked,
    // conditional delayed effect look immediate and certain.
    for name in [
        "Kjeldoran Guard",
        "Kjeldoran Elite Guard",
        "Heart Wolf",
        "War Barge",
    ] {
        let index = baylee_cards::decks::by_name(name).unwrap();
        let definition = baylee_cards::by_index(index).unwrap();
        let mut checked = 0;
        for ability in definition.abilities_for_face(0) {
            let (AbilityDef::Activated { effects, .. }
            | AbilityDef::ActivatedConditional { effects, .. }) = ability
            else {
                continue;
            };
            checked += 1;
            assert_eq!(
                agent().effects_worth(&v, origin, effects, Aim::Source, 0),
                None,
                "{name}: the future zone-change exchange stays unread"
            );
        }
        assert_eq!(checked, 1, "{name}: one activation checked");
    }
}

/// Verifies `pins/baseline.tsv` and every `pins/deltas/*.tsv` load cleanly,
/// and that unknown keys or negative totals panic.
#[test]
fn activation_census_pins_load_cleanly() {
    let loaded = pins::load();
    assert!(loaded.of > 0 && loaded.read <= loaded.of);

    let mut adjusted = loaded;
    adjusted.apply_delta_str(
        "# synthetic delta\nnote\twave check\nread\t+3\nof\t+5\tcomment\n",
        "synthetic",
    );
    assert_eq!(adjusted.read, loaded.read + 3);
    assert_eq!(adjusted.of, loaded.of + 5);

    let bad_key = std::panic::catch_unwind(|| {
        let mut p = loaded;
        p.apply_delta_str("unknown_key\t+1\n", "bad_key");
    });
    assert!(
        bad_key.is_err(),
        "unknown activation census keys must panic"
    );

    let underflow = std::panic::catch_unwind(|| {
        let mut p = pins::ActivationCensusPin { read: 0, of: 1 };
        p.apply_delta_str("read\t-1\n", "underflow");
    });
    assert!(underflow.is_err(), "negative activation counts must panic");
}

/// Reconcile the census delta against every card in the first Partial batch.
#[test]
fn first_partial_completion_changes_exactly_three_activation_reader_rows() {
    let v = view(0, &[20, 20], vec![]);
    let origin = Origin {
        id: obj(1),
        object: None,
    };
    let reader = agent();
    // Bone Shaman's former empty activation contributed one readable zero.
    assert_eq!(
        reader.effects_worth(&v, origin, &[], Aim::Source, 0),
        Some(0)
    );

    for (name, expected) in [
        ("Arcum's Weathervane", 2),
        ("Bone Shaman", 1),
        ("Energy Storm", 0),
        ("Fire Covenant", 0),
        ("Incinerate", 0),
        ("Lhurgoyf", 0),
        ("Lost Order of Jarkeld", 0),
        ("Shyft", 0),
        // A real readable activation guards against a reader that refuses all.
        ("Jayemdae Tome", 1),
    ] {
        let index = baylee_cards::decks::by_name(name).unwrap();
        let definition = baylee_cards::by_index(index).unwrap();
        let rows: Vec<_> = (0..definition.faces.len())
            .flat_map(|face| definition.abilities_for_face(face))
            .filter(|ability| {
                matches!(
                    ability,
                    AbilityDef::Activated {
                        mana_ability: false,
                        ..
                    } | AbilityDef::ActivatedConditional {
                        mana_ability: false,
                        ..
                    } | AbilityDef::ModalActivated {
                        mana_ability: false,
                        ..
                    } | AbilityDef::Loyalty { .. }
                )
            })
            .collect();
        assert_eq!(rows.len(), expected, "{name}: exact census members");
        for row in rows {
            let (AbilityDef::Activated { effects, .. }
            | AbilityDef::ActivatedConditional { effects, .. }
            | AbilityDef::Loyalty { effects, .. }) = row
            else {
                panic!("{name} does not contribute an unbound modal activation");
            };
            assert_eq!(
                reader
                    .effects_worth(&v, origin, effects, Aim::Source, 0)
                    .is_some(),
                name == "Jayemdae Tome",
                "{name}: supertype changes and live regeneration grants stay unread"
            );
        }
    }
}
