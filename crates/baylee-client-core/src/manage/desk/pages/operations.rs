//! What Central runs: the service itself, its assistant, its Telegram bot, the
//! accounts that are still to move and what it tells everybody.
use super::{
    Block, Cell, Control, Cx, Fact, Page, Phrase as P, Row, State, Tile, Tone, records as r,
    words as w,
};
use crate::manage::central::written;
use crate::manage::desk::form::{Form, Kind, Offer};
use crate::manage::say;
use central_api::admin::client::Ask;
use central_api::assistant::settings::ApiKind;
use serde_json::{Value, json};

/// From this age on the last backup is worth a look.
const OLD_BACKUP: u64 = 2 * 86_400;

pub(super) fn page(cx: &Cx<'_>, controls: &mut Vec<Control>) -> Page {
    controls.push(cx.parts(&[P::CentralService, P::AssistName, P::CentralTelegram]));
    match cx.part() {
        1 => assistant(cx),
        2 => telegram(cx),
        _ => Ok(service(cx)),
    }
}

fn registration(cx: &Cx<'_>) -> Vec<Block> {
    let open = match cx.read(Ask::Registration {}, "registration") {
        Ok(answer) => answer["open"] == true,
        Err(state) => return vec![Block::State(state)],
    };
    let body = json!({"change":"set_registration","open":!open});
    let (title, now, then) = if open {
        (
            P::CentralClose,
            P::DeskRegistrationOpen,
            P::DeskRegistrationClosed,
        )
    } else {
        (
            P::CentralOpen,
            P::DeskRegistrationClosed,
            P::DeskRegistrationOpen,
        )
    };
    let form = Form::new(title, "", body).note(then);
    let form = if open { form.danger() } else { form };
    vec![
        Block::Heading(cx.text(P::ManageRegistrations)),
        Block::Note(cx.text(now), if open { Tone::Good } else { Tone::Warn }),
        Block::Controls(vec![form.button(cx)]),
    ]
}

/// The switches of Central's configuration by the names of its diagnostics.
const SWITCHES: [(&str, P); 23] = [
    ("about_you", P::DeskAboutYou),
    ("admin_ranked_players", P::DeskRankedNames),
    ("ranked_table_decks", P::DeskTableDecks),
    ("web_play", P::DeskWebPlay),
    ("web_play_referrer", P::DeskWebPlayNamed),
    ("database", P::ManageSourceDatabase),
    ("listen", P::DeskListen),
    ("official_address", P::DeskOfficial),
    ("bridge", P::DeskBridge),
    ("opaque_setup", P::DeskPasswords),
    ("token_keys", P::DeskTokenKeys),
    ("browser", P::DeskBrowser),
    ("page", P::DeskWebPlay),
    ("countries", P::DeskCountries),
    ("pictures", P::DeskPictures),
    ("mail", P::DeskMail),
    ("push", P::DeskPush),
    ("telegram", P::CentralTelegram),
    ("mcp", P::DeskMcp),
    ("tower_origin", P::DeskTower),
    ("funding", P::DeskFunding),
    ("legacy", P::CentralLegacy),
    ("deployment", P::DeskEnvironment),
];

fn switches(cx: &Cx<'_>, settings: &Value) -> Vec<Fact> {
    let known = SWITCHES
        .iter()
        .filter_map(|(key, name)| Some((*key, cx.text(*name), settings.get(*key)?)));
    let others = settings
        .as_object()
        .into_iter()
        .flatten()
        .filter_map(|(key, value)| {
            let known = SWITCHES.iter().any(|(of, _)| of == key);
            (!known).then(|| (key.as_str(), key.clone(), value))
        });
    known
        .chain(others)
        .map(|(_, name, value)| match value.as_str() {
            Some("true") => w::on(cx, name, true),
            Some("false") => w::on(cx, name, false),
            Some("set") => Fact::new(name, cx.text(P::DeskSetUp)).meant(Tone::Good),
            _ => Fact::new(name, r::value(cx, value)),
        })
        .collect()
}

