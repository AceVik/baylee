//! AI accounts, versioned decks, league plans and proposed changes.
use super::{
    Block, Cell, Control, Cx, Page, Phrase as P, Row, State, Tone, operations::fields, part,
    records as r,
};
use crate::manage::central::{AiPlayer, Id, written};
use crate::manage::desk::office::{Form, Kind};
use central_api::admin::{AdminRequest, ai::draft::Draft, client::Ask};
use serde_json::{Value, json};

fn unsupported(cx: &Cx<'_>) -> State {
    State::Refused(cx.text(P::ManageNotThereYet), false)
}

fn ai<'a>(cx: &Cx<'a>, request: Value) -> Result<&'a Value, State> {
    let request = serde_json::from_value(request).map_err(|_| unsupported(cx))?;
    let a = cx.read(Ask::Ai { request }, "ai")?;
    Ok(&a["reply"])
}

fn edit(title: P, target: &str, request: Value) -> Form {
    let mut body = json!({"change":"ai"});
    body["request"] = request;
    Form::new(title, target, body)
}

fn inspect(title: P, target: &str, request: Value) -> Form {
    let mut body = json!({"ask":"ai"});
    body["request"] = request;
    Form::new(title, target, body).filter("ai")
}

fn inquiry(cx: &Cx<'_>, page: &mut Vec<Block>) {
    let request = &cx.desk.office.inquiry.0["request"];
    if request.is_null() {
        return;
    }
    page.push(part(
        ai(cx, request.clone()).map(|a| fields(cx, "ai-preview", P::HousePreview, a)),
    ));
}

pub(super) fn page(cx: &Cx<'_>) -> Page {
    match cx.part() {
        3 => drafts(cx),
        4 => league(cx),
        _ => create(cx),
    }
}

fn settings(form: Form) -> Form {
    form.field("/settings/display_name", P::RowDisplayName, Kind::Text, 24)
        .field("/settings/label", P::ManageAiLabel, Kind::Text, 80)
        .field(
            "/settings/max_games",
            P::ManageRunningGames,
            Kind::Number,
            3,
        )
        .field("/settings/daily_games", P::ManageAiGames, Kind::Issue, 8)
}

fn create(cx: &Cx<'_>) -> Page {
    let choices = ai(cx, json!({"action":"choices"}))?;
    let simple=Form::new(P::CentralCreateAi,"house · model · net",json!({"change":"create_ai_player","settings":{"kind":null,"profile":null,"max_games":1,"daily_games":null,"display_name":null,"label":null},"tag":null}))
        .field("/settings/kind",P::ManageKind,Kind::Text,8).field("/settings/profile",P::ManageAiProfile,Kind::Text,160);
    let whole = edit(
        P::ManageAiSettingsPart,
        &cx.text(P::CentralCreateAi),
        json!({"action":"create","plan":null}),
    )
    .field("/request/plan", P::CentralCreateAi, Kind::Json, 60000);
    let standing = inspect(
        P::ManageRatings,
        "standard · highlander · commander",
        json!({"action":"standing","format":null,"elo":null}),
    )
    .field("/request/format", P::CheckFormat, Kind::Text, 16)
    .field("/request/elo", P::ManageElo, Kind::Number, 5);
    let rows=r::items(&choices["templates"]).iter().map(|t|{
        let name=r::value(cx,&t["name"]);
        let mut row=Row::new(format!("{}-{}-{}",r::value(cx,&t["source"]),r::value(cx,&t["format"]),r::value(cx,&t["key"])),vec![Cell::text(&name),Cell::text(r::value(cx,&t["format"])),Cell::text(r::value(cx,&t["source"]))]);
        row.presses.push(inspect(P::HousePreview,&name,json!({"action":"template","format":t["format"],"source":t["source"],"key":t["key"]})).button(cx));
        row
    }).collect();
    let mut page = vec![
        Block::Controls(vec![
            settings(simple).button(cx),
            whole.button(cx),
            standing.button(cx),
        ]),
        r::data(
            cx,
            "minds",
            P::ManageAiProfile,
            &[("profile", P::ManageAiProfile), ("seen_at", P::ManageSeen)],
            &choices["minds"],
        ),
        r::list(
            cx,
            "templates",
            P::RankedDecks,
            &[P::ManageSortName, P::CheckFormat, P::ManageDoor],
            rows,
            false,
        ),
    ];
    inquiry(cx, &mut page);
    Ok(page)
}

