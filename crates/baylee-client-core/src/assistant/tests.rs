use super::*;
use crate::lobby::play::known_clocks;
use baylee_core::preset::TableFormat;

fn offer(tasks: Vec<Task>, left: u16) -> Offer {
    Offer {
        tasks,
        tiers: vec![
            TierOffer {
                tier: Tier::Low,
                within_secs: 20,
            },
            TierOffer {
                tier: Tier::High,
                within_secs: 90,
            },
        ],
        provider: "DeepSeek".into(),
        left,
        daily: 30,
    }
}

fn plan(query: &str) -> SearchPlan {
    SearchPlan {
        query: query.into(),
        note: None,
    }
}

#[test]
fn nothing_is_offered_until_central_says_so() {
    let mut assistant = Assistant::default();
    assert!(!assistant.offered(Task::Search));
    assert_eq!(
        assistant.hold(Task::Search),
        Some(Phrase::AssistUnavailable)
    );
    assert!(!assistant.ask(Task::Search, search_ask("goblins", "")));
    assert_eq!(assistant.job, None);
    // an offer of nothing shows nothing either
    assistant.offer = Some(Offer::none());
    assert!(!assistant.offered(Task::Search));
    assert_eq!(assistant.left(), None);
    // a task offered elsewhere is not this one
    assistant.offer = Some(offer(vec![Task::Table], 30));
    assert!(!assistant.offered(Task::Search));
    assert!(assistant.offered(Task::Table));
}

#[test]
fn one_job_runs_from_ask_to_answer() {
    let mut assistant = Assistant {
        offer: Some(offer(vec![Task::Search, Task::Table], 30)),
        ..Assistant::default()
    };
    assert_eq!(assistant.tier(), Some(Tier::Low));
    assistant.tier = Some(Tier::Medium); // not offered: the quickest is
    assert_eq!(assistant.tier(), Some(Tier::Low));
    assistant.tier = Some(Tier::High);
    assert_eq!(assistant.tier(), Some(Tier::High));

    assert!(assistant.ask(Task::Search, search_ask(" red goblins ", " c:r ")));
    assert!(assistant.running(Task::Search));
    assert!(!assistant.running(Task::Table));
    // a second ask waits for the first
    assert_eq!(assistant.hold(Task::Table), Some(Phrase::AssistRunning));
    assert!(!assistant.ask(Task::Table, search_ask("x", "")));
    let Some(Job {
        ask: Ask::Search(sent),
        ..
    }) = &assistant.job
    else {
        panic!("a search job");
    };
    assert_eq!(
        (sent.prompt.as_str(), sent.current.as_str()),
        ("red goblins", "c:r")
    );

    assistant.started([7; 16], 20);
    assistant.pending(3);
    assert_eq!(
        assistant.job.as_ref().unwrap().stage,
        Stage::Running {
            job: [7; 16],
            within_secs: 20,
            secs: 3
        }
    );
    let job = assistant.done(29).unwrap();
    assert_eq!(job.task, Task::Search);
    assert_eq!(assistant.left(), Some((29, 30)));
    assert_eq!(assistant.job, None);
    assert_eq!(assistant.said(Task::Search), None);
}

#[test]
fn a_request_that_comes_to_nothing_leaves_one_sentence_until_the_player_types() {
    let mut assistant = Assistant {
        offer: Some(offer(vec![Task::Search], 30)),
        ..Assistant::default()
    };
    assert!(assistant.ask(Task::Search, search_ask("goblins", "")));
    assistant.ended(failed(Cause::Timeout));
    assert_eq!(assistant.job, None);
    assert_eq!(assistant.said(Task::Search), Some(Phrase::AssistTimeout));
    assert_eq!(assistant.said(Task::Table), None);
    assistant.unsay(Task::Search);
    assert_eq!(assistant.said(Task::Search), None);

    // a cancel says nothing, and hands back the job to drop once it ran
    assert!(assistant.ask(Task::Search, search_ask("goblins", "")));
    assert_eq!(assistant.cancel(), None);
    assert!(assistant.ask(Task::Search, search_ask("goblins", "")));
    assistant.started([3; 16], 20);
    assert_eq!(assistant.cancel(), Some([3; 16]));
    assert_eq!(assistant.said(Task::Search), None);

    // the day's requests spent: the entry stays, the ask does not go
    assistant.offer = Some(offer(vec![Task::Search], 0));
    assert_eq!(assistant.hold(Task::Search), Some(Phrase::AssistExhausted));
    assert!(!assistant.ask(Task::Search, search_ask("goblins", "")));
}