fn service(cx: &Cx<'_>) -> Vec<Block> {
    let mut blocks = registration(cx);
    let a = match cx.read(Ask::Service {}, "service") {
        Ok(a) => &a["status"],
        Err(e) => {
            blocks.push(Block::State(e));
            return blocks;
        }
    };
    let backup = a["last_backup"]
        .as_i64()
        .is_none_or(|at| cx.clock.since(at) > OLD_BACKUP);
    let free = P::ManageOfTotal.fill(
        cx.lang,
        &[
            &r::value(cx, &a["pool_idle"]),
            &r::value(cx, &a["pool_size"]),
        ],
    );
    let size = a["database_bytes"]
        .as_u64()
        .map_or_else(|| "—".into(), |bytes| say::bytes(cx.lang, bytes));
    blocks.insert(
        0,
        Block::Tiles(vec![
            Tile::new(cx.text(P::ManageBuild), r::value(cx, &a["version"])).noted(format!(
                "{} {}",
                cx.text(P::DeskSince),
                r::moment(cx, &a["started_at"])
            )),
            Tile::new(
                cx.text(P::ManageLastBackup),
                r::moment(cx, &a["last_backup"]),
            )
            .meant(if backup { Tone::Warn } else { Tone::Good }),
            Tile::new(cx.text(P::DeskDatabaseSize), size),
            Tile::new(
                cx.text(P::DeskPushNow),
                r::value(cx, &a["push_connections"]),
            ),
        ]),
    );
    blocks.push(Block::Heading(cx.text(P::DeskSwitches)));
    let mut facts = switches(cx, &a["settings"]);
    facts.push(Fact::new(cx.text(P::DeskPool), free));
    facts.push(Fact::new(
        cx.text(P::DeskSweep),
        r::moment(cx, &a["last_sweep"]),
    ));
    blocks.push(Block::Facts(facts));
    blocks.extend(counts(cx, a));
    let events: Vec<String> = r::items(&a["events"])
        .iter()
        .map(|line| r::value(cx, line))
        .collect();
    if !events.is_empty() {
        blocks.push(Block::Words {
            label: cx.text(P::ManageLogTitle),
            text: events.join("\n"),
        });
    }
    blocks
}

fn counts(cx: &Cx<'_>, a: &Value) -> Vec<Block> {
    let bytes = |v: &Value| {
        v.as_u64().map_or_else(
            || Cell::text("—"),
            |n| Cell::ordered(say::bytes(cx.lang, n), n as f64),
        )
    };
    [
        (
            "mail",
            P::DeskMail,
            vec![
                P::ManageDay,
                P::ManageKind,
                P::ManageMessagesSent,
                P::ManageMessagesRefused,
            ],
        ),
        (
            "assistant",
            P::AssistName,
            vec![P::ManageDay, P::DeskAskedToday, P::ManageAccounts],
        ),
        (
            "largest",
            P::ManageStoredMany,
            vec![P::ManageSortName, P::ManageSize],
        ),
    ]
    .map(|(key, title, columns)| {
        let rows = r::items(&a[key])
            .iter()
            .enumerate()
            .map(|(i, row)| {
                let cells = (0..columns.len()).map(|n| match &row[n] {
                    v if key == "largest" && n == 1 => bytes(v),
                    Value::Number(number) => Cell::ordered(
                        number
                            .as_u64()
                            .map_or_else(|| number.to_string(), |n| cx.count(n)),
                        number.as_f64().unwrap_or_default(),
                    ),
                    v => Cell::text(r::value(cx, v)),
                });
                Row::new(i.to_string(), cells.collect())
            })
            .collect();
        r::list(cx, key, title, &columns, rows, false)
    })
    .into()
}

const TIERS: [P; 3] = [P::AssistTierLow, P::AssistTierMedium, P::AssistTierHigh];

fn kinds(cx: &Cx<'_>) -> Vec<(ApiKind, String)> {
    [
        ApiKind::DeepSeek,
        ApiKind::Gemini,
        ApiKind::OpenAi,
        ApiKind::Anthropic,
        ApiKind::Compatible,
    ]
    .map(|kind| {
        let name = kind
            .preset_name()
            .map_or_else(|| cx.text(P::DeskApiOther), str::to_owned);
        (kind, name)
    })
    .into()
}

