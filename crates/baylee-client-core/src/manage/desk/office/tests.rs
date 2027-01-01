use super::*;
use crate::manage::desk::{
    Detail, Rights, Section,
    orders::{self, Asked, Deed},
};
use crate::manage::made_up::stand::MadeUp;
use central_api::admin::client::Change;
use serde_json::json;

#[test]
fn central_opens_on_today_and_unread_leads_to_the_filtered_inbox() {
    let mut d = Desk::default();
    d.grant(Rights {
        central: Some(true),
        gateway: false,
    });
    assert_eq!(d.section(), Section::CentralToday);
    MadeUp::default().stand(&mut d, Clock::default(), 0.);
    let s = d.sheet(Lang::En, Clock::default(), 0.);
    let Block::Wants(lines) = &s.blocks[0] else {
        panic!()
    };
    assert!(lines.len() >= 5 && lines.iter().all(|l| l.press.is_some()));
    let Some(Control::Press { act, .. }) = &lines[0].press else {
        panic!()
    };
    press(&mut d, act.clone(), "");
    assert_eq!(d.section(), Section::Reports);
    assert_eq!(d.office.reports.0["unseen"], true);
}

#[test]
fn beginning_a_season_warns_before_confirmation() {
    let mut d = open(Section::Seasons, None);
    d.take(
        &super::super::Wanted::Central(AtCentral::Seasons),
        Ok(Answered::Central(Box::new(
            crate::manage::central::Answer::Seasons {
                calendar: crate::manage::central::calendar::Calendar::default(),
            },
        ))),
        0.,
    );
    let intent = form(&d, Phrase::CentralBegin);
    press(&mut d, Act::Ask(intent), "");
    assert!(
        d.asked()
            .unwrap()
            .said(Lang::En)
            .body
            .iter()
            .any(|line| line == Phrase::CentralGap.text(Lang::En))
    );
    assert!(press(&mut d, Act::Go, "").is_empty());
    write(&mut d, Phrase::ManageSortName, "Winter league");
    assert!(
        matches!(press(&mut d,Act::Go,"").as_slice(),[Effect::Do(Deed::Central(Change::BeginSeason{name}))] if name=="Winter league")
    );
}

fn panel(section: Section, n: u8) -> Desk {
    let mut d = open(section, None);
    press(&mut d, Act::Part(n), "");
    MadeUp::default().stand(&mut d, Clock::default(), 0.);
    d
}

#[test]
fn service_and_player_tabs_are_independent_and_answered() {
    for (section, max) in [
        (Section::Service, 2),
        (Section::AiPlayers, 4),
        (Section::Transfers, 0),
        (Section::Broadcasts, 0),
    ] {
        for n in 0..=max {
            let d = panel(section, n);
            let s = d.sheet(Lang::En, Clock::default(), 0.);
            assert!(
                !s.blocks
                    .iter()
                    .any(|b| matches!(b, Block::State(State::Loading | State::Refused(..)))),
                "{section:?} {n}"
            );
        }
    }
}

#[test]
fn a_proposal_is_requested_once_and_a_separate_confirmation_applies_it() {
    let mut d = panel(Section::AiPlayers, 3);
    let i = form(&d, Phrase::CrashAsk);
    press(&mut d, Act::Ask(i), "");
    assert!(press(&mut d, Act::Go, "").is_empty());
    write(&mut d, Phrase::DeskWish, "Give Hearth a seat");
    press(&mut d, Act::Go, "");
    MadeUp::default().stand(&mut d, Clock::default(), 0.);
    let s = d.sheet(Lang::En, Clock::default(), 60.);
    assert!(
        !s.wants
            .iter()
            .any(|w| matches!(w,super::super::Wanted::Central(AtCentral::Read(r)) if r.draft()))
    );
    let i = form(&d, Phrase::SheetApply);
    press(&mut d, Act::Ask(i), "");
    assert!(matches!(
        press(&mut d, Act::Go, "").as_slice(),
        [Effect::Do(Deed::Central(Change::SetAiEnabled {
            enabled: true,
            ..
        }))]
    ));
}

