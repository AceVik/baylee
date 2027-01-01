//! One AI player's setup: its decks, its rating, what it is told and what it
//! may change, and its place in an upper league.
use super::super::{Block, Cell, Cx, Fact, Phrase as P, Row, Tone, part, records as r, words as w};
use super::{ai, cards, edit, inquired, inspect, ready, settings};
use crate::manage::central::{AiPlayer, Id, written};
use crate::manage::desk::code::Language;
use crate::manage::desk::form::{Form, Kind, Offer};
use serde_json::{Value, json};

pub(in crate::manage::desk::pages) fn player(
    cx: &Cx<'_>,
    p: &AiPlayer,
    name: &str,
    page: &mut Vec<Block>,
) {
    let account = p.account;
    let off = || p.enabled.then(|| cx.text(P::DeskEloWhenOff));
    let now = json!({"kind":p.kind,"profile":p.profile,"label":p.label,"display_name":p.display_name,"daily_games":p.daily_games,"max_games":p.max_games});
    let change = Form::new(
        P::Edit,
        name,
        json!({"change":"set_ai_player","account":account,"settings":now}),
    );
    page.push(Block::Controls(vec![
        settings(change, "/settings").button(cx),
        edit(
            P::DeskSetElo,
            name,
            json!({"action":"set_rating","account":account,"format":"standard","elo":1_750}),
        )
        .note(P::DeskRatingNote)
        .one("/request/format", P::CheckFormat, w::formats(cx))
        .number("/request/elo", P::DeskNewElo, 500, 2_239)
        .button(cx)
        .unless(off()),
        Form::new(
            P::ManageRemove,
            name,
            json!({"change":"remove_ai_player","account":account}),
        )
        .require(name)
        .button(cx),
    ]));
    match ai(cx, json!({"action":"setups"})) {
        Ok(data) => {
            if let Some(setup) = r::items(&data["setups"])
                .iter()
                .find(|a| r::id(&a["account"]) == Some(account))
            {
                setup_of(cx, p, name, setup, page);
            }
        }
        Err(state) => page.push(Block::State(state)),
    }
}

fn setup_of(cx: &Cx<'_>, p: &AiPlayer, name: &str, a: &Value, page: &mut Vec<Block>) {
    let history = ai(cx, json!({"action":"history","account":p.account}));
    page.push(Block::Heading(cx.text(P::ManageAiSettingsPart)));
    page.push(Block::Facts(standing(cx, a)));
    decks(cx, p.account, name, a, page);
    if p.kind == "model" {
        prompt(cx, p.account, name, a, history.as_ref().ok().copied(), page);
        changes(cx, p.account, name, &a["changes"], page);
        seat(cx, p, name, a, page);
    }
    page.push(part(history.map(|h| ratings(cx, &h["ratings"]))));
}

/// How far its runner has come with what is set here.
fn standing(cx: &Cx<'_>, a: &Value) -> Vec<Fact> {
    let (runner, tone) = match a["runner"].as_str() {
        Some("current") => (P::DeskRunnerCurrent, Tone::Good),
        Some("behind") => (P::DeskRunnerBehind, Tone::Warn),
        _ => (P::DeskRunnerNever, Tone::Warn),
    };
    let decks = r::items(&a["decks"]);
    let count = |is: &dyn Fn(&Value) -> bool| decks.iter().filter(|d| is(d)).count() as u64;
    let refused = count(&|d| d["check"]["refused"].is_array());
    let waiting = count(&|d| d["check"] == "waiting");
    let drawn = count(&|d| d["in_draw"] == true);
    let mut facts = vec![
        Fact::new(cx.text(P::ManageRunner), cx.text(runner)).meant(tone),
        Fact::new(cx.text(P::DeskRunnerRead), r::moment(cx, &a["read_at"])),
        Fact::new(cx.text(P::DeskInDraw), cx.count(drawn)),
    ];
    if waiting > 0 {
        facts.push(Fact::new(cx.text(P::DeskCheckWaiting), cx.count(waiting)).meant(Tone::Warn));
    }
    if refused > 0 {
        facts.push(Fact::new(cx.text(P::DeskCheckRefused), cx.count(refused)).meant(Tone::Bad));
    }
    facts
}