/// How the assistant stands, and what was asked of it today.
fn asked_today(cx: &Cx<'_>, a: &Value) -> Block {
    let (settings, usage) = (&a["settings"], &a["usage"]);
    let (state, tone) = if settings["enabled"] != true {
        (P::ManageIsOff, Tone::Quiet)
    } else if usage["resting"] == true {
        (P::DeskWayUnreachable, Tone::Bad)
    } else if usage["offered"] == false {
        (P::DeskWayMissing, Tone::Warn)
    } else {
        (P::ManageIsOn, Tone::Good)
    };
    let number = |v: &Value| v.as_u64().unwrap_or_default();
    let of = |label: P, now: &Value, most: &Value| {
        let (now, most) = (number(now), number(most));
        let mut tile = Tile::new(
            cx.text(label),
            P::ManageOfTotal.fill(cx.lang, &[&cx.count(now), &cx.count(most)]),
        );
        tile.meter = (most > 0).then(|| (now as f32 / most as f32).min(1.0));
        tile
    };
    Block::Tiles(vec![
        Tile::new(cx.text(P::AssistName), cx.text(state)).meant(tone),
        of(P::DeskAskedToday, &usage["today"], &settings["daily_all"]),
        of(P::DeskRunning, &usage["running"], &settings["running"]),
        Tile::new(
            cx.text(P::ManageAccounts),
            cx.count(number(&usage["accounts"])),
        ),
    ])
}

fn assistant(cx: &Cx<'_>) -> Page {
    let a = cx.read(Ask::AssistantSettings {}, "assistant_settings")?;
    let settings = &a["settings"];
    if !settings.is_object() {
        return Err(State::Refused(cx.text(P::ManageNotThereYet), false));
    }
    let change =
        |op: &str| json!({"change":"set_assistant_settings","settings":settings,"key":{"key":op}});
    let kinds = kinds(cx);
    let kind = kinds
        .iter()
        .find(|(kind, _)| json!(kind) == settings["api"])
        .map_or_else(|| r::value(cx, &settings["api"]), |(_, name)| name.clone());
    let stored = a["key_set"] == true;
    let fact = |label: P, key: &str| Fact::new(cx.text(label), r::value(cx, &settings[key]));
    let facts = vec![
        fact(P::DeskProvider, "provider"),
        fact(P::DeskModel, "model"),
        Fact::new(cx.text(P::DeskApi), kind),
        fact(P::DeskApiUrl, "base_url"),
        Fact::new(
            cx.text(P::DeskApiKey),
            cx.text(if stored {
                P::DeskKeyStored
            } else {
                P::DeskKeyAbsent
            }),
        )
        .meant(if stored { Tone::Good } else { Tone::Warn }),
        fact(P::DeskPerPlayer, "daily_per_account"),
        Fact::new(
            cx.text(P::ManageChangedLast),
            r::moment(cx, &a["changed_at"]),
        ),
    ];
    let host = r::value(cx, &settings["base_url"]);
    let mut key = change("set");
    key["key"]["value"] = Value::Null;
    let mut actions = vec![
        assistant_form(change("keep"), kinds, cx).button(cx),
        Form::new(P::DeskApiKey, &host, key)
            .field("/key/value", P::DeskApiKey, Kind::Secret, 255)
            .hint(P::DeskKeySealed)
            .button(cx),
    ];
    if stored {
        actions.push(
            Form::new(P::ManageRemove, &host, change("remove"))
                .named(format!(
                    "{} · {}",
                    cx.text(P::DeskApiKey),
                    cx.text(P::ManageRemove)
                ))
                .warn(P::DeskKeyGone)
                .button(cx),
        );
    }
    Ok(vec![
        asked_today(cx, a),
        Block::Facts(facts),
        Block::Controls(actions),
        tiers(cx, settings, &change("keep")),
    ])
}