#[test]
fn every_decline_and_failure_has_a_sentence() {
    assert_eq!(declined(Declined::NotOffered), Phrase::AssistUnavailable);
    assert_eq!(declined(Declined::Running), Phrase::AssistRunning);
    assert_eq!(declined(Declined::Exhausted), Phrase::AssistExhausted);
    assert_eq!(declined(Declined::Busy), Phrase::AssistBusy);
    assert_eq!(declined(Declined::Other), Phrase::AssistFailed);
    assert_eq!(failed(Cause::Unreadable), Phrase::AssistUnreadable);
    assert_eq!(failed(Cause::Unavailable), Phrase::AssistUnavailable);
    assert_eq!(failed(Cause::Other), Phrase::AssistFailed);
    for lang in Lang::ALL {
        for phrase in [
            Phrase::AssistTimeout,
            Phrase::AssistUnreadable,
            Phrase::AssistUnavailable,
            Phrase::AssistRunning,
            Phrase::AssistExhausted,
            Phrase::AssistBusy,
            Phrase::AssistFailed,
        ] {
            let end = match lang {
                Lang::Ja | Lang::ZhHans | Lang::ZhHant => '。',
                _ => '.',
            };
            assert!(phrase.text(lang).ends_with(end), "{phrase:?} {lang:?}");
        }
    }
}

#[test]
fn a_filter_lands_only_when_this_client_reads_every_key_and_value() {
    assert_eq!(
        filter(&plan("mv<=2 c:r t:goblin o:flying")),
        Some("mv<=2 c:r t:goblin o:flying")
    );
    assert_eq!(filter(&plan("is:playable")), Some("is:playable"));
    assert!(filter(&plan("-(t:creature or t:artifact) !\"Lightning Bolt\"")).is_some());
    // a key or a value nothing here knows would show an empty pool
    assert_eq!(filter(&plan("kw:flying")), None);
    assert_eq!(filter(&plan("c:purple")), None);
    assert_eq!(filter(&plan("is:shiny")), None);
    assert_eq!(filter(&plan("mv<=two")), None);
    // nothing at all is no filter
    assert_eq!(filter(&plan("   ")), None);
}

#[test]
fn every_key_central_allows_is_one_this_client_reads() {
    for key in central_api::assistant::search::KEYS {
        let query = cardquery::parse(&format!("{key}:goblin"));
        assert!(
            query
                .terms()
                .iter()
                .all(|term| !matches!(term.key, Key::Unknown(_))),
            "{key}"
        );
    }
}

fn table(fields: impl FnOnce(&mut TablePlan)) -> TablePlan {
    let mut plan = TablePlan::default();
    fields(&mut plan);
    plan
}