pub(super) fn player(cx: &Cx<'_>, p: &AiPlayer, name: &str, page: &mut Vec<Block>) {
    let account = p.account;
    let target = format!("{name} · {}", written(account));
    let remove = Form::new(
        P::ManageRemove,
        &target,
        json!({"change":"remove_ai_player","account":account}),
    )
    .require(name);
    let current = json!({"kind":p.kind,"profile":p.profile,"label":p.label,"display_name":p.display_name,"daily_games":p.daily_games,"max_games":p.max_games});
    let change = Form::new(
        P::Edit,
        &target,
        json!({"change":"set_ai_player","account":account,"settings":current}),
    );
    page.push(Block::Controls(vec![
        settings(change).button(cx),
        edit(
            P::ManageRatings,
            &target,
            json!({"action":"set_rating","account":account,"format":null,"elo":null}),
        )
        .field("/request/format", P::CheckFormat, Kind::Text, 16)
        .field("/request/elo", P::ManageElo, Kind::Number, 5)
        .button(cx),
        edit(
            P::BuildRename,
            &target,
            json!({"action":"set_name","account":account,"name":null}),
        )
        .field("/request/name", P::RowDisplayName, Kind::Text, 24)
        .button(cx),
        edit(
            P::CrashAsk,
            &target,
            json!({"action":"ask_names","account":account}),
        )
        .button(cx),
        remove.button(cx),
    ]));
    let setups = ai(cx, json!({"action":"setups"}));
    let history = ai(cx, json!({"action":"history","account":account}));
    if let Ok(data) = setups {
        if let Some(setup) = r::items(&data["setups"])
            .iter()
            .find(|a| r::id(&a["account"]) == Some(account))
        {
            setup_controls(cx, page, account, &target, setup);
        }
    } else if let Err(state) = setups {
        page.push(Block::State(state));
    }
    page.push(part(
        history.map(|a| fields(cx, "ai-history", P::ManageGroupHistory, a)),
    ));
    inquiry(cx, page);
}

fn setup_controls(cx: &Cx<'_>, page: &mut Vec<Block>, account: Id, target: &str, a: &Value) {
    let base = a["guidance"].as_u64().unwrap_or_default();
    page.push(fields(cx, "ai-setup", P::ManageAiSettingsPart, a));
    page.push(Block::Controls(vec![
        edit(
            P::CentralGuidance,
            target,
            json!({"action":"set_guidance","account":account,"base":base,"text":null}),
        )
        .field("/request/text", P::CentralGuidance, Kind::Optional, 10000)
        .button(cx),
        edit(
            P::EchoesAdd,
            target,
            json!({"action":"add_deck","account":account,"deck":null}),
        )
        .field("/request/deck", P::BuildPaneDeck, Kind::Json, 60000)
        .button(cx),
        edit(
            P::ManageSectionSettings,
            target,
            json!({"action":"set_deck_changes","account":account,"rules":a["changes"]}),
        )
        .field("/request/rules", P::ManageSectionSettings, Kind::Json, 4096)
        .button(cx),
        edit(
            P::CentralSeat,
            target,
            json!({"action":"league","ask":"set_seat","account":account,"seat":null}),
        )
        .field("/request/seat", P::CentralSeat, Kind::Json, 4096)
        .button(cx),
    ]));
    page.push(decks(cx, target, a));
}