fn assistant_form(body: Value, kinds: Vec<(ApiKind, String)>, cx: &Cx<'_>) -> Form {
    let presets = |of: fn(ApiKind) -> Option<&'static str>| -> Vec<Offer> {
        kinds
            .iter()
            .filter_map(|(kind, name)| Some(Offer::new(name.clone(), of(*kind)?)))
            .collect()
    };
    let (urls, names) = (presets(ApiKind::preset_url), presets(ApiKind::preset_name));
    let kinds = kinds
        .into_iter()
        .map(|(kind, name)| Offer::new(name, json!(kind)))
        .collect();
    Form::new(P::SettingsTitle, cx.text(P::AssistName), body)
        .switch("/settings/enabled", P::DeskAssistOn, cx)
        .hint(P::DeskAssistOnHint)
        .one("/settings/api", P::DeskApi, kinds)
        .field("/settings/base_url", P::DeskApiUrl, Kind::Text, 199)
        .hint(P::DeskApiUrlHint)
        .offering(urls)
        .field("/settings/model", P::DeskModel, Kind::Text, 100)
        .hint(P::DeskModelHint)
        .field("/settings/provider", P::DeskPublicName, Kind::Text, 40)
        .hint(P::DeskPublicNameHint)
        .offering(names)
        .number("/settings/daily_per_account", P::DeskPerPlayer, 0, 16_384)
        .hint(P::DeskPerPlayerHint)
        .number("/settings/running", P::DeskRunning, 1, 128)
        .hint(P::DeskRunningHint)
        .number("/settings/daily_all", P::DeskDailyAll, 1, 1_048_576)
        .hint(P::DeskDailyAllHint)
}

fn tiers(cx: &Cx<'_>, settings: &Value, body: &Value) -> Block {
    let rows = r::items(&settings["tiers"])
        .iter()
        .zip(TIERS)
        .enumerate()
        .map(|(at, (tier, name))| {
            let offered = tier["offered"] == true;
            let effort = if tier["effort"].is_null() {
                cx.text(P::DeskThinkingNone)
            } else {
                w::word(cx, &tier["effort"], &w::EFFORTS)
            };
            let count = |v: &Value| Cell::text(v.as_u64().map_or_default(|n| cx.count(n)));
            let mut row = Row::new(
                at.to_string(),
                vec![
                    Cell::text(cx.text(name)),
                    Cell::text(cx.text(if offered {
                        P::ManageIsOn
                    } else {
                        P::ManageIsOff
                    }))
                    .meant(if offered { Tone::Good } else { Tone::Quiet }),
                    Cell::text(effort),
                    count(&tier["max_tokens"]),
                    count(&tier["within_secs"]),
                ],
            );
            let path = |field: &str| format!("/settings/tiers/{at}/{field}");
            row.presses.push(
                Form::new(P::Edit, cx.text(name), body.clone())
                    .switch(path("offered"), P::DeskOffered, cx)
                    .one(path("effort"), P::DeskThinking, w::offers(cx, &w::EFFORTS))
                    .hint(P::DeskThinkingNone)
                    .optional()
                    .number(path("max_tokens"), P::DeskTokens, 256, 131_072)
                    .hint(P::DeskTokensHint)
                    .number(path("within_secs"), P::DeskSecs, 5, 1_024)
                    .hint(P::DeskSecsHint)
                    .button(cx),
            );
            row
        })
        .collect();
    r::list(
        cx,
        "assistant-tiers",
        P::DeskTiers,
        &[
            P::ManageSortName,
            P::DeskOffered,
            P::DeskThinking,
            P::DeskTokens,
            P::DeskSecs,
        ],
        rows,
        false,
    )
}

/// What the bot can tell about, in the order of its bits.
const NEWS: [P; 9] = [
    P::DeskTelegramMessages,
    P::DeskTelegramContacts,
    P::DeskTelegramFeedback,
    P::DeskTelegramCrashes,
    P::DeskTelegramCentral,
    P::DeskTelegramGateway,
    P::DeskTelegramClient,
    P::DeskTelegramRegistration,
    P::DeskTelegramPlay,
];

