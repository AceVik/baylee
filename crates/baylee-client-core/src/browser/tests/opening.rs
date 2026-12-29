//! What puts the sheet on screen, what takes it away again, and whose doing each of those is: a reveal the seat is shown opens it edge-triggered on the ids and the reveal ending closes it, a search that is answered shuts the sheet it opened, and a panel the player opened by hand outlives every question that arrives after it. The pile tabs beside the mat are the other door in, including the pile that is not a door at all - a library opens nothing, because nobody may look through one (CR 401.2). Only the open flag and its ownership are under test here; which ids a choice offers belongs with the offers, and what a question does to a sheet it is holding belongs with the answering.

#[allow(clippy::wildcard_imports)] // this module's own vocabulary
use super::*;

/// A reveal with no question attached opens the sheet by itself.
///
/// This is the job the "Zones" chip used to do and the reason the chip
/// could not simply be deleted: cards in `looking_at` are shown to a seat
/// without anything being asked of them, they are drawn on no other
/// surface in the client, and `follow` only ever runs when a *choice*
/// arrives. Edge-triggered on the ids, so the player can put it away.
/// A library has no tab, so a tap on one has nowhere to go.
///
/// The second of the two readings that enforce CR 401.2 — `ZonePile::
/// is_browsable` is the other — and the one that would silently start
/// working if a `Looking`-shaped variant were ever added for libraries.
#[test]
fn a_library_has_no_tab_to_open() {
    use crate::layout::PileKind;

    let seat = PlayerId::new(0);
    assert_eq!(BrowseZone::of_pile(PileKind::Library, seat), None);
    assert_eq!(
        BrowseZone::of_pile(PileKind::Graveyard, seat),
        Some(BrowseZone::Graveyard(seat))
    );
    assert_eq!(
        BrowseZone::of_pile(PileKind::Exile, seat),
        Some(BrowseZone::Exile(seat))
    );
    // Both command piles are one zone (CR 408.1): a seat with two
    // commanders has two places on the mat and one tab.
    assert_eq!(
        BrowseZone::of_pile(PileKind::Command2, seat),
        BrowseZone::of_pile(PileKind::Command, seat)
    );
}

#[test]
fn cards_shown_to_a_seat_open_the_sheet_by_themselves() {
    let mut b = Browser::new();
    let nothing = ViewBuilder::new(2).build();
    b.saw_reveal(&nothing);
    assert!(!b.is_open(), "an empty reveal is not a reveal");

    let shown = ViewBuilder::new(2)
        .with_looking_at(vec![printed(10, 0, "Ponder", 1)])
        .build();
    b.saw_reveal(&shown);
    assert!(
        b.is_open(),
        "cards being shown open the sheet that draws them"
    );
    assert_eq!(ticks(&b), vec![BrowseZone::Looking]);

    // …and it stays closed once the player closes it, however many views
    // arrive carrying the same cards. A per-frame decision would make the
    // panel impossible to dismiss.
    b.close();
    for _ in 0..5 {
        b.saw_reveal(&shown);
        assert!(!b.is_open(), "the same reveal re-opened it");
    }

    // A reveal that ends and another that begins is two reveals, and the
    // second one opens it again — which a length comparison would miss,
    // because both are one card.
    let other = ViewBuilder::new(2)
        .with_looking_at(vec![printed(11, 0, "Brainstorm", 2)])
        .build();
    b.saw_reveal(&other);
    assert!(b.is_open(), "a different reveal is a new one");

    // But the *same* cards in a different order are the same reveal. A
    // scry is exactly that — every rearrangement comes back as a view —
    // and a sheet the player had closed must not reappear on each one.
    let top = printed(20, 0, "Island", 3);
    let under = printed(21, 0, "Opt", 4);
    let ordered = ViewBuilder::new(2)
        .with_looking_at(vec![top.clone(), under.clone()])
        .build();
    let swapped = ViewBuilder::new(2)
        .with_looking_at(vec![under, top])
        .build();
    b.saw_reveal(&ordered);
    b.close();
    b.saw_reveal(&swapped);
    assert!(!b.is_open(), "reordering the same cards reopened the sheet");
}

