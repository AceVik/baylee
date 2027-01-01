//! The sentence a player reads over the buttons, in every language: `Prompt::headline`, the `Turn` it takes off the active seat, and the two lines about another chair that have to name a seat instead of printing a number. A priority window on somebody else's turn must not say it is your turn, four card choices read as four different decisions rather than four copies of "Choose 1 card(s)", helping to pay a cost is never worded as targeting, and every `Pending` variant produces a non-empty headline - the guard that makes a new engine choice fail here instead of at the table. What the player may then do about that sentence is asserted in the other files.

#[allow(clippy::wildcard_imports)] // this module's own vocabulary
use super::*;

#[test]
fn an_entry_counter_replacement_names_its_kind_in_both_languages() {
    let headline = |kind, lang| {
        interaction(Pending::YesNo {
            player: me(),
            prompt: YesNoPrompt::ApplyAdditionalCountersNext {
                permanent: ObjectId::new(1, 0),
                additional: 1,
                kind,
            },
            source: None,
        })
        .prompt()
        .headline(lang, Turn::Mine, None, false)
    };
    for lang in [Lang::En, Lang::De] {
        let specific = headline(Some(baylee_cards_dsl::CounterKind::P1P1), lang);
        assert!(specific.contains("+1/+1"), "{specific}");
        assert_ne!(specific, headline(None, lang));
    }
}

#[test]
fn continuing_a_bounded_counter_removal_names_the_remaining_maximum() {
    for lang in [Lang::En, Lang::De] {
        let headline = interaction(Pending::YesNo {
            player: me(),
            prompt: YesNoPrompt::ContinueRemovingCounters {
                target: ObjectId::new(1, 0),
                remaining: 2,
            },
            source: None,
        })
        .prompt()
        .headline(lang, Turn::Mine, None, false);
        assert!(headline.contains('2'), "{headline}");
    }
}

/// A priority window on somebody else's turn does not say it is yours.
///
/// The same `Pending`, the same buttons under it, two sentences — and
/// the German is where it was worst: "Du bist dran" over Pass and Skip
/// says *it is your turn* in a way "Your move" only implies. Both
/// languages are asserted because a phrase that reads right in one and
/// wrong in the other is exactly what `Phrase` exists to stop.
#[test]
fn the_bar_says_whose_turn_it_is_over_the_same_two_buttons() {
    let i = interaction(Pending::Priority {
        player: me(),
        legal: Box::new(LegalActions {
            unpaid_abilities: vec![],
            payable: vec![],
            cast_ways: vec![],
            spell_increases: vec![],
            spell_reductions: vec![],
            buyback_less: 0,
            activation_increases: vec![],
            can_pass: true,
            lands: vec![],
            castable: vec![],
            mana_abilities: vec![],
            abilities: vec![],
            suspendable: vec![],
            foretellable: vec![],
            unpaid_foretell: vec![],
            unpaid_suspend: vec![],
            restricted_taps: vec![],
            restricted_floating: vec![],
            spell_spending: vec![],
            granted_actions: vec![],
        }),
    });
    assert_eq!(
        i.prompt().headline(Lang::En, Turn::Mine, None, false),
        "Your move"
    );
    assert_eq!(
        i.prompt().headline(Lang::De, Turn::Mine, None, false),
        "Du bist dran"
    );
    assert_eq!(
        i.prompt().headline(Lang::En, Turn::Theirs, None, false),
        "You may respond"
    );
    assert_eq!(
        i.prompt().headline(Lang::De, Turn::Theirs, None, false),
        "Du kannst reagieren"
    );
}

/// "As Phantasmal Terrain enters, choose a basic land type" is not headed
/// "Choose a creature type": the engine offers the five basic land types
/// (CR 205.3i) and the sentence names them. A list with a creature type in
/// it is still the creature question.
#[test]
fn a_choice_of_the_five_basic_land_types_is_headed_as_one() {
    use baylee_core::generated::subtypes::{creature, land};
    let basics = vec![
        land::PLAINS,
        land::ISLAND,
        land::SWAMP,
        land::MOUNTAIN,
        land::FOREST,
    ];
    let headline = |options: Vec<baylee_core::ids::SubtypeId>, lang| {
        interaction(Pending::ChooseSubtype {
            player: me(),
            options,
        })
        .prompt()
        .headline(lang, Turn::Mine, None, false)
    };
    assert_eq!(
        headline(basics.clone(), Lang::En),
        "Choose a basic land type"
    );
    assert_eq!(
        headline(basics.clone(), Lang::De),
        "Wähle einen Standardlandtyp"
    );
    let lands = baylee_core::generated::subtypes::ALL_LAND_TYPES
        .iter()
        .collect::<Vec<_>>();
    assert_eq!(headline(lands.clone(), Lang::En), "Choose a land type");
    assert_eq!(headline(lands, Lang::De), "Wähle einen Landtyp");
    let mut mixed = basics;
    mixed.push(creature::ELF);
    assert_eq!(headline(mixed, Lang::En), "Choose a creature type");
}

/// And `Turn` is read off the seat, not guessed at.
#[test]
fn a_turn_belongs_to_the_seat_that_is_active() {
    assert_eq!(Turn::of(me(), me()), Turn::Mine);
    assert_eq!(Turn::of(PlayerId::new(1), me()), Turn::Theirs);
}

/// A resolved spell's ending is asked as where it goes: "how do you cast it"
/// over a spell that has already resolved would be the wrong question.
#[test]
fn a_spells_ending_asks_where_it_goes_in_both_languages() {
    use baylee_engine::choice::{CastModeDesc, CastModeKind, SpellEnding};
    let i = interaction(Pending::ChooseCastMode {
        player: me(),
        object: obj(1),
        options: [SpellEnding::Hand, SpellEnding::Rebound]
            .into_iter()
            .zip(0..)
            .map(|(ending, index)| CastModeDesc {
                index,
                kind: CastModeKind::SpellEnding(ending),
                cost: baylee_core::mana::ManaCost::ZERO,
            })
            .collect(),
    });
    assert_eq!(
        i.prompt().headline(Lang::En, Turn::Mine, None, false),
        "Where does the spell go?"
    );
    assert_eq!(
        i.prompt().headline(Lang::De, Turn::Mine, None, false),
        "Wohin geht der Zauberspruch?"
    );
}

/// QA 06.12.2026, #19: Tireless Provisioner's landfall chooses a Food or a
/// Treasure through the same question a cast does, and nothing is being
/// cast: rows that are modes and nothing else ask for a mode.
#[test]
fn a_triggers_mode_is_asked_as_a_mode_and_not_as_a_cast() {
    use baylee_engine::choice::{CastModeDesc, CastModeKind};
    let i = interaction(Pending::ChooseCastMode {
        player: me(),
        object: obj(1),
        options: [0_u32, 1]
            .into_iter()
            .zip([0_usize, 1])
            .map(|(index, mode)| CastModeDesc {
                index,
                kind: CastModeKind::Mode(mode),
                cost: baylee_core::mana::ManaCost::ZERO,
            })
            .collect(),
    });
    assert_eq!(
        i.prompt().headline(Lang::En, Turn::Mine, None, false),
        "Choose a mode"
    );
    assert_eq!(
        i.prompt().headline(Lang::De, Turn::Mine, None, false),
        "Wähle einen Modus"
    );
}

/// Multikicker reads as replicate does, and buyback names the whole price.
#[test]
fn optional_costs_say_what_they_cost_in_both_languages() {
    let i = interaction(Pending::ChooseNumber {
        player: me(),
        min: 0,
        max: 3,
        reason: baylee_engine::choice::NumberPrompt::Multikicker {
            cost: baylee_core::mana::ManaCost::parse("{1}{G}"),
        },
    });
    assert_eq!(
        i.prompt().headline(Lang::En, Turn::Mine, None, false),
        "Multikicker {1}{G}: pay it how many times? (0–3)"
    );
    assert_eq!(
        i.prompt().headline(Lang::De, Turn::Mine, None, false),
        "Mehrfachbonus {1}{G}: wie oft zahlen? (0–3)"
    );
    let buyback = |cost: baylee_core::mana::ManaCost, parts| {
        interaction(Pending::YesNo {
            player: me(),
            prompt: YesNoPrompt::Buyback { cost, parts },
            source: None,
        })
    };
    let none = baylee_engine::choice::BuybackParts::default();
    assert_eq!(
        buyback(baylee_core::mana::ManaCost::parse("{3}"), none)
            .prompt()
            .headline(Lang::En, Turn::Mine, None, false),
        "Buyback: {3}? The spell comes back to your hand as it resolves."
    );
    let flood = baylee_engine::choice::BuybackParts {
        life: 3,
        random_discards: 1,
        ..none
    };
    assert_eq!(
        buyback(baylee_core::mana::ManaCost::ZERO, flood)
            .prompt()
            .headline(Lang::En, Turn::Mine, None, false),
        "Buyback: pay 3 life, discard a card at random? The spell comes back to your hand as \
         it resolves."
    );
    let forbid = baylee_engine::choice::BuybackParts {
        discards: 2,
        ..none
    };
    assert_eq!(
        buyback(baylee_core::mana::ManaCost::ZERO, forbid)
            .prompt()
            .headline(Lang::De, Turn::Mine, None, false),
        "Rückkauf: 2 Karten abwerfen? Der Zauberspruch kehrt beim Verrechnen auf deine Hand \
         zurück."
    );
    let kicker_opt = interaction(Pending::YesNo {
        player: me(),
        prompt: YesNoPrompt::KickerOption {
            index: 0,
            cost: baylee_core::mana::ManaCost::parse("{1}{G}"),
            parts: none,
        },
        source: None,
    });
    assert_eq!(
        kicker_opt
            .prompt()
            .headline(Lang::En, Turn::Mine, None, false),
        "Pay kicker cost {1}{G}?"
    );
    assert_eq!(
        kicker_opt
            .prompt()
            .headline(Lang::De, Turn::Mine, None, false),
        "Bonuskosten {1}{G} zahlen?"
    );
}

