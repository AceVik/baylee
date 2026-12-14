//! Synthetic credentials only. No process environment, DNS or network access.
use super::{ENDPOINT, Key, keychain_value};
use crate::{Limits, Model, Service, exchange};
use hyper_util::rt::TokioIo;
use serde_json::{Value, json};
use tokio::io::{AsyncBufReadExt, AsyncWriteExt, BufReader, duplex};

const FLASH: &str = "deepseek:deepseek-flash";
const PRO: &str = "deepseek:deepseek-v4-pro";

fn synthetic() -> String {
    "x".repeat(32)
}

fn selected(name: &str) -> Model {
    Model::configure(name.into(), || Key::new(synthetic())).unwrap()
}

#[test]
fn only_exact_remote_selections_read_credentials() {
    for name in [FLASH, PRO] {
        assert!(Model::is_deepseek(name));
        assert!(Model::local(name.into()).is_none());
        assert!(selected(name).is_remote());
        assert!(Model::configure(name.into(), || Key::read(false, || panic!(), || None)).is_err());
    }
    for name in [
        "deepseek:",
        "deepseek:other",
        "deepseek:deepseek-flash ",
        "deepseek:deepseek-v4-pro/other",
        "DeepSeek:deepseek-flash",
        "deepseek:https://example.invalid",
    ] {
        assert!(!Model::is_deepseek(name));
        assert!(Model::configure(name.into(), || panic!("unexpected lookup")).is_err());
    }
    for name in ["deepseek-r1:8b", "lmstudio:deepseek-ai/model", "test"] {
        assert!(!Model::is_deepseek(name));
        let model = Model::configure(name.into(), || panic!("unexpected lookup")).unwrap();
        assert!(!model.is_remote());
    }
}

#[test]
fn malformed_credentials_fail_before_a_request() {
    for bad in [
        String::new(),
        "too-short".to_owned(),
        "x".repeat(513),
        format!("{}\n", synthetic()),
        format!("Bearer {}", synthetic()),
        format!("{}\r\nHost: localhost", synthetic()),
    ] {
        assert!(Model::configure(FLASH.into(), || Key::new(bad)).is_err());
    }
}

#[test]
fn keychain_is_exclusive_and_discards_failed_output() {
    let lookup = || keychain_value(true, format!("{}\n", synthetic()).into_bytes());
    assert!(Key::read(true, lookup, || panic!("unexpected env fallback")).is_ok());
    assert!(Key::read(true, || None, || panic!("unexpected env fallback")).is_err());
    assert!(
        Key::read(
            false,
            || panic!("unexpected Keychain access"),
            || Some(synthetic())
        )
        .is_ok()
    );
    assert!(keychain_value(false, synthetic().into_bytes()).is_none());
    assert!(keychain_value(true, vec![0xff]).is_none());
    assert!(
        Key::new(keychain_value(true, format!("{}\n\n", synthetic()).into_bytes()).unwrap())
            .is_err()
    );
}

#[test]
fn fixed_origin_sensitive_bearer_and_schema_stay_separate() {
    assert_eq!(ENDPOINT, "https://api.deepseek.com/chat/completions");
    let limits = Limits {
        envelope: 2048,
        output: 512,
        tokens: 128,
        seconds: 1,
    };
    for (name, id) in [(FLASH, "deepseek-flash"), (PRO, "deepseek-v4-pro")] {
        let model = selected(name);
        let Service::DeepSeek(ref key) = model.service else {
            panic!()
        };
        let schema = json!({"type":"object","required":["quests"]});
        let bytes = model.body("Write", "Draft", &schema, limits).unwrap();
        assert!(!String::from_utf8_lossy(&bytes).contains(&synthetic()));
        let body: Value = serde_json::from_slice(&bytes).unwrap();
        assert_eq!(body["model"], id);
        assert_eq!(body["stream"], false);
        assert_eq!(body["max_tokens"], limits.tokens);
        assert_eq!(body["thinking"]["type"], "disabled");
        assert_eq!(body["response_format"]["type"], "json_object");
        assert_eq!(body["messages"][0]["role"], "system");
        let system = body["messages"][0]["content"].as_str().unwrap();
        assert!(system.contains("JSON"));
        assert!(system.contains(&schema.to_string()));
        assert_eq!(
            body["messages"][1],
            json!({"role":"user","content":"Draft"})
        );
        let request = key.request(bytes).unwrap();
        assert_eq!(request.method(), "POST");
        assert_eq!(request.headers()["host"], "api.deepseek.com");
        assert_eq!(request.uri(), "/chat/completions");
        let auth = &request.headers()["authorization"];
        assert!(auth.is_sensitive());
        assert!(auth.as_bytes() == format!("Bearer {}", synthetic()).as_bytes());
        assert!(
            model
                .body("Write", &"\"".repeat(1024), &schema, limits)
                .is_none()
        );
    }
}

#[test]
fn one_complete_bounded_json_object_is_required() {
    let model = selected(FLASH);
    let decode = |payload: Value| model.decode(payload.to_string().as_bytes(), 8);
    let choice = json!({"finish_reason":"stop","message":{"content":"{}"}});
    assert_eq!(decode(json!({"choices":[choice]})).as_deref(), Some("{}"));
    assert!(decode(json!({"choices":[choice,choice]})).is_none());
    assert!(decode(json!({"choices":[{"message":{"content":"{}"}}]})).is_none());
    for (reason, content) in [
        ("length", "{}"),
        ("content_filter", "{}"),
        ("stop", "[]"),
        ("stop", "incomplete"),
        ("stop", "       {}"),
    ] {
        let payload = json!({"choices":[{"finish_reason":reason,"message":{"content":content}}]});
        assert!(decode(payload).is_none());
    }
}

#[tokio::test]
async fn authenticated_exchange_rejects_redirects_and_caps_chunked_replies() {
    let key = Key::new(synthetic()).unwrap();
    for (status, limit, accepted) in [
        ("200 OK", 4, true),
        ("200 OK", 3, false),
        (
            "307 Temporary Redirect\r\nLocation: https://example.invalid",
            4,
            false,
        ),
        ("429 Too Many Requests", 4, false),
    ] {
        let (client, server) = duplex(1024);
        let reply = async move {
            let mut reader = BufReader::new(server);
            let mut line = String::new();
            loop {
                line.clear();
                assert_ne!(reader.read_line(&mut line).await.unwrap(), 0);
                if line == "\r\n" {
                    break;
                }
            }
            let response = format!(
                "HTTP/1.1 {status}\r\nTransfer-Encoding: chunked\r\nConnection: close\r\n\r\n\
                 2\r\nab\r\n2\r\ncd\r\n0\r\n\r\n"
            );
            reader
                .get_mut()
                .write_all(response.as_bytes())
                .await
                .unwrap();
        };
        let request = key.request(Vec::new()).unwrap();
        let (response, ()) = tokio::join!(exchange(TokioIo::new(client), request, limit), reply);
        assert_eq!(response.as_deref(), accepted.then_some(&b"abcd"[..]));
    }
}
