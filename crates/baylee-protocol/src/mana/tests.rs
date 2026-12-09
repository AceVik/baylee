use super::*;

fn step(source: u32) -> Step {
    Step {
        source,
        tap: TapWay::Intrinsic,
        color: None,
        second: None,
    }
}

fn source(id: u32) -> Source {
    Source {
        id,
        card: Some(Card {
            index: 801,
            face: 0,
        }),
        tap: TapWay::Intrinsic,
        colors: "G".to_owned(),
        amount: 1,
        bundle: false,
        priced: false,
        snow: false,
        dear: None,
        converter: None,
        bonus: String::new(),
        fodder: None,
        preserve: 0,
    }
}

fn payment() -> Payment {
    Payment {
        id: 0,
        t: 81_234,
        paying: Paying {
            what: Paid::Spell,
            object: Some(412),
            card: Some(Card {
                index: 9123,
                face: 0,
            }),
            mode: None,
            ability: None,
        },
        route: Route::TapFirst,
        offered: Offered::Castable,
        after_n: Some(118),
        cost: "{1}{G}".to_owned(),
        pool: [0; 6],
        life: 17,
        own_turn: true,
        suggestion: vec![step(51), step(52)],
        sources: vec![source(51), source(52), source(60)],
        hand: vec![Card {
            index: 4410,
            face: 0,
        }],
        taps: vec![
            Tap {
                step: step(51),
                how: How::Plan,
                n: Some(119),
            },
            Tap {
                step: Step {
                    color: Some(Color::G),
                    ..step(60)
                },
                how: How::Hand,
                n: Some(120),
            },
        ],
        struck: vec![52],
        paid_n: Some([119, 121]),
        result: Outcome::TakenChanged,
        times: Times {
            first_touch: Some(900),
            pay: Some(2_210),
            first_tap: Some(2_250),
            done: Some(2_290),
        },
        events: vec![
            Event {
                dt: 0,
                what: Happened::Shown,
            },
            Event {
                dt: 900,
                what: Happened::Strike { source: 52 },
            },
            Event {
                dt: 2_250,
                what: Happened::Sent {
                    action: Sent::Tap,
                    source: Some(51),
                },
            },
            Event {
                dt: 2_270,
                what: Happened::Applied {
                    n: 119,
                    by: By::Seat,
                },
            },
        ],
    }
}

fn batch() -> Batch {
    Batch {
        contract: CONTRACT.to_owned(),
        seat: 1,
        from: 0,
        client: Client {
            build: "0.3.4-beta.o1+build.8501 (abcdef0123)".to_owned(),
            planner: "manaplan".to_owned(),
            planner_revision: 1,
            input: Some(Device::Pointer),
            autopay_default: Some(true),
            rating: None,
        },
        lines: vec![
            Line::Payment(Box::new(payment())),
            Line::Stray(Stray {
                t: 90_210,
                step: Step {
                    color: Some(Color::R),
                    ..step(77)
                },
                n: Some(131),
            }),
        ],
    }
}