#[test]
#[allow(clippy::too_many_lines)] // one table of prompts and their words
fn prompt_headlines_are_written_for_a_player_not_a_developer() {
    let i = interaction(Pending::ChooseTargets {
        player: me(),
        options: vec![obj(1)],
        player_options: vec![],
        min: 0,
        max: 2,
        reason: TargetPrompt::Targets,
    });
    assert_eq!(
        i.prompt().headline(Lang::En, Turn::Mine, None, false),
        "Choose up to 2 targets"
    );

    let i = interaction(Pending::ChooseNumber {
        player: me(),
        min: 0,
        max: 50,
        reason: baylee_engine::choice::NumberPrompt::X,
    });
    assert_eq!(
        i.prompt().headline(Lang::En, Turn::Mine, None, false),
        "Choose a number (0–50)"
    );

    // Fury's division: which target, of how many, and what is left.
    let i = interaction(Pending::ChooseNumber {
        player: me(),
        min: 1,
        max: 2,
        reason: baylee_engine::choice::NumberPrompt::DivideDamage {
            target: baylee_core::ids::TargetRef::Object(baylee_core::ids::DamageSourceRef {
                object: obj(1),
                version: 0,
            }),
            index: 0,
            of: 3,
            left: 4,
        },
    });
    assert_eq!(
        i.prompt().headline(Lang::En, Turn::Mine, None, false),
        "Damage to target 1 of 3, 4 left to divide (1–2)"
    );
    assert_eq!(
        i.prompt().headline(Lang::De, Turn::Mine, None, false),
        "Schaden an Ziel 1 von 3, noch 4 zu verteilen (1–2)"
    );
    // The same question of a prevention (`Interaction::prompt_in`).
    let Prompt::ChooseNumber { min, max, reason } = i.prompt() else {
        panic!("a number is asked")
    };
    let prevention = Prompt::PreventionShare { min, max, reason };
    assert_eq!(
        prevention.headline(Lang::En, Turn::Mine, None, false),
        "Damage prevented for target 1 of 3, 4 left to divide (1–2)"
    );
    assert_eq!(
        prevention.headline(Lang::De, Turn::Mine, None, false),
        "Verhinderter Schaden für Ziel 1 von 3, noch 4 zu verteilen (1–2)"
    );

    // Banding's division of a creature's combat damage says it is combat
    // damage, and which creature of how many the share is for.
    let i = interaction(Pending::ChooseNumber {
        player: me(),
        min: 0,
        max: 3,
        reason: baylee_engine::choice::NumberPrompt::CombatDamage {
            source: obj(1),
            recipient: obj(2),
            index: 0,
            of: 2,
            left: 3,
            lethal: None,
        },
    });
    assert_eq!(
        i.prompt().headline(Lang::En, Turn::Mine, None, false),
        "Combat damage to creature 1 of 2, 3 left to divide (0–3)"
    );
    assert_eq!(
        i.prompt().headline(Lang::De, Turn::Mine, None, false),
        "Kampfschaden an Kreatur 1 von 2, noch 3 zu verteilen (0–3)"
    );

    // The band question counts attackers joining the band, not cards.
    let i = interaction(Pending::ChooseCards {
        player: me(),
        options: vec![obj(2), obj(3)],
        min: 0,
        max: 2,
        prompt: baylee_engine::choice::ChoicePrompt::Band { with: obj(1) },
        total: None,
    });
    let line = i.prompt().headline(Lang::En, Turn::Mine, None, false);
    assert!(line.contains("attackers to join the band"), "{line}");

    // The same question counting replicate payments says so, and what each
    // one costs: "choose a number" over a Lose Focus did not.
    let i = interaction(Pending::ChooseNumber {
        player: me(),
        min: 0,
        max: 2,
        reason: baylee_engine::choice::NumberPrompt::Replicate {
            cost: baylee_core::mana::ManaCost::parse("{U}"),
        },
    });
    assert_eq!(
        i.prompt().headline(Lang::En, Turn::Mine, None, false),
        "Replicate {U}: pay it how many times? (0–2)"
    );
    assert_eq!(
        i.prompt().headline(Lang::De, Turn::Mine, None, false),
        "Reproduktion {U}: wie oft zahlen? (0–2)"
    );

    let i = interaction(Pending::YesNo {
        player: me(),
        prompt: YesNoPrompt::PayLifeOrEnterTapped { amount: 2 },
        source: None,
    });
    assert_eq!(
        i.prompt().headline(Lang::En, Turn::Mine, None, false),
        "Pay 2 life? Otherwise it enters tapped"
    );
}

/// Two lines in this `match` are about **another chair**, and both had
/// the seat in hand and printed a number. A draw offer is the one that
/// matters: at a table of four, "a draw was offered" is not a question
/// anybody can answer.
#[test]
fn the_two_lines_about_another_seat_say_whose_seat_it_is() {
    let mut roster = crate::test_support::statics(0);
    roster.seats.push(baylee_view::SeatIdentity {
        player: PlayerId::new(1),
        display_name: "AceVik".to_string(),
        is_ai: false,
        away: false,
        team: None,
        guest: false,
    });

    let waiting = interaction(Pending::ChooseTargets {
        player: PlayerId::new(1),
        options: vec![obj(1)],
        player_options: vec![],
        min: 1,
        max: 1,
        reason: TargetPrompt::Targets,
    })
    .prompt();
    assert_eq!(
        waiting.headline(Lang::De, Turn::Theirs, Some(&roster), false),
        "Warte auf AceVik"
    );

    let offer = interaction(Pending::YesNo {
        player: me(),
        prompt: YesNoPrompt::DrawOffer {
            proposer: PlayerId::new(1),
        },
        source: None,
    })
    .prompt();
    assert_eq!(
        offer.headline(Lang::En, Turn::Mine, Some(&roster), false),
        "AceVik offers a draw. Accept?"
    );
    assert_eq!(
        offer.headline(Lang::De, Turn::Mine, Some(&roster), false),
        "AceVik bietet ein Unentschieden an. Annehmen?"
    );

    // A frame drawn before `GameStatic` arrives numbers the seat rather
    // than dropping it: the sentence is about a chair that exists either
    // way, and this is what both lines said before there was a roster to
    // ask. The seat the roster does not describe answers the same way.
    assert_eq!(
        waiting.headline(Lang::De, Turn::Theirs, None, false),
        "Warte auf Platz 1"
    );
    assert_eq!(
        offer.headline(Lang::En, Turn::Mine, None, false),
        "Seat 1 offers a draw. Accept?"
    );
}

/// A seat that has kept its opening hand while others still decide theirs
/// (#257) holds no question, and the bar says who it is waiting on.
///
/// Four views of one table of four, seat 0's: still deciding itself (its
/// own question is the sentence, so nothing here), kept with one other
/// seat left (named, as any other wait is), kept with two left (counted),
/// and turn 1 (nothing: `deciding` is empty and whatever is asked then
/// arrives as a question).
#[test]
fn a_seat_that_has_kept_is_told_who_is_still_deciding() {
    let mut roster = crate::test_support::statics(0);
    roster.seats.push(baylee_view::SeatIdentity {
        player: PlayerId::new(2),
        display_name: "AceVik".to_string(),
        is_ai: false,
        away: false,
        team: None,
        guest: false,
    });
    let at = |deciding: &[u8]| {
        let mut view = crate::test_support::ViewBuilder::new(4).build();
        view.seat = me();
        view.awaiting = deciding.contains(&me().get()).then_some(me());
        view.deciding = deciding.iter().copied().map(PlayerId::new).collect();
        Prompt::after_keeping(&view)
    };

    assert!(
        at(&[0, 2]).is_none(),
        "this seat is still deciding, and its own question says so"
    );
    let one = at(&[2]).expect("seat 2 is still deciding");
    assert_eq!(
        one.headline(Lang::En, Turn::Mine, Some(&roster), false),
        "Waiting for AceVik"
    );
    assert_eq!(
        one.headline(Lang::De, Turn::Mine, Some(&roster), false),
        "Warte auf AceVik"
    );
    let two = at(&[1, 3]).expect("seats 1 and 3 are still deciding");
    assert_eq!(
        two.headline(Lang::En, Turn::Mine, Some(&roster), false),
        "Waiting for 2 players"
    );
    assert_eq!(
        two.headline(Lang::De, Turn::Mine, Some(&roster), false),
        "Warte auf 2 Spieler"
    );
    assert!(at(&[]).is_none(), "from turn 1 on nobody is deciding");
}

/// The word for a held chair, on the one line that needed it.
///
/// #81 gave a chair the house is holding a dashed rim on its mat and no
/// word anywhere in the interface. `Warte auf AceVik` over a table that is
/// not in fact waiting for that player — the house is answering for them —
/// is the question a player asks and the sentence that would not answer it.
///
/// Both counter-cases are here, because the flag has two neighbours it must
/// not be confused with: the same roster with `away` cleared goes back to
/// naming the player, and an AI chair is not a held one — that seat was
/// always the house and nobody is coming back to it.
#[test]
fn a_held_chair_says_the_house_is_answering_for_it() {
    let mut roster = crate::test_support::statics(0);
    roster.seats.push(baylee_view::SeatIdentity {
        player: PlayerId::new(1),
        display_name: "AceVik".to_string(),
        is_ai: false,
        away: true,
        team: None,
        guest: false,
    });
    let waiting = interaction(Pending::ChooseTargets {
        player: PlayerId::new(1),
        options: vec![obj(1)],
        player_options: vec![],
        min: 1,
        max: 1,
        reason: TargetPrompt::Targets,
    })
    .prompt();

    assert_eq!(
        waiting.headline(Lang::En, Turn::Theirs, Some(&roster), false),
        "Waiting for the house — AceVik is away"
    );
    assert_eq!(
        waiting.headline(Lang::De, Turn::Theirs, Some(&roster), false),
        "Warte auf das Haus – AceVik ist abwesend"
    );

    roster.seats[1].away = false;
    assert_eq!(
        waiting.headline(Lang::De, Turn::Theirs, Some(&roster), false),
        "Warte auf AceVik",
        "the line is not turned by the flag"
    );

    roster.seats[1].is_ai = true;
    assert_eq!(
        waiting.headline(Lang::En, Turn::Theirs, Some(&roster), false),
        "Waiting for AceVik",
        "an AI chair was read as a held one"
    );
}

/// A search that finds nothing says so, and not "up to 0 cards".
#[test]
fn a_search_that_finds_nothing_says_that_nothing_can_be_chosen() {
    let found = interaction(Pending::ChooseCards {
        player: me(),
        options: vec![],
        min: 0,
        max: 0,
        prompt: ChoicePrompt::SearchLibrary,
        total: None,
    });
    assert_eq!(
        found.prompt().headline(Lang::En, Turn::Mine, None, false),
        "Nothing here can be chosen."
    );
}