#[test]
fn announcements_need_an_ordered_interval_and_named_languages() {
    let mut d = open(Section::Broadcasts, None);
    let i = form(&d, Phrase::ManageAnnounceNew);
    press(&mut d, Act::Ask(i), "");
    write(
        &mut d,
        Phrase::ManageAnnounceText,
        "The winter league is open.",
    );
    write(&mut d, Phrase::ManageBegins, "2027-01-04 14:00");
    write(&mut d, Phrase::ManageEndsAt, "2027-01-03 15:30");
    choose(&mut d, Phrase::CentralImportant, "Yes");
    // Every language is chosen at first. A press takes one out again.
    choose(&mut d, Phrase::Language, Lang::En.name());
    assert!(
        press(&mut d, Act::Go, "").is_empty(),
        "it ends before it begins"
    );
    write(&mut d, Phrase::ManageEndsAt, "2027-01-05 15:30");
    assert!(
        matches!(press(&mut d,Act::Go,"").as_slice(),[Effect::Do(Deed::Central(Change::Announce{begins_at,ends_at,important:true,languages,..}))] if begins_at<ends_at && languages.len()==Lang::ALL.len()-1)
    );
}

#[test]
fn gateway_beats_keep_the_original_cursor_and_tokens_need_the_name() {
    let d = open(Section::Gateways, Some(Detail::Gateway([1; 16])));
    let page = d.sheet(Lang::En, Clock::default(), 0.);
    assert!(page.blocks.iter().any(
        |b| matches!(b,Block::Table(t) if t.id=="beats" && t.rows[0].key=="1798122840000000")
    ));
    assert!(
        page.blocks.iter().any(
            |b| matches!(b,Block::Table(t) if t.id=="tokens" && !t.rows[0].presses.is_empty())
        )
    );
}

#[test]
fn both_credential_kinds_use_their_own_format_and_close_with_the_page() {
    for (part, label, choice, prefix) in [
        (
            1,
            Phrase::CentralScopes,
            Phrase::DeskMayFile.text(Lang::En),
            "brt_",
        ),
        (2, Phrase::ManageSectionAiPlayers, "Hearth#1051", "bat_"),
    ] {
        let mut d = open(Section::Gateways, None);
        press(&mut d, Act::Part(part), "");
        MadeUp::default().stand(&mut d, Clock::default(), 0.);
        let i = form(&d, Phrase::CentralIssue);
        press(&mut d, Act::Ask(i), "");
        assert!(press(&mut d, Act::Go, "").is_empty());
        write(&mut d, Phrase::ManageSortName, "club");
        choose(&mut d, label, choice);
        write(&mut d, Phrase::CentralDays, "7");
        assert_eq!(press(&mut d, Act::Go, "").len(), 1);
        d.received(
            json!({"answer":"token_created","token":vec![0;32],"expires_at":1_798_122_840}),
            Lang::En,
            Clock::default(),
            1.,
        );
        assert!(matches!(d.office.copy().as_slice(),[Effect::Copy(s)] if s.starts_with(prefix)));
        press(&mut d, Act::Part(0), "");
        assert!(d.office.copy().is_empty());
    }
}

#[test]
fn bulk_trash_is_bound_to_the_marked_rows_and_is_confirmed_once() {
    let mut d = open(Section::Reports, None);
    for k in [1, 2] {
        press(&mut d, Act::Mark([k; 16]), "");
    }
    let order = form(&d, Phrase::CentralTrashIt);
    press(&mut d, Act::Ask(order), "");
    assert!(
        matches!(press(&mut d,Act::Go,"").as_slice(),[Effect::Do(Deed::Central(Change::ReportsBulk{reports,..}))] if reports==&[[1;16],[2;16]])
    );
}

#[test]
fn every_report_panel_and_attachment_can_be_opened_without_a_gateway() {
    let mut d = open(Section::Reports, None);
    for act in [
        Act::Part(1),
        Act::Part(2),
        Act::Part(3),
        Act::Open(Detail::Report([1; 16])),
        Act::Open(Detail::Attachment([1; 16], false)),
    ] {
        press(&mut d, act, "");
        MadeUp::default().stand(&mut d, Clock::default(), 0.);
        let s = d.sheet(Lang::En, Clock::default(), 0.);
        assert!(
            s.blocks
                .iter()
                .any(|b| matches!(b, Block::Table(_) | Block::Code { .. }))
        );
        assert!(
            s.wants
                .iter()
                .all(|w| matches!(w, super::super::Wanted::Central(_)))
        );
    }
}

#[test]
fn groups_below_five_show_neither_a_number_nor_a_share() {
    let d = open(Section::Registrations, None);
    let s = d.sheet(Lang::En, Clock::default(), 0.);
    assert!(
        s.blocks
            .iter()
            .any(|b| matches!(b,Block::Plot(p) if p.series.len()==4))
    );
    let row = s
        .blocks
        .iter()
        .find_map(|b| match b {
            Block::Table(t) if t.id == "country" => t.rows.iter().find(|r| r.key == "CA"),
            _ => None,
        })
        .unwrap();
    assert_eq!(
        row.cells[1].text,
        Phrase::ManageFewerThanFive.text(Lang::En)
    );
    assert!(!row.cells[2].text.contains('%'));
}