fn decks(cx: &Cx<'_>, target: &str, a: &Value) -> Block {
    let rows = r::items(&a["decks"])
        .iter()
        .filter_map(|d| {
            let id = r::id(&d["id"])?;
            let name = r::value(cx, &d["name"]);
            let base = &d["version"];
            let target = format!("{target} · {name} · {}", written(id));
            let mut row = Row::new(
                written(id),
                vec![
                    Cell::text(&name),
                    Cell::text(r::value(cx, &d["format"])),
                    Cell::text(r::value(cx, base)),
                    Cell::text(r::value(cx, &d["in_draw"])),
                ],
            );
            row.presses.push(
                inspect(P::HousePreview, &target, json!({"action":"deck","deck":id})).button(cx),
            );
            row.leads = vec![
                edit(
                    P::Edit,
                    &target,
                    json!({"action":"change_deck","deck":id,"base":base,"name":name,"cards":null}),
                )
                .field("/request/name", P::SheetName, Kind::Text, 100)
                .field("/request/cards", P::ManageCardsInDeck, Kind::Json, 60000)
                .button(cx),
                edit(
                    P::RankedRestore,
                    &target,
                    json!({"action":"restore_deck","deck":id,"base":base,"version":null}),
                )
                .field("/request/version", P::ManageBuild, Kind::Number, 9)
                .button(cx),
                edit(
                    P::CentralReserve,
                    &target,
                    json!({"action":"set_reserve","deck":id,"cards":null}),
                )
                .field("/request/cards", P::CentralReserve, Kind::Json, 60000)
                .button(cx),
                edit(
                    if d["in_draw"] == true {
                        P::ManageSwitchOff
                    } else {
                        P::ManageSwitchOn
                    },
                    &target,
                    json!({"action":"set_deck_in_draw","deck":id,"in_draw":d["in_draw"]!=true}),
                )
                .button(cx),
                edit(
                    P::ManageRemove,
                    &target,
                    json!({"action":"remove_deck","deck":id}),
                )
                .require(name)
                .button(cx),
            ];
            Some(row)
        })
        .collect();
    r::list(
        cx,
        "ai-decks",
        P::RankedDecks,
        &[P::SheetName, P::CheckFormat, P::ManageBuild, P::ManageState],
        rows,
        false,
    )
}

fn league(cx: &Cx<'_>) -> Page {
    let board = &ai(cx, json!({"action":"league","ask":"board"}))?["board"];
    let name = cx.text(P::ManageLeague);
    let buttons = vec![
        edit(
            P::CentralModels,
            &name,
            json!({"action":"league","ask":"set_model","model":null}),
        )
        .field("/request/model", P::CentralModels, Kind::Json, 4096)
        .button(cx),
        edit(
            P::ManageLeague,
            &name,
            json!({"action":"league","ask":"set_league","plan":null}),
        )
        .field("/request/plan", P::ManageLeague, Kind::Json, 4096)
        .button(cx),
        edit(
            P::ManageSectionSettings,
            &name,
            json!({"action":"league","ask":"set_limits","limits":null}),
        )
        .field(
            "/request/limits",
            P::ManageSectionSettings,
            Kind::Json,
            4096,
        )
        .button(cx),
        edit(
            P::CentralFill,
            &name,
            json!({"action":"league","ask":"fill"}),
        )
        .require(&name)
        .button(cx),
    ];
    let rows = r::items(&board["models"])
        .iter()
        .map(|m| {
            let key = r::value(cx, &m["key"]);
            let mut row = Row::new(
                &key,
                vec![
                    Cell::text(r::value(cx, &m["label"])),
                    Cell::text(&key),
                    Cell::text(r::value(cx, &m["model"])),
                ],
            );
            row.presses.push(
                edit(
                    P::ManageRemove,
                    &key,
                    json!({"action":"league","ask":"remove_model","key":key}),
                )
                .require(&key)
                .button(cx),
            );
            row
        })
        .collect();
    Ok(vec![
        Block::Controls(buttons),
        r::list(
            cx,
            "models",
            P::CentralModels,
            &[P::ManageAiLabel, P::ManageSortName, P::ManageAiModel],
            rows,
            false,
        ),
        r::data(
            cx,
            "leagues",
            P::ManageLeagues,
            &[("plan", P::ManageLeague), ("present", P::ManageTabPlayers)],
            &board["leagues"],
        ),
        r::data(
            cx,
            "providers",
            P::ManageSectionSettings,
            &[
                ("provider", P::SeatProvider),
                ("limits", P::ManageSectionSettings),
            ],
            &board["providers"],
        ),
    ])
}