/// A search that opened the sheet closes it again when it is answered.
///
/// The fetchland's round trip, which is what the owner asked for: the
/// library goes on screen, a land is picked, and the next question wants
/// nothing from the sheet — so the sheet gets out of the way instead of
/// standing over the board until somebody closes it.
#[test]
fn a_sheet_opened_for_a_search_shuts_when_the_search_is_answered() {
    let view = ViewBuilder::new(2)
        .with_battlefield(0, vec![printed(1, 0, "Grizzly Bears", 1)])
        .with_graveyard(0, vec![printed(4, 0, "Llanowar Elves", 3)])
        .build();
    let search = Interaction::new(
        Pending::ChooseCards {
            player: me(),
            options: vec![obj(4)],
            min: 1,
            max: 1,
            prompt: ChoicePrompt::Generic,
            total: None,
        },
        me(),
    );
    let mut b = Browser::new();
    b.follow(&view, Some(&search));
    assert!(b.is_open(), "the search did not open it");

    // The answer went in; the engine's next question is about the board.
    let after = Interaction::new(
        Pending::ChooseTargets {
            player: me(),
            options: vec![obj(1)],
            player_options: Vec::new(),
            min: 1,
            max: 1,
            reason: TargetPrompt::Targets,
        },
        me(),
    );
    b.follow(&view, Some(&after));
    assert!(!b.is_open(), "the sheet stayed open with nothing to say");
}

/// But a sheet the *player* opened is never closed behind their back.
#[test]
fn a_sheet_opened_by_hand_survives_the_next_question() {
    let view = ViewBuilder::new(2)
        .with_battlefield(0, vec![printed(1, 0, "Grizzly Bears", 1)])
        .with_graveyard(0, vec![printed(4, 0, "Llanowar Elves", 3)])
        .build();
    let mut b = Browser::new();
    b.open_at(BrowseZone::Graveyard(me()));
    let it = Interaction::new(
        Pending::ChooseTargets {
            player: me(),
            options: vec![obj(1)],
            player_options: Vec::new(),
            min: 1,
            max: 1,
            reason: TargetPrompt::Targets,
        },
        me(),
    );
    b.start_typing();
    b.follow(&view, Some(&it));
    assert!(b.is_open(), "the player's own sheet was closed for them");
    // QA 07.12.2026: but the keyboard is the question's, or `Space` typed a
    // blank into the filter box over Murder's target.
    assert!(
        !b.is_typing(),
        "the filter box kept the keyboard from the target question"
    );
}

/// A reveal opens the sheet and the reveal ending closes it.
#[test]
fn a_reveal_takes_its_sheet_away_with_it() {
    let shown = ViewBuilder::new(2)
        .with_looking_at(vec![printed(7, 0, "Ponder", 6)])
        .build();
    let done = ViewBuilder::new(2).build();
    let mut b = Browser::new();
    b.saw_reveal(&shown);
    assert!(b.is_open(), "the reveal did not open it");
    b.saw_reveal(&done);
    assert!(!b.is_open(), "the sheet outlived what it was showing");
}

/// A tap that lands on a pile is not a request to abandon the search.
///
/// `open_at` is the only door that writes `tab` without asking the lock,
/// and it also turns a `ForChoice` opening into a by-hand one — so a tap
/// on a graveyard while a library search stood open took the sheet away
/// from the question, `answers_here` went false, and the question's own
/// keys stopped working on a dialog that was still on the screen.
#[test]
fn a_tap_on_a_pile_does_not_take_the_sheet_from_a_question() {
    let view = ViewBuilder::new(2)
        .with_looking_at(vec![printed(4, 0, "Forest", 3)])
        .build();
    let it = Interaction::new(
        baylee_engine::choice::Pending::ChooseCards {
            player: PlayerId::new(0),
            options: vec![ObjectId::new(4, 0)],
            min: 1,
            max: 1,
            prompt: baylee_engine::choice::ChoicePrompt::Generic,
            total: None,
        },
        PlayerId::new(0),
    );
    let mut b = Browser::new();
    b.follow(&view, Some(&it));
    assert!(b.answers_here(Some(&it)), "the sheet holds the question");

    b.open_at(BrowseZone::Graveyard(PlayerId::new(0)));

    assert!(
        b.answers_here(Some(&it)),
        "a tap on a pile took the sheet away from the question"
    );
    assert_eq!(
        ticks(&b),
        vec![BrowseZone::Looking],
        "and it must not have moved the tab either"
    );
}