fn open(section: Section, detail: Option<Detail>) -> Desk {
    let mut desk = Desk::default();
    desk.grant(Rights {
        central: Some(true),
        gateway: false,
    });
    press(&mut desk, Act::Section(section), "");
    if let Some(detail) = detail {
        press(&mut desk, Act::Open(detail), "");
    }
    MadeUp::default().stand(&mut desk, Clock::default(), 0.);
    desk
}

/// Where the line called `label` stands in the form that is open.
fn line(d: &Desk, label: Phrase) -> usize {
    let lines = d.asked().expect("a form").said(Lang::En).lines;
    lines
        .iter()
        .position(|line| line.label == label.text(Lang::En))
        .unwrap_or_else(|| panic!("no {label:?} among {lines:?}"))
}

fn write(d: &mut Desk, label: Phrase, text: &str) {
    d.write(line(d, label), text);
}

fn choose(d: &mut Desk, label: Phrase, option: &str) {
    let at = line(d, label);
    let said = d.asked().unwrap().said(Lang::En);
    let orders::Asks::Chosen { options, .. } = &said.lines[at].asks else {
        panic!("{label:?} is typed")
    };
    let option = options
        .iter()
        .position(|(name, _)| name == option)
        .unwrap_or_else(|| panic!("no {option} among {options:?}"));
    press(d, Act::Choose { pick: at, option }, "");
}

fn press(d: &mut Desk, act: Act, text: &str) -> Vec<Effect> {
    d.press(act, text, Lang::En, Clock::default(), 0.)
}

fn form(desk: &Desk, title: Phrase) -> Intent {
    let sheet = desk.sheet(Lang::En, Clock::default(), 0.);
    sheet
        .blocks
        .iter()
        .flat_map(|b| match b {
            Block::Controls(v) => v.as_slice(),
            _ => &[],
        })
        .find_map(|c| match c {
            Control::Press {
                act: Act::Ask(i @ Intent::AtCentral(Order::Form(f))),
                ..
            } if f.title == title => Some(i.clone()),
            _ => None,
        })
        .expect("form on the page")
}

#[test]
fn people_only_ask_central_and_private_words_are_literal() {
    let d = open(Section::Accounts, Some(Detail::Account([1; 16])));
    let page = d.sheet(Lang::En, Clock::default(), 0.);
    assert!(
        page.wants
            .iter()
            .all(|w| matches!(w, super::super::Wanted::Central(_)))
    );
    assert!(
        page.blocks
            .iter()
            .any(|b| matches!(b,Block::Words{text,..} if text.contains("Friday")))
    );
    assert!(!format!("{:?}", d.answers()).contains("Friday"));
    assert!(d.put_away().answers().of(&page.wants[0]).is_none());
}

#[test]
fn destructive_changes_need_the_exact_login_and_suspension_has_a_review() {
    for title in [Phrase::DeleteAccount, Phrase::CentralGive] {
        let mut d = open(Section::Accounts, Some(Detail::Account([1; 16])));
        let i = form(&d, title);
        press(&mut d, Act::Ask(i), "");
        for wrong in ["", "Dov", "dov-clou"] {
            d.write(0, wrong);
            assert!(press(&mut d, Act::Go, "").is_empty());
        }
        d.write(0, "dov-cloud");
        assert!(
            matches!(press(&mut d,Act::Go,"").as_slice(),[Effect::Do(Deed::Central(c))] if c.valid())
        );
        assert!(press(&mut d, Act::Go, "").is_empty(), "it is on its way");
    }
    let mut d = open(Section::Accounts, Some(Detail::Account([1; 16])));
    let i = form(&d, Phrase::CentralSuspend);
    press(&mut d, Act::Ask(i), "");
    write(&mut d, Phrase::DeskLockedUntil, "2027-02-31");
    write(&mut d, Phrase::ManageBanReason, "Repeated abuse");
    assert!(
        press(&mut d, Act::Go, "").is_empty(),
        "there is no such day"
    );
    write(&mut d, Phrase::DeskLockedUntil, "2027-03-01");
    assert!(
        matches!(press(&mut d,Act::Go,"").as_slice(),[Effect::Do(Deed::Central(Change::Suspend{until:Some(day),..}))] if day=="2027-03-01")
    );
}

