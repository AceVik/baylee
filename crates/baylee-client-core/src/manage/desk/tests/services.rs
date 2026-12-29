//! The gateway's parts and versions: which buttons there are as things are, what
//! is said of an order that waits or was refused, and what a gateway shows that
//! nobody starts anew from here.

use super::super::Sheet;
use super::super::own::{Own, Restarts};
use super::*;
use crate::manage::server::{Hands, HandsRefused, Held, Server, UpdateMode, UpdateStage, Waiting};

const SERVER: Wanted = Wanted::Gateway(Question::Server { hours: 24 });

/// The page `section` once the gateway answered `change` made of the made-up
/// server.
fn page(section: Section, change: impl FnOnce(&mut Server)) -> Sheet {
    let mut desk = turned(section, MadeUp::default());
    let Ok(Answered::Server(mut server)) = MadeUp::default().answer(&SERVER) else {
        panic!("no server");
    };
    change(&mut server);
    desk.take(&SERVER, Ok(Answered::Server(server)), 0.0);
    desk.sheet(Lang::En, CLOCK, 0.0)
}

fn services(change: impl FnOnce(&mut Server)) -> Sheet {
    page(Section::Services, change)
}

/// The orders about the gateway that can be pressed, and why the others cannot.
fn orders(controls: &[Control]) -> Vec<(Own, Option<String>)> {
    let own = |control: &Control| match control {
        Control::Press {
            act: Act::Ask(Intent::Own(own)),
            off,
            ..
        } => Some((own.clone(), off.clone())),
        _ => None,
    };
    controls.iter().filter_map(own).collect()
}

fn restarts(sheet: &Sheet) -> Vec<(Own, Option<String>)> {
    let table = sheet.blocks.iter().find_map(|block| match block {
        Block::Table(table) if table.id == "parts" => Some(table),
        _ => None,
    });
    let rows = &table.expect("the parts").rows;
    rows.iter().flat_map(|row| orders(&row.presses)).collect()
}

fn notes(sheet: &Sheet) -> Vec<&str> {
    let said = sheet.blocks.iter().filter_map(|block| match block {
        Block::Note(text, _) => Some(text.as_str()),
        _ => None,
    });
    said.collect()
}

fn newer(server: &mut Server) -> &mut crate::manage::server::Updates {
    let updates = server.updates.as_mut().expect("made up");
    updates.mode = UpdateMode::Install;
    updates.installed = "0.5.5".into();
    updates.available = Some("0.5.6".into());
    updates.held = None;
    updates.back = None;
    updates.waiting = None;
    updates
}

fn held() -> Held {
    Held {
        version: "0.5.6".into(),
        since: Some("2026-12-24T09:12:00Z".into()),
    }
}

/// Only what is possible now has a button: what goes in by itself can be held
/// back, what does not can be installed.
#[test]
fn a_newer_version_is_held_back_or_installed_never_both() {
    let install = Own::Install {
        version: "0.5.6".into(),
        games: 3,
    };
    let hold = Own::Hold {
        version: "0.5.6".into(),
    };
    let of = |change: &dyn Fn(&mut crate::manage::server::Updates)| {
        let sheet = services(|server| {
            server.hands.as_mut().expect("made up").waited_for = 3;
            change(newer(server));
        });
        orders(&sheet.controls)
    };
    let on = |own: &Own| (own.clone(), None);
    assert_eq!(of(&|_| {}), [on(&hold), on(&Own::Look)]);
    assert_eq!(
        of(&|updates| updates.held = Some(held())),
        [on(&install), on(&Own::Look)]
    );
    assert_eq!(
        of(&|updates| updates.mode = UpdateMode::Tell),
        [on(&install), on(&Own::Look)]
    );
    // It waits for games already, whatever is set since.
    assert_eq!(
        of(&|updates| {
            updates.mode = UpdateMode::Tell;
            updates.stage = UpdateStage::Ready;
        }),
        [on(&hold), on(&Own::Look)]
    );
    assert_eq!(of(&|updates| updates.available = None), [on(&Own::Look)]);
    assert_eq!(of(&|updates| updates.package = false), [on(&Own::Look)]);
    let nobody = Phrase::ManageUpdatesAreOff.text(Lang::En).to_owned();
    assert_eq!(
        of(&|updates| updates.mode = UpdateMode::Off),
        [(Own::Look, Some(nobody))]
    );
    // The operator's own setting is said, and nothing but the look can be ordered.
    let locked = Phrase::ManageUpdatesLocked.text(Lang::En);
    let kept = of(&|updates| {
        updates.locked = true;
        updates.back = Some("0.5.4".into());
    });
    assert_eq!(kept.len(), 3);
    for (own, off) in &kept {
        let why = (*own != Own::Look).then_some(locked);
        assert_eq!(off.as_deref(), why, "{own:?}");
    }
}

