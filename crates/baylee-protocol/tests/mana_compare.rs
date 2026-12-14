//! The comparison channel's contract (`mana_compare`,
//! `MANA-CLIENT-TESTPLAN.md` J5): a batch the bounds keep is taken, each
//! bound refuses on its own, an unknown field does not read, and the largest
//! batch the bounds keep fits the body bound.

use std::collections::BTreeMap;

use baylee_protocol::mana::Client;
use baylee_protocol::mana_compare::{
    Batch, CONTRACT, Counts, MAX_BATCH_BYTES, MAX_BATCHES_PER_SEAT, MAX_MODEL, MAX_SAMPLE_BYTES,
    MAX_SAMPLES, MAX_SAMPLES_BYTES, MAX_SAMPLES_PER_SEAT, MODES, encode,
};

/// A sample of `len` bytes behind the magic.
fn sample(len: usize) -> String {
    let mut bytes = b"MCS1".to_vec();
    bytes.resize(len, 0xa5);
    encode(&bytes)
}

/// A batch the bounds keep: one sample, a few counts.
fn valid() -> Batch {
    Batch {
        contract: CONTRACT.into(),
        client: Client {
            build: "0.3.4-test".into(),
            planner: "mana-net".into(),
            planner_revision: 1,
            input: None,
            autopay_default: None,
            rating: None,
        },
        model: "bmn2-w64r2-41736a02615aed96".into(),
        mode: "net".into(),
        format: Some(0),
        seat: 1,
        seats: 4,
        counts: Counts {
            decisions: 12,
            compared: 10,
            disagreements: 2,
            played_net: 11,
            fallbacks: 1,
            samples_dropped: 0,
            outside: BTreeMap::from([("search_cut".into(), 2)]),
        },
        samples: vec![sample(400)],
    }
}

/// J5: the constants.
#[test]
fn the_bounds_are_the_plans() {
    assert_eq!(CONTRACT, "mana_compare_v1");
    assert_eq!(MAX_SAMPLES, 8);
    assert_eq!(MAX_SAMPLE_BYTES, 3072);
    assert_eq!(MAX_MODEL, 64);
    assert_eq!(MAX_BATCH_BYTES, 48 * 1024);
    assert_eq!(MAX_SAMPLES_BYTES, 24 * 1024);
    assert_eq!(MAX_BATCHES_PER_SEAT, 40);
    assert_eq!(MAX_SAMPLES_PER_SEAT, 200);
    assert_eq!(MODES, ["net", "heuristic"]);
}