/// The counter-test: with no question standing, a tap on a pile is
/// exactly what opens that pile, which is the whole job of `open_at`.
#[test]
fn a_tap_on_a_pile_still_opens_that_pile() {
    let mut b = Browser::new();
    b.open_at(BrowseZone::Graveyard(PlayerId::new(0)));
    assert!(b.is_open());
    assert_eq!(ticks(&b), vec![BrowseZone::Graveyard(PlayerId::new(0))]);
}

/// The tray's button is a toggle, and what it toggles keeps everything.
///
/// "Minimised" and "closed" are one state here, which is the whole reason
/// the button exists: what makes the word honest is not a fourth
/// [`Opening`] but the fact that the button is on the ledge either way, so
/// a sheet that is down is one click from being up again with the ticks
/// and the filter the player left in it. This is the test that the click
/// actually returns those and does not hand back a fresh panel.
#[test]
fn the_tray_button_puts_the_sheet_away_and_brings_it_back_as_it_was() {
    let mut b = Browser::new();
    b.open_at(BrowseZone::Graveyard(me()));
    b.set_filter("t:land");
    assert!(b.is_open());

    b.toggle_by_hand();
    assert!(!b.is_open(), "the sheet did not go away");

    b.toggle_by_hand();
    assert!(b.is_open(), "the sheet did not come back");
    assert_eq!(
        ticks(&b),
        vec![BrowseZone::Graveyard(me())],
        "it came back showing a different zone"
    );
    assert_eq!(
        b.filter().trim(),
        "t:land",
        "it came back with the filter thrown away"
    );
}

/// A question's sheet is put aside by it, and never lost: the question is
/// still this sheet's, and the next press shows it as it was.
#[test]
fn the_tray_button_puts_a_questions_sheet_aside_and_brings_it_back() {
    let view = ViewBuilder::new(2)
        .with_looking_at(vec![printed(4, 0, "Forest", 3)])
        .build();
    let it = Interaction::new(
        Pending::ChooseCards {
            player: me(),
            options: vec![ObjectId::new(4, 0)],
            min: 1,
            max: 1,
            prompt: ChoicePrompt::Generic,
            total: None,
        },
        me(),
    );
    let mut b = Browser::new();
    b.follow(&view, Some(&it));
    assert!(b.answers_here(Some(&it)), "the sheet holds the question");

    b.set_filter("t:land");
    let before = ticks(&b);

    b.toggle_by_hand();
    assert!(!b.is_open() && b.is_put_aside(), "it did not go aside");
    assert!(b.answering(), "the question lost its sheet");
    assert!(!b.dims_the_table(), "the table stays dark behind nothing");

    b.toggle_by_hand();
    assert!(b.is_open() && !b.is_put_aside(), "it did not come back");
    assert_eq!(ticks(&b), before, "it came back on another pile");
    assert_eq!(
        b.filter().trim(),
        "t:land",
        "it came back without its words"
    );
    assert!(b.answers_here(Some(&it)), "and its keys stopped working");
}