/// While something waits for games nothing else is ordered, and a way back can
/// be called off.
#[test]
fn what_waits_is_said_and_can_be_called_off() {
    let waiting = |order: &str, what: &str, until: Option<&str>| {
        services(|server| {
            let updates = newer(server);
            updates.back = Some("0.5.4".into());
            updates.waiting = Some(Waiting {
                order: order.into(),
                what: what.into(),
                until: until.map(Into::into),
            });
        })
    };
    let sheet = waiting("go_back", "0.5.4", Some("2026-12-24T20:30:00Z"));
    let stay = Own::Stay {
        version: "0.5.5".into(),
        back: "0.5.4".into(),
    };
    assert_eq!(orders(&sheet.controls), [(stay, None), (Own::Look, None)]);
    let said = notes(&sheet).join("\n");
    assert!(
        said.contains("goes back to version 0.5.4") && said.contains(":30"),
        "{said}"
    );
    assert!(restarts(&sheet).iter().all(|(_, off)| off.is_some()));

    let sheet = waiting("restart_part", "agent", None);
    assert_eq!(orders(&sheet.controls), [(Own::Look, None)]);
    let said = notes(&sheet).join("\n");
    assert!(
        said.contains("“Games (agent and engines)” restarts"),
        "{said}"
    );
}

/// A restart says how many games it waits for. Where whoever does it cannot
/// wait, it cannot be ordered while there are any, and says so.
#[test]
fn a_part_is_restarted_only_where_somebody_would() {
    let with = |change: &dyn Fn(&mut Hands)| {
        restarts(&services(|server| {
            newer(server);
            let hands = server.hands.as_mut().expect("made up");
            hands.waited_for = 3;
            change(hands);
        }))
    };
    let of = |part| Own::Restart { part, games: 3 };
    let both = [(of(Restarts::Gateway), None), (of(Restarts::Agent), None)];
    assert_eq!(with(&|_| {}), both);
    let ends = with(&|hands| hands.waits = false);
    assert_eq!(ends.len(), 2);
    for (_, off) in ends {
        assert_eq!(
            off.as_deref(),
            Some("A restart now would end running games: 3.")
        );
    }
    let none = with(&|hands| {
        hands.waits = false;
        hands.waited_for = 0;
    });
    assert!(none.iter().all(|(_, off)| off.is_none()));
    assert_eq!(with(&|hands| hands.restarts.clear()), []);
    // One from before this says nothing of it, and nothing is missing.
    let older = services(|server| server.hands = None);
    assert_eq!(restarts(&older), []);
    assert_eq!(orders(&older.controls), []);
}

/// A gateway whose operator starts its programs shows what there is and says
/// why the rest is not.
#[test]
fn without_anybody_who_starts_programs_the_page_says_why() {
    let sheet = services(|server| {
        server.updates = None;
        let hands = server.hands.as_mut().expect("made up");
        *hands = Hands {
            running: 4,
            ..Hands::default()
        };
    });
    assert_eq!(orders(&sheet.controls), []);
    let said = notes(&sheet);
    for phrase in [Phrase::ManageNoUpdatesHere, Phrase::ManageNoRestartsHere] {
        assert!(said.contains(&phrase.text(Lang::En)), "{said:?}");
    }
    assert!(restarts(&sheet).is_empty());
}