#[test]
fn a_table_answer_fills_what_it_decides_and_marks_it() {
    let clocks = known_clocks();
    let mut draft = TableDraft::default();
    let asked = TableAsked::new(&draft, "", &clocks);
    let plan = table(|plan| {
        plan.template = Some(TableTemplate::Duel);
        plan.players = Some(4);
        plan.mulligans = Some(1);
        plan.clock = u8::try_from(clocks.iter().position(|c| c.name == "casual").unwrap()).ok();
        plan.spectators = Some(false);
        plan.name = Some("  Friday duel  ".into());
    });
    let (filled, name) = asked.fill(&plan, &mut draft, "", &clocks);
    assert_eq!(
        (draft.kind, draft.format()),
        (Kind::FreeForAll, TableFormat::Host)
    );
    // the template's life, and the chairs the answer said over its two
    assert_eq!((draft.life, draft.players), (20, 4));
    assert_eq!(draft.mulligans, 1);
    assert_eq!(draft.clock.seconds(&clocks), Some(600));
    assert_eq!(draft.spectators, Some(false));
    assert_eq!(name.as_deref(), Some("Friday duel"));
    for field in [
        Filled::Template,
        Filled::Players,
        Filled::Mulligans,
        Filled::Clock,
        Filled::Spectators,
        Filled::Name,
    ] {
        assert!(filled.has(field), "{field:?}");
    }
    assert!(!filled.has(Filled::Life));
    let mut marks = filled;
    marks.remove(Filled::Players);
    assert!(!marks.has(Filled::Players) && !marks.is_empty());
}

#[test]
fn what_the_player_changed_while_the_job_ran_stays_the_player_s() {
    let clocks = known_clocks();
    let mut draft = TableDraft::default();
    let asked = TableAsked::new(&draft, "Mine", &clocks);
    // while it ran: six chairs, 30 life, a new name
    draft.players = 6;
    draft.life = 30;
    let plan = table(|plan| {
        plan.template = Some(TableTemplate::Duel);
        plan.players = Some(2);
        plan.life = Some(25);
        plan.name = Some("Theirs".into());
    });
    let (filled, name) = asked.fill(&plan, &mut draft, "Mine, renamed", &clocks);
    assert_eq!((draft.players, draft.life), (6, 30));
    assert_eq!(name, None);
    assert!(filled.has(Filled::Template));
    assert!(!filled.has(Filled::Players) && !filled.has(Filled::Life));
    assert!(!filled.has(Filled::Name));
}

#[test]
fn a_clock_is_read_by_the_position_the_model_was_given() {
    let clocks = known_clocks();
    let mut draft = TableDraft::default();
    let asked = TableAsked::new(&draft, "", &clocks);
    let at = clocks.iter().position(|c| c.name == "blitz").unwrap();
    // the gateway's list changed order while the job ran
    let mut now = clocks.clone();
    now.reverse();
    let plan = table(|plan| plan.clock = u8::try_from(at).ok());
    let (filled, _) = asked.fill(&plan, &mut draft, "", &now);
    assert_eq!(draft.clock.seconds(&now), Some(30));
    assert!(filled.has(Filled::Clock));
    draft.clock = ClockChoice::Seconds(77);
    let (filled, _) = asked.fill(&plan, &mut draft, "", &now);
    assert_eq!(draft.clock, ClockChoice::Seconds(77));
    assert!(filled.is_empty());
    // a clock the gateway no longer offers changes nothing
    let gone: Vec<_> = clocks
        .iter()
        .filter(|c| c.name != "blitz")
        .cloned()
        .collect();
    let mut draft = TableDraft::default();
    let (filled, _) = asked.fill(&plan, &mut draft, "", &gone);
    assert_eq!(draft.clock, ClockChoice::Preset(0));
    assert!(filled.is_empty());
}

#[test]
fn a_table_ask_lists_the_clocks_as_the_player_reads_them_and_no_house_ai() {
    let clocks = known_clocks();
    let asked = TableAsked::new(&TableDraft::default(), "", &clocks);
    for lang in Lang::ALL {
        let ask = asked.ask("  Commander for four  ", lang, &clocks, false);
        assert!(ask.check().is_ok());
        let Ask::Table(table) = ask else {
            panic!("a table ask");
        };
        assert_eq!(table.prompt, "Commander for four");
        assert_eq!(table.clocks.len(), clocks.len());
        assert_eq!(table.clocks[0], clock_label(lang, &clocks[0]));
        assert!(table.levels.is_empty());
        assert!(!table.loop_rules);
    }
    assert_eq!(choice(&"x".repeat(60)).chars().count(), MAX_CHOICE_CHARS);
    assert_eq!(choice("a\nb"), "a b");
}

