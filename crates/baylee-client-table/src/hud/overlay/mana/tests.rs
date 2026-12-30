use super::Guidance;
use crate::{Duel, cardtext::CardTexts};
use baylee_client_core::{Interaction, Lang, i18n::Phrase, test_support::ViewBuilder};
use baylee_core::{
    ids::{ObjectId, PlayerId},
    mana::ManaCost,
};
use baylee_engine::choice::{CastModeDesc, CastModeKind, LegalActions, Pending};

const ID: ObjectId = ObjectId::new(73, 0);
const ME: PlayerId = PlayerId::new(0);

fn at_priority(name: &str, legal: LegalActions) -> Duel {
    let mut view = ViewBuilder::new(2)
        .with_hand(vec![(name, 1, ID.slot())])
        .build();
    let index = baylee_cards::decks::by_name(name).unwrap();
    view.hand[0].card.index = index;
    view.hand[0].types = baylee_cards::by_index(index).unwrap().faces[0].types;
    Duel {
        view: Some(view),
        hovered: Some(ID),
        interaction: Some(Interaction::new(
            Pending::Priority {
                player: ME,
                legal: Box::new(legal),
            },
            ME,
        )),
        ..Duel::default()
    }
}

fn guide(duel: &Duel) -> Option<Guidance> {
    Guidance::for_hover(duel, ID, &CardTexts::default(), Lang::De, 540.0)
}

#[test]
fn narrow_cost_captions_keep_the_start_and_never_cut_a_mana_symbol_in_half() {
    let long = "Zusatzkosten · Eine Kreatur opfern oder {3}{B} bezahlen";
    let caption = super::fit_caption(long.to_owned(), 2, 105.0, 360.0);
    assert!(caption.starts_with("Zusatzkosten") && caption.ends_with('…'));
    let caption = super::fit_caption("{T}{W/U}{W/U}{W/U}".to_owned(), 1, 40.0, 105.0);
    assert_eq!(caption, "{T}…");
}

#[test]
fn refusing_is_conservative_and_never_masks_a_selection() {
    let mut duel = at_priority("Wild Nacatl", LegalActions::default());
    assert_eq!(
        guide(&duel).unwrap().rows[0].text,
        Phrase::GuideNoPlay.text(Lang::De)
    );
    duel.view.as_mut().unwrap().active = PlayerId::new(1);
    assert_eq!(
        guide(&duel).unwrap().rows[0].text,
        Phrase::GuideMain.text(Lang::De)
    );
    duel.interaction = None;
    assert_eq!(
        guide(&duel).unwrap().rows[0].text,
        Phrase::GuideNoPriority.text(Lang::De)
    );
    duel.interaction = Some(Interaction::new(
        Pending::MulliganBottom {
            player: ME,
            count: 1,
        },
        ME,
    ));
    assert!(guide(&duel).is_none());
    duel.watching = true;
    duel.interaction = None;
    assert!(guide(&duel).is_none());
    assert!(duel.outbox().is_empty());
}

#[test]
fn missing_payment_shows_the_adjusted_price_without_spending_mana() {
    let duel = at_priority(
        "Wild Nacatl",
        LegalActions {
            payable: vec![ID],
            spell_increases: vec![(ID, CastModeKind::Normal, 2)],
            ..LegalActions::default()
        },
    );
    let guide = guide(&duel).unwrap();
    assert_eq!(
        guide.rows[0].text,
        Phrase::CardCostsUnavailable.text(Lang::De)
    );
    assert_eq!(
        guide.rows[1].before,
        baylee_client_core::manapip::cost(&ManaCost::parse("{2}{G}"))
    );
    assert!(duel.outbox().is_empty());
}

