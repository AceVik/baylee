use super::*;

fn setup() -> (tempfile::TempDir, Value) {
    let dir = tempfile::tempdir().unwrap();
    let config = json!({"poll_seconds":1,"training":{"root":dir.path().join("run"),"controller":{"pid":1234,"start_ticks":567,"boot_id":"boot"},"round_floor":9}});
    files::atomic_json(&dir.path().join("config.json"), &config).unwrap();
    (dir, config)
}

#[test]
fn archived_identity_token_is_unchanged() {
    assert_eq!(token(&json!({"boot_id":"ebf55ae5-05a2-41fc-a994-e5da27268ced","pid":1_161_477,"start_ticks":5_439_662})).unwrap(),"49efb950e5b82472");
}

#[test]
fn complete_rounds_are_recorded_once_and_said_once() {
    let (dir, config) = setup();
    let root = dir.path();
    let run = root.join("run");
    files::atomic_json(
        &run.join("rounds/round-0009/summary.json"),
        &json!({"round":9,"completed_unix":12.0,"mixed_stage":{"model":"checkpoint"}}),
    )
    .unwrap();
    files::atomic_json(&run.join("status.json"), &json!({"phase":"training"})).unwrap();
    let owner = identity(&config["training"]["controller"]).unwrap();
    let current = |_| Some(owner.clone());
    let said = check_with(root, 100.0, current).unwrap();
    assert!(said.starts_with("checked; recorded: "), "{said}");
    let state = files::read_json(&root.join("state.json")).unwrap();
    assert!(state["pending"].as_object().unwrap().is_empty());
    let id = state["recorded"]
        .as_object()
        .unwrap()
        .keys()
        .next()
        .unwrap()
        .clone();
    assert!(said.contains(&id), "{said}");
    assert_eq!(state["recorded"][&id]["at"], 100.0);
    assert_eq!(check_with(root, 163.0, current).unwrap(), "checked");
    let again = files::read_json(&root.join("state.json")).unwrap();
    assert_eq!(again["recorded"].as_object().unwrap().len(), 1);
}

#[test]
fn recycled_pid_and_corrupt_ledgers_never_hide_failure_or_record_it_twice() {
    let (dir, _) = setup();
    let root = dir.path();
    let wrong = |_| {
        Some(Identity {
            pid: 1234,
            start_ticks: 999,
            boot_id: "boot".into(),
        })
    };
    assert_eq!(check_with(root, 100.0, wrong).unwrap(), "checked");
    let said = check_with(root, 102.0, wrong).unwrap();
    assert!(said.contains("exited"), "{said}");
    assert_eq!(check_with(root, 104.0, wrong).unwrap(), "checked");
    files::atomic_json(&root.join("state.json"), &json!({"delivered":[]})).unwrap();
    assert!(check_with(root, 200.0, wrong).is_err());
}

#[test]
fn owner_stop_and_future_quota_hold_are_not_training_restarts() {
    let (dir, mut config) = setup();
    config.as_object_mut().unwrap().remove("training");
    config["training_stopped_by_owner"] = json!({"phase":"stopped"});
    config["flash_probe"] = json!({"root":dir.path().join("probe"),"not_before_unix":1000.0});
    files::atomic_json(&dir.path().join("config.json"), &config).unwrap();
    check_with(dir.path(), 100.0, |_| None).unwrap();
    let state = files::read_json(&dir.path().join("state.json")).unwrap();
    assert!(state["observed"].as_object().unwrap().is_empty());
}