fn drafts(cx: &Cx<'_>) -> Page {
    let offer = &cx.read(
        Ask::AiDrafts {
            request: central_api::admin::ai::draft::Request::Offer,
        },
        "ai_drafts",
    )?["reply"];
    let name = r::value(cx, &offer["provider"]);
    let mut blocks = vec![fields(cx, "offer", P::CentralDrafts, offer)];
    if offer["provider"].as_str().is_none_or(str::is_empty) {
        blocks.push(Block::Note(cx.text(P::CentralUnavailable), Tone::Quiet));
        return Ok(blocks);
    }
    let ask = Form::new(
        P::CrashAsk,
        &name,
        json!({"ask":"ai_drafts","request":{"step":"ask","about":null,"words":null}}),
    )
    .field("/request/about", P::ManageAccounts, Kind::Id, 36)
    .field("/request/words", P::ManageText, Kind::Text, 4000)
    .filter("draft");
    blocks.push(Block::Controls(vec![ask.button(cx)]));
    let office = &cx.desk.office;
    if office.draft.0.is_null() {
        return Ok(blocks);
    }
    let result = match &office.outcome {
        Some(Ok(v)) => &v.0,
        Some(Err(e)) => return Err(State::Refused(cx.text(e.phrase()), false)),
        None => cx.read(
            serde_json::from_value(office.draft.0.clone()).map_err(|_| unsupported(cx))?,
            "ai_drafts",
        )?,
    };
    let mut reply = &result["reply"];
    if let Some(job) = r::id(&reply["job"]) {
        let poll = central_api::admin::ai::draft::Request::Poll { job };
        reply = &cx.read(Ask::AiDrafts { request: poll }, "ai_drafts")?["reply"];
        if reply["kind"] == "pending" {
            blocks.push(Block::Controls(vec![
                Control::press(cx.text(P::ManageLastLook), super::Act::Retry),
                Form::new(
                    P::ActCancel,
                    written(job),
                    json!({"ask":"ai_drafts","request":{"step":"cancel","job":job}}),
                )
                .filter("draft")
                .button(cx),
            ]));
        }
    }
    blocks.push(fields(cx, "proposals", P::CentralDrafts, reply));
    for d in r::items(&reply["drafts"]["drafts"]) {
        if let Some(body) = proposed(d) {
            blocks.push(Block::Controls(vec![
                Form::new(P::SheetApply, r::value(cx, d), body).button(cx),
            ]));
        }
    }
    Ok(blocks)
}

/// A model may propose only the operations in Central's draft type.
fn proposed(d: &Value) -> Option<Value> {
    let draft: Draft = serde_json::from_value(d.clone()).ok()?;
    if !draft.valid() {
        return None;
    }
    Some(match draft.request() {
        AdminRequest::SetAiPlayer { account, settings } => {
            json!({"change":"set_ai_player","account":account,"settings":settings})
        }
        AdminRequest::SetAiEnabled { account, enabled } => {
            json!({"change":"set_ai_enabled","account":account,"enabled":enabled})
        }
        AdminRequest::Ai { request } => json!({"change":"ai","request":request}),
        _ => return None,
    })
}