#[test]
fn code_dies_with_page_role_and_session_and_late_receipts_are_ignored() {
    let mut d = open(Section::Accounts, Some(Detail::Account([1; 16])));
    let i = form(&d, Phrase::DeskResetCode);
    d.asked = Some(Asked::new(i));
    assert_eq!(press(&mut d, Act::Go, "").len(), 1);
    let result = || json!({"answer":"reset_code","code":"example only","expires_at":1_798_122_840});
    let mut closed = d.put_away();
    closed.received(result(), Lang::En, Clock::default(), 1.);
    assert!(closed.office.copy().is_empty());
    d.received(result(), Lang::En, Clock::default(), 1.);
    assert_eq!(d.office.copy().len(), 1);
    assert!(!format!("{d:?}").contains("example only"));
    assert!(d.put_away().office.copy().is_empty());
    d.grant(Rights::default());
    assert!(d.office.copy().is_empty());
}

#[test]
fn losing_the_answer_refreshes_reads_without_another_change() {
    let mut d = open(Section::Accounts, Some(Detail::Account([1; 16])));
    let i = form(&d, Phrase::DeskResetCode);
    press(&mut d, Act::Ask(i), "");
    assert_eq!(press(&mut d, Act::Go, "").len(), 1);
    d.carried(Err(Trouble::Unreachable), Lang::En, 1.);
    assert!(d.asked().is_none());
    assert!(press(&mut d, Act::Go, "").is_empty());
    let wants = d.sheet(Lang::En, Clock::default(), 2.).wants;
    assert!(!d.due(&wants, 2.).is_empty());
}

#[test]
fn an_older_central_loses_only_the_unsupported_part() {
    let mut d = open(Section::Accounts, Some(Detail::Account([1; 16])));
    let sheet = d.sheet(Lang::En, Clock::default(), 0.);
    let about=sheet.wants.iter().find(|q|matches!(q,super::super::Wanted::Central(AtCentral::Read(r)) if r.expected=="about")).unwrap();
    d.take(about, Err(Trouble::Missing), 1.);
    let next = d.sheet(Lang::En, Clock::default(), 1.);
    assert!(next.blocks.iter().any(
        |b| matches!(b,Block::Note(line,_) if line==Phrase::CentralUnavailable.text(Lang::En))
    ));
    assert!(
        next.blocks
            .iter()
            .any(|b| matches!(b,Block::Table(t) if t.id=="sessions"))
    );
    d.grant(Rights::default());
    d.take(about, MadeUp::default().answer(about), 2.);
    assert!(d.answers().of(about).is_none());
}

#[test]
fn today_keeps_the_other_links_when_mail_counts_are_missing() {
    let mut d = open(Section::CentralToday, None);
    let s = d.sheet(Lang::En, Clock::default(), 0.);
    let wanted = s
        .wants
        .iter()
        .find(|q| {
            matches!(q,
                super::super::Wanted::Central(AtCentral::Read(r)) if r.expected == "service"
            )
        })
        .unwrap();
    let Block::Wants(before) = &s.blocks[0] else {
        panic!()
    };
    assert_eq!(before.len(), 6);
    assert_eq!(before[5].tone, Tone::Warn);
    d.take(
        wanted,
        Ok(Answered::Read(Private(
            json!({"answer":"service","status":{}}),
        ))),
        1.,
    );
    let s = d.sheet(Lang::En, Clock::default(), 1.);
    let Block::Wants(after) = &s.blocks[0] else {
        panic!()
    };
    assert_eq!(before[..5], after[..5]);
    assert_eq!(after[5].tone, Tone::Quiet);
    assert!(
        after[5]
            .text
            .contains(Phrase::ManageNotThereYet.text(Lang::En))
    );
    for (index, section) in [
        (1, Section::Gateways),
        (2, Section::Gateways),
        (5, Section::Service),
    ] {
        press(&mut d, Act::Section(section), "");
        press(&mut d, Act::Part(2), "");
        press(&mut d, Act::Section(Section::CentralToday), "");
        let Some(Control::Press { act, .. }) = &after[index].press else {
            panic!()
        };
        press(&mut d, act.clone(), "");
        assert_eq!(d.section(), section);
        assert_eq!(Cx::new(&d, Lang::En, Clock::default()).part(), 0);
    }
}