#[test]
fn loop_rules_are_explicit_and_never_undo_a_later_manual_selection() {
    use baylee_core::preset::LoopPolicy;
    let clocks = known_clocks();
    let mut draft = TableDraft::default();
    for (mode, expected) in [
        (TableLoops::Break, LoopPolicy::RunOnceThenBreak),
        (TableLoops::Draw, LoopPolicy::CompRulesDraw),
        (TableLoops::Off, LoopPolicy::Off),
    ] {
        let asked = TableAsked::new(&draft, "", &clocks);
        let ask = asked.ask("Schleifen", Lang::De, &clocks, true);
        let plan = table(|plan| plan.loops = Some(mode));
        assert!(Answer::Table(plan.clone()).check(&ask).is_ok());
        let (marks, _) = asked.fill(&plan, &mut draft, "", &clocks);
        assert!(marks.has(Filled::Loops));
        assert_eq!(draft.setup().loop_policy, Some(expected));
    }
    let asked = TableAsked::new(&draft, "", &clocks);
    draft.loop_policy = LoopPolicy::CompRulesDraw;
    let plan = table(|plan| {
        plan.loops = Some(TableLoops::Break);
        plan.life = Some(42);
    });
    let (marks, _) = asked.fill(&plan, &mut draft, "", &clocks);
    assert_eq!(draft.loop_policy, LoopPolicy::CompRulesDraw);
    assert!(!marks.has(Filled::Loops));
    assert_eq!(draft.life, 42);
}

#[test]
fn the_tiers_and_buttons_fit_their_controls() {
    for lang in Lang::ALL {
        for tier in Tier::ALL {
            assert!(tier_phrase(tier).text(lang).chars().count() <= 12);
        }
        for phrase in [
            Phrase::AssistCreateFilter,
            Phrase::AssistCancel,
            Phrase::AssistUndo,
        ] {
            assert!(phrase.text(lang).chars().count() <= 18);
        }
    }
    assert_eq!(language(Lang::De), Language::De);
    assert_eq!(language(Lang::En), Language::En);
}

fn row(
    count: u16,
    name: &str,
    set: Option<&str>,
    number: Option<&str>,
    section: Section,
) -> DeckRow {
    DeckRow {
        count,
        name: name.into(),
        set: set.map(Into::into),
        number: number.map(Into::into),
        section,
    }
}

#[test]
fn a_deck_ask_carries_the_paste_trimmed_and_only_what_central_reads() {
    assert!(deck_ask("").is_none());
    assert!(deck_ask("  \n\t ").is_none(), "nothing but blanks");
    let Some(ask) = deck_ask("\n4 Forest\n1 Sol Ring  \n") else {
        panic!("a deck ask");
    };
    assert!(ask.check().is_ok());
    let Ask::Deck(DeckAsk {
        prompt,
        source: DeckSource::Text { text },
    }) = ask
    else {
        panic!("pasted text, never a link");
    };
    assert_eq!(prompt, "");
    assert_eq!(text, "4 Forest\n1 Sol Ring");
    // the bound is in characters, as Central counts them
    assert!(deck_ask(&"ä".repeat(MAX_TEXT_CHARS)).is_some());
    assert!(deck_ask(&"ä".repeat(MAX_TEXT_CHARS + 1)).is_none());
    // the sentence that says so names the same bound
    let shown = MAX_TEXT_CHARS / 1_000;
    assert!(
        Phrase::AssistDeckTooLong
            .text(Lang::En)
            .contains(&format!("{shown},000"))
    );
    assert!(
        Phrase::AssistDeckTooLong
            .text(Lang::De)
            .contains(&format!("{shown}.000"))
    );
}

