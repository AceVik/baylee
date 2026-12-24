use super::*;
use baylee_account::ranked::League;
use baylee_account::ranked::ai::league::{Effort, Mind as LeagueMind};
use baylee_client_core::llmseat::keys::{KeyEntry, MemoryKeys};

/// A directory of this test's own, removed when dropped.
struct Scratch(PathBuf);

impl Scratch {
    fn new(name: &str) -> Self {
        let dir =
            std::env::temp_dir().join(format!("baylee-league-{name}-{}", uuid::Uuid::now_v7()));
        std::fs::create_dir_all(&dir).unwrap();
        Self(dir)
    }
}

impl Drop for Scratch {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

fn mind(provider: Provider, model: &str, paths: &[By]) -> LeagueMind {
    LeagueMind {
        provider,
        model: model.into(),
        effort: Effort::Low,
        paths: paths.to_vec(),
    }
}

/// Terra by its subscription and its key, Haiku and `DeepSeek` behind it.
fn terra() -> LeagueSeat {
    LeagueSeat {
        league: League::Platinum,
        mind: mind(
            Provider::Openai,
            "gpt-6.1-terra",
            &[By::Subscription, By::Key],
        ),
        substitutes: vec![
            mind(Provider::Anthropic, "claude-haiku-5-5", &[By::Key]),
            mind(Provider::Deepseek, "deepseek-flash", &[By::Key]),
        ],
        limits: Vec::new(),
    }
}

fn limits(provider: Provider) -> Limits {
    Limits {
        provider,
        subscription_daily: None,
        subscription_at_once: 1,
        month_cents: None,
        day_cents: None,
    }
}

/// The machine file of a machine signed in to `OpenAI` alone.
fn machine(dir: &std::path::Path) -> Machine {
    let program = dir.join("codex");
    std::fs::write(&program, "").unwrap();
    std::fs::create_dir_all(dir.join("home")).unwrap();
    let file = dir.join("league.json");
    std::fs::write(
        &file,
        json!({
            "shared": dir.join("shared"),
            "worker": "/opt/worker",
            "controller": "/opt/controller",
            "path": "/usr/bin",
            "subscriptions": {
                "openai": {"program": program, "home": dir.join("home")},
            },
        })
        .to_string(),
    )
    .unwrap();
    Machine::load(&file).unwrap()
}

/// The pilot of the account `name`, with keys for `keyed`.
fn pilot(dir: &Scratch, name: &str, keyed: &[Provider]) -> LeaguePilot {
    let keys = MemoryKeys::default();
    for provider in keyed {
        let at = address(*provider);
        let base = llmseat_keys::address(at.api, Some(at.base), None);
        keys.set(
            &KeyEntry::new(at.key_env, &base).unwrap(),
            "TEST-league-0123456789abcdef",
        )
        .unwrap();
    }
    let mut pilot = LeaguePilot::new(
        Setup {
            machine: machine(&dir.0),
            state: dir.0.join(name),
            transcripts: None,
            house_level: "expert".into(),
        },
        Arc::new(keys),
    )
    .unwrap();
    // No test asks a real way anything.
    pilot.prober = Arc::new(|_| Box::pin(async { Ok(String::new()) }));
    pilot.follow(Some(&terra()));
    pilot
}

/// Codex said a moment ago how its plan stands.
fn codex_used(pilot: &LeaguePilot, used_percent: f64) {
    let quota = json!({"used_percent": used_percent, "until": now() + 3600, "at": now()});
    std::fs::write(pilot.purse.quota_file(Provider::Openai), quota.to_string()).unwrap();
}

#[test]
fn the_machine_file_names_places_and_nothing_else() {
    let dir = Scratch::new("machine");
    let file = dir.0.join("league.json");
    let good = json!({
        "shared": "/var/lib/x", "worker": "/w", "controller": "/c", "path": "/usr/bin",
    });
    std::fs::write(&file, good.to_string()).unwrap();
    assert!(Machine::load(&file).is_ok());
    for (key, value) in [("shared", json!("relative")), ("api_key", json!("x"))] {
        let mut bad = good.clone();
        bad[key] = value;
        std::fs::write(&file, bad.to_string()).unwrap();
        assert!(Machine::load(&file).is_err(), "{key}");
    }
}

/// Under the subscription first. While other matches take every place under
/// the sign-in the AI offers nothing, and never pays with the key instead.
#[test]
fn a_busy_sign_in_is_waited_for() {
    let dir = Scratch::new("busy");
    let keyed = [Provider::Openai];
    let (one, two) = (pilot(&dir, "one", &keyed), pilot(&dir, "two", &keyed));
    codex_used(&one, 40.0);
    assert_eq!((one.ready(), two.ready()), (Ok(()), Ok(())));
    let playing = one.place(&terra(), Provider::Openai).unwrap();
    let why = two.ready().unwrap_err();
    assert!(why.contains("other AIs"), "{why}");
    assert!(!two.asks());
    let mut wider = terra();
    wider.limits = vec![Limits {
        subscription_at_once: 2,
        ..limits(Provider::Openai)
    }];
    two.follow(Some(&wider));
    assert_eq!(two.ready(), Ok(()), "a second place");
    two.follow(Some(&terra()));
    drop(playing);
    assert_eq!(two.ready(), Ok(()));
}

/// A plan that is used up, a day's matches that are played and a sign-in
/// that is refused each send the AI to its key; without a key it offers
/// nothing, whatever the substitutes have.
#[tokio::test]
async fn the_key_follows_only_where_the_subscription_does_not_work() {
    let dir = Scratch::new("follows");
    let all = [Provider::Openai, Provider::Anthropic, Provider::Deepseek];
    let one = pilot(&dir, "one", &all);
    codex_used(&one, 95.0);
    one.purse
        .found(Provider::Openai, By::Key, PathState::Working, None, now());
    assert_eq!(one.ready(), Ok(()));
    let playing = one.place(&terra(), Provider::Openai);
    assert_eq!(one.ready(), Ok(()), "the key needs no place");
    drop(playing);
    let states: Vec<PathState> = one.paths().iter().map(|path| path.state).collect();
    assert_eq!(states, [PathState::QuotaUsed, PathState::Working]);

    codex_used(&one, 10.0);
    let mut seat = terra();
    seat.limits = vec![Limits {
        subscription_daily: Some(1),
        ..limits(Provider::Openai)
    }];
    one.follow(Some(&seat));
    assert_eq!(one.paths()[0].state, PathState::Working);
    one.purse.count_game(Provider::Openai, now());
    assert_eq!(one.paths()[0].state, PathState::SpendLimit);
    assert_eq!(one.paths()[0].games_today, Some(1));

    let without = pilot(&dir, "two", &[Provider::Anthropic, Provider::Deepseek]);
    codex_used(&without, 95.0);
    let why = without.ready().unwrap_err();
    assert!(why.contains("missing"), "{why}");
}

/// A key is asked whether it works before the AI offers with it, once for
/// every AI of the machine.
#[tokio::test]
async fn a_key_is_asked_before_the_offer() {
    let dir = Scratch::new("asked");
    let keyed = [Provider::Openai];
    let (one, two) = (pilot(&dir, "one", &keyed), pilot(&dir, "two", &keyed));
    codex_used(&one, 95.0);
    let why = one.ready().unwrap_err();
    assert!(why.contains("asked"), "{why}");
    for _ in 0..100 {
        if one.ready().is_ok() {
            break;
        }
        tokio::time::sleep(Duration::from_millis(10)).await;
    }
    assert_eq!(one.ready(), Ok(()));
    assert_eq!(two.ready(), Ok(()), "what the one found is the other's too");
}

/// What a match may cost goes to one book for all; an AI's own day is told
/// apart in it.
#[test]
fn a_limit_in_money_holds_the_key_back() {
    let dir = Scratch::new("money");
    let keyed = [Provider::Openai];
    let (one, two) = (pilot(&dir, "one", &keyed), pilot(&dir, "two", &keyed));
    codex_used(&one, 95.0);
    let at = spend::now();
    let entry = json!({
        "id": 1, "at": at.unix, "day": at.day(), "model": "gpt-6.1-terra",
        "profile": profile_name(&one.who(), "gpt-6.1-terra"),
        "reserved_usd": 3.0, "spent_usd": 2.0, "settled": at.unix,
    });
    std::fs::write(
        one.purse.book(Provider::Openai),
        json!({"version": 1, "games": [entry]}).to_string(),
    )
    .unwrap();
    assert_eq!(one.spent(Provider::Openai, at), (200, 200));
    assert_eq!(two.spent(Provider::Openai, at), (200, 0));
    let limited = |month, day| {
        let mut seat = terra();
        seat.limits = vec![Limits {
            month_cents: month,
            day_cents: day,
            ..limits(Provider::Openai)
        }];
        seat
    };
    let by_key = |pilot: &LeaguePilot, seat: &LeagueSeat| {
        pilot.follow(Some(seat));
        pilot.paths()[1].state
    };
    assert_eq!(by_key(&one, &limited(None, None)), PathState::Working);
    assert_eq!(by_key(&one, &limited(Some(1200), None)), PathState::Working);
    for nothing_left in [200, 201] {
        assert_eq!(
            by_key(&one, &limited(Some(nothing_left), None)),
            PathState::SpendLimit,
            "less than one call may cost"
        );
    }
    assert_eq!(
        by_key(&one, &limited(None, Some(150))),
        PathState::SpendLimit
    );
    assert_eq!(by_key(&two, &limited(None, Some(150))), PathState::Working);

    // What one match may spend: all that is left of the AI's day, and a fifth
    // of what is left of everybody's month.
    let budget = |pilot: &LeaguePilot, seat: &LeagueSeat| {
        pilot.follow(Some(seat));
        let key = ways(seat).into_iter().find(|way| way.path == By::Key);
        let path = pilot.by_key(&key.unwrap()).unwrap();
        let plan = crate::ranked_llm::plan_of(&path.join).unwrap().unwrap();
        (plan.settings.spend_usd.unwrap(), path.unbudgeted)
    };
    let near = |(dollars, unbudgeted): (f64, bool), most: f64| {
        assert!((dollars - most).abs() < 1e-9 && !unbudgeted, "{dollars}");
    };
    near(budget(&two, &limited(None, Some(150))), 1.5);
    near(budget(&two, &limited(Some(1200), None)), 2.0);
    near(budget(&two, &limited(Some(1200), Some(150))), 1.5);
    assert!(budget(&two, &limited(None, None)).1, "no limit, no budget");
}

/// Nobody can count what a model without a price costs, so under a limit in
/// money it is not asked.
#[test]
fn a_model_without_a_price_plays_under_no_limit_in_money() {
    let dir = Scratch::new("priceless");
    let one = pilot(&dir, "one", &[Provider::Mistral]);
    let seat = |day_cents| LeagueSeat {
        mind: mind(Provider::Mistral, "mistral-unpriced", &[By::Key]),
        substitutes: Vec::new(),
        limits: vec![Limits {
            day_cents,
            ..limits(Provider::Mistral)
        }],
        ..terra()
    };
    one.follow(Some(&seat(None)));
    assert_eq!(one.paths()[0].state, PathState::Working);
    one.follow(Some(&seat(Some(500))));
    assert_eq!(one.paths()[0].state, PathState::SpendLimit);
    assert!(one.by_key(&ways(&seat(Some(500)))[0]).is_err());
}

/// A setup says which model is asked, never where: the address and the
/// key's name are this build's.
#[test]
fn a_key_goes_to_its_own_provider() {
    let dir = Scratch::new("address");
    let keyed = [Provider::Openai, Provider::Google, Provider::Mistral];
    let one = pilot(&dir, "one", &keyed);
    for (provider, model, base, key, effort) in [
        (
            Provider::Openai,
            "gpt-6.1-terra",
            "https://api.openai.com/v1",
            "OPENAI_API_KEY",
            Some("low"),
        ),
        (
            Provider::Google,
            "gemini-of-tomorrow",
            "https://generativelanguage.googleapis.com/v1beta/openai",
            "GEMINI_API_KEY",
            None,
        ),
        (
            Provider::Mistral,
            "mistral-5-flash",
            "https://api.mistral.ai/v1",
            "MISTRAL_API_KEY",
            None,
        ),
    ] {
        let path = one
            .by_key(&Way {
                mind: mind(provider, model, &[By::Key]),
                path: By::Key,
                own: true,
            })
            .unwrap();
        let file = store::load(path.join.config.as_deref().unwrap())
            .unwrap()
            .unwrap();
        let profile = file.profiles.values().next().unwrap();
        assert_eq!(profile.model, model);
        assert_eq!(profile.base_url.as_deref(), Some(base));
        assert_eq!(profile.key_env.as_deref(), Some(key));
        assert_eq!(profile.effort.as_deref(), effort);
        assert_eq!(
            path.join.ledger.as_deref(),
            Some(one.purse.book(provider).as_path())
        );
    }
}

/// The controller is told the program, the model and how hard it thinks,
/// and only where a sign-in lies.
#[test]
fn a_controller_plays_the_model_central_names() {
    let dir = Scratch::new("controller");
    let one = pilot(&dir, "one", &[]);
    let way = |provider, model: &str| Way {
        mind: mind(provider, model, &[By::Subscription]),
        path: By::Subscription,
        own: true,
    };
    let file = one
        .controller_config(&way(Provider::Openai, "gpt-6.1-terra"))
        .unwrap();
    let said: serde_json::Value = serde_json::from_slice(&std::fs::read(file).unwrap()).unwrap();
    assert_eq!(said["model"], "gpt-6.1-terra");
    assert_eq!(said["effort"], "low");
    assert_eq!(said["codex"], json!(dir.0.join("codex")));
    assert!(said.get("claude").is_none());
    assert_eq!(
        said["quota_file"],
        json!(one.purse.quota_file(Provider::Openai))
    );
    assert!(
        one.controller_config(&way(Provider::Anthropic, "claude-haiku-5-5"))
            .is_err(),
        "this machine is not signed in there"
    );
}

/// Whoever takes over writes down how the model before it stood, by the
/// provider that model is of.
#[tokio::test]
async fn a_standby_writes_down_how_the_way_before_it_stood() {
    let dir = Scratch::new("standby");
    let purse = Purse::open(&dir.0).unwrap();
    let hand = Hand {
        purse: purse.clone(),
        notes: Notes::default(),
        first: "openai".into(),
        providers: BTreeMap::from([
            ("openai".to_owned(), Provider::Openai),
            ("haiku".to_owned(), Provider::Anthropic),
        ]),
    };
    let limit = |by: Option<&str>, failed| Limit {
        turn: 4,
        why: if failed { "401 unauthorized" } else { "429" }.into(),
        lifts_in: (!failed).then_some(Duration::from_mins(15)),
        failed,
        by: by.map(str::to_owned),
    };
    let left = Arc::new(tokio::sync::Notify::new());
    let next = || leaving(&left, Disclosure::Llm);
    (hand.over(next(), None).arm)(&limit(None, false)).unwrap();
    let stood = purse.last(Provider::Openai, By::Key).unwrap();
    assert_eq!(stood.state, PathState::QuotaUsed);
    assert!(stood.until.unwrap() >= now() + 890);
    // The seat is handed on: whoever plays the stretch hears it.
    tokio::time::timeout(Duration::from_secs(1), left.notified())
        .await
        .unwrap();
    (hand.over(next(), None).arm)(&limit(Some("haiku"), true)).unwrap();
    assert_eq!(
        purse.last(Provider::Anthropic, By::Key).unwrap().state,
        PathState::SignInRefused
    );
    assert_eq!(
        purse.last(Provider::Openai, By::Key).unwrap().state,
        PathState::QuotaUsed
    );
}

/// It plays whatever model Central names, and nothing while it names none.
#[test]
fn it_flies_what_central_names() {
    let dir = Scratch::new("flies");
    let one = pilot(&dir, "one", &[]);
    assert_eq!(one.profile(), "model:gpt-6.1-terra");
    let declared = one.declared();
    assert_eq!(
        (declared.model.as_str(), declared.effort.as_str()),
        ("gpt-6.1-terra", "low")
    );
    one.follow(None);
    assert!(one.ready().is_err() && one.paths().is_empty() && !one.asks());
}

#[test]
fn a_profile_name_is_one_the_settings_take() {
    let name = profile_name("a1b2c3", "vendor/some.model-with-a-very-long-name-2027");
    assert!(name.len() <= 32 && name.starts_with("a1b2c3-vendor-some-model"));
    assert!(name.chars().all(|c| c.is_ascii_alphanumeric() || c == '-'));
}