/// A case of a spoilt batch: its name and how it is spoilt.
type Case = (&'static str, fn(&mut Batch));

/// J5: a valid batch is taken; each case of the plan is refused.
#[test]
fn every_bound_refuses_on_its_own() {
    assert_eq!(valid().check(), Ok(()));
    let mut heuristic = valid();
    heuristic.mode = "heuristic".into();
    assert_eq!(heuristic.check(), Ok(()));
    let mut counts_only = valid();
    counts_only.samples.clear();
    assert_eq!(counts_only.check(), Ok(()), "counts and no sample");
    let mut samples_only = valid();
    samples_only.counts = Counts::default();
    assert_eq!(samples_only.check(), Ok(()), "a sample and no counts");

    let cases: [Case; 11] = [
        ("another contract", |b| {
            b.contract = "mana_compare_v2".into();
        }),
        ("nine samples", |b| b.samples = vec![sample(100); 9]),
        ("a sample over 3072 bytes", |b| {
            b.samples = vec![sample(MAX_SAMPLE_BYTES + 1)];
        }),
        ("a sample without its magic", |b| {
            b.samples = vec![encode(&[0x4d, 0x43, 0x53, 0x32, 0, 0])];
        }),
        ("a sample that is not base64", |b| {
            b.samples = vec!["MCS1!!not base64".into()];
        }),
        ("a model over 64", |b| b.model = "m".repeat(MAX_MODEL + 1)),
        ("a mode of none", |b| b.mode = "planner".into()),
        ("a seat past the seats", |b| b.seat = b.seats),
        ("seventeen seats", |b| {
            b.seats = 17;
            b.seat = 0;
        }),
        ("nothing said", |b| {
            b.samples.clear();
            b.counts = Counts::default();
        }),
        ("over 48 KiB", |b| {
            b.samples = vec![sample(MAX_SAMPLE_BYTES); MAX_SAMPLES];
            b.client.build = "b".repeat(MAX_BATCH_BYTES);
        }),
    ];
    for (case, make) in cases {
        let mut batch = valid();
        make(&mut batch);
        if case == "over 48 KiB" {
            let json = serde_json::to_vec(&batch).expect("a batch serializes");
            assert!(json.len() > MAX_BATCH_BYTES, "{case}: {} bytes", json.len());
        }
        assert!(batch.check().is_err(), "{case} is taken");
    }
    // The base64 of a sample at the bound is taken.
    let mut at_the_bound = valid();
    at_the_bound.samples = vec![sample(MAX_SAMPLE_BYTES)];
    assert_eq!(at_the_bound.check(), Ok(()));
}

/// J5: the largest batch every other bound keeps serializes within the body
/// bound, so `check` needs no size clause of its own and the gateway's 413
/// refuses only what `check` would.
#[test]
fn the_largest_batch_fits_the_body_bound() {
    let mut batch = valid();
    batch.client.build = "b".repeat(baylee_protocol::mana::MAX_BUILD);
    batch.client.planner = "p".repeat(64);
    batch.client.planner_revision = u32::MAX;
    batch.client.rating = Some(baylee_protocol::mana::Rating {
        format: "f".repeat(32),
        elo: i32::MIN,
        games: Some(u32::MAX),
    });
    batch.client.autopay_default = Some(false);
    batch.client.input = Some(baylee_protocol::mana::Device::Keyboard);
    batch.model = "m".repeat(MAX_MODEL);
    batch.mode = "heuristic".into();
    batch.format = Some(u8::MAX);
    batch.seats = 16;
    batch.seat = 15;
    batch.counts = Counts {
        decisions: u32::MAX,
        compared: u32::MAX,
        disagreements: u32::MAX,
        played_net: u32::MAX,
        fallbacks: u32::MAX,
        samples_dropped: u32::MAX,
        outside: (0..32).map(|at| (format!("{at:0>32}"), u32::MAX)).collect(),
    };
    batch.samples = vec![sample(MAX_SAMPLE_BYTES); MAX_SAMPLES];
    assert_eq!(batch.check(), Ok(()));
    let json = serde_json::to_vec(&batch).expect("a batch serializes");
    assert!(
        json.len() <= MAX_BATCH_BYTES,
        "{} bytes, over the {MAX_BATCH_BYTES} the body may have",
        json.len()
    );
}

/// J5: an unknown field, in the batch or in its counts, does not read.
#[test]
fn an_unknown_field_does_not_read() {
    let json = serde_json::to_value(valid()).expect("a batch serializes");
    let back: Batch = serde_json::from_value(json.clone()).expect("a batch reads back");
    assert_eq!(back, valid());
    let mut extra = json.clone();
    extra["account"] = "someone".into();
    assert!(serde_json::from_value::<Batch>(extra).is_err());
    let mut deep = json;
    deep["counts"]["deck"] = "a list".into();
    assert!(serde_json::from_value::<Batch>(deep).is_err());
}

/// J4, the batch half: a batch has no field for an account, a name, a deck
/// or a text of the player's.
#[test]
fn a_batch_names_no_player() {
    let json = serde_json::to_value(valid()).expect("a batch serializes");
    let mut fields: Vec<&str> = json
        .as_object()
        .expect("an object")
        .keys()
        .map(String::as_str)
        .collect();
    fields.sort_unstable();
    assert_eq!(
        fields,
        [
            "client", "contract", "counts", "format", "mode", "model", "samples", "seat", "seats"
        ]
    );
}
