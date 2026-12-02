use super::*;
use crate::lobby::play::known_clocks;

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
            assert!(phrase.text(lang).ends_with('.'), "{phrase:?}");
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
    assert_eq!(
        filter(&plan("-(t:creature or t:artifact) !\"Lightning Bolt\"")).is_some(),
        true
    );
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
    assert_eq!(draft.template, Template::Duel);
    // the template's life, and the chairs the answer said over its two
    assert_eq!((draft.life, draft.players), (20, 4));
    assert_eq!(draft.mulligans, 1);
    assert_eq!(clocks[draft.clock].name, "casual");
    assert!(!draft.spectators);
    assert!(draft.adjust, "Adjust unfolds to show the mulligans set");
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
    assert_eq!(draft.template, Template::Duel);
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
    assert_eq!(now[draft.clock].name, "blitz");
    assert!(filled.has(Filled::Clock));
    // a clock the gateway no longer offers changes nothing
    let gone: Vec<_> = clocks
        .iter()
        .filter(|c| c.name != "blitz")
        .cloned()
        .collect();
    let mut draft = TableDraft::default();
    let (filled, _) = asked.fill(&plan, &mut draft, "", &gone);
    assert_eq!(draft.clock, 0);
    assert!(filled.is_empty());
}

#[test]
fn a_table_ask_lists_the_clocks_as_the_player_reads_them_and_no_house_ai() {
    let clocks = known_clocks();
    let asked = TableAsked::new(&TableDraft::default(), "", &clocks);
    for lang in Lang::ALL {
        let ask = asked.ask("  Commander for four  ", lang, &clocks);
        assert!(ask.check().is_ok());
        let Ask::Table(table) = ask else {
            panic!("a table ask");
        };
        assert_eq!(table.prompt, "Commander for four");
        assert_eq!(table.clocks.len(), clocks.len());
        assert_eq!(table.clocks[0], clock_label(lang, &clocks[0]));
        assert!(table.levels.is_empty());
    }
    assert_eq!(choice(&"x".repeat(60)).chars().count(), MAX_CHOICE_CHARS);
    assert_eq!(choice("a\nb"), "a b");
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