fn telegram(cx: &Cx<'_>) -> Page {
    let state = &cx.read(Ask::Telegram {}, "telegram")?["state"];
    if state.is_null() {
        return Ok(vec![Block::Note(
            cx.text(P::CentralUnavailable),
            Tone::Quiet,
        )]);
    }
    let mut blocks = vec![Block::Facts(vec![Fact::new(
        cx.text(P::CentralTelegram),
        r::value(cx, &state["bot"]),
    )])];
    for channel in [false, true] {
        let label = cx.text(if channel {
            P::DeskTelegramChannel
        } else {
            P::DeskTelegramPrivate
        });
        let speaks = || {
            vec![
                Offer::new(crate::i18n::Lang::De.name(), true),
                Offer::new(crate::i18n::Lang::En.name(), false),
            ]
        };
        let target = r::items(&state["targets"])
            .iter()
            .find(|t| t["channel"] == channel);
        let mut actions = vec![];
        blocks.push(Block::Heading(label.clone()));
        if let Some(t) = target {
            blocks.push(chat(cx, t));
            let news = NEWS
                .iter()
                .zip(central_api::admin::telegram::EVENTS)
                .map(|(name, bit)| Offer::new(cx.text(*name), bit))
                .collect();
            let chat = r::value(cx, &t["chat"]);
            actions.push(
                Form::new(P::DeskTelegramAbout, &chat, json!({"change":"telegram","settings":{"operation":"save","channel":channel,"switches":t["switches"],"german":t["german"]}}))
                    .named(cx.text(P::Edit))
                    .field("/settings/switches", P::DeskTelegramAbout, Kind::Bits(news), 0)
                    .optional()
                    .one("/settings/german", P::Language, speaks())
                    .button(cx),
            );
        }
        actions.push(
            Form::new(P::DeskTelegramCode, &label, json!({"change":"telegram","settings":{"operation":"issue","channel":channel,"german":cx.lang==crate::i18n::Lang::De}}))
                .go(P::DeskTelegramCode)
                .one("/settings/german", P::Language, speaks())
                .button(cx),
        );
        if let Some(t) = target {
            actions.push(
                Form::new(P::ManageRemove, r::value(cx, &t["chat"]), json!({"change":"telegram","settings":{"operation":"unlink","channel":channel}}))
                    .warn(P::DeskChatGone)
                    .button(cx),
            );
        } else {
            blocks.push(Block::Note(cx.text(P::DeskWayMissing), Tone::Quiet));
        }
        blocks.push(Block::Controls(actions));
    }
    Ok(blocks)
}

/// A chat the bot writes to, and what it is told.
fn chat(cx: &Cx<'_>, t: &Value) -> Block {
    let bits = t["switches"].as_i64().unwrap_or_default();
    let lang = if t["german"] == true {
        crate::i18n::Lang::De
    } else {
        crate::i18n::Lang::En
    };
    let mut facts = vec![
        Fact::new(cx.text(P::ManageSortName), r::value(cx, &t["chat"])),
        Fact::new(cx.text(P::Language), lang.name()),
    ];
    if t["automatic"] == true {
        facts.push(Fact::new(
            cx.text(P::DeskTelegramAbout),
            cx.text(P::DeskTelegramDefault),
        ));
    }
    facts.extend(
        NEWS.iter()
            .zip(central_api::admin::telegram::EVENTS)
            .map(|(name, bit)| w::on(cx, cx.text(*name), bits & i64::from(bit) != 0)),
    );
    Block::Facts(facts)
}

