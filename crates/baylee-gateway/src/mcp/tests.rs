use super::*;

const TEST_TOKEN: &str = "0123456789abcdef0123456789abcdef0123456789abcdef0123456789abcdef";
const WRONG_TOKEN: &str = "123456789abcdef0123456789abcdef0123456789abcdef0123456789abcdef0";

#[test]
fn separate_operator_credentials_expire_at_the_exact_boundary() {
    let digest = auth::token_hash(TEST_TOKEN);
    let read = |expiry: Option<&str>, console, other: &[Option<&str>]| {
        OperatorSettings::read(Some(&digest), expiry, console, other)
    };
    let settings = read(Some("100"), true, &[Some(WRONG_TOKEN)])
        .unwrap()
        .unwrap();
    assert_eq!(
        settings.admitted_for(TEST_TOKEN, Duration::from_millis(99_995)),
        Some(Duration::from_millis(5))
    );
    assert!(
        settings
            .admitted_for(TEST_TOKEN, Duration::from_secs(100))
            .is_none()
    );
    assert!(
        settings
            .admitted_for(WRONG_TOKEN, Duration::from_secs(99))
            .is_none()
    );
    assert!(
        settings
            .admitted_for("invalid", Duration::from_secs(99))
            .is_none()
    );
    assert!(read(None, true, &[Some(TEST_TOKEN)]).is_err());
    assert!(read(None, false, &[]).is_err());
    assert!(read(Some("0"), true, &[]).is_err());
    assert!(OperatorSettings::read(None, Some("10"), true, &[]).is_err());
    assert!(
        OperatorSettings::read(None, None, false, &[])
            .unwrap()
            .is_none()
    );
    assert!(OperatorSettings::read(Some("invalid"), None, true, &[]).is_err());
}

#[test]
fn statistics_keep_fixed_buckets_and_explicit_empty_percentiles() {
    let measurements = Measurements::default();
    let empty = serde_json::to_value(measurements.snapshot()).unwrap();
    assert_eq!(empty["tools"][0]["p50_upper_ms"], serde_json::Value::Null);
    for _ in 0..98 {
        measurements.tool(Operation::Lobby, true, Duration::from_micros(1100), 2, 12);
    }
    measurements.tool(Operation::Lobby, false, Duration::from_millis(100), 3, 0);
    measurements.tool(Operation::Lobby, false, Duration::from_secs(6), 4, 0);
    measurements.endpoint(EndpointEvent::UnknownTool);
    let value = serde_json::to_value(measurements.snapshot()).unwrap();
    assert_eq!(value["endpoint"]["unknown_tool_calls"], 1);
    let lobby = &value["tools"][0];
    assert_eq!(lobby["name"], "gateway_lobby_stats");
    assert_eq!(lobby["ok"], 98);
    assert_eq!(lobby["rejected"], 2);
    assert_eq!(lobby["argument_bytes"], 203);
    assert_eq!(lobby["result_bytes"], 1176);
    assert_eq!(lobby["p50_upper_ms"], 2);
    assert_eq!(lobby["p95_upper_ms"], 2);
    assert_eq!(lobby["p99_upper_ms"], 100);
    assert_eq!(lobby["latency_bucket_counts"][12], 1);
}