/// A deck's check in a word; what it found is beside it.
fn check(cx: &Cx<'_>, check: &Value) -> Cell {
    if let Some(found) = check["refused"].as_array() {
        let found: Vec<&str> = found.iter().filter_map(Value::as_str).collect();
        return Cell {
            hint: Some(found.join("\n")).filter(|text| !text.is_empty()),
            ..Cell::text(cx.text(P::DeskCheckRefused)).meant(Tone::Bad)
        };
    }
    Cell::text(w::standing(cx, check)).meant(if check == "passed" {
        Tone::Good
    } else {
        Tone::Warn
    })
}

fn decks(cx: &Cx<'_>, account: Id, name: &str, a: &Value, page: &mut Vec<Block>) {
    let own = r::items(&a["decks"]);
    page.push(Block::Heading(cx.text(P::DeskDecks)));
    page.push(Block::Note(
        cx.text(if own.is_empty() {
            P::DeskDecksRunner
        } else {
            P::DeskDecksLead
        }),
        Tone::Quiet,
    ));
    let list = edit(
        P::DeskAddDeck,
        name,
        json!({"action":"add_deck","account":account,"deck":{"format":"standard","name":null,"source":{"from":"list","cards":[]}}}),
    )
    .note(P::DeskDeckAddEffect)
    .one("/request/deck/format", P::CheckFormat, w::formats(cx))
    .field("/request/deck/name", P::DeskDeckName, Kind::Text, 60)
    .hint(P::DeskDeckNameHint)
    .field("/request/deck/source/cards", P::DeskList, Kind::Cards, 20_000)
    .hint(P::DeskListHint);
    let mut buttons = vec![list.button(cx)];
    let choices = ai(cx, json!({"action":"choices"}));
    if let Ok(offers) = choices.map(|choices| ready(cx, choices, None))
        && !offers.is_empty()
    {
        buttons.push(
            edit(
                P::DeskReadyDecks,
                name,
                json!({"action":"add_deck","account":account,"deck":null}),
            )
            .note(P::DeskDeckAddEffect)
            .go(P::DeskAddDeck)
            .one("/request/deck", P::DeskReadyDecks, offers)
            .button(cx),
        );
    }
    page.push(Block::Controls(buttons));
    if !own.is_empty() {
        page.push(deck_table(cx, own));
    }
    if let Some((request, answer)) = inquired(cx)
        && request["action"] == "deck"
        && let Some(deck) = own.iter().find(|deck| deck["id"] == request["deck"])
    {
        match answer {
            Ok(answer) => opened(cx, deck, answer, page),
            Err(state) => page.push(Block::State(state)),
        }
    }
}

fn deck_table(cx: &Cx<'_>, decks: &[Value]) -> Block {
    let rows = decks
        .iter()
        .filter_map(|d| {
            let id = r::id(&d["id"])?;
            let name = r::value(cx, &d["name"]);
            let drawn = d["in_draw"] == true;
            let mut row = Row::new(
                written(id),
                vec![
                    Cell::text(&name),
                    Cell::text(w::format(cx, &d["format"])),
                    check(cx, &d["check"]),
                    Cell::text(cx.text(if drawn {
                        P::ActAnswerYes
                    } else {
                        P::ActAnswerNo
                    }))
                    .meant(if drawn { Tone::Good } else { Tone::Quiet }),
                    Cell::text(r::value(cx, &d["copies"])),
                    Cell::text(r::value(cx, &d["version"])),
                ],
            );
            row.presses.push(
                inspect(P::DeskDeckOpen, &name, json!({"action":"deck","deck":id}))
                    .at_once()
                    .button(cx),
            );
            row.leads = vec![
                edit(
                    if drawn { P::DeskDrawOut } else { P::DeskDrawIn },
                    &name,
                    json!({"action":"set_deck_in_draw","deck":id,"in_draw":!drawn}),
                )
                .at_once()
                .button(cx),
                edit(
                    P::ManageRemove,
                    &name,
                    json!({"action":"remove_deck","deck":id}),
                )
                .warn(P::DeskDeckGone)
                .button(cx),
            ];
            Some(row)
        })
        .collect();
    r::list(
        cx,
        "ai-decks",
        P::DeskDecks,
        &[
            P::SheetName,
            P::CheckFormat,
            P::ManageState,
            P::DeskInDraw,
            P::ManageCardsInDeck,
            P::ManageBuild,
        ],
        rows,
        false,
    )
}

