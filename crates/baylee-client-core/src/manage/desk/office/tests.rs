use super::*;
use crate::manage::desk::{
    Detail, Rights, Section,
    orders::{Asked, Deed},
};
use crate::manage::made_up::stand::MadeUp;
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
    assert!(press(&mut d, Act::Go, "Winter league").is_empty());
    let Intent::AtCentral(Order::Form(review)) = &d.asked().unwrap().intent else {
        panic!()
    };
    assert!(
        review
            .words(Lang::En)
            .1
            .iter()
            .any(|line| line == Phrase::CentralGap.text(Lang::En))
    );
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
    for text in ["-", "Give Hearth a seat", ""] {
        assert!(press(&mut d, Act::Go, text).is_empty());
    }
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
    for text in [
        "2027-01-03 14:00",
        "2027-01-04 15:30",
        "en, de",
        "1",
        "The winter league is open.",
    ] {
        assert!(press(&mut d, Act::Go, text).is_empty());
    }
    assert!(
        matches!(press(&mut d,Act::Go,"").as_slice(),[Effect::Do(Deed::Central(Change::Announce{begins_at,ends_at,important:true,languages,..}))] if begins_at<ends_at && languages.len()==2)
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
    for (part, scope, prefix) in [
        (1, "read", "brt_"),
        (2, "019a0000-0000-7000-8000-000000000001", "bat_"),
    ] {
        let mut d = open(Section::Gateways, None);
        press(&mut d, Act::Part(part), "");
        MadeUp::default().stand(&mut d, Clock::default(), 0.);
        let i = form(&d, Phrase::CentralIssue);
        press(&mut d, Act::Ask(i), "");
        for field in ["club", scope, "7"] {
            assert!(press(&mut d, Act::Go, field).is_empty());
        }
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
fn bulk_trash_is_bound_to_the_marked_rows_and_requires_confirmation() {
    let mut d = open(Section::Reports, None);
    for k in [1, 2] {
        press(&mut d, Act::Mark([k; 16]), "");
    }
    let order = form(&d, Phrase::CentralTrashIt);
    press(&mut d, Act::Ask(order), "");
    assert!(press(&mut d, Act::Go, "").is_empty());
    let id = crate::manage::central::written([1; 16]);
    assert!(
        matches!(press(&mut d,Act::Go,&id).as_slice(),[Effect::Do(Deed::Central(Change::ReportsBulk{reports,..}))] if reports==&[[1;16],[2;16]])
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
        for wrong in ["", "Dov", "dov-cloud "] {
            assert!(press(&mut d, Act::Go, wrong).is_empty());
        }
        assert!(
            matches!(press(&mut d,Act::Go,"dov-cloud").as_slice(),[Effect::Do(Deed::Central(c))] if c.valid())
        );
        assert!(press(&mut d, Act::Go, "dov-cloud").is_empty());
    }
    let mut d = open(Section::Accounts, Some(Detail::Account([1; 16])));
    let i = form(&d, Phrase::CentralSuspend);
    press(&mut d, Act::Ask(i), "");
    for field in ["Repeated abuse", "2027-02-31", "2027-03-01"] {
        assert!(press(&mut d, Act::Go, field).is_empty());
    }
    assert!(
        matches!(press(&mut d,Act::Go,"").as_slice(),[Effect::Do(Deed::Central(Change::Suspend{until:Some(day),..}))] if day=="2027-03-01")
    );
}

#[test]
fn code_dies_with_page_role_and_session_and_late_receipts_are_ignored() {
    let mut d = open(Section::Accounts, Some(Detail::Account([1; 16])));
    let i = form(&d, Phrase::CentralReset);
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
    let i = form(&d, Phrase::CentralReset);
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
