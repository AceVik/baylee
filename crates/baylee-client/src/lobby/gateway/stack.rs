//! The shortcut to a local stack's world, on a developer's computer.

pub(in crate::lobby) fn stack_gateway(configured: &str) -> Option<String> {
    // PLATFORM(browser, mobile): a stack on this computer is a desktop developer's.
    if !cfg!(all(
        debug_assertions,
        not(any(
            test,
            target_arch = "wasm32",
            target_os = "android",
            target_os = "ios"
        ))
    )) {
        return None;
    }
    local_world(
        configured,
        std::env::var("BAYLEE_DEV_WORLD_GATEWAY").ok().as_deref(),
    )
}

fn local_world(configured: &str, launch: Option<&str>) -> Option<String> {
    let port = configured
        .strip_prefix("http://127.0.0.1:")?
        .parse::<u16>()
        .ok()?;
    (port != 0 && launch == Some(configured) && configured == format!("http://127.0.0.1:{port}"))
        .then(|| configured.to_owned())
}

#[test]
fn world_shortcut_requires_the_exact_local_stack_origin() {
    let local = "http://127.0.0.1:28779";
    assert_eq!(local_world(local, Some(local)).as_deref(), Some(local));
    assert_eq!(local_world(local, None), None);
    assert_eq!(local_world(local, Some("http://127.0.0.1:28766")), None);
    for bad in [
        "https://example.org",
        "http://127.0.0.1:0",
        "http://127.0.0.1:80@other",
        "http://127.0.0.1:80/extra",
    ] {
        assert_eq!(local_world(bad, Some(bad)), None);
    }
}