/// A deck's cards, what its model may put in, and every version it had.
fn opened(cx: &Cx<'_>, deck: &Value, answer: &Value, page: &mut Vec<Block>) {
    let Some(id) = r::id(&deck["id"]) else {
        return;
    };
    let name = r::value(cx, &deck["name"]);
    let base = &deck["version"];
    let versions = r::items(&answer["versions"]);
    let now = versions
        .iter()
        .find(|v| v["version"] == *base)
        .or_else(|| versions.first());
    let list = now.map_or(Value::Null, |v| v["cards"].clone());
    page.push(Block::Heading(name.clone()));
    page.push(Block::Controls(vec![
        edit(
            P::Edit,
            &name,
            json!({"action":"change_deck","deck":id,"base":base,"name":deck["name"],"cards":list}),
        )
        .note(P::DeskDeckEffect)
        .field("/request/name", P::DeskDeckName, Kind::Text, 60)
        .hint(P::DeskDeckNameHint)
        .field("/request/cards", P::DeskList, Kind::Cards, 20_000)
        .hint(P::DeskListHint)
        .button(cx),
        edit(
            P::CentralReserve,
            &name,
            json!({"action":"set_reserve","deck":id,"cards":answer["reserve"]}),
        )
        .field("/request/cards", P::CentralReserve, Kind::Cards, 20_000)
        .hint(P::DeskReserveHint)
        .optional()
        .button(cx),
    ]));
    if let Some(found) = deck["check"]["refused"].as_array() {
        let found: Vec<&str> = found.iter().filter_map(Value::as_str).collect();
        page.push(Block::Words {
            label: cx.text(P::DeskProblems),
            text: found.join("\n"),
        });
    }
    page.push(Block::Code {
        lang: Language::Plain,
        title: cx.text(P::DeskList),
        text: cards(&list),
    });
    if !r::items(&answer["reserve"]).is_empty() {
        page.push(Block::Code {
            lang: Language::Plain,
            title: cx.text(P::CentralReserve),
            text: cards(&answer["reserve"]),
        });
    }
    page.push(history(cx, id, &name, base, versions));
}

/// Whoever made a version.
fn by(cx: &Cx<'_>, version: &Value) -> String {
    cx.text(if version["by_model"] == true {
        P::DeskByModel
    } else {
        P::DeskByAdmin
    })
}

fn history(cx: &Cx<'_>, id: Id, name: &str, base: &Value, versions: &[Value]) -> Block {
    let rows = versions
        .iter()
        .map(|v| {
            let number = r::value(cx, &v["version"]);
            let current = v["version"] == *base;
            let at = v["at"].as_i64().unwrap_or_default();
            let mut row = Row::new(
                &number,
                vec![
                    Cell::ordered(&number, v["version"].as_f64().unwrap_or_default()),
                    Cell::ordered(r::moment(cx, &v["at"]), at as f64),
                    Cell::text(by(cx, v)),
                    Cell::text(r::value(cx, &v["moved"])),
                    if current {
                        Cell::text(cx.text(P::DeskInForce)).meant(Tone::Good)
                    } else {
                        check(cx, &v["check"])
                    },
                ],
            );
            row.detail = vec![Block::Code {
                lang: Language::Plain,
                title: cx.text(P::DeskList),
                text: cards(&v["cards"]),
            }];
            if let Some(note) = v["note"].as_str() {
                row.detail.insert(
                    0,
                    Block::Words {
                        label: by(cx, v),
                        text: note.into(),
                    },
                );
            }
            if !current {
                row.presses.push(
                    edit(
                        P::DeskBringBack,
                        format!("{name} · {number}"),
                        json!({"action":"restore_deck","deck":id,"base":base,"version":v["version"]}),
                    )
                    .button(cx),
                );
            }
            row
        })
        .collect();
    r::list(
        cx,
        "deck-versions",
        P::DeskVersions,
        &[
            P::ManageBuild,
            P::ManageWhen,
            P::DeskWho,
            P::DeskMoved,
            P::ManageState,
        ],
        rows,
        false,
    )
}

fn prompt(
    cx: &Cx<'_>,
    account: Id,
    name: &str,
    a: &Value,
    history: Option<&Value>,
    page: &mut Vec<Block>,
) {
    let base = a["guidance"].as_u64().unwrap_or_default();
    let now = history
        .into_iter()
        .flat_map(|h| r::items(&h["guidance"]))
        .find(|v| v["version"] == base)
        .map_or(&Value::Null, |v| &v["text"]);
    page.push(Block::Heading(cx.text(P::DeskPrompt)));
    page.push(Block::Note(cx.text(P::DeskPromptLead), Tone::Quiet));
    if let Some(text) = now.as_str() {
        page.push(Block::Prose { text: text.into() });
    } else {
        page.push(Block::Note(cx.text(P::DeskPromptNone), Tone::Plain));
    }
    page.push(Block::Controls(vec![
        edit(
            P::DeskPrompt,
            name,
            json!({"action":"set_guidance","account":account,"base":base,"text":now}),
        )
        .named(cx.text(P::Edit))
        .field("/request/text", P::DeskPrompt, Kind::Prose, 4_000)
        .hint(P::DeskPromptHint)
        .optional()
        .button(cx),
    ]));
}