/// The same question told again leaves its sheet as the player left it, and
/// another one opens afresh.
#[test]
fn a_sheet_put_aside_stays_aside_until_another_question_comes() {
    let view = ViewBuilder::new(2)
        .with_looking_at(vec![printed(4, 0, "Forest", 3)])
        .build();
    let asked = |min| Pending::ChooseCards {
        player: me(),
        options: vec![ObjectId::new(4, 0)],
        min,
        max: 1,
        prompt: ChoicePrompt::Generic,
        total: None,
    };
    let first = Interaction::new(asked(1), me());
    let mut b = Browser::new();
    b.follow(&view, Some(&first));
    b.set_filter("t:land");
    b.put_down();
    assert!(b.is_put_aside());

    let again = Interaction::new_keeping(asked(1), me(), Some(&first));
    b.follow(&view, Some(&again));
    assert!(b.is_put_aside(), "a new view opened it");
    assert_eq!(b.filter().trim(), "t:land", "a new view took its words");

    let other = Interaction::new_keeping(asked(0), me(), Some(&again));
    b.follow(&view, Some(&other));
    assert!(b.is_open(), "the next question stayed out of sight");
    assert_eq!(b.filter(), "", "it is read through the last one's words");

    b.put_down();
    b.follow(&view, None);
    assert!(!b.answering() && !b.is_open(), "its question is over");
}

#[test]
fn a_mixed_target_sheet_keeps_its_obscured_battlefield_answer_reachable() {
    let mut view = ViewBuilder::new(2)
        .with_battlefield(
            0,
            vec![
                printed(9, 0, "White Knight", 2),
                printed(11, 0, "Grizzly Bears", 2),
            ],
        )
        .build();
    view.stack = vec![printed(20, 1, "Solitude", 5)];
    let it = Interaction::new(
        Pending::ChooseTargets {
            player: me(),
            options: vec![obj(9), obj(20)],
            player_options: vec![],
            min: 1,
            max: 1,
            reason: TargetPrompt::Targets,
        },
        me(),
    );
    let mut browser = Browser::new();
    browser.follow(&view, Some(&it));
    assert!(browser.is_open());
    assert!(browser.answering());
    assert!(browser.answers_here(Some(&it)));
    assert_eq!(browser.locked(), None);
    assert!(browser.zones(&view).contains(&BrowseZone::Battlefield));
    let rows = browser.rows(&view, Some(&it), Names::projected());
    assert_eq!(rows.len(), 2);
    assert!(
        rows.iter()
            .any(|row| row.id == obj(9) && row.standing.selectable)
    );
    assert!(
        rows.iter()
            .any(|row| row.id == obj(20) && row.standing.selectable)
    );
    assert!(!rows.iter().any(|row| row.id == obj(11)));

    let only_stack = Interaction::new(
        Pending::ChooseTargets {
            player: me(),
            options: vec![obj(20)],
            player_options: vec![],
            min: 1,
            max: 1,
            reason: TargetPrompt::Targets,
        },
        me(),
    );
    browser.follow(&view, Some(&only_stack));
    assert_eq!(browser.locked(), Some(BrowseZone::Stack));
    assert!(!browser.zones(&view).contains(&BrowseZone::Battlefield));
    assert!(browser.answering());
    let rows = browser.rows(&view, Some(&only_stack), Names::projected());
    assert_eq!(rows.len(), 1);
    assert_eq!(rows[0].id, obj(20));
}

#[test]
fn a_mixed_craft_exile_cost_exposes_both_graveyard_and_battlefield_tabs() {
    let view = ViewBuilder::new(2)
        .with_battlefield(
            0,
            vec![printed(9, 0, "Relic", 1), printed(11, 0, "Ornithopter", 0)],
        )
        .with_graveyard(0, vec![printed(20, 0, "Welding Jar", 0)])
        .build();
    let it = Interaction::new(
        Pending::ChooseCards {
            player: me(),
            options: vec![obj(11), obj(20)],
            min: 2,
            max: 2,
            prompt: ChoicePrompt::CostExile,
            total: None,
        },
        me(),
    );
    let mut browser = Browser::new();
    browser.follow(&view, Some(&it));
    assert!(browser.is_open());
    assert!(browser.answers_here(Some(&it)));
    assert_eq!(browser.locked(), None);
    let zones = browser.zones(&view);
    assert!(zones.contains(&BrowseZone::Battlefield));
    assert!(zones.contains(&BrowseZone::Graveyard(me())));
}