/// The wire shape the training side reads (posted on #574): a payment is
/// `kind: payment` with `for`, a tap is its step flattened beside `how` and
/// `n`, an event is `dt` beside `e`, a colour is its letter.
#[test]
fn a_batch_is_written_in_the_shape_the_training_side_reads() {
    let json = serde_json::to_value(batch()).expect("serializes");
    let payment = &json["lines"][0];
    assert_eq!(payment["kind"], "payment");
    assert_eq!(payment["for"]["what"], "spell");
    assert_eq!(payment["for"]["object"], 412);
    assert!(
        payment["for"].get("mode").is_none(),
        "an absent mode is left out"
    );
    assert_eq!(payment["route"], "tap_first");
    assert_eq!(payment["taps"][1]["source"], 60);
    assert_eq!(payment["taps"][1]["color"], "G");
    assert_eq!(payment["taps"][1]["how"], "hand");
    assert_eq!(payment["taps"][1]["n"], 120);
    assert_eq!(payment["sources"][0]["tap"], "intrinsic");
    assert_eq!(payment["paid_n"], serde_json::json!([119, 121]));
    assert_eq!(payment["result"], "taken_changed");
    assert_eq!(payment["events"][1]["e"], "strike");
    assert_eq!(payment["events"][1]["source"], 52);
    assert_eq!(payment["events"][3]["e"], "applied");
    assert_eq!(payment["events"][3]["by"], "seat");
    let stray = &json["lines"][1];
    assert_eq!(stray["kind"], "stray");
    assert_eq!(stray["color"], "R");
    assert_eq!(stray["n"], 131);
    let ability = serde_json::to_value(TapWay::Ability(2)).unwrap();
    assert_eq!(ability, serde_json::json!({"ability": 2}));
    let back: Batch = serde_json::from_value(json).expect("reads back");
    assert_eq!(back, batch());
}

/// A batch of its shape and bounds passes; the contract, the bounds, the
/// texts and the struck sources are each held.
#[test]
fn a_batch_is_held_to_its_contract_and_bounds() {
    assert_eq!(batch().check(), Ok(()));
    let unfit = |change: fn(&mut Batch)| {
        let mut batch = batch();
        change(&mut batch);
        batch.check().err()
    };
    assert_eq!(
        unfit(|b| b.contract = "mana_payment_v0".into()),
        Some(Unfit::Contract)
    );
    assert_eq!(unfit(|b| b.lines.clear()), Some(Unfit::TooMany));
    assert_eq!(
        unfit(|b| b.lines = vec![b.lines[1].clone(); MAX_LINES + 1]),
        Some(Unfit::TooMany)
    );
    assert_eq!(
        unfit(|b| b.from = MAX_STREAM_LINES - 1),
        Some(Unfit::TooLong),
        "two lines from the last place"
    );
    assert_eq!(unfit(|b| b.client.build = String::new()), Some(Unfit::Text));
    assert_eq!(
        unfit(|b| b.client.build = "x\u{7}".into()),
        Some(Unfit::Text)
    );
    let payment_unfit = |change: fn(&mut Payment)| {
        let mut batch = batch();
        if let Line::Payment(payment) = &mut batch.lines[0] {
            change(payment);
        }
        batch.check().err()
    };
    assert_eq!(
        payment_unfit(|p| p.cost = "{1}{G} or so".into()),
        Some(Unfit::Text)
    );
    assert_eq!(
        payment_unfit(|p| p.sources[0].colors = "GQ".into()),
        Some(Unfit::Color)
    );
    assert_eq!(
        payment_unfit(|p| p.struck.push(999)),
        Some(Unfit::NoSuchSource)
    );
    assert_eq!(
        payment_unfit(|p| p.events = vec![p.events[0]; MAX_EVENTS + 1]),
        Some(Unfit::TooMany)
    );
}

/// A field the contract does not name refuses the batch rather than
/// passing through into the store: what the gateway keeps is only what the
/// contract says.
#[test]
fn a_field_outside_the_contract_refuses_the_batch() {
    let mut json = serde_json::to_value(batch()).unwrap();
    json["lines"][0]["player"] = "Alice".into();
    assert!(serde_json::from_value::<Batch>(json).is_err());
    let mut json = serde_json::to_value(batch()).unwrap();
    json["client"]["name"] = "Alice".into();
    assert!(serde_json::from_value::<Batch>(json).is_err());
    let mut json = serde_json::to_value(batch()).unwrap();
    json["lines"][1]["kind"] = "chat".into();
    assert!(serde_json::from_value::<Batch>(json).is_err());
}

/// The route a client posts to and the pattern the gateway serves are the
/// same path.
#[test]
fn the_route_and_its_pattern_agree() {
    assert_eq!(path("{game}"), ROUTE);
    assert_eq!(path("0193"), "/games/0193/mana");
}