fn changes(cx: &Cx<'_>, account: Id, name: &str, rules: &Value, page: &mut Vec<Block>) {
    page.push(Block::Heading(cx.text(P::DeskOwnChanges)));
    page.push(Block::Note(cx.text(P::DeskChangesLead), Tone::Quiet));
    if rules.is_null() {
        page.push(Block::Note(cx.text(P::DeskChangesOff), Tone::Plain));
    } else {
        let colours: Vec<String> = w::COLOURS
            .iter()
            .filter(|(code, _)| {
                rules["colours"]
                    .as_str()
                    .is_none_or(|all| all.contains(code))
            })
            .map(|(_, name)| cx.text(*name))
            .collect();
        let sets: Vec<String> = r::items(&rules["sets"])
            .iter()
            .filter_map(Value::as_str)
            .map(str::to_uppercase)
            .collect();
        page.push(Block::Facts(vec![
            Fact::new(
                cx.text(P::DeskAfterLoss),
                r::value(cx, &rules["after_loss"]),
            ),
            Fact::new(
                cx.text(P::DeskAfterDrop),
                r::value(cx, &rules["after_drop"]),
            ),
            Fact::new(cx.text(P::DeskColours), colours.join(", ")),
            Fact::new(
                cx.text(P::DeskSets),
                if sets.is_empty() {
                    cx.text(P::BrowseAll)
                } else {
                    sets.join(", ")
                },
            ),
            Fact::new(cx.text(P::DeskForbidden), r::value(cx, &rules["forbidden"])),
        ]));
    }
    let now = if rules.is_null() {
        json!({"after_loss":0,"after_drop":0,"colours":null,"sets":[],"forbidden":[]})
    } else {
        rules.clone()
    };
    let steps = |to: u64| (0..=to).map(|n| Offer::new(n.to_string(), n)).collect();
    let colours = w::offers(cx, &w::COLOURS);
    page.push(Block::Controls(vec![
        edit(
            P::DeskOwnChanges,
            name,
            json!({"action":"set_deck_changes","account":account,"rules":now}),
        )
        .named(cx.text(P::Edit))
        .without_rules()
        .one("/request/rules/after_loss", P::DeskAfterLoss, steps(1))
        .one("/request/rules/after_drop", P::DeskAfterDrop, steps(3))
        .field(
            "/request/rules/colours",
            P::DeskColours,
            Kind::Letters(colours),
            0,
        )
        .hint(P::DeskColoursHint)
        .optional()
        .field("/request/rules/sets", P::DeskSets, Kind::Sets, 450)
        .hint(P::DeskSetsHint)
        .optional()
        .field(
            "/request/rules/forbidden",
            P::DeskForbidden,
            Kind::Lines,
            9_000,
        )
        .hint(P::DeskForbiddenHint)
        .optional()
        .button(cx),
    ]));
}