/// The backlog's own check, as a test: four card choices, and each line
/// has to be placeable without knowing which card asked it. Before this,
/// all four read "Choose 1 card(s)".
#[test]
fn four_card_choices_read_as_four_different_decisions() {
    let line = |reason, min, max, lang| {
        interaction(Pending::ChooseCards {
            player: me(),
            options: vec![obj(1), obj(2), obj(3)],
            min,
            max,
            prompt: reason,
            total: None,
        })
        .prompt()
        .headline(lang, Turn::Mine, None, false)
    };

    assert_eq!(
        line(ChoicePrompt::SearchLibrary, 1, 1, Lang::En),
        "Choose 1 card from your library"
    );
    assert_eq!(
        line(ChoicePrompt::PutBackOnTop, 1, 1, Lang::De),
        "Wähle 1 Karte, die oben auf deine Bibliothek kommt"
    );
    assert_eq!(
        line(ChoicePrompt::Wish, 1, 3, Lang::En),
        "Choose 1–3 cards from outside the game"
    );
    // Delve is answered a line earlier: it is part of a cost, not a
    // selection, and that arm must not be shadowed by the reason noun.
    assert_eq!(
        line(ChoicePrompt::Delve, 0, 4, Lang::En),
        "Exile cards from your graveyard to help pay — each pays for one"
    );
    // The other two costs are the opposite case: one named card, and the
    // player has to be told what happens to it. Both languages, because the
    // German is a relative clause and agrees with the number.
    assert_eq!(
        line(ChoicePrompt::CostSacrifice, 1, 1, Lang::En),
        "Choose 1 permanent to sacrifice"
    );
    assert_eq!(
        line(ChoicePrompt::CostSacrifice, 1, 1, Lang::De),
        "Wähle 1 Permanent, das geopfert wird"
    );
    assert_eq!(
        line(ChoicePrompt::CostDiscard, 1, 1, Lang::En),
        "Choose 1 card to discard"
    );
    assert_eq!(
        line(ChoicePrompt::CostDiscard, 2, 2, Lang::De),
        "Wähle 2 Karten, die abgeworfen werden"
    );
    // The two asking costs whose card survives being named, which is the
    // whole reason neither shares the sacrifice's sentence — and why they do
    // not share each other's: a tap wants an untapped permanent (CR 118.3)
    // and Quirion Ranger's Forest is usually tapped when it is returned.
    assert_eq!(
        line(ChoicePrompt::CostTap, 1, 1, Lang::En),
        "Choose 1 untapped permanent to tap"
    );
    assert_eq!(
        line(ChoicePrompt::CostTap, 1, 1, Lang::De),
        "Wähle 1 ungetapptes Permanent, das getappt wird"
    );
    assert_eq!(
        line(ChoicePrompt::CostReturn, 1, 1, Lang::En),
        "Choose 1 permanent to return to its owner's hand"
    );
    assert_eq!(
        line(ChoicePrompt::CostReturn, 1, 1, Lang::De),
        "Wähle 1 Permanent, das auf die Hand seines Besitzers zurückgebracht wird"
    );
    // And the pile the card leaves, which delve's plain noun never had to
    // say: Mines of Moria asks three times, one card at a time.
    assert_eq!(
        line(ChoicePrompt::CostExile, 1, 1, Lang::En),
        "Choose 1 card to exile from your graveyard"
    );
    assert_eq!(
        line(ChoicePrompt::CostExile, 1, 1, Lang::De),
        "Wähle 1 Karte aus deinem Friedhof, die ins Exil geschickt wird"
    );

    // Atraxa asks once per card type, and the type is the question.
    let creature = ChoicePrompt::OneOfType {
        card_type: baylee_core::types::TypeSet::CREATURE,
    };
    assert_eq!(
        line(creature, 0, 1, Lang::En),
        "Put up to one Creature card into your hand"
    );
    assert_eq!(
        line(creature, 0, 1, Lang::De),
        "Nimm bis zu eine Karte vom Typ Kreatur auf deine Hand"
    );

    // And the whole of AS's second half: one card is never "card(s)".
    for lang in Lang::ALL {
        let one = line(ChoicePrompt::Generic, 1, 1, lang);
        assert!(!one.contains("(s)") && !one.contains("(n)"), "{one}");
    }
    assert_eq!(line(ChoicePrompt::Generic, 1, 1, Lang::De), "Wähle 1 Karte");
    assert_eq!(
        line(ChoicePrompt::Generic, 2, 2, Lang::De),
        "Wähle 2 Karten"
    );

    // Kudzu's move (09.10.): says what is chosen, never "up to 1 card".
    let host = ChoicePrompt::NewHost { aura: obj(9) };
    assert_eq!(
        line(host, 0, 1, Lang::En),
        "Choose up to 1 object for the Aura to enchant"
    );
    assert_eq!(
        line(host, 0, 1, Lang::De),
        "Wähle bis zu 1 Objekt, das die Aura verzaubert"
    );
}

/// A card draw is asked about one card at a time, and each question it can
/// raise has a line of its own in both languages (K12). Dredge is the
/// question whether this draw happens at all, and the German names the
/// keyword as the German printings do ("Ausgraben"); the order of several
/// replacements is a whole sentence, as the entry replacements are; and the
/// two older prompts a draw now asks through, Chains of Mephistopheles'
/// discard and Aladdin's Lamp's cards for the bottom, keep their nouns.
#[test]
fn the_questions_a_card_draw_raises_are_each_said_in_both_languages() {
    let line = |reason, min, max, lang| {
        interaction(Pending::ChooseCards {
            player: me(),
            options: vec![obj(1), obj(2), obj(3)],
            min,
            max,
            prompt: reason,
            total: None,
        })
        .prompt()
        .headline(lang, Turn::Mine, None, false)
    };

    // Naming none draws, and the line says so rather than "up to 1 card".
    assert_eq!(
        line(ChoicePrompt::Dredge, 0, 1, Lang::En),
        "Dredge a card instead of drawing? Choose one from your graveyard, or confirm without \
         a selection to draw."
    );
    assert_eq!(
        line(ChoicePrompt::Dredge, 0, 1, Lang::De),
        "Eine Karte ausgraben, statt zu ziehen? Wähle eine aus deinem Friedhof oder bestätige \
         ohne Auswahl, um normal zu ziehen."
    );
    assert_eq!(
        line(ChoicePrompt::DrawReplacement, 1, 1, Lang::En),
        "Which replacement will you apply to this draw next?"
    );
    assert_eq!(
        line(ChoicePrompt::DrawReplacement, 1, 1, Lang::De),
        "Welchen Ersatzeffekt möchtest du als Nächstes auf dieses Ziehen anwenden?"
    );
    assert_eq!(
        line(ChoicePrompt::LifeGainReplacement, 1, 1, Lang::En),
        "Which replacement will you apply to this life gain?"
    );
    assert_eq!(
        line(ChoicePrompt::LifeGainReplacement, 1, 1, Lang::De),
        "Welchen Ersatzeffekt möchtest du auf diesen Lebensgewinn anwenden?"
    );
    // Both are sentences: neither is the entry replacements' and neither is
    // the plain count of cards.
    for lang in Lang::ALL {
        let dredge = line(ChoicePrompt::Dredge, 0, 1, lang);
        let order = line(ChoicePrompt::DrawReplacement, 1, 1, lang);
        let entry = line(ChoicePrompt::EntryReplacement, 1, 1, lang);
        assert_ne!(order, entry, "{lang:?}");
        assert_ne!(dredge, line(ChoicePrompt::Generic, 0, 1, lang), "{lang:?}");
    }

    // Chains asks for exactly one card from the hand, and a Lamp for all
    // but the one it draws.
    assert_eq!(
        line(ChoicePrompt::Discard, 1, 1, Lang::En),
        "Choose 1 card to discard"
    );
    assert_eq!(
        line(ChoicePrompt::Discard, 1, 1, Lang::De),
        "Wähle 1 Karte, die abgeworfen wird"
    );
    assert_eq!(
        line(ChoicePrompt::PutOnBottom, 2, 2, Lang::En),
        "Choose 2 cards to put on the bottom of your library"
    );
    assert_eq!(
        line(ChoicePrompt::PutOnBottom, 2, 2, Lang::De),
        "Wähle 2 Karten, die unter deine Bibliothek kommen"
    );
    assert_eq!(
        line(ChoicePrompt::Amplify, 0, 2, Lang::En),
        "Choose up to 2 cards to reveal for amplify"
    );
    assert_eq!(
        line(ChoicePrompt::Amplify, 0, 2, Lang::De),
        "Wähle bis zu 2 Karten zum Vorzeigen für Verstärken"
    );
}

/// Entering as a copy chooses and does not target (09.10.: Vesuvan
/// Doppelganger's question said "target").
#[test]
fn a_copy_choice_is_not_called_a_target() {
    for lang in Lang::ALL {
        let i = interaction(Pending::ChooseTargets {
            player: me(),
            options: vec![obj(2)],
            player_options: Vec::new(),
            min: 0,
            max: 1,
            reason: baylee_engine::choice::TargetPrompt::CopyOf,
        });
        let line = i.prompt().headline(lang, Turn::Mine, None, false);
        assert!(
            !line.to_lowercase().contains("target") && !line.contains("Ziel"),
            "{line}"
        );
    }
}

#[test]
fn every_pending_variant_produces_a_prompt_without_panicking() {
    // A completeness guard: adding a choice to the engine without teaching
    // the client about it should fail here rather than at the table.
    let all = vec![
        Pending::Mulligan {
            player: me(),
            taken: 0,
            next_is_free: true,
            can_take: true,
        },
        Pending::MulliganBottom {
            player: me(),
            count: 1,
        },
        Pending::Priority {
            player: me(),
            legal: Box::new(LegalActions {
                can_pass: true,
                ..LegalActions::default()
            }),
        },
        attack_choice(vec![obj(1)], vec![seat(1)]),
        Pending::ChooseBlockers {
            demands: Vec::new(),
            player: me(),
            attacker: PlayerId::new(1),
            blockers: vec![],
            capacity: Vec::new(),
            obeying: Vec::new(),
            bounds: Vec::new(),
        },
        Pending::DiscardChoice {
            player: me(),
            count: 1,
        },
        Pending::LegendChoice {
            player: me(),
            options: vec![obj(1), obj(2)],
        },
        Pending::ChooseCards {
            player: me(),
            options: vec![],
            min: 0,
            max: 1,
            prompt: ChoicePrompt::Generic,
            total: None,
        },
        Pending::ChooseTargets {
            player: me(),
            options: vec![],
            player_options: vec![],
            min: 0,
            max: 1,
            reason: TargetPrompt::Targets,
        },
        Pending::ChooseSubtype {
            player: me(),
            options: vec![],
        },
        Pending::ChooseColor {
            player: me(),
            options: vec![ManaColor::White],
        },
        Pending::ChooseNumber {
            player: me(),
            min: 0,
            max: 1,
            reason: baylee_engine::choice::NumberPrompt::X,
        },
        Pending::ChoosePlayer {
            player: me(),
            options: vec![me()],
        },
        Pending::ChooseCastMode {
            player: me(),
            object: obj(1),
            options: vec![],
        },
        put_back(vec![]),
        Pending::YesNo {
            player: me(),
            prompt: YesNoPrompt::Generic,
            source: None,
        },
    ];
    for pending in all {
        let i = interaction(pending);
        assert!(
            !i.prompt()
                .headline(Lang::En, Turn::Mine, None, false)
                .is_empty()
        );
    }
}

/// Convoke and delve say what they are, in both languages.
///
/// Reported from a live game: a waterbend spell "wollte von mir 99
/// Targets". Both halves of that were true — the engine published the
/// question in the targeting variant with a sentinel bound — and both are
/// fixed at the source. What is pinned here is the half a player reads:
/// the line must not be the "choose N targets" one, because tapping your
/// own creatures to help pay is not choosing a target for anything.
#[test]
fn helping_to_pay_is_not_asked_for_as_targeting() {
    let convoke = interaction(Pending::ChooseTargets {
        player: me(),
        options: vec![obj(1), obj(2)],
        player_options: vec![],
        min: 0,
        max: 2,
        reason: TargetPrompt::Convoke,
    });
    let delve = interaction(Pending::ChooseCards {
        player: me(),
        options: vec![obj(1)],
        min: 0,
        max: 1,
        prompt: ChoicePrompt::Delve,
        total: None,
    });
    let targeting = interaction(Pending::ChooseTargets {
        player: me(),
        options: vec![obj(1), obj(2)],
        player_options: vec![],
        min: 0,
        max: 2,
        reason: TargetPrompt::Targets,
    });
    for lang in [Lang::En, Lang::De] {
        let target_line = targeting.prompt().headline(lang, Turn::Mine, None, false);
        for asking in [&convoke, &delve] {
            let line = asking.prompt().headline(lang, Turn::Mine, None, false);
            assert!(!line.is_empty());
            assert_ne!(
                line, target_line,
                "helping to pay was asked for as targeting in {lang:?}"
            );
        }
    }
    // And the selection itself is unchanged: it is still a bounded pick
    // over the offered permanents, answerable with none.
    assert!(convoke.confirm().is_some(), "convoke may be declined");
}