/// Why the last order was not carried out is said on the page it was given on,
/// in the reader's words, for a day.
#[test]
fn a_refused_order_is_said_where_it_was_given() {
    let refused = |section, order: &str, at: i64| {
        let sheet = page(section, |server| {
            newer(server);
            server.hands.as_mut().expect("made up").refused = Some(HandsRefused {
                at: super::super::moments::written(at).expect("a moment"),
                order: order.into(),
                why: "often".into(),
            });
        });
        let why = Phrase::ManageRefusedOften.text(Lang::En);
        let said = notes(&sheet).into_iter().find(|note| note.contains(why));
        said.map(str::to_owned)
    };
    let said = refused(Section::Services, "go_back", NOW - 60).expect("it says so");
    assert!(said.contains("“Go back”"), "{said}");
    assert_eq!(refused(Section::Database, "go_back", NOW - 60), None);
    let said = refused(Section::Database, "start_backup", NOW - 60).expect("it says so");
    assert!(said.contains("“Start a backup”"), "{said}");
    assert_eq!(refused(Section::Services, "start_backup", NOW - 60), None);
    assert_eq!(refused(Section::Services, "go_back", NOW - 90_000), None);
}

#[test]
fn a_backup_that_runs_was_never_made_or_has_no_unit_is_said_so() {
    let of = |unit, since: Option<&str>| {
        page(Section::Database, |server| {
            let hands = server.hands.as_mut().expect("made up");
            hands.refused = None;
            hands.backup_unit = unit;
            hands.backup_since = since.map(Into::into);
            hands.backup = unit != Some(false);
        })
    };
    let runs = of(Some(true), Some("2026-12-24T18:29:10Z"));
    let [(Own::Backup { .. }, Some(why))] = &orders(&runs.controls)[..] else {
        panic!("one order that cannot be given: {:?}", runs.controls);
    };
    assert_eq!(why, "A backup is being made");
    let facts = |sheet: &Sheet| {
        let mut blocks: Vec<&Block> = Vec::new();
        for block in &sheet.blocks {
            match block {
                Block::Halves(left, right) => blocks.extend([&**left, &**right]),
                block => blocks.push(block),
            }
        }
        format!("{blocks:?}")
    };
    assert!(facts(&runs).contains("A backup is being made"));
    assert!(facts(&runs).contains("Last backup"), "and the one before");
    assert!(!facts(&of(Some(true), None)).contains("A backup is being made"));

    // Of no backup at all.
    let none = |unit| {
        let mut desk = turned(Section::Database, MadeUp::default());
        for (wanted, change) in [(Wanted::Gateway(Question::Database), true), (SERVER, false)] {
            let mut answered = MadeUp::default().answer(&wanted).expect("made up");
            match &mut answered {
                Answered::Database(database) if change => database.backup = None,
                Answered::Server(server) => {
                    server.hands.as_mut().expect("made up").backup_unit = unit;
                }
                _ => {}
            }
            desk.take(&wanted, Ok(answered), 0.0);
        }
        facts(&desk.sheet(Lang::En, CLOCK, 0.0))
    };
    assert!(none(Some(true)).contains("no run of it is known yet"));
    assert!(none(Some(false)).contains("Set one up as baylee-backup.service"));
    assert!(none(None).contains("Let pg_dump run every day"));
}

/// A backup is ordered where backups are read about, and only where somebody
/// makes one.
#[test]
fn a_backup_is_started_from_the_database_s_page() {
    let of = |backup| {
        let sheet = page(Section::Database, |server| {
            server.hands.as_mut().expect("made up").backup = backup;
        });
        orders(&sheet.controls)
    };
    let there = of(true);
    assert!(
        matches!(there[..], [(Own::Backup { .. }, None)]),
        "{there:?}"
    );
    let nobody = of(false);
    assert!(matches!(nobody[..], [(Own::Backup { .. }, Some(_))]));
}

/// A hold is on the page for as long as it lasts, with its day.
#[test]
fn a_version_that_is_held_back_is_said_with_since_when() {
    let sheet = services(|server| newer(server).held = Some(held()));
    let said = notes(&sheet).join("\n");
    assert!(
        said.contains("Version 0.5.6 is held back by an administrator · since"),
        "{said}"
    );
}