#[test]
fn sacrifice_discard_and_alternative_prices_come_from_the_right_face() {
    let offered = LegalActions {
        castable: vec![ID],
        ..LegalActions::default()
    };
    for (name, expected) in [
        (
            "Village Rites",
            Phrase::CostChoiceCreature.text(Lang::De).to_owned(),
        ),
        (
            "Thrill of Possibility",
            Phrase::BuybackPriceDiscard.text_count(Lang::De, 1),
        ),
    ] {
        let duel = at_priority(name, offered.clone());
        let guide = guide(&duel).unwrap();
        assert_eq!(guide.rows.len(), 1);
        assert!(guide.rows[0].text.contains(&expected));
    }
    let duel = at_priority(
        "Snuff Out",
        LegalActions {
            cast_ways: vec![(
                ID,
                CastModeDesc {
                    index: 1,
                    kind: CastModeKind::Alternative(0),
                    cost: ManaCost::ZERO,
                },
            )],
            ..offered
        },
    );
    let guide = guide(&duel).unwrap();
    assert!(
        guide.rows[0]
            .text
            .contains(&Phrase::BuybackPriceLife.fill(Lang::De, &["4"]))
    );
}

#[test]
fn the_footer_uses_the_current_cached_plan_and_leaves_taps_editable() {
    use bevy::prelude::{App, Update};
    let _serial = crate::mana_ai_tests::engine_serial();
    let (mut duel, card) =
        crate::mana_ai_tests::scene(&["Wild Nacatl"], &["Forest", "Forest"], "Wild Nacatl");
    duel.hovered = Some(card);
    duel.reachable.insert(card);
    let mut app = App::new();
    app.insert_resource(duel)
        .add_systems(Update, crate::mana_ai::refresh);
    app.update();
    let mut duel = app.world_mut().resource_mut::<Duel>();
    let texts = CardTexts::default();
    let guide = Guidance::for_hover(&duel, card, &texts, Lang::En, 540.0).unwrap();
    assert!(guide.height() <= 124.0);
    assert_eq!(guide.rows[0].before.len(), 1);
    assert!(guide.rows.iter().any(|r| r.text.starts_with("Forest")));
    assert!(
        guide
            .rows
            .iter()
            .any(|r| r.text == Phrase::GuideAdjust.text(Lang::En))
    );
    assert!(duel.outbox().is_empty());
    assert!(!duel.drafting());
    duel.view.as_mut().unwrap().seq += 1;
    let updated = Guidance::for_hover(&duel, card, &texts, Lang::En, 540.0);
    assert!(updated.is_none_or(|guide| guide.rows.iter().all(|row| {
        !row.text.starts_with("Forest") && row.text != Phrase::GuideAdjust.text(Lang::En)
    })));
    duel.view.as_mut().unwrap().seq -= 1;
    let source = duel.mana_preview.as_ref().unwrap().plan.steps[0].source;
    let _ = crate::input::activate_card(&mut duel, card);
    assert!(duel.drafting());
    assert!(duel.will_tap(source));
    let _ = crate::input::activate_card(&mut duel, source);
    assert!(!duel.will_tap(source));
    assert!(duel.pay_staged.is_struck(source));
    assert!(duel.outbox().is_empty());
}

/// A line with two rows to it is drawn small enough for its words, which are
/// not broken where the arithmetic would like: on a telephone "Für diese Karte
/// gibt es kein gültiges Ziel mehr" ran into a third row and was cut off.
#[test]
fn words_that_have_two_rows_take_no_third() {
    let widths = crate::face::Widths::of(None);
    for lang in Lang::ALL {
        for wide in [157.0, 190.0, 250.0, 340.0] {
            let text = Phrase::CardHasNoTarget.text(lang);
            let row = super::Row::new(text, bevy::color::Color::WHITE, 2);
            let size = row.size(wide, &widths);
            // As large as it is drawn, not as it is asked for.
            let rows = super::broken(text, wide / (size * crate::hud::UI_SCALE), &widths);
            assert!(rows <= 2, "{lang:?} {wide}: {rows} rows at {size}");
        }
    }
}