/// The tap-to-help line names no card type, because one question asks it
/// for two keywords that tap different things.
///
/// Convoke taps creatures (CR 702.51a), a waterbend artifacts and creatures
/// (CR 701.67a), and both arrive as `TargetPrompt::Convoke` (#229). The line
/// used to say "creatures or artifacts", which was wrong for convoke once
/// the engine stopped offering it artifacts. And the German is "tappen",
/// the game's word, and never "tippen", which is a finger on the glass.
#[test]
fn the_tap_to_help_line_names_no_card_type() {
    let convoke = interaction(Pending::ChooseTargets {
        player: me(),
        options: vec![obj(1)],
        player_options: vec![],
        min: 0,
        max: 1,
        reason: TargetPrompt::Convoke,
    });
    for lang in [Lang::En, Lang::De] {
        let line = convoke
            .prompt()
            .headline(lang, Turn::Mine, None, false)
            .to_lowercase();
        for kind in ["creature", "artifact", "kreatur", "artefakt"] {
            assert!(!line.contains(kind), "{lang:?} names {kind}: {line}");
        }
        assert!(!line.contains("tippe"), "{lang:?} says tippen: {line}");
    }
}

/// A payment window is a priority window and must not read as one.
///
/// The shape is the whole difficulty: a CR 605.3a window is an ordinary
/// `Pending::Priority` offering mana abilities and nothing else, which is what
/// lets every client draw it and every agent answer it without a new question
/// — and is exactly why neither could tell it from a quiet pass. The house
/// agent found nothing castable, passed, and its own spell was countered.
///
/// Both languages, and both turns: a payment window on an opponent's turn is
/// still a payment window, so `owing` has to beat `Turn` rather than sit
/// inside it.
#[test]
fn a_payment_window_says_what_it_is_instead_of_your_move() {
    let i = interaction(Pending::Priority {
        player: me(),
        legal: Box::new(LegalActions {
            unpaid_abilities: vec![],
            payable: vec![],
            cast_ways: vec![],
            spell_increases: vec![],
            spell_reductions: vec![],
            buyback_less: 0,
            activation_increases: vec![],
            can_pass: true,
            lands: vec![],
            castable: vec![],
            mana_abilities: vec![],
            abilities: vec![],
            suspendable: vec![],
            foretellable: vec![],
            unpaid_foretell: vec![],
            unpaid_suspend: vec![],
            restricted_taps: vec![],
            restricted_floating: vec![],
            spell_spending: vec![],
            granted_actions: vec![],
        }),
    });
    for turn in [Turn::Mine, Turn::Theirs] {
        assert_eq!(
            i.prompt().headline(Lang::En, turn, None, true),
            "You owe mana. Choose a land to swap it in or out; nothing taps until you pay."
        );
        assert_eq!(
            i.prompt().headline(Lang::De, turn, None, true),
            "Du schuldest Mana. Wähle ein Land, um es zu tauschen; getappt wird erst beim Bezahlen."
        );
    }
}

/// And it is the *priority* sentence it replaces, not every sentence.
///
/// `owing` is read off `PlayerView::owed`, which is a fact about the seat and
/// not about the question — so it is live while any prompt is on screen, and a
/// branch written one level too high would put the payment line over a
/// mulligan or a discard. The engine cannot open a payment window inside
/// those, so the only thing this can catch is the branch being in the wrong
/// place; that is the thing worth catching.
#[test]
fn owing_changes_the_priority_line_and_no_other() {
    for pending in [
        Pending::Mulligan {
            player: me(),
            taken: 1,
            next_is_free: false,
            can_take: true,
        },
        Pending::MulliganBottom {
            player: me(),
            count: 2,
        },
        Pending::ChooseNumber {
            player: me(),
            min: 0,
            max: 3,
            reason: baylee_engine::choice::NumberPrompt::X,
        },
    ] {
        let i = interaction(pending);
        let with = i.prompt().headline(Lang::En, Turn::Mine, None, true);
        let without = i.prompt().headline(Lang::En, Turn::Mine, None, false);
        assert_eq!(
            with, without,
            "owing moved a sentence that is not the priority one: {with:?}"
        );
        assert!(!with.is_empty(), "and it must still say something");
    }
}

/// A one-pile ordering says which end of the library the named order runs
/// from, in both languages.
///
/// The cards are named in turn and the first one named is the first listed,
/// so on top it is the new top card and on the bottom it is the card just
/// under what the library already held — the last one named is the bottom
/// card. "Put these in order" alone left a player to guess which of the two
/// the numbers beside the cards meant.
#[test]
fn a_one_pile_ordering_says_which_end_the_first_card_is() {
    let bottom = Pending::Arrange {
        player: me(),
        cards: vec![obj(1), obj(2)],
        piles: vec![ArrangePile::all_of(ArrangePlace::LibraryBottom, 2)],
        prompt: ArrangePrompt::Order,
    };
    let graveyard = Pending::Arrange {
        player: me(),
        cards: vec![obj(1), obj(2)],
        piles: vec![ArrangePile::all_of(ArrangePlace::Graveyard, 2)],
        prompt: ArrangePrompt::Order,
    };
    for (pending, en, de) in [
        (
            put_back(vec![obj(1), obj(2)]),
            "new top card",
            "neue oberste Karte",
        ),
        (bottom, "the bottom card", "unterste Karte"),
        (graveyard, "first card on top", "erste Karte oben"),
    ] {
        let i = interaction(pending);
        let english = i.prompt().headline(Lang::En, Turn::Mine, None, false);
        let german = i.prompt().headline(Lang::De, Turn::Mine, None, false);
        assert!(english.contains(en), "{english}");
        assert!(german.contains(de), "{german}");
    }
}

#[test]
fn each_owner_can_order_both_ends_without_scrying() {
    let order = interaction(Pending::Arrange {
        player: me(),
        cards: vec![obj(1), obj(2)],
        prompt: ArrangePrompt::Order,
        piles: vec![
            ArrangePile::up_to(ArrangePlace::LibraryTop, 2),
            ArrangePile::up_to(ArrangePlace::LibraryBottom, 2),
        ],
    });
    let en = order.prompt().headline(Lang::En, Turn::Mine, None, false);
    assert!(
        en.contains("top or bottom") && en.contains("top down"),
        "{en}"
    );
    let de = order.prompt().headline(Lang::De, Turn::Mine, None, false);
    assert!(
        de.contains("oben oder unten") && de.contains("von oben nach unten"),
        "{de}"
    );
}

/// Arrangement headlines name both destinations. The top/graveyard choice
/// is shared by surveil and explore, so it must not claim either mechanic.
#[test]
fn arrangement_headlines_describe_the_destinations_without_mislabeling_explore() {
    let look = |prompt, away| Pending::Arrange {
        player: me(),
        cards: vec![obj(1), obj(2)],
        piles: vec![
            ArrangePile::up_to(ArrangePlace::LibraryTop, 2),
            ArrangePile::up_to(away, 2),
        ],
        prompt,
    };
    for (pending, en, de) in [
        (
            look(ArrangePrompt::Scry, ArrangePlace::LibraryBottom),
            ["Scry", "bottom"],
            ["Hellsicht", "unter die Bibliothek"],
        ),
        (
            look(ArrangePrompt::Surveil, ArrangePlace::Graveyard),
            ["top", "graveyard"],
            ["oben", "Friedhof"],
        ),
    ] {
        let i = interaction(pending);
        let english = i.prompt().headline(Lang::En, Turn::Mine, None, false);
        let german = i.prompt().headline(Lang::De, Turn::Mine, None, false);
        assert!(en.iter().all(|w| english.contains(w)), "{english}");
        assert!(de.iter().all(|w| german.contains(w)), "{german}");
        assert!(!english.contains("Surveil"), "{english}");
        assert!(!german.contains("Überwachen"), "{german}");
    }
}

/// A roster in which seat 1 is called Mira, and a view in which this seat
/// looks at two cards `owner` owns.
fn looking_at_cards_of(owner: u8) -> (GameStatic, PlayerView) {
    let mut roster = crate::test_support::statics(0);
    roster.seats.push(baylee_view::SeatIdentity {
        player: PlayerId::new(1),
        display_name: "Mira".to_string(),
        is_ai: false,
        away: false,
        team: None,
        guest: false,
    });
    let view = crate::test_support::ViewBuilder::new(2)
        .with_looking_at(vec![
            crate::test_support::token(1, owner, "Mountain", 0, 0),
            crate::test_support::token(2, owner, "Island", 0, 0),
        ])
        .build();
    (roster, view)
}

/// Architects of Will aimed at an opponent puts the cards back on top of
/// *their* library: the line and the pile's heading name that player, in
/// both languages, and the player's own library reads as it always did. A
/// line that named no library read as the player's own (hc-smoke,
/// game-0002, question 278). The question carries no owner; the cards the
/// view shows do (CR 400.3).
#[test]
fn ordering_another_players_library_names_that_player() {
    let i = interaction(put_back(vec![obj(1), obj(2)]));
    let (roster, theirs) = looking_at_cards_of(1);
    assert_eq!(i.library_in(&theirs), Some(PlayerId::new(1)));
    let line = |lang| {
        i.prompt_in(&theirs)
            .headline(lang, Turn::Mine, Some(&roster), false)
    };
    assert_eq!(
        line(Lang::En),
        "Put these back on top of Mira's library: the first is the new top card"
    );
    assert_eq!(
        line(Lang::De),
        "Lege diese oben auf die Bibliothek von Mira zurück: die erste ist die neue oberste Karte"
    );
    let arrangement = i.arrangement().expect("an arrangement");
    let mira = Some("Mira");
    assert_eq!(
        arrangement.label_text(Row::Pile(0), Lang::En, mira),
        "On top of Mira's library"
    );
    assert_eq!(
        arrangement.label_text(Row::Pile(0), Lang::De, mira),
        "Oben auf die Bibliothek von Mira"
    );

    let (roster, mine) = looking_at_cards_of(0);
    assert_eq!(i.library_in(&mine), None);
    assert_eq!(
        i.prompt_in(&mine)
            .headline(Lang::En, Turn::Mine, Some(&roster), false),
        "Put these back on top: the first is the new top card"
    );
    assert_eq!(
        arrangement.label_text(Row::Pile(0), Lang::En, None),
        "On top of the library"
    );
}