/// Its place in an upper league, and the names its model proposed.
fn seat(cx: &Cx<'_>, p: &AiPlayer, name: &str, a: &Value, page: &mut Vec<Block>) {
    let board = ai(cx, json!({"action":"league","ask":"board"}));
    let models = board
        .as_ref()
        .map_or(&[][..], |b| r::items(&b["board"]["models"]));
    let offers: Vec<Offer> = models
        .iter()
        .filter(|m| m["plays"] == true)
        .map(|m| Offer::new(r::value(cx, &m["label"]), m["key"].clone()))
        .collect();
    let plan = &a["seat"]["plan"];
    page.push(Block::Heading(cx.text(P::CentralSeat)));
    page.push(Block::Note(cx.text(P::DeskSeatNow), Tone::Quiet));
    if plan.is_null() {
        page.push(Block::Note(cx.text(P::DeskSeatNone), Tone::Plain));
    } else {
        let model = models
            .iter()
            .find(|m| m["key"] == plan["model"])
            .map_or_else(
                || r::value(cx, &plan["model"]),
                |m| r::value(cx, &m["label"]),
            );
        let mut facts = vec![
            Fact::new(cx.text(P::ManageLeague), w::league(cx, &plan["league"])),
            Fact::new(cx.text(P::DeskModel), model),
            Fact::new(cx.text(P::DeskSeatElo), r::value(cx, &plan["start_elo"])),
        ];
        facts.extend(
            r::items(&a["seat"]["paths"])
                .iter()
                .map(|path| super::league::path(cx, path)),
        );
        page.push(Block::Facts(facts));
    }
    let off = || p.enabled.then(|| cx.text(P::DeskSeatWhenOff));
    let now = if plan.is_null() {
        json!({"league":"platinum","model":null,"start_elo":2_000})
    } else {
        plan.clone()
    };
    let mut buttons = vec![];
    if !offers.is_empty() {
        buttons.push(
            edit(
                P::CentralSeat,
                name,
                json!({"action":"league","ask":"set_seat","account":p.account,"seat":now}),
            )
            .note(P::DeskSeatNote)
            .one("/request/seat/league", P::ManageLeague, w::leagues(cx))
            .one("/request/seat/model", P::DeskModel, offers)
            .number("/request/seat/start_elo", P::DeskSeatElo, 500, 2_700)
            .hint(P::DeskSeatEloHint)
            .button(cx)
            .unless(off()),
        );
    }
    if !plan.is_null() {
        buttons.push(
            edit(
                P::DeskSeatLeave,
                name,
                json!({"action":"league","ask":"set_seat","account":p.account,"seat":null}),
            )
            .go(P::ManageRemove)
            .warn(P::DeskSeatLeft)
            .button(cx)
            .unless(off()),
        );
        buttons.push(
            edit(
                P::DeskAskNames,
                name,
                json!({"action":"ask_names","account":p.account}),
            )
            .note(P::DeskNamesLead)
            .button(cx),
        );
    }
    page.push(Block::Controls(buttons));
    names(cx, p.account, name, a, page);
}

fn names(cx: &Cx<'_>, account: Id, name: &str, a: &Value, page: &mut Vec<Block>) {
    if a["name_wanted"] == true {
        page.push(Block::Note(cx.text(P::DeskNamesWaiting), Tone::Quiet));
    }
    let ideas = r::items(&a["names"]);
    if ideas.is_empty() {
        return;
    }
    let rows = ideas
        .iter()
        .map(|idea| {
            let proposed = r::value(cx, &idea["name"]);
            let fine = idea["verdict"] == "fine";
            let verdict = w::word(cx, &idea["verdict"], &VERDICTS);
            let mut row = Row::new(
                &proposed,
                vec![
                    Cell::text(&proposed),
                    Cell::text(verdict).meant(if fine { Tone::Good } else { Tone::Quiet }),
                ],
            );
            if fine {
                row.presses.push(
                    edit(
                        P::DeskNameTake,
                        format!("{name} → {proposed}"),
                        json!({"action":"set_name","account":account,"name":idea["name"]}),
                    )
                    .note(P::DeskNameEffect)
                    .button(cx),
                );
            }
            row
        })
        .collect();
    page.push(r::list(
        cx,
        "ai-names",
        P::DeskNamesIdeas,
        &[P::RowDisplayName, P::ManageState],
        rows,
        false,
    ));
}

const VERDICTS: [(&str, P); 8] = [
    ("fine", P::DeskNameFine),
    ("shape", P::DeskNameShape),
    ("office", P::DeskNameOffice),
    ("provider", P::DeskNameProvider),
    ("insult", P::DeskNameInsult),
    ("person", P::DeskNamePerson),
    ("taken", P::DeskNameTaken),
    ("other", P::DeskNameOther),
];

/// The Elo an administrator gave it.
fn ratings(cx: &Cx<'_>, all: &Value) -> Block {
    let rows = r::items(all)
        .iter()
        .enumerate()
        .map(|(at, change)| {
            let when = change["at"].as_i64().unwrap_or_default();
            Row::new(
                at.to_string(),
                vec![
                    Cell::ordered(r::moment(cx, &change["at"]), when as f64),
                    Cell::text(w::format(cx, &change["format"])),
                    Cell::text(r::value(cx, &change["before"])),
                    Cell::text(r::value(cx, &change["after"])),
                    Cell::text(r::value(cx, &change["games"])),
                ],
            )
        })
        .collect();
    r::list(
        cx,
        "ai-ratings",
        P::DeskEloHistory,
        &[
            P::ManageWhen,
            P::CheckFormat,
            P::DeskBefore,
            P::DeskNewElo,
            P::ManageGames,
        ],
        rows,
        false,
    )
}
