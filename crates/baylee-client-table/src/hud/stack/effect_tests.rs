use super::*;
use crate::cardtext::{CardTexts, fixture};
use baylee_client_core::board::Openings;
use baylee_client_core::test_support::{ViewBuilder, printed};
use baylee_core::types::TypeSet;

#[test]
fn stack_order_counts_grouped_copies_before_the_following_spell() {
    assert_eq!(entry::resolution_number(0, 1), "1");
    assert_eq!(entry::resolution_number(1, 4), "2–5");
    assert_eq!(entry::resolution_number(5, 1), "6");
}

fn spell_words(texts: &CardTexts, name: &str, types: TypeSet, hidden: bool) -> Option<String> {
    let mut spell = fixture::showing(printed(77, 0, name, 1), fixture::card(name));
    spell.stack_item = Some(baylee_view::StackItem::Spell);
    spell.types = types;
    let view = ViewBuilder::new(2).with_stack(vec![spell]).build();
    let mut board = baylee_client_core::BoardModel::from_view(
        &view,
        Openings::none(),
        &[],
        crate::cardart::registry(),
    );
    board.stack[0].face_down = hidden;
    let faces = FaceCtx {
        texts,
        mode: &crate::face::FaceMode::default(),
        settings: &crate::settings::ClientSettings::default(),
        view: Some(&view),
        widths: crate::face::Widths::of(None),
    };
    stack_sentence(&board.stack[0], &faces).map(|blocks| crate::cardtext::join_rules(&blocks))
}

#[test]
fn stack_effects_prefer_the_localized_print_and_use_english_before_it_arrives() {
    let name = "Lightning Bolt";
    let localized = "Blitzschlag fügt einem Ziel deiner Wahl 3 Schadenspunkte zu.";
    let texts = CardTexts::filed(fixture::german(name, "Blitzschlag", Some(localized)));
    assert_eq!(
        spell_words(&texts, name, TypeSet::INSTANT, false).as_deref(),
        Some(localized)
    );
    let missing = CardTexts::filed(fixture::german(name, "Blitzschlag", None));
    assert_eq!(
        spell_words(&missing, name, TypeSet::INSTANT, false).as_deref(),
        baylee_cards::oracle::face(fixture::card(name), 0)
    );
    let name = "Divination";
    assert_eq!(
        spell_words(&CardTexts::default(), name, TypeSet::SORCERY, false).as_deref(),
        baylee_cards::oracle::face(fixture::card(name), 0)
    );
    assert_eq!(spell_words(&texts, name, TypeSet::SORCERY, true), None);
    assert_eq!(
        spell_words(&texts, "Llanowar Elves", TypeSet::CREATURE, false),
        None
    );
}

#[test]
fn adjacent_effects_wrap_and_keep_mana_and_tap_symbols() {
    let blocks = [
        TextBlock::Rules("{T}: Add {G}.".into()),
        TextBlock::Rules("Draw a card.".into()),
    ];
    let spans = spans_of(&blocks, None);
    assert_eq!(spans.iter().filter(|span| span.mark).count(), 2);
    assert!(spans.iter().any(|span| span.text == "\n"));
}

#[test]
fn stack_effects_do_not_glue_words_to_reminders_or_separate_punctuation() {
    let words = "Flying (Reminder) and haste (Reminder).";
    let blocks = baylee_client_core::card_face::split_blocks(words);
    let spans = spans_of(&blocks, None);
    let shown = spans
        .iter()
        .map(|piece| piece.text.as_str())
        .collect::<String>();
    assert_eq!(shown, words);
}

#[test]
fn stack_effects_keep_power_and_toughness_together_without_touching_other_slashes() {
    let blocks = [TextBlock::Rules(
        "Erhält +3/+3, -1/−2, +X/+X, 10/10 oder */* und/oder {W/U}.".into(),
    )];
    let spans = spans_of(&blocks, None);
    let shown = spans
        .iter()
        .filter(|piece| !piece.mark)
        .map(|piece| piece.text.as_str())
        .collect::<String>();
    let separator = "\u{2060}/\u{2060}";
    for pair in ["+3/+3", "-1/−2", "+X/+X", "10/10", "*/*"] {
        assert!(shown.contains(&pair.replace('/', separator)), "{shown:?}");
    }
    assert!(shown.contains("und/oder"));
    assert!(spans.iter().any(|piece| piece.mark));
}