#[test]
fn a_deck_answer_reads_as_a_document_in_its_lists() {
    use baylee_deckio::Zone;
    let plan = DeckPlan {
        name: Some("Elves".into()),
        rows: vec![
            row(1, "Ezuri, Renegade Leader", None, None, Section::Commander),
            row(
                4,
                " Llanowar Elves ",
                Some("dom"),
                Some("168"),
                Section::Main,
            ),
            // a number without its set is a number nothing can find
            row(2, "Forest", None, Some("277"), Section::Main),
            row(1, "Naturalize", None, None, Section::Side),
        ],
    };
    let read = deck_read(&plan);
    assert!(read.skipped.is_empty(), "{:?}", read.skipped);
    assert!(read.document.validate().is_ok());
    assert_eq!(read.document.name.as_deref(), Some("Elves"));
    let cards = &read.document.cards;
    let zones: Vec<_> = cards.iter().map(|card| card.zone).collect();
    assert_eq!(zones, [Zone::Commander, Zone::Main, Zone::Main, Zone::Side]);
    assert_eq!(cards[1].name, "Llanowar Elves");
    assert_eq!(cards[1].count, 4);
    let elves = cards[1].row();
    assert_eq!(elves.print.set.as_deref(), Some("DOM"));
    assert_eq!(elves.print.collector_number.as_deref(), Some("168"));
    let forest = cards[2].row();
    assert_eq!(forest.print.set, None);
    assert_eq!(forest.print.collector_number, None);
}

#[test]
fn a_row_the_store_cannot_hold_is_skipped_by_its_place_and_the_rest_taken() {
    let plan = DeckPlan {
        // a deck name with a control character is left for the builder
        name: Some("Bad\u{7}name".into()),
        rows: vec![
            row(4, "Forest", None, None, Section::Main),
            row(1, "Sol\u{1b}Ring", None, None, Section::Main),
            row(1, "Island", None, None, Section::Main),
            row(1, "  ", None, None, Section::Side),
        ],
    };
    let read = deck_read(&plan);
    assert!(read.document.validate().is_ok());
    assert_eq!(read.document.name, None);
    let names: Vec<_> = read
        .document
        .cards
        .iter()
        .map(|card| card.name.as_str())
        .collect();
    assert_eq!(names, ["Forest", "Island"]);
    let lines: Vec<_> = read.skipped.iter().map(|skipped| skipped.line).collect();
    assert_eq!(lines, [2, 4], "by the row's place in the answer, from one");
}

/// An answer names one template where the page asks three questions.
#[test]
fn an_answer_s_template_is_a_type_its_decks_and_its_modes() {
    let clocks = known_clocks();
    let filled = |word: TableTemplate, from: TableDraft| {
        let mut draft = from;
        let asked = TableAsked::new(&draft, "", &clocks);
        asked.fill(
            &table(|plan| plan.template = Some(word)),
            &mut draft,
            "",
            &clocks,
        );
        draft
    };
    let mut giant = TableDraft::with_decks("modern");
    giant.play(Kind::Giant);
    let commander = filled(TableTemplate::Commander, giant.clone());
    assert_eq!((commander.kind, commander.life), (Kind::FreeForAll, 40));
    assert_eq!(commander.rules.formats[0].format, "commander");
    let mixed = filled(TableTemplate::Mixed, giant.clone());
    assert_eq!((mixed.format(), mixed.life), (TableFormat::Mixed, 20));
    let lands = filled(TableTemplate::FiveLand, giant);
    assert!(lands.adds(TableMode::FiveLands));
    assert_eq!((lands.life, lands.players), (20, 4));
    let duel = filled(TableTemplate::Duel, lands);
    assert!(!duel.adds(TableMode::FiveLands));
    assert_eq!((duel.life, duel.players), (20, 2));
}