/// Report 01a23111: closing a choice-opened browser clears choice-pinned tabs
/// (such as `BrowseZone::Stack` from ordering triggers) so opening the browser
/// later by hand never lands back on the stack tab, and stack ability rows
/// resolve their source/token/rules artwork instead of rendering blank boxes.
#[test]
#[allow(clippy::too_many_lines)]
fn stack_ability_rows_carry_art_and_choice_close_clears_stack_tab() {
    use baylee_core::ids::{CardIndex, PrintRef};
    use baylee_engine::choice::{ArrangePile, ArrangePlace, ArrangePrompt};
    use baylee_view::{OrderedTrigger, RulesFace, StackItem, TokenAbility};

    let mut source = printed(10, 0, "Wartime Protestors", 42);
    source.card = Some(baylee_view::CardIdentity {
        index: CardIndex::new(500),
        print: PrintRef::new(42),
        face: 0,
    });

    let mut live_ability = crate::test_support::token(20, 0, "Wartime Protestors", 0, 0);
    live_ability.token = None;
    live_ability.stack_item = Some(StackItem::Ability {
        source: obj(10),
        ability: None,
        text: None,
        rules: Some(RulesFace {
            card: CardIndex::new(500),
            face: 0,
        }),
        token: None,
    });

    let mut gone_ability = crate::test_support::token(21, 0, "Wartime Protestors", 0, 0);
    gone_ability.token = None;
    gone_ability.stack_item = Some(StackItem::Ability {
        source: obj(999),
        ability: None,
        text: None,
        rules: Some(RulesFace {
            card: CardIndex::new(500),
            face: 0,
        }),
        token: None,
    });

    let mut token_ability = crate::test_support::token(22, 0, "Food", 0, 0);
    token_ability.token = None;
    token_ability.stack_item = Some(StackItem::Ability {
        source: obj(998),
        ability: None,
        text: None,
        rules: None,
        token: Some(TokenAbility { token: 7, index: 0 }),
    });

    let mut view = ViewBuilder::new(2)
        .with_battlefield(0, vec![source])
        .with_stack(vec![live_ability, gone_ability, token_ability])
        .build();
    let trigger_handle = ObjectId::queued_trigger(0);
    view.trigger_order = vec![OrderedTrigger {
        handle: trigger_handle,
        name: "Wartime Protestors".to_string(),
        twin: 0,
        about_object: None,
        about_name: Some("Ally".to_string()),
        about_player: None,
        amount: None,
        asks_targets: false,
        modal: false,
        item: StackItem::Ability {
            source: obj(10),
            ability: None,
            text: None,
            rules: Some(RulesFace {
                card: CardIndex::new(500),
                face: 0,
            }),
            token: None,
        },
    }];

    let arrange = Interaction::new(
        Pending::Arrange {
            player: me(),
            cards: vec![trigger_handle],
            piles: vec![ArrangePile::all_of(ArrangePlace::Stack, 1)],
            prompt: ArrangePrompt::TriggerOrder,
        },
        me(),
    );

    let mut browser = Browser::new();
    browser.follow(&view, Some(&arrange));
    assert!(browser.for_choice());
    assert_eq!(browser.locked(), Some(BrowseZone::Stack));

    // Once the trigger order is submitted, `follow(view, None)` closes the
    // modal and clears the choice-pinned Stack tab.
    view.trigger_order.clear();
    browser.follow(&view, None);
    assert!(!browser.is_open());
    assert!(!browser.for_choice());
    assert_eq!(browser.locked(), None);
    assert!(
        browser.ticked().is_empty(),
        "choice-pinned Stack tab must not persist after closing"
    );

    // If the player inspects the stack rows, every ability carries artwork.
    browser.open_at(BrowseZone::Stack);
    let rows = browser.rows(&view, None, Names::projected());
    assert_eq!(rows.len(), 3);
    let art_of = |id: u32| {
        rows.iter()
            .find(|r| r.id == obj(id))
            .expect("stack row present")
            .art
    };
    assert_eq!(
        art_of(20),
        Some(ImageKey::new(PrintRef::new(42), 0, ArtSize::Small)),
        "live source ability borrows source printing"
    );
    assert_eq!(
        art_of(21),
        Some(ImageKey::card(CardIndex::new(500), 0, ArtSize::Small)),
        "ability whose source left falls back to rules card art"
    );
    assert_eq!(
        art_of(22),
        Some(ImageKey::token(7, ArtSize::Small)),
        "token ability carries its captured token art"
    );
}