/// Jace, the Mind Sculptor's +2 asks in a scry's shape about the top of an
/// opponent's library, and Bribery searches one: neither is said as the
/// player's own library, and the look is no scry (CR 701.22a).
#[test]
fn a_look_or_a_search_through_another_players_library_names_that_player() {
    let (roster, theirs) = looking_at_cards_of(1);
    let look = interaction(Pending::Arrange {
        player: me(),
        cards: vec![obj(1)],
        piles: vec![
            ArrangePile::up_to(ArrangePlace::LibraryTop, 1),
            ArrangePile::up_to(ArrangePlace::LibraryBottom, 1),
        ],
        prompt: ArrangePrompt::Scry,
    });
    let line = look
        .prompt_in(&theirs)
        .headline(Lang::En, Turn::Mine, Some(&roster), false);
    assert_eq!(
        line,
        "Mira's library: keep cards on top or put them on the bottom"
    );
    let arrangement = look.arrangement().expect("an arrangement");
    assert_eq!(
        arrangement.label_text(Row::Pile(1), Lang::En, Some("Mira")),
        "Under Mira's library"
    );

    let search = |options| {
        interaction(Pending::ChooseCards {
            player: me(),
            options,
            min: 0,
            max: 1,
            prompt: ChoicePrompt::SearchLibrary,
            total: None,
        })
    };
    // From what it offers, or from the library it went through.
    for offered in [vec![obj(2)], Vec::new()] {
        let line = |lang| {
            search(offered.clone()).prompt_in(&theirs).headline(
                lang,
                Turn::Mine,
                Some(&roster),
                false,
            )
        };
        assert!(
            line(Lang::En).contains("card from Mira's library"),
            "{}",
            line(Lang::En)
        );
        assert!(
            line(Lang::De).contains("Karte aus der Bibliothek von Mira"),
            "{}",
            line(Lang::De)
        );
    }
    // Intuition's opponent puts a card into the hand of whoever searched.
    let hand = interaction(Pending::ChooseCards {
        player: me(),
        options: vec![obj(2)],
        min: 1,
        max: 1,
        prompt: ChoicePrompt::PutIntoHand,
        total: None,
    });
    let line = |lang| {
        hand.prompt_in(&theirs)
            .headline(lang, Turn::Mine, Some(&roster), false)
    };
    assert_eq!(line(Lang::En), "Choose 1 card to put into Mira's hand");
    assert_eq!(
        line(Lang::De),
        "Wähle 1 Karte, die auf die Hand von Mira kommt"
    );
    let (roster, mine) = looking_at_cards_of(0);
    let line =
        search(vec![obj(2)])
            .prompt_in(&mine)
            .headline(Lang::En, Turn::Mine, Some(&roster), false);
    assert!(line.contains("card from your library"), "{line}");
}

#[test]
fn life_ward_is_a_localized_explicit_payment_and_only_the_payer_may_answer() {
    let payer = PlayerId::new(1);
    let pending = Pending::YesNo {
        player: payer,
        prompt: YesNoPrompt::PayLife {
            amount: 7,
            permanent: None,
        },
        source: None,
    };
    // Use the wire decoder so the new enum must survive serialization too.
    let pending: Pending = serde_json::from_slice(&serde_json::to_vec(&pending).unwrap()).unwrap();
    let mine = Interaction::new(pending.clone(), payer);
    assert_eq!(mine.answer_yes_no(true), Some(PlayerAction::YesNo(true)));
    assert_eq!(mine.answer_yes_no(false), Some(PlayerAction::YesNo(false)));
    let other = Interaction::new(pending, PlayerId::new(0));
    assert_eq!(other.answer_yes_no(true), None);
    let prompt = Prompt::YesNo {
        question: YesNoPrompt::PayLife {
            amount: 7,
            permanent: None,
        },
        whose: None,
    };
    assert_eq!(
        prompt.headline(Lang::En, Turn::Theirs, None, false),
        "Pay 7 life?"
    );
    assert_eq!(
        prompt.headline(Lang::De, Turn::Theirs, None, false),
        "7 Lebenspunkte zahlen?"
    );
    assert!(
        !YesNoPrompt::PayLife {
            amount: 7,
            permanent: None
        }
        .automatable()
    );
}

/// From rules revision 1 a miracle is two questions (CR 702.94a): reveal the
/// card as it is drawn, then, as its trigger resolves, cast it. The reveal
/// names the card where the client knows it, and neither is automatable.
#[test]
fn miracle_revealing_and_casting_have_separate_questions() {
    let card = obj(25);
    let reveal = Prompt::YesNo {
        question: YesNoPrompt::RevealForMiracle { card },
        whose: None,
    };
    let cast = Prompt::YesNo {
        question: YesNoPrompt::Miracle { card },
        whose: None,
    };
    let names = |id| (id == card).then(|| "Terminus".to_string());
    let unnamed = |_: ObjectId| None::<String>;

    for (lang, revealing, unnamed_line, casting) in [
        (
            Lang::En,
            "Reveal Terminus for miracle?",
            "Reveal the drawn card for miracle?",
            "Cast it for its miracle cost?",
        ),
        (
            Lang::De,
            "Terminus für Mirakulum vorzeigen?",
            "Die gezogene Karte für Mirakulum vorzeigen?",
            "Für die Mirakulum-Kosten wirken?",
        ),
    ] {
        assert!(
            reveal
                .headline_naming(lang, Turn::Mine, None, false, &names)
                .starts_with(revealing)
        );
        assert!(
            reveal
                .headline_naming(lang, Turn::Mine, None, false, &unnamed)
                .starts_with(unnamed_line)
        );
        assert_eq!(cast.headline(lang, Turn::Mine, None, false), casting);
    }
    assert!(!YesNoPrompt::RevealForMiracle { card }.automatable());
}

/// Cleansing asks land by land whether to pay 1 life for that land (CR
/// 608.2d), and a seat told only "Pay 1 life?" paid for ten lands it could
/// not tell apart (Carbon b8, segment 3, attempt 27, q163-q173). The line
/// names the land where the renderer can, and reads as before where it
/// cannot.
#[test]
fn a_life_payment_for_a_land_names_the_land() {
    let land = obj(25);
    let prompt = Prompt::YesNo {
        question: YesNoPrompt::PayLife {
            amount: 1,
            permanent: Some(land),
        },
        whose: None,
    };
    let names = |id: ObjectId| (id == land).then(|| "Plains".to_string());
    assert_eq!(
        prompt.headline_naming(Lang::En, Turn::Theirs, None, false, &names),
        "Pay 1 life for Plains?"
    );
    assert_eq!(
        prompt.headline_naming(Lang::De, Turn::Theirs, None, false, &names),
        "1 Lebenspunkt für Plains zahlen?"
    );
    assert_eq!(
        prompt.headline(Lang::En, Turn::Theirs, None, false),
        "Pay 1 life?",
        "a land the renderer cannot name"
    );
}

/// Cleansing asks every player for every land, so the line says whose land
/// it is where it is another player's: its controller off the view, its
/// name off the roster (`Interaction::prompt_in`). The deciding player's own
/// land is named alone. While it is asked the table lights that land and
/// dims every other (`asked_about`, `leaves_out`), the other Plains of the
/// same player too, and another seat's question lights nothing here.
#[test]
fn a_life_payment_for_another_players_land_says_whose_and_lights_that_land() {
    let (roster, _) = looking_at_cards_of(1);
    let view = crate::test_support::ViewBuilder::new(2)
        .with_battlefield(0, [crate::test_support::token(30, 0, "Plains", 0, 0)])
        .with_battlefield(
            1,
            [
                crate::test_support::token(25, 1, "Plains", 0, 0),
                crate::test_support::token(26, 1, "Plains", 0, 0),
            ],
        )
        .build();
    let pending = |player, land| Pending::YesNo {
        player,
        prompt: YesNoPrompt::PayLife {
            amount: 1,
            permanent: Some(land),
        },
        source: None,
    };
    let names = |id: ObjectId| view.object(id).map(|o| o.name.to_string());
    let line = |i: &Interaction, lang| {
        i.prompt_in(&view)
            .headline_naming(lang, Turn::Theirs, Some(&roster), false, &names)
    };

    let theirs = interaction(pending(me(), obj(25)));
    assert_eq!(theirs.permanent_in(&view), Some(PlayerId::new(1)));
    assert_eq!(line(&theirs, Lang::En), "Pay 1 life for Mira's Plains?");
    assert_eq!(
        line(&theirs, Lang::De),
        "1 Lebenspunkt für Plains von Mira zahlen?"
    );

    let mine = interaction(pending(me(), obj(30)));
    assert_eq!(mine.permanent_in(&view), None, "the deciding player's own");
    assert_eq!(line(&mine, Lang::En), "Pay 1 life for Plains?");
    assert_eq!(line(&mine, Lang::De), "1 Lebenspunkt für Plains zahlen?");

    assert_eq!(theirs.asked_about(), Some(obj(25)));
    assert!(!theirs.leaves_out(obj(25)), "the land it is asked about");
    assert!(
        theirs.leaves_out(obj(26)),
        "the other Plains of the same player"
    );
    assert!(
        theirs.leaves_out(obj(30)),
        "the deciding player's own Plains"
    );

    let elsewhere = Interaction::new(pending(PlayerId::new(1), obj(30)), me());
    assert_eq!(elsewhere.asked_about(), None, "another seat's question");
    assert!(!elsewhere.leaves_out(obj(25)));

    let unnamed = interaction(Pending::YesNo {
        player: me(),
        prompt: YesNoPrompt::PayLife {
            amount: 7,
            permanent: None,
        },
        source: None,
    });
    assert_eq!(unnamed.asked_about(), None);
    assert!(
        !unnamed.leaves_out(obj(30)),
        "a ward's payment is about no land"
    );
}

#[test]
fn skipping_a_turn_names_the_cost_and_only_the_turn_owner_may_answer() {
    let owner = PlayerId::new(1);
    let question = YesNoPrompt::SkipTurn { source: obj(7) };
    let pending = Pending::YesNo {
        player: owner,
        prompt: question,
        source: None,
    };
    let pending: Pending = serde_json::from_slice(&serde_json::to_vec(&pending).unwrap()).unwrap();
    let mine = Interaction::new(pending.clone(), owner);
    assert_eq!(mine.answer_yes_no(true), Some(PlayerAction::YesNo(true)));
    assert_eq!(mine.answer_yes_no(false), Some(PlayerAction::YesNo(false)));
    let other = Interaction::new(pending, PlayerId::new(0));
    assert_eq!(other.answer_yes_no(true), None);
    assert_eq!(other.answer_yes_no(false), None);
    assert_eq!(
        mine.prompt().headline(Lang::En, Turn::Mine, None, false),
        "Skip this turn to untap this permanent?"
    );
    assert_eq!(
        mine.prompt().headline(Lang::De, Turn::Mine, None, false),
        "Diesen Zug überspringen, um dieses Permanent zu enttappen?"
    );
    assert!(!question.automatable());
}

#[test]
fn pact_question_names_the_colored_cost_and_warns_about_losing() {
    let i = interaction(Pending::YesNo {
        player: me(),
        prompt: baylee_engine::choice::YesNoPrompt::PayPact {
            cost: baylee_core::mana::ManaCost::parse("{3}{U}{U}"),
        },
        source: None,
    });
    for (lang, warning) in [
        (Lang::En, "lose the game"),
        (Lang::De, "verlierst du das Spiel"),
    ] {
        let text = i.prompt().headline(lang, Turn::Mine, None, false);
        assert!(text.contains("{3}{U}{U}"), "{text}");
        assert!(text.contains(warning), "{text}");
    }
}

/// Conduit of Worlds' offer: the line says the card is cast paying its mana
/// cost and that the mana is made first, because a yes opens a payment
/// window rather than casting at once.
/// Crew (CR 702.122a) is answered with any number of creatures, and what
/// decides is their total power — so the line names the total, not a count.
#[test]
fn crew_question_names_the_total_power() {
    let i = interaction(Pending::ChooseCards {
        player: me(),
        options: vec![obj(1), obj(2), obj(3)],
        min: 1,
        max: 3,
        prompt: ChoicePrompt::CostCrew { power: 2 },
        total: None,
    });
    for (lang, crew, total) in [
        (Lang::En, "Crew 2", "total power 2 or more"),
        (Lang::De, "Bemannen 2", "Gesamtstärke von 2 oder mehr"),
    ] {
        let text = i.prompt().headline(lang, Turn::Mine, None, false);
        assert!(text.contains(crew), "{text}");
        assert!(text.contains(total), "{text}");
    }
}