/// The example answers are ones Central could give: its own types read them.
#[test]
fn the_examples_are_answers_central_could_give() {
    let account = Value::from(vec![1; 16]);
    let questions = [
        json!({"ask":"service"}),
        json!({"ask":"registration"}),
        json!({"ask":"assistant_settings"}),
        json!({"ask":"telegram"}),
        json!({"ask":"legacy_accounts"}),
        json!({"ask":"announcements"}),
        json!({"ask":"ai_drafts","request":{"step":"offer"}}),
        json!({"ask":"ai_drafts","request":{"step":"poll","job":account}}),
        json!({"ask":"ai","request":{"action":"setups"}}),
        json!({"ask":"ai","request":{"action":"history","account":account}}),
        json!({"ask":"ai","request":{"action":"choices"}}),
        json!({"ask":"ai","request":{"action":"deck","deck":account}}),
        json!({"ask":"ai","request":{"action":"standing","format":"standard","elo":1750}}),
        json!({"ask":"ai","request":{"action":"template","format":"standard","source":"house","key":"a"}}),
        json!({"ask":"ai","request":{"action":"league","ask":"board"}}),
        json!({"ask":"gateway","gateway":account}),
        json!({"ask":"heartbeats","gateway":account,"before":null}),
        json!({"ask":"ai_runner_tokens"}),
        json!({"ask":"report_tokens"}),
        json!({"ask":"report_details","report":account}),
        json!({"ask":"report_views"}),
        json!({"ask":"report_admins"}),
        json!({"ask":"report_stats"}),
        json!({"ask":"registrations","days":30}),
        json!({"ask":"report_list","filter":{},"sort":"received","descending":true,"offset":0,"limit":50}),
        json!({"ask":"report_facets","filter":{}}),
        json!({"ask":"crash_groups","filter":{}}),
        json!({"ask":"report_neighbours","report":account,"filter":{},"sort":"received","descending":true}),
        json!({"ask":"account_access","account":account}),
        json!({"ask":"about","account":account}),
        json!({"ask":"picture","request":{"action":"case","account":account}}),
    ];
    let mut wrong = vec![];
    for question in questions {
        let ask = match serde_json::from_value(question.clone()) {
            Ok(ask) => ask,
            Err(why) => {
                wrong.push(format!("{question}: {why}"));
                continue;
            }
        };
        let answer = samples::reply(ask).unwrap();
        if let Err(why) = fits(&answer) {
            wrong.push(format!("{question}: {why}"));
        }
    }
    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
}

/// Whether Central's own types read what `answer` carries.
fn fits(answer: &Value) -> Result<(), String> {
    use central_api::{about, admin, ai_runner, legacy, picture, report_tokens, reports};
    fn of<T: serde::de::DeserializeOwned>(value: &Value) -> Result<(), String> {
        serde_json::from_value::<T>(value.clone())
            .map(drop)
            .map_err(|why| why.to_string())
    }
    match answer["answer"].as_str().unwrap_or_default() {
        "service" => of::<admin::client::Status>(&answer["status"]),
        "registration" => of::<bool>(&answer["open"]),
        "assistant_settings" => {
            use central_api::assistant::settings::{Settings, Usage};
            of::<Settings>(&answer["settings"])?;
            of::<Usage>(&answer["usage"])
        }
        "telegram" => of::<admin::telegram::State>(&answer["state"]),
        "legacy_accounts" => of::<Vec<legacy::LegacyAccount>>(&answer["accounts"]),
        "announcements" => of::<Vec<admin::client::Notice>>(&answer["items"]),
        "ai_drafts" => of::<admin::ai::draft::Reply>(&answer["reply"]),
        "ai" => of::<admin::ai::AiAdminAnswer>(&answer["reply"]),
        "gateway" => of::<Vec<central_api::owner::TokenInfo>>(&answer["tokens"]),
        "heartbeats" => of::<Vec<admin::client::Beat>>(&answer["samples"]),
        "ai_runner_tokens" => of::<Vec<ai_runner::AiRunnerTokenInfo>>(&answer["tokens"]),
        "report_tokens" => of::<Vec<report_tokens::ReportTokenInfo>>(&answer["tokens"]),
        "report_list" => of::<Vec<reports::ReportSummary>>(&answer["reports"]),
        "report_details" => of::<reports::ReportDetail>(&answer["report"]),
        "report_facets" => of::<reports::ReportFacets>(&answer["facets"]),
        "report_views" => of::<Vec<reports::SavedView>>(&answer["views"]),
        "report_admins" => of::<Vec<reports::ReportAdmin>>(&answer["admins"]),
        "report_stats" => of::<Vec<reports::DayCount>>(&answer["days"]),
        "crash_groups" => of::<Vec<reports::CrashGroup>>(&answer["groups"]),
        "neighbours" => of::<reports::Neighbours>(&answer["neighbours"]),
        "registrations" => of::<Vec<about::Group>>(&answer["groups"]),
        "account_access" => of::<admin::client::Access>(&answer["access"]),
        "about" => of::<about::Details>(&answer["details"]),
        "picture_case" => of::<Vec<picture::AdminPictureReport>>(&answer["reports"]),
        other => Err(format!("nothing reads {other}")),
    }
}

