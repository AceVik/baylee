use super::*;
use baylee_cardtext::BanSource;

fn entry(name: &str, index: Option<u32>) -> BanEntry {
    BanEntry {
        name: name.into(),
        index,
        ..BanEntry::default()
    }
}

fn body() -> BansBody {
    BansBody {
        version: "a".into(),
        formats: vec![
            FormatBans {
                key: "highlander".into(),
                name: "European Highlander".into(),
                source: BanSource {
                    name: "The council".into(),
                    url: "https://example.com/rules".into(),
                },
                read: Some("2026-12-24".into()),
                history_from: Some("2026-11-15".into()),
                banned: vec![
                    entry("Sol Ring", Some(1)),
                    BanEntry {
                        group: Some("dexterity".into()),
                        seen: Some("2027-01-02".into()),
                        ..entry("Chaos Orb", None)
                    },
                ],
                trial: vec![BanEntry {
                    since: Some("2026-11-15".into()),
                    until: Some("2027-02-15".into()),
                    ..entry("Skullclamp", Some(2))
                }],
                ..FormatBans::default()
            },
            FormatBans {
                key: "modern".into(),
                name: "Modern".into(),
                source: BanSource {
                    name: "The feed".into(),
                    url: "https://example.com/feed".into(),
                },
                official: Some(BanSource {
                    name: "The keeper".into(),
                    url: "https://example.com/modern".into(),
                }),
                history_from: Some("2026-12-25".into()),
                ..FormatBans::default()
            },
        ],
        changes: vec![
            BanChange {
                format: "highlander".into(),
                name: "Chaos Orb".into(),
                was: "legal".into(),
                now: "banned".into(),
                seen: "2027-01-02".into(),
                read_by: Some("assistant".into()),
                ..BanChange::default()
            },
            BanChange {
                format: "highlander".into(),
                name: "Skullclamp".into(),
                index: Some(2),
                was: "banned".into(),
                now: "trial".into(),
                since: Some("2026-11-15".into()),
                until: Some("2027-02-15".into()),
                seen: "2026-11-15".into(),
                ..BanChange::default()
            },
        ],
    }
}

fn german(index: u32) -> Option<String> {
    (index == 1).then(|| "Sonnenring".to_owned())
}

fn texts(rows: &[Row]) -> Vec<String> {
    rows.iter()
        .map(|row| joined(&[row.text.clone(), row.note.clone()]))
        .collect()
}

#[test]
fn a_formats_page_says_its_cards_and_what_changed() {
    let page = page(&body(), "highlander", "", &|_| None, Lang::En).expect("the format");
    assert_eq!(page.source, "Source: The council · read on 24 Dec 2026");
    assert_eq!(page.url, "https://example.com/rules");
    assert_eq!(
        texts(&page.changes),
        [
            "Chaos Orb is banned · seen on 2 Jan 2027 · read by the assistant",
            "Skullclamp is allowed on trial until 15 Feb 2027 · since 15 Nov 2026",
        ]
    );
    let said: Vec<_> = page
        .sections
        .iter()
        .map(|section| (section.title.as_str(), texts(&section.cards)))
        .collect();
    assert_eq!(
        said,
        [
            (
                "On trial",
                vec!["Skullclamp · since 15 Nov 2026 · until 15 Feb 2027".to_owned()]
            ),
            (
                "Banned",
                vec![
                    "Chaos Orb · Dexterity and subgames · seen on 2 Jan 2027".to_owned(),
                    "Sol Ring".to_owned(),
                ]
            ),
        ]
    );
}

#[test]
fn a_search_finds_a_card_by_either_of_its_names() {
    for query in ["sonnen", " SOL r"] {
        let page = page(&body(), "highlander", query, &german, Lang::De).expect("the format");
        assert_eq!(page.sections.len(), 1);
        assert_eq!(texts(&page.sections[0].cards), ["Sonnenring"]);
        assert_eq!(page.changes.len(), 2, "a search cuts the list alone");
    }
    let none = page(&body(), "highlander", "Opt", &german, Lang::De).expect("the format");
    assert_eq!(none.sections, []);
}

/// A format without a change says since when anybody looked, and links to
/// its own page rather than the feed's.
#[test]
fn a_quiet_format_says_since_when_it_is_watched() {
    let page = page(&body(), "modern", "", &|_| None, Lang::En).expect("the format");
    assert_eq!(texts(&page.changes), ["No change since 25 Dec 2026"]);
    assert_eq!(page.url, "https://example.com/modern");
    assert_eq!(
        super::page(&body(), "pauper", "", &|_| None, Lang::En),
        None
    );
}

#[test]
fn a_mark_says_why_and_since_when() {
    let mark = |index| mark(&body(), "highlander", index, Lang::En);
    assert_eq!(
        mark(1).map(|mark| (mark.trial, mark.text)),
        Some((
            false,
            "European Highlander · Banned · Source: The council".to_owned()
        ))
    );
    assert_eq!(
        mark(2).map(|mark| (mark.trial, mark.text)),
        Some((
            true,
            "European Highlander · On trial · since 15 Nov 2026 · until 15 Feb 2027 \
             · Source: The council"
                .to_owned()
        ))
    );
    assert_eq!(mark(3), None);
}

/// Words and days a later gateway may send are shown as they came.
#[test]
fn what_this_build_does_not_know_is_shown_as_it_came() {
    let mut body = body();
    body.changes.truncate(1);
    body.changes[0].now = "watched".into();
    body.changes[0].seen = "soon".into();
    body.formats[0].key = "newformat".into();
    body.changes[0].format = "newformat".into();
    assert_eq!(
        formats(&body, Lang::De)[0],
        ("newformat", "European Highlander")
    );
    let page = page(&body, "newformat", "", &|_| None, Lang::En).expect("the format");
    assert_eq!(
        texts(&page.changes),
        ["Chaos Orb · watched · seen on soon · read by the assistant"]
    );
}