/// Teamwork N asks with the plain reason for a tapped permanent, so the line
/// takes the total from the question, in every language; a tap without one
/// keeps its ordinary line.
#[test]
fn a_tap_with_a_total_power_names_the_power() {
    let ask = |total| {
        interaction(Pending::ChooseCards {
            player: me(),
            options: vec![obj(1), obj(2), obj(3)],
            min: 1,
            max: 3,
            prompt: ChoicePrompt::CostTap,
            total,
        })
    };
    let teamwork = ask(Some(baylee_engine::choice::CardTotal {
        of: baylee_engine::choice::Measure::Power,
        weights: vec![2, 2, 1],
        at_least: Some(4),
        at_most: None,
    }));
    let plain = ask(None);
    for lang in Lang::ALL {
        let headline = |i: &Interaction| i.prompt().headline(lang, Turn::Mine, None, false);
        let text = headline(&teamwork);
        assert!(text.contains('4'), "{lang:?}: {text}");
        assert_ne!(text, headline(&plain), "{lang:?}");
    }
    let text = teamwork
        .prompt()
        .headline(Lang::En, Turn::Mine, None, false);
    assert!(text.contains("total power 4 or more"), "{text}");
}

/// While creatures are chosen for a total power the client says how much is
/// reached: by the question's own weights, not by the number of creatures.
#[test]
fn a_total_power_is_counted_while_choosing() {
    let ask = |of| {
        interaction(Pending::ChooseCards {
            player: me(),
            options: vec![obj(1), obj(2), obj(3)],
            min: 1,
            max: 3,
            prompt: ChoicePrompt::CostTap,
            total: Some(baylee_engine::choice::CardTotal {
                of,
                weights: vec![5, 2, -1],
                at_least: Some(6),
                at_most: None,
            }),
        })
    };
    let mut i = ask(baylee_engine::choice::Measure::Power);
    assert_eq!(i.power_tally(), Some((0, 6)));
    i.toggle(obj(1));
    i.toggle(obj(3));
    assert_eq!(i.power_tally(), Some((4, 6)));
    assert!(!i.can_confirm());
    i.toggle(obj(2));
    assert_eq!(i.power_tally(), Some((6, 6)));
    let say = |lang| Phrase::PowerTally.fill(lang, &["4", "6"]);
    assert_eq!(say(Lang::En), "Total power chosen: 4 of 6");
    for lang in Lang::ALL {
        let text = say(lang);
        assert!(text.contains('4') && text.contains('6'), "{lang:?}: {text}");
    }
    let mut values = ask(baylee_engine::choice::Measure::ManaValue);
    assert_eq!(values.power_tally(), None);
    values.toggle(obj(1));
    let sum = values.sum_tally().expect("a sum of mana values");
    assert_eq!(sum.said(Lang::En), "Total mana value chosen: 5 of 6");
    assert_eq!(sum.missing(Lang::En).as_deref(), Some("1 more needed"));
    assert_eq!(sum.missing(Lang::De).as_deref(), Some("Noch 1 nötig"));
}

#[test]
fn cast_paying_question_says_the_mana_is_made_first() {
    let i = interaction(Pending::YesNo {
        player: me(),
        prompt: baylee_engine::choice::YesNoPrompt::CastPaying { card: obj(7) },
        source: None,
    });
    for (lang, cost, first) in [
        (Lang::En, "paying its mana cost", "make the mana first"),
        (Lang::De, "Manakosten bezahlen", "zuerst das Mana"),
    ] {
        let text = i.prompt().headline(lang, Turn::Mine, None, false);
        assert!(text.contains(cost), "{text}");
        assert!(text.contains(first), "{text}");
    }
}

/// The band and combat damage questions name their creatures where the
/// renderer can: a double block by two Bears is two shares (CR 510.1c), and
/// "creature 1 of 2" does not say which Bear is first.
#[test]
fn division_and_band_questions_name_their_creatures() {
    let i = interaction(Pending::ChooseCards {
        player: me(),
        options: vec![obj(2), obj(3)],
        min: 0,
        max: 2,
        prompt: baylee_engine::choice::ChoicePrompt::Band { with: obj(1) },
        total: None,
    });
    let names = |id: ObjectId| {
        [(obj(1), "Craw Wurm"), (obj(2), "Grizzly Bears")]
            .into_iter()
            .find(|(o, _)| *o == id)
            .map(|(_, n)| n.to_string())
    };
    let line = i
        .prompt()
        .headline_naming(Lang::En, Turn::Mine, None, false, &names);
    assert_eq!(line, "Choose up to 2 attackers to band with Craw Wurm");
    let line = i
        .prompt()
        .headline_naming(Lang::De, Turn::Mine, None, false, &names);
    assert_eq!(
        line,
        "Wähle bis zu 2 Angreifer, die mit Craw Wurm ein Bündnis bilden"
    );
    let i = interaction(Pending::ChooseNumber {
        player: me(),
        min: 0,
        max: 6,
        reason: baylee_engine::choice::NumberPrompt::CombatDamage {
            source: obj(1),
            recipient: obj(2),
            index: 0,
            of: 2,
            left: 6,
            lethal: None,
        },
    });
    assert_eq!(
        i.prompt()
            .headline_naming(Lang::En, Turn::Mine, None, false, &names),
        "Combat damage from Craw Wurm to Grizzly Bears (1 of 2), 6 left to divide (0–6)"
    );
    assert_eq!(
        i.prompt()
            .headline_naming(Lang::De, Turn::Mine, None, false, &names),
        "Kampfschaden von Craw Wurm an Grizzly Bears (1 von 2), noch 6 zu verteilen (0–6)"
    );
    // A creature the renderer cannot name keeps the count.
    assert_eq!(
        i.prompt()
            .headline_naming(Lang::En, Turn::Mine, None, false, &|_| None),
        "Combat damage to creature 1 of 2, 6 left to divide (0–6)"
    );
    // A trampler's share says what is lethal and where the rest goes
    // (CR 702.19b), named or not.
    let i = interaction(Pending::ChooseNumber {
        player: me(),
        min: 2,
        max: 4,
        reason: baylee_engine::choice::NumberPrompt::CombatDamage {
            source: obj(1),
            recipient: obj(2),
            index: 1,
            of: 2,
            left: 4,
            lethal: Some(2),
        },
    });
    assert_eq!(
        i.prompt()
            .headline_naming(Lang::En, Turn::Mine, None, false, &names),
        "Combat damage from Craw Wurm to Grizzly Bears (2 of 2), 4 left to divide (2–4) \
         – 2 is lethal here. Once every blocker has lethal, the rest tramples over to what \
         it attacks."
    );
    assert_eq!(
        i.prompt()
            .headline_naming(Lang::De, Turn::Mine, None, false, &names),
        "Kampfschaden von Craw Wurm an Grizzly Bears (2 von 2), noch 4 zu verteilen (2–4) \
         – 2 ist hier tödlich. Sobald jeder Blocker tödlichen Schaden hat, geht der Rest als \
         Trampelschaden an das Angriffsziel."
    );
    assert!(
        i.prompt()
            .headline(Lang::En, Turn::Mine, None, false)
            .ends_with("– 2 is lethal here. Once every blocker has lethal, the rest tramples over to what it attacks."),
        "without names too"
    );
}

#[test]
fn counter_amount_names_the_counter_and_recipient_in_both_languages() {
    let mut i = interaction(Pending::ChooseNumber {
        player: me(),
        min: 0,
        max: 4,
        reason: baylee_engine::choice::NumberPrompt::Counters {
            target: obj(1),
            kind: baylee_engine::object::CounterKind::Plus {
                power: 1,
                toughness: 0,
            },
        },
    });
    assert_eq!(
        i.prompt().headline(Lang::En, Turn::Mine, None, false),
        "How many +1/+0 counters? (0–4)"
    );
    assert_eq!(
        i.prompt()
            .headline_naming(Lang::En, Turn::Mine, None, false, &|_| Some(
                "Clockwork Beast".into()
            )),
        "How many +1/+0 counters on Clockwork Beast? (0–4)"
    );
    assert_eq!(
        i.prompt()
            .headline_naming(Lang::De, Turn::Mine, None, false, &|_| Some(
                "Uhrwerkbestie".into()
            )),
        "Wie viele +1/+0-Marken auf Uhrwerkbestie? (0–4)"
    );
    assert_eq!(i.confirm(), Some(PlayerAction::ChooseNumber(0)));
    assert_eq!(i.set_number(u32::MAX), 4);
    assert_eq!(i.confirm(), Some(PlayerAction::ChooseNumber(4)));
}

#[test]
fn retarget_explains_when_an_empty_answer_preserves_the_existing_target() {
    for min in [0, 1] {
        let mut i = interaction(Pending::ChooseTargets {
            player: me(),
            options: vec![obj(1)],
            player_options: vec![],
            min,
            max: 1,
            reason: TargetPrompt::Retarget {
                current: crate::test_support::target(obj(9)),
                index: 1,
                of: 3,
            },
        });
        for lang in [Lang::En, Lang::De] {
            let phrase = if min == 0 {
                Phrase::ChooseNewTargetOrKeep
            } else {
                Phrase::ChooseNewTarget
            };
            assert_eq!(
                i.prompt().headline_naming_targets(
                    lang,
                    Turn::Mine,
                    None,
                    false,
                    &|_| None,
                    &|_| Some("Goblin".into())
                ),
                format!(
                    "{} {}",
                    if lang == Lang::En {
                        "Target 2 of 3: Goblin."
                    } else {
                        "Ziel 2 von 3: Goblin."
                    },
                    phrase.text(lang)
                )
            );
        }
        assert_eq!(i.can_confirm(), min == 0);
        if min == 0 {
            assert_eq!(
                i.confirm(),
                Some(PlayerAction::ChooseObjects { objects: vec![] })
            );
        }
        i.toggle(obj(1));
        assert_eq!(
            i.confirm(),
            Some(PlayerAction::ChooseObjects {
                objects: vec![obj(1)],
            })
        );
    }
}

#[test]
fn retarget_names_the_current_player_and_sends_a_selected_player() {
    let other = PlayerId::new(1);
    let mut i = interaction(Pending::ChooseTargets {
        player: me(),
        options: vec![obj(1)],
        player_options: vec![other],
        min: 0,
        max: 1,
        reason: TargetPrompt::Retarget {
            current: baylee_engine::choice::TargetRef::Player(me()),
            index: 0,
            of: 1,
        },
    });
    for lang in [Lang::En, Lang::De] {
        let expected = format!(
            "{}: {}.",
            if lang == Lang::En {
                "Target 1 of 1"
            } else {
                "Ziel 1 von 1"
            },
            crate::i18n::seat_name(lang, None, me()),
        );
        assert!(
            i.prompt()
                .headline(lang, Turn::Mine, None, false)
                .starts_with(&expected)
        );
    }
    assert_eq!(
        i.confirm(),
        Some(PlayerAction::ChooseObjects { objects: vec![] })
    );
    i.toggle_player(other);
    assert_eq!(
        i.confirm(),
        Some(PlayerAction::ChooseTargets {
            objects: vec![],
            players: vec![other],
        })
    );
}

