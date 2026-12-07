use super::*;
use tokio::sync::oneshot;

fn lease(until: Instant) -> Arc<proxy::Lease> {
    Arc::new(proxy::Lease::new(
        Uuid::now_v7().to_string(),
        1,
        12345,
        BearerDigest::from_secret(&"e".repeat(64)),
        Instant::now(),
        until,
    ))
}

#[test]
fn both_authority_fields_must_agree_with_the_configured_origin() {
    let executable = std::env::current_exe().unwrap().into_os_string();
    let peer = "127.0.0.1:12345".parse::<SocketAddr>().unwrap();
    let hosted = Hosted::configured(Some(executable), Some("https://seat.test"), peer)
        .unwrap()
        .unwrap();
    let request = |target: &str, host: Option<&str>| {
        let mut builder = Request::builder().uri(target).extension(ConnectInfo(peer));
        if let Some(host) = host {
            builder = builder.header(header::HOST, host);
        }
        builder.body(axum::body::Body::empty()).unwrap()
    };

    assert!(hosted.addressed(&request("/mcp/seat/x", Some("seat.test"))));
    assert!(hosted.addressed(&request("https://seat.test/mcp/seat/x", None)));
    assert!(!hosted.addressed(&request("/mcp/seat/x", None)));
    assert!(!hosted.addressed(&request("https://other.test/mcp/seat/x", Some("seat.test"))));
    assert!(!hosted.addressed(&request("https://seat.test/mcp/seat/x", Some("other.test"))));
}

#[tokio::test]
async fn abandoning_an_invitation_retires_its_worker() {
    let lease = lease(Instant::now() + Duration::from_secs(30));
    let (send, receive) = oneshot::channel();
    let invitation = Some(Invitation {
        mcp_url: String::new(),
        enrollment_url: String::new(),
        enrollment_token: String::new(),
        enroll_within_secs: 120,
    });
    assert!(
        send.send(Launched {
            lease: lease.clone(),
            invitation
        })
        .is_ok()
    );
    drop(receive);
    tokio::time::timeout(Duration::from_secs(1), lease.revoked())
        .await
        .unwrap();
}

#[tokio::test]
async fn reaching_the_lifetime_limit_retires_the_worker() {
    let lease = lease(Instant::now());
    tokio::time::timeout(Duration::from_secs(1), lease.retired())
        .await
        .unwrap();
    tokio::time::timeout(Duration::from_secs(1), lease.revoked())
        .await
        .unwrap();
}