/// A card question that offers Equipment lying under its creature (#305)
/// opens the sheet on the battlefield's offered permanents: Akiri, Fearless
/// Voyager's "unattach an Equipment from a creature you control" offered two
/// Equipment folded under one Bears, and the table had nothing to click
/// (15.12.2026). An offer of permanents that stand on their own stays a
/// click on the table.
#[test]
fn a_card_question_about_equipment_under_its_creature_opens_the_sheet() {
    let mut sword = printed(3, 0, "Short Sword", 1);
    sword.attached_to = Some(obj(2));
    let mut scimitar = printed(4, 0, "Leonin Scimitar", 1);
    scimitar.attached_to = Some(obj(2));
    let view = ViewBuilder::new(2)
        .with_battlefield(0, vec![printed(2, 0, "Grizzly Bears", 2), sword, scimitar])
        .build();
    let asked = |options| {
        Interaction::new(
            Pending::ChooseCards {
                player: me(),
                options,
                min: 0,
                max: 1,
                prompt: ChoicePrompt::Generic,
                total: None,
            },
            me(),
        )
    };
    let it = asked(vec![obj(3), obj(4)]);
    let mut browser = Browser::new();
    browser.follow(&view, Some(&it));
    assert!(browser.is_open(), "a list to choose from");
    assert!(browser.answers_here(Some(&it)));
    assert_eq!(browser.locked(), Some(BrowseZone::Battlefield));
    let rows = browser.rows(&view, Some(&it), Names::projected());
    let ids: Vec<_> = rows.iter().map(|row| row.id).collect();
    assert_eq!(ids.len(), 2, "the two Equipment and not the Bears: {ids:?}");
    assert!(ids.contains(&obj(3)) && ids.contains(&obj(4)));
    assert!(rows.iter().all(|row| row.standing.selectable));

    let mut table = Browser::new();
    let bears = asked(vec![obj(2)]);
    table.follow(&view, Some(&bears));
    assert!(!table.is_open(), "a permanent standing alone is clicked");
}

/// Where the table can answer, it does: one Equipment under a creature
/// the question does not ask for, beside a permanent standing alone, is
/// chosen by a click on the creature; a creature asked for together with
/// the Equipment under it is not, and the sheet opens.
#[test]
fn a_mixed_card_question_opens_the_sheet_only_where_the_table_cannot_answer() {
    let mut sword = printed(3, 0, "Short Sword", 1);
    sword.attached_to = Some(obj(2));
    let view = ViewBuilder::new(2)
        .with_battlefield(
            0,
            vec![
                printed(2, 0, "Grizzly Bears", 2),
                sword,
                printed(5, 0, "Ornithopter", 1),
            ],
        )
        .build();
    let asked = |options| {
        Interaction::new(
            Pending::ChooseCards {
                player: me(),
                options,
                min: 1,
                max: 1,
                prompt: ChoicePrompt::CostSacrifice,
                total: None,
            },
            me(),
        )
    };
    let mut table = Browser::new();
    table.follow(&view, Some(&asked(vec![obj(3), obj(5)])));
    assert!(!table.is_open(), "the Bears' click reaches the Sword");
    let mut sheet = Browser::new();
    sheet.follow(&view, Some(&asked(vec![obj(2), obj(3), obj(5)])));
    assert!(sheet.is_open(), "a click on the Bears is the Bears");
}