pub(super) fn legacy(cx: &Cx<'_>) -> Page {
    let got = cx.read(Ask::LegacyAccounts {}, "legacy_accounts")?;
    let rows = r::items(&got["accounts"])
        .iter()
        .enumerate()
        .map(|(at, a)| {
            let refused = a["failures"].as_u64().unwrap_or_default();
            let barred = a["banned"] == true;
            let mut row = Row::new(
                at.to_string(),
                vec![
                    Cell::text(r::name(a)),
                    Cell::text(r::value(cx, &a["username"])),
                    Cell::text(w::standing(cx, &a["progress"])),
                    Cell::text(r::moment(cx, &a["imported_at"])),
                    Cell::ordered(cx.count(refused), refused as f64),
                    Cell::text(r::moment(cx, &a["locked_until"])),
                    Cell::text(cx.text(if barred {
                        P::ManageIsBanned
                    } else {
                        P::ActAnswerNo
                    }))
                    .meant(if barred { Tone::Bad } else { Tone::Quiet }),
                ],
            );
            row.detail = vec![Block::Facts(vec![
                Fact::new(cx.text(P::CentralLegacy), r::value(cx, &a["legacy_id"])),
                Fact::new(
                    cx.text(P::ManageSize),
                    a["snapshot_bytes"]
                        .as_u64()
                        .map_or_else(|| "—".into(), |n| say::bytes(cx.lang, n)),
                ),
            ])];
            row
        })
        .collect();
    Ok(vec![
        Block::Facts(vec![Fact::new(
            cx.text(P::ManageEndsAt),
            r::moment(cx, &got["deadline"]),
        )]),
        r::list(
            cx,
            "transfers",
            P::CentralLegacy,
            &[
                P::ProfilePlayer,
                P::DeskSignInName,
                P::ManageState,
                P::ManageFirstTime,
                P::ManageFailedRequests,
                P::DeskLockedUntil,
                P::ManageIsBanned,
            ],
            rows,
            false,
        ),
    ])
}

pub(super) fn announcements(cx: &Cx<'_>) -> Page {
    let got = cx.read(Ask::Announcements {}, "announcements")?;
    let hour = (cx.clock.now / 3_600 + 1) * 3_600;
    let new = Form::new(
        P::ManageAnnounceNew,
        "",
        json!({"change":"announce","begins_at":hour,"ends_at":hour + 86_400,"languages":crate::i18n::Lang::ALL.map(crate::i18n::Lang::code),"important":false,"text":null}),
    )
    .go(P::ManageAnnounce)
    .field("/text", P::ManageAnnounceText, Kind::Text, 500)
    .field("/begins_at", P::ManageBegins, Kind::Moment(cx.clock.offset), 16)
    .hint(P::DeskYourClock)
    .field("/ends_at", P::ManageEndsAt, Kind::Moment(cx.clock.offset), 16)
    .hint(P::DeskYourClock)
    .many("/languages", P::Language, w::languages())
    .switch("/important", P::CentralImportant, cx)
    .button(cx);
    let rows = r::items(&got["items"])
        .iter()
        .filter_map(|a| {
            let id = r::id(&a["id"])?;
            let text = r::value(cx, &a["text"]);
            let (from, to) = (a["begins_at"].as_i64()?, a["ends_at"].as_i64()?);
            let (state, tone) = if to <= cx.clock.now {
                (P::ManageOver, Tone::Quiet)
            } else if from > cx.clock.now {
                (P::ManageStandsPrepared, Tone::Plain)
            } else {
                (P::ManageRunningNow, Tone::Good)
            };
            let spoken: Vec<String> = r::items(&a["languages"]).iter().map(w::language).collect();
            let important = a["important"] == true;
            let mut row = Row::new(
                written(id),
                vec![
                    Cell::text(&text),
                    Cell::text(cx.text(state)).meant(tone),
                    Cell::ordered(cx.clock.moment(cx.lang, from), from as f64),
                    Cell::ordered(cx.clock.moment(cx.lang, to), to as f64),
                    Cell::text(if spoken.is_empty() {
                        cx.text(P::BrowseAll)
                    } else {
                        spoken.join(", ")
                    }),
                    Cell::text(cx.text(if important {
                        P::ActAnswerYes
                    } else {
                        P::ActAnswerNo
                    }))
                    .meant(if important { Tone::Warn } else { Tone::Quiet }),
                ],
            );
            row.presses.push(
                Form::new(
                    P::CentralWithdraw,
                    text,
                    json!({"change":"recall","announcement":id}),
                )
                .warn(P::DeskRecalled)
                .button(cx),
            );
            Some(row)
        })
        .collect();
    Ok(vec![
        Block::Controls(vec![new]),
        r::list(
            cx,
            "broadcasts",
            P::CentralBroadcasts,
            &[
                P::ManageText,
                P::ManageState,
                P::ManageBegins,
                P::ManageEndsAt,
                P::Language,
                P::CentralImportant,
            ],
            rows,
            false,
        ),
    ])
}