#[test]
fn optional_payment_keeps_zero_and_overpayment_reachable() {
    let mut i = interaction(Pending::ChooseNumber {
        player: me(),
        min: 0,
        max: 80,
        reason: baylee_engine::choice::NumberPrompt::ManaPayment {
            preventable_damage: 2,
        },
    });
    assert_eq!(i.confirm(), Some(PlayerAction::ChooseNumber(0)));
    assert_eq!(i.set_number(80), 80);
    assert_eq!(i.confirm(), Some(PlayerAction::ChooseNumber(80)));
    assert_eq!(
        i.prompt().headline(Lang::En, Turn::Mine, None, false),
        "How much mana will you pay? (0–80; prevent up to 2 damage)"
    );
    assert_eq!(
        i.prompt().headline(Lang::De, Turn::Mine, None, false),
        "Wie viel Mana zahlen? (0–80; bis zu 2 Schaden verhindern)"
    );
}

#[test]
fn bounded_resource_payments_name_the_resource_and_range() {
    use baylee_engine::choice::NumberPrompt;

    for (reason, english, german) in [
        (
            NumberPrompt::VariableManaPayment,
            "How much mana will you pay? (1–4)",
            "Wie viel Mana zahlen? (1–4)",
        ),
        (
            NumberPrompt::VariableEnergyPayment,
            "How much energy will you pay? (1–4)",
            "Wie viel Energie zahlen? (1–4)",
        ),
        (
            NumberPrompt::VariableLifePayment,
            "How much life will you pay? (1–4)",
            "Wie viele Lebenspunkte zahlen? (1–4)",
        ),
    ] {
        let mut i = interaction(Pending::ChooseNumber {
            player: me(),
            min: 1,
            max: 4,
            reason,
        });
        assert_eq!(i.confirm(), Some(PlayerAction::ChooseNumber(1)));
        assert_eq!(i.set_number(4), 4);
        assert_eq!(i.confirm(), Some(PlayerAction::ChooseNumber(4)));
        for (lang, expected) in [(Lang::En, english), (Lang::De, german)] {
            assert_eq!(i.prompt().headline(lang, Turn::Mine, None, false), expected);
        }
    }
    assert_eq!(
        super::super::headline::payment_line(
            Lang::De,
            baylee_core::mana::ManaPayment::Variable { min: 1, max: 4 }
        ),
        "Du kannst Mana erzeugen. Passe, um den Betrag zu wählen (1–4)."
    );
}

#[test]
fn an_effects_sacrifice_choice_names_the_player_who_loses_the_cards() {
    let i = interaction(Pending::ChooseCards {
        player: me(),
        options: vec![obj(1)],
        min: 1,
        max: 1,
        prompt: ChoicePrompt::SacrificeFor {
            player: PlayerId::new(1),
        },
        total: None,
    });
    assert!(
        i.prompt()
            .headline(Lang::En, Turn::Mine, None, false)
            .starts_with("Seat 1 sacrifices the chosen permanents.")
    );
    assert!(
        i.prompt()
            .headline(Lang::De, Turn::Mine, None, false)
            .starts_with("Platz 1 opfert die gewählten Permanents.")
    );
}

#[test]
fn large_target_counts_survive_selection_and_the_display_boundary() {
    let options: Vec<_> = (1..=300).map(obj).collect();
    let mut i = interaction(Pending::ChooseTargets {
        player: me(),
        options: options.clone(),
        player_options: vec![],
        min: 300,
        max: 300,
        reason: TargetPrompt::Targets,
    });
    assert_eq!(i.bounds(), Some((300, 300)));
    assert!(
        i.prompt()
            .headline(Lang::En, Turn::Mine, None, false)
            .contains("300")
    );
    for &object in &options[..299] {
        i.toggle(object);
    }
    assert!(!i.can_confirm());
    i.toggle(options[299]);
    assert_eq!(
        i.confirm(),
        Some(PlayerAction::ChooseObjects { objects: options })
    );
    let retarget = interaction(Pending::ChooseTargets {
        player: me(),
        options: vec![obj(1)],
        player_options: vec![],
        min: 0,
        max: 1,
        reason: TargetPrompt::Retarget {
            current: crate::test_support::target(obj(2)),
            index: 69_999,
            of: 70_000,
        },
    });
    assert!(
        retarget
            .prompt()
            .headline(Lang::En, Turn::Mine, None, false)
            .starts_with("Target 70000 of 70000:")
    );
}

#[test]
fn retarget_identity_and_names_include_the_original_incarnation() {
    let question = |version| Pending::ChooseTargets {
        player: me(),
        options: vec![obj(9)],
        player_options: vec![],
        min: 0,
        max: 1,
        reason: TargetPrompt::Retarget {
            current: baylee_engine::choice::TargetRef::Object(baylee_core::ids::DamageSourceRef {
                object: obj(9),
                version,
            }),
            index: 0,
            of: 1,
        },
    };
    let mut first = interaction(question(1));
    let name = first.prompt().headline_naming_targets(
        Lang::En,
        Turn::Mine,
        None,
        false,
        &|_| panic!("current-object names must not label historical targets"),
        &|source| {
            assert_eq!(source.version, 1);
            Some("Old Bears (earlier incarnation)".into())
        },
    );
    assert!(name.contains("Old Bears (earlier incarnation)"));
    let missing = first
        .prompt()
        .headline_naming(Lang::En, Turn::Mine, None, false, &|_| {
            Some("New secret identity".into())
        });
    assert!(!missing.contains("secret"));
    first.toggle(obj(9));
    let next = Interaction::new_keeping(question(3), me(), Some(&first));
    assert_ne!(first.decision_id(), next.decision_id());
    assert_eq!(
        next.confirm(),
        Some(PlayerAction::ChooseObjects { objects: vec![] })
    );
}

/// Raging River asks the attacking player once per attacker, and two of the
/// questions are word for word the same unless the line says which attacker
/// it is about — played live, with two Grizzly Bears on the table the
/// unnamed line read as a question about the pointer's card. Named in both
/// languages; a renderer that cannot name it keeps the old line.
#[test]
fn a_river_label_names_the_attacker_it_is_for() {
    let i = interaction(Pending::ChoosePile {
        player: me(),
        piles: vec![vec![obj(5)], vec![obj(6), obj(7)]],
        label: Some(obj(2)),
    });
    let names = |id: ObjectId| (id == obj(2)).then(|| "Hill Giant".to_string());
    assert_eq!(
        i.prompt()
            .headline_naming(Lang::En, Turn::Mine, None, false, &names),
        "Hill Giant: choose \"left\" or \"right\"; only that pile and fliers may block it"
    );
    assert_eq!(
        i.prompt()
            .headline_naming(Lang::De, Turn::Mine, None, false, &names),
        "Hill Giant: wähle „links“ oder „rechts“; nur dieser Haufen und Flieger dürfen ihn blocken"
    );
    assert_eq!(
        i.prompt()
            .headline_naming(Lang::En, Turn::Mine, None, false, &|_| None),
        "Choose \"left\" (first) or \"right\": only that pile and fliers may block it"
    );
    // Fact or Fiction's pile is not a label, and says nothing of blocking.
    let i = interaction(Pending::ChoosePile {
        player: me(),
        piles: vec![vec![obj(5)], vec![obj(6)]],
        label: None,
    });
    assert!(
        !i.prompt()
            .headline_naming(Lang::En, Turn::Mine, None, false, &names)
            .contains("Hill Giant")
    );
}

#[test]
fn saddle_question_names_its_power_cost_in_both_languages() {
    let i = interaction(Pending::ChooseCards {
        player: me(),
        options: vec![obj(1)],
        min: 0,
        max: 1,
        prompt: ChoicePrompt::CostSaddle { power: 3 },
        total: None,
    });
    for (lang, name, power) in [
        (Lang::En, "Saddle 3", "total power 3 or more"),
        (Lang::De, "Aufsatteln 3", "Gesamtstärke von 3 oder mehr"),
    ] {
        let text = i.prompt().headline(lang, Turn::Mine, None, false);
        assert!(text.contains(name) && text.contains(power), "{text}");
    }
}

#[test]
fn discard_replacement_prompt_explains_the_public_disclosure_choice() {
    for lang in [Lang::En, Lang::De] {
        let prompt = interaction(Pending::ChooseCards {
            player: me(),
            options: vec![obj(2)],
            min: 0,
            max: 1,
            prompt: ChoicePrompt::RevealDiscard,
            total: None,
        });
        let line = prompt.prompt().headline(lang, Turn::Mine, None, false);
        assert!(line.contains("Nephalia Academy"));
        assert!(line.contains(if lang == Lang::De {
            "verdeckt"
        } else {
            "hidden"
        }));
    }
}

#[test]
fn energy_payment_allows_zero_and_overpayment_and_names_both_bounds() {
    let mut i = interaction(Pending::ChooseNumber {
        player: me(),
        min: 0,
        max: 9,
        reason: baylee_engine::choice::NumberPrompt::EnergyPayment { candidates: 2 },
    });
    assert_eq!(
        i.prompt().headline(Lang::En, Turn::Mine, None, false),
        "Pay energy (0–9); up to 2 tapped permanents can receive counters"
    );
    assert_eq!(
        i.prompt().headline(Lang::De, Turn::Mine, None, false),
        "Energie bezahlen (0–9); bis zu 2 getappte Permanents können Marken erhalten"
    );
    assert_eq!(i.confirm(), Some(PlayerAction::ChooseNumber(0)));
    assert_eq!(i.set_number(u32::MAX), 9);
    assert_eq!(i.confirm(), Some(PlayerAction::ChooseNumber(9)));
    assert_eq!(
        counter_label(baylee_engine::object::CounterKind::Stun, Lang::De),
        "Betäubungsmarken"
    );
}

#[test]
fn tapped_entry_counter_choice_names_the_resource_and_amount_in_both_languages() {
    let kind = baylee_engine::object::CounterKind::Rad;
    let i = interaction(Pending::YesNo {
        player: me(),
        prompt: YesNoPrompt::EnterTappedForCounters { kind, amount: 2 },
        source: None,
    });
    assert_eq!(
        i.prompt().headline(Lang::En, Turn::Mine, None, false),
        format!("Enter tapped and get 2 {}?", counter_label(kind, Lang::En))
    );
    assert_eq!(
        i.prompt().headline(Lang::De, Turn::Mine, None, false),
        format!(
            "Getappt ins Spiel kommen und 2 {} erhalten?",
            counter_label(kind, Lang::De)
        )
    );
}

#[test]
fn damage_clearing_choice_round_trips_and_names_both_outcomes() {
    let pending = Pending::YesNo {
        player: me(),
        source: None,
        prompt: YesNoPrompt::UseDamageClearingReplacement { permanent: obj(7) },
    };
    let decoded: Pending = serde_json::from_slice(&serde_json::to_vec(&pending).unwrap()).unwrap();
    let Pending::YesNo {
        player,
        source,
        prompt,
    } = &decoded
    else {
        panic!("round trip changed the prompt variant");
    };
    assert_eq!(*player, me());
    assert_eq!(*source, None);
    assert!(
        matches!(prompt, YesNoPrompt::UseDamageClearingReplacement { permanent } if *permanent == obj(7))
    );
    let i = interaction(decoded);
    assert_eq!(
        i.prompt().headline(Lang::En, Turn::Mine, None, false),
        "Replace destruction by removing all marked damage? No uses another applicable replacement."
    );
    assert_eq!(
        i.prompt().headline(Lang::De, Turn::Mine, None, false),
        "Zerstörung ersetzen und stattdessen allen markierten Schaden entfernen? „Nein“ nutzt einen anderen anwendbaren Ersatzeffekt."
    );
}