/// Cards from outside the game that a permission lets the seat play (The
/// Holodeck) are shown while it has priority, and they ask nothing: no sheet
/// opens over the board for them, the one the player has open stays as they
/// left it, and the cards have a tab to be looked up in.
#[test]
fn an_offer_from_outside_the_game_opens_no_sheet() {
    use baylee_engine::choice::LegalActions;

    let offer = |slot: u32| {
        let view = ViewBuilder::new(2)
            .with_looking_at(vec![printed(slot, 0, "Grizzly Bears", 1)])
            .with_graveyard(0, vec![printed(7, 0, "Llanowar Elves", 2)])
            .build();
        let legal = Box::new(LegalActions {
            castable: vec![view.looking_at[0].id],
            ..LegalActions::default()
        });
        let pending = Pending::Priority {
            player: me(),
            legal,
        };
        (view, Interaction::new(pending, me()))
    };
    let mut b = Browser::new();
    let arrives = |b: &mut Browser, slot: u32| {
        let (view, interaction) = offer(slot);
        assert!(Browser::offers_the_shown(&view, Some(&interaction)));
        assert!(!Browser::about_the_shown(&view, &interaction));
        b.saw_reveal(&view);
        b.follow(&view, Some(&interaction));
        assert!(b.zones(&view).contains(&BrowseZone::Looking));
    };
    arrives(&mut b, 10);
    assert!(!b.is_open(), "nothing was asked");

    b.open_at(BrowseZone::Graveyard(me()));
    arrives(&mut b, 11);
    assert!(b.is_open() && !b.for_choice(), "it is the player's sheet");
    assert_eq!(ticks(&b), vec![BrowseZone::Graveyard(me())]);
}

/// The card the seat is casting from outside the game is shown while it
/// chooses X for it and pays for it: no sheet opens for that either, and the
/// target it asks for opens the one its question needs.
#[test]
fn a_card_being_cast_from_outside_the_game_opens_no_sheet() {
    use baylee_engine::choice::NumberPrompt;

    let card = printed(10, 0, "Walking Ballista", 1);
    let casting = Some(card.id);
    let mut view = ViewBuilder::new(2).with_looking_at(vec![card]).build();
    view.casting = casting;
    let pending = Pending::ChooseNumber {
        player: me(),
        min: 0,
        max: 3,
        reason: NumberPrompt::X,
    };
    let interaction = Interaction::new(pending, me());
    assert!(!Browser::wanted(&view, &interaction));
    let mut b = Browser::new();
    b.saw_reveal(&view);
    b.follow(&view, Some(&interaction));
    assert!(!b.is_open(), "the question is about a number");
    // The view before its question.
    let mut b = Browser::new();
    b.saw_reveal(&view);
    assert!(Browser::asks_nothing_of_the_shown(&view, None));
    b.follow(&view, None);
    assert!(!b.is_open());
}

/// The tab of cards the seat may play from outside the game, or is casting
/// from there, says where they are; cards a question is about stay "Shown".
#[test]
fn a_tab_of_cards_from_outside_the_game_says_so() {
    use crate::Phrase;
    use baylee_engine::choice::{LegalActions, NumberPrompt};

    let mut view = ViewBuilder::new(2)
        .with_looking_at(vec![printed(10, 0, "Walking Ballista", 1)])
        .build();
    let card = view.looking_at[0].id;
    let names = |view: &PlayerView, pending| {
        let it = Interaction::new(pending, me());
        let zone = BrowseZone::Looking;
        (
            zone.label_in(view, Some(&it)),
            zone.badge_in(view, Some(&it)),
        )
    };
    let outside = (Phrase::BrowseOutside, Phrase::BrowseOutsideShort);
    let priority = Pending::Priority {
        player: me(),
        legal: Box::new(LegalActions {
            castable: vec![card],
            ..LegalActions::default()
        }),
    };
    assert_eq!(names(&view, priority), outside);

    let number = || Pending::ChooseNumber {
        player: me(),
        min: 0,
        max: 3,
        reason: NumberPrompt::X,
    };
    let shown = (Phrase::BrowseLooking, Phrase::BrowseLooking);
    assert_eq!(names(&view, number()), shown);
    view.casting = Some(card);
    assert_eq!(names(&view, number()), outside);
    assert_eq!(
        BrowseZone::Graveyard(me()).label_in(&view, None),
        Phrase::BrowseGraveyard
    );
}
