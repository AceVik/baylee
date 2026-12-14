use super::{Portrait, Sample, Style};

fn rows(lines: &[&str]) -> Vec<String> {
    lines.iter().map(|line| (*line).to_owned()).collect()
}

#[test]
fn split_prints_outvote_a_one_of_and_keep_the_actual_majority_illustration() {
    let mut deck = rows(&[
        "1 Shivan Dragon",
        "1 Grizzly Bears scryfall=aaaaaaaa-1111-2222-3333-444444444444",
        "3 Grizzly Bears scryfall=bbbbbbbb-1111-2222-3333-444444444444",
        "12 Forest",
    ]);
    let portrait = Portrait::of("freeform", &deck, &rows(&["12 Serra Angel"]), &[]);
    let lead = portrait.digest.signature.as_ref().unwrap();
    assert_eq!(lead.name, "Grizzly Bears");
    assert_eq!(lead.scryfall_id, "bbbbbbbb-1111-2222-3333-444444444444");
    deck.reverse();
    assert_eq!(
        Portrait::of("freeform", &deck, &rows(&["12 Serra Angel"]), &[]),
        portrait
    );
    assert_eq!(portrait.style, Style::Unclear);
}

#[test]
fn commander_and_lands_do_not_invent_a_signature() {
    let deck = rows(&["4 Grizzly Bears", "1 Serra Angel", "1 Forest"]);
    let lead = rows(&["Serra Angel"]);
    let portrait = Portrait::of("commander", &deck, &[], &lead);
    assert!(portrait.digest.signature.is_none());
    assert_eq!(portrait.digest.leaders[0].name, lead[0]);
    let lands = Portrait::of("freeform", &rows(&["24 Island"]), &[], &[]);
    assert_eq!(lands.style, Style::Unclear);
    assert!(lands.digest.signature.is_none());
}

#[test]
fn a_plan_needs_enablers_and_payoffs_and_adequate_coverage() {
    let mut sample = Sample {
        total: 40,
        creatures: 8,
        answers: 14,
        value: 10,
        ..Default::default()
    };
    assert_eq!(sample.style(0), Style::Control);
    sample.ramp = 9;
    assert_eq!(sample.style(0), Style::Control);
    sample.big = 10;
    assert_eq!(sample.style(0), Style::Ramp);
    sample.tokens = 12;
    assert_eq!(sample.style(0), Style::Tokens);
    sample.slingers = 5;
    sample.spells = 20;
    assert_eq!(sample.style(0), Style::Spellslinger);
    sample.death = 4;
    sample.sac = 5;
    assert_eq!(sample.style(0), Style::Aristocrats);
    assert_eq!(sample.style(12), Style::Unclear);
    let aggro = Sample {
        total: 36,
        creatures: 25,
        cheap: 26,
        ..Default::default()
    };
    assert_eq!(aggro.style(0), Style::Aggro);
    assert_eq!(Sample { cheap: 8, ..aggro }.style(0), Style::Midrange);
}

#[test]
fn actual_printed_threats_drive_the_plan_and_the_art_instead_of_lands_and_splashes() {
    let deck = rows(&[
        "4 White Knight",
        "4 Savannah Lions",
        "4 Benalish Hero",
        "1 Shivan Dragon",
        "24 Plains",
    ]);
    let portrait = Portrait::of("freeform", &deck, &rows(&["12 Wrath of God"]), &[]);
    let face = portrait.digest.signature.unwrap();
    assert_eq!(portrait.style, Style::Aggro);
    assert!(matches!(
        face.name.as_str(),
        "White Knight" | "Savannah Lions" | "Benalish Hero"
    ));
    assert!(!face.scryfall_id.is_empty());
}

#[test]
fn genuine_card_profiles_recognize_interaction_plus_draw_as_control() {
    let spells = rows(&[
        "4 Counterspell",
        "4 Ancestral Recall",
        "4 Swords to Plowshares",
        "2 Wrath of God",
        "2 Serra Angel",
        "12 Island",
        "12 Plains",
    ]);
    let portrait = Portrait::of("freeform", &spells, &[], &[]);
    assert_eq!(portrait.style, Style::Control);
}

#[test]
fn offline_cache_distinguishes_zones_commands_and_format() {
    let deck = rows(&["4 Grizzly Bears"]);
    let main = Portrait::key("standard", &deck, &[], &[]);
    assert_ne!(main, Portrait::key("standard", &[], &deck, &[]));
    assert_ne!(main, Portrait::key("standard", &deck, &[], &deck));
    assert_ne!(main, Portrait::key("modern", &deck, &[], &[]));
}