#[test]
fn regeneration_choice_explains_that_no_preserves_the_shield_and_still_regenerates() {
    let i = interaction(Pending::YesNo {
        player: me(),
        source: None,
        prompt: YesNoPrompt::UseRegenerationShield { permanent: obj(7) },
    });
    assert_eq!(
        i.prompt().headline(Lang::En, Turn::Mine, None, false),
        "Use up a regeneration shield? No uses the permanent's own regeneration and keeps the shield."
    );
    assert_eq!(
        i.prompt().headline(Lang::De, Turn::Mine, None, false),
        "Einen Regenerationsschild verbrauchen? „Nein“ nutzt die eigene Regeneration des Permanents und bewahrt den Schild."
    );
}

#[test]
fn large_life_payment_round_trips_and_labels_the_exact_amount() {
    for amount in [65_536, u32::MAX] {
        let payer = PlayerId::new(1);
        let pending = Pending::YesNo {
            player: payer,
            prompt: YesNoPrompt::PayLife {
                amount,
                permanent: None,
            },
            source: None,
        };
        let decoded: Pending =
            serde_json::from_slice(&serde_json::to_vec(&pending).unwrap()).unwrap();
        let mine = Interaction::new(decoded.clone(), payer);
        assert_eq!(mine.answer_yes_no(true), Some(PlayerAction::YesNo(true)));
        assert_eq!(
            Interaction::new(decoded, PlayerId::new(0)).answer_yes_no(true),
            None
        );
        let prompt = Prompt::YesNo {
            question: YesNoPrompt::PayLife {
                amount,
                permanent: None,
            },
            whose: None,
        };
        assert_eq!(
            prompt.headline(Lang::En, Turn::Mine, None, false),
            format!("Pay {amount} life?")
        );
        assert_eq!(
            prompt.headline(Lang::De, Turn::Mine, None, false),
            format!("{amount} Lebenspunkte zahlen?")
        );
    }
}

#[test]
fn mandatory_aura_host_choice_covers_cards_and_tokens_without_optional_wording() {
    let prompt = interaction(Pending::ChooseCards {
        player: me(),
        options: vec![obj(1)],
        min: 1,
        max: 1,
        prompt: ChoicePrompt::NewHost { aura: obj(9) },
        total: None,
    });
    assert_eq!(
        prompt.prompt().headline(Lang::En, Turn::Mine, None, false),
        "Choose 1 object for the Aura to enchant"
    );
    assert_eq!(
        prompt.prompt().headline(Lang::De, Turn::Mine, None, false),
        "Wähle 1 Objekt, das die Aura verzaubert"
    );
}

#[test]
fn optional_exact_tap_payment_states_both_legal_counts_in_both_languages() {
    let i = interaction(Pending::ChooseCards {
        player: me(),
        options: (1..=5).map(obj).collect(),
        min: 0,
        max: 5,
        prompt: ChoicePrompt::CostTapExactlyOrNone { count: 5 },
        total: None,
    });
    assert_eq!(
        i.prompt().headline(Lang::En, Turn::Mine, None, false),
        "Choose exactly 5 permanents to tap, or choose none"
    );
    assert_eq!(
        i.prompt().headline(Lang::De, Turn::Mine, None, false),
        "Wähle genau 5 Permanents zum Tappen oder keine"
    );
}

#[test]
fn mixed_payment_and_untap_replacement_questions_explain_the_complete_choice() {
    let cost = baylee_core::mana::ManaCost::from_symbol_generic(2);
    let prompt = Prompt::YesNo {
        question: YesNoPrompt::PayManaAndLife { cost, life: 65_536 },
        whose: None,
    };
    assert_eq!(
        prompt.headline(Lang::En, Turn::Mine, None, false),
        format!("Pay {cost} and 65536 life?")
    );
    assert!(
        prompt
            .headline(Lang::De, Turn::Mine, None, false)
            .contains("65536")
    );
    let pending = Pending::YesNo {
        player: me(),
        source: None,
        prompt: YesNoPrompt::RemoveCountersInsteadOfUntapping {
            permanent: obj(7),
            kind: baylee_engine::object::CounterKind::Stun,
            count: 1,
        },
    };
    let decoded: Pending = serde_json::from_slice(&serde_json::to_vec(&pending).unwrap()).unwrap();
    let i = interaction(decoded);
    let english = i.prompt().headline(Lang::En, Turn::Mine, None, false);
    assert!(english.contains("instead of untapping"), "{english}");
    assert!(
        english.contains("No chooses another replacement"),
        "{english}"
    );
    assert!(
        i.prompt()
            .headline(Lang::De, Turn::Mine, None, false)
            .contains("Ersatzeffekt")
    );
    assert_eq!(i.answer_yes_no(false), Some(PlayerAction::YesNo(false)));
}

/// A vote is headed as one, not as "choose 1 card", and the ballots cast so
/// far are told in the order cast, the reader's own as "You" and another
/// seat by its name (CR 701.38a, 608.2d). Outside a vote there is no line.
#[test]
fn a_vote_is_headed_as_one_and_its_ballots_are_told() {
    let i = interaction(Pending::ChooseCards {
        player: me(),
        options: vec![obj(1), obj(2)],
        min: 1,
        max: 1,
        prompt: ChoicePrompt::Vote,
        total: None,
    });
    assert_eq!(
        i.prompt().headline(Lang::En, Turn::Mine, None, false),
        "Cast your vote: choose one."
    );
    assert_eq!(
        i.prompt().headline(Lang::De, Turn::Mine, None, false),
        "Gib deine Stimme ab: Wähle eine Option."
    );

    let mut roster = crate::test_support::statics(0);
    roster.seats.push(baylee_view::SeatIdentity {
        player: PlayerId::new(1),
        display_name: "AceVik".to_string(),
        is_ai: false,
        away: false,
        team: None,
        guest: false,
    });
    let mut view = crate::test_support::ViewBuilder::new(2).build();
    view.seat = me();
    let name = |id: ObjectId| (id == obj(1)).then(|| "Sol Ring".to_string());
    assert_eq!(
        crate::interaction::ballots_line(Lang::En, Some(view.seat), &view, Some(&roster), &name),
        None
    );
    view.ballots = vec![
        baylee_view::Ballot {
            voter: PlayerId::new(1),
            choice: obj(1),
        },
        baylee_view::Ballot {
            voter: me(),
            choice: obj(2),
        },
    ];
    assert_eq!(
        crate::interaction::ballots_line(Lang::En, Some(view.seat), &view, Some(&roster), &name)
            .as_deref(),
        Some("Votes so far: AceVik for Sol Ring, You for a permanent")
    );
    assert_eq!(
        crate::interaction::ballots_line(Lang::De, Some(view.seat), &view, Some(&roster), &name)
            .as_deref(),
        Some("Bisherige Stimmen: AceVik für Sol Ring, Du für ein Permanent")
    );
    // A spectator has no vote of theirs among these: seat 0 goes by its name. The
    // roster here calls it "You", as `LocalHost` does, so it is named first.
    roster.seats[0].display_name = "Ada".to_string();
    assert_eq!(
        crate::interaction::ballots_line(Lang::En, None, &view, Some(&roster), &name).as_deref(),
        Some("Votes so far: AceVik for Sol Ring, Ada for a permanent")
    );
}

/// A ranked duel gives one free mulligan (owner, 06.12.2026), and the keep
/// question says what keeping costs and what the next mulligan does instead
/// of "(2 taken)", which left the player to count the free ones.
#[test]
fn the_keep_question_says_what_keeping_costs_and_what_the_next_mulligan_does() {
    let mut tally = MulliganTally::default();
    let mut headline = |taken: u8, next_is_free: bool, can_take: bool, lang: Lang| {
        let pending = Pending::Mulligan {
            player: me(),
            taken,
            next_is_free,
            can_take,
        };
        tally.observe(&pending, me());
        interaction(pending)
            .prompt()
            .with_mulligans(&tally)
            .headline(lang, Turn::Mine, None, false)
    };
    // One free mulligan: the first question, the free one taken, then one
    // that costs a card.
    assert_eq!(
        headline(0, true, true, Lang::En),
        "Keep this hand? Mulligans: 0 · keep: no card to the bottom · next mulligan free"
    );
    assert_eq!(
        headline(1, false, true, Lang::En),
        "Keep this hand? Mulligans: 1 · keep: no card to the bottom · next mulligan +1 card"
    );
    assert_eq!(
        headline(2, false, true, Lang::De),
        "Diese Hand behalten? Mulligans: 2 · Behalten: 1 Karte nach unten · nächster Mulligan \
         +1 Karte"
    );
    assert_eq!(
        headline(3, false, false, Lang::En),
        "Keep this hand? Mulligans: 3 · keep: 2 cards to the bottom"
    );
    // A seat that missed its earlier questions does not guess.
    let joined = interaction(Pending::Mulligan {
        player: me(),
        taken: 2,
        next_is_free: false,
        can_take: true,
    })
    .prompt()
    .with_mulligans(&MulliganTally::default())
    .headline(Lang::En, Turn::Mine, None, false);
    assert_eq!(joined, "Keep this hand? (2 taken)");
}

/// QA 06.12.2026, #5: an X the engine leaves open is not "0–4294967295".
#[test]
fn an_open_x_reads_as_open() {
    let i = interaction(Pending::ChooseNumber {
        player: me(),
        min: 0,
        max: u32::MAX,
        reason: baylee_engine::choice::NumberPrompt::X,
    });
    assert_eq!(
        i.prompt().headline(Lang::En, Turn::Mine, None, false),
        "Choose a number (0 or more)"
    );
    assert_eq!(
        i.prompt().headline(Lang::De, Turn::Mine, None, false),
        "Wähle eine Zahl (0 oder mehr)"
    );
}

#[test]
fn exert_question_names_the_attacker_and_cannot_use_a_standing_answer() {
    let attacker = obj(25);
    let question = YesNoPrompt::Exert { attacker };
    let prompt = Prompt::YesNo {
        question,
        whose: None,
    };
    let names = |id| (id == attacker).then(|| "Glorybringer".to_string());
    for (lang, start) in [
        (Lang::En, "Exert Glorybringer?"),
        (Lang::De, "Glorybringer erschöpfen?"),
    ] {
        assert!(
            prompt
                .headline_naming(lang, Turn::Mine, None, false, &names)
                .starts_with(start)
        );
    }
    assert!(!question.automatable());
    assert!(question.declining_does_nothing());
}

#[test]
fn optional_search_names_the_shuffle_without_offering_a_graveyard() {
    let question = YesNoPrompt::SearchAndShuffle;
    let prompt = Prompt::YesNo {
        question,
        whose: None,
    };
    for (lang, words) in [(Lang::En, "shuffle"), (Lang::De, "mischen")] {
        assert!(
            prompt
                .headline_naming(lang, Turn::Mine, None, false, &|_| None)
                .contains(words)
        );
    }
    assert!(!question.automatable());
    assert!(question.declining_does_nothing());
}