/// Every form of the administration speaks in words: no id, no wire name and
/// no JSON, neither in what it asks nor in what it offers.
#[test]
fn no_form_shows_an_id_or_a_wire_name() {
    let pages = [
        (Section::Service, 0..3),
        (Section::AiPlayers, 0..5),
        (Section::Gateways, 0..3),
        (Section::Reports, 0..4),
        (Section::Accounts, 0..3),
        (Section::Broadcasts, 0..1),
        (Section::Transfers, 0..1),
        (Section::Seasons, 0..1),
    ];
    let details = [
        Detail::Account([1; 16]),
        Detail::Gateway([1; 16]),
        Detail::Report([1; 16]),
        Detail::Ai(players()[0]),
        Detail::Ai(players()[1]),
    ];
    let mut desks = vec![];
    for (section, parts) in pages {
        desks.extend(parts.map(|part| panel(section, part)));
    }
    desks.extend(
        details
            .into_iter()
            .map(|detail| open(Section::Accounts, Some(detail))),
    );
    let mut forms = 0;
    let mut wrong = std::collections::BTreeSet::new();
    let mut bare = std::collections::BTreeSet::new();
    for desk in &desks {
        for intent in orders_on(&desk.sheet(Lang::En, Clock::default(), 0.)) {
            forms += 1;
            let asked = Asked::new(intent);
            let at_once = asked.at_once();
            let said = asked.said(Lang::En);
            if !at_once && said.body.is_empty() && said.lines.is_empty() {
                bare.insert(said.title.clone());
            }
            let mut words = vec![said.title, said.go];
            words.extend(said.about);
            words.extend(said.body);
            for line in said.lines {
                words.push(line.label);
                words.extend(line.hint);
                match line.asks {
                    orders::Asks::Chosen { options, .. } => {
                        words.extend(options.into_iter().map(|(name, _)| name));
                    }
                    orders::Asks::Written { offers, .. } => words.extend(offers),
                }
            }
            wrong.extend(words.into_iter().filter(|word| raw(word)));
        }
    }
    assert!(forms > 60, "only {forms} forms were found");
    assert!(wrong.is_empty(), "{wrong:#?}");
    assert!(bare.is_empty(), "nothing says what these do: {bare:#?}");
}

/// An id, a wire name or JSON.
fn raw(word: &str) -> bool {
    let wire = |three: &[u8]| {
        three[0].is_ascii_lowercase() && three[1] == b'_' && three[2].is_ascii_lowercase()
    };
    word.contains('{')
        || word.as_bytes().windows(3).any(wire)
        || word
            .split_whitespace()
            .any(|part| part.len() == 36 && part.bytes().filter(|byte| *byte == b'-').count() == 4)
}

/// The accounts of the made-up AI players.
fn players() -> Vec<crate::manage::central::Id> {
    let all: Value = serde_json::from_str(crate::manage::made_up::central::AI_PLAYERS).unwrap();
    all["players"]
        .as_array()
        .unwrap()
        .iter()
        .map(|player| serde_json::from_value(player["account"].clone()).unwrap())
        .collect()
}

/// Every order of Central that `sheet` offers, in its rows too.
fn orders_on(sheet: &crate::manage::desk::Sheet) -> Vec<Intent> {
    fn take(controls: &[Control], found: &mut Vec<Intent>) {
        for control in controls {
            if let Control::Press {
                act: Act::Ask(intent @ Intent::AtCentral(Order::Form(_))),
                ..
            } = control
            {
                found.push(intent.clone());
            }
        }
    }
    let mut found = vec![];
    for block in &sheet.blocks {
        match block {
            Block::Controls(controls) => take(controls, &mut found),
            Block::Table(table) => {
                for row in &table.rows {
                    take(&row.presses, &mut found);
                    take(&row.leads, &mut found);
                }
            }
            _ => {}
        }
    }
    found
}
