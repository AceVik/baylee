use super::*;

fn lease() -> Lease {
    Lease::new(
        uuid::Uuid::now_v7().to_string(),
        1,
        12345,
        BearerDigest::from_secret(&"e".repeat(64)),
        Instant::now(),
        Instant::now() + Duration::from_hours(4),
    )
}

#[tokio::test]
async fn an_unsettled_enrollment_retires_its_worker() {
    let lease = lease();
    let pending = EnrollmentAttempt {
        lease: &lease,
        settled: false,
    };
    drop(pending);
    tokio::time::timeout(Duration::from_secs(1), lease.revoked())
        .await
        .unwrap();
}

#[tokio::test]
async fn rejecting_an_enrollment_body_keeps_the_invitation_available() {
    let lease = lease();
    let token = "e".repeat(64);
    let request = Request::builder()
        .header(header::AUTHORIZATION, format!("Bearer {token}"))
        .body(Body::from("unexpected body"))
        .unwrap();
    let response = lease
        .forward(&client(), &Semaphore::new(1), request, Route::Enroll)
        .await;
    assert_eq!(response.status(), StatusCode::PAYLOAD_TOO_LARGE);
    assert!(!*lease.revoked.borrow());
    assert!(lease.accepts(Route::Enroll, &token));
}

#[tokio::test]
async fn an_unused_credential_expires_at_the_first_call_deadline() {
    let mut lease = lease();
    let start = Instant::now() - baylee_mcp::http::ENROLLMENT_WINDOW;
    lease.first_use = EnrollmentWindow::new(start, lease.until);
    let token = "a".repeat(64);
    let body = serde_json::json!({"access_token": token});
    assert!(lease.remember(&serde_json::to_vec(&body).unwrap()));
    tokio::time::timeout(Duration::from_secs(1), lease.retired())
        .await
        .unwrap();
    assert!(*lease.revoked.borrow());
}

#[tokio::test]
async fn a_confirmed_client_holds_the_seat_until_withdrawal_or_lease_expiry() {
    let mut lease = lease();
    let start = Instant::now() - baylee_mcp::http::ENROLLMENT_WINDOW;
    lease.first_use = EnrollmentWindow::new(start, lease.until);
    assert!(lease.first_use.confirm(start));
    assert!(
        tokio::time::timeout(Duration::from_millis(10), lease.retired())
            .await
            .is_err()
    );
    assert!(!*lease.revoked.borrow());
}
