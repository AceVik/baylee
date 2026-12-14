//! Both provider protocols run against an isolated loopback fixture.
use super::*;
use tokio::{
    io::{AsyncBufReadExt, AsyncReadExt, AsyncWriteExt, BufReader},
    net::TcpListener,
};

async fn listener(name: &str) -> (TcpListener, Model) {
    let socket = TcpListener::bind((Ipv4Addr::LOCALHOST, 0)).await.unwrap();
    let mut model = Model::local(name.to_owned()).unwrap();
    let port = socket.local_addr().unwrap().port();
    model.service = match model.service {
        Service::Ollama(_) => Service::Ollama(port),
        Service::Studio(_) => Service::Studio(port),
        Service::DeepSeek(_) => unreachable!(),
    };
    (socket, model)
}

async fn mock(listener: &TcpListener, path: &str, status: &str, payload: &str) -> Value {
    let (stream, _) = listener.accept().await.unwrap();
    let mut input = BufReader::new(stream);
    let mut header = String::new();
    input.read_line(&mut header).await.unwrap();
    assert_eq!(header, format!("POST {path} HTTP/1.1\r\n"));
    let mut size = None;
    loop {
        header.clear();
        assert_ne!(input.read_line(&mut header).await.unwrap(), 0);
        if header == "\r\n" {
            break;
        }
        assert!(!header.to_ascii_lowercase().starts_with("authorization:"));
        if let Some(len) = header.to_ascii_lowercase().strip_prefix("content-length: ") {
            size = Some(len.trim().parse::<usize>().unwrap());
        }
    }
    let mut body = vec![0; size.unwrap()];
    input.read_exact(&mut body).await.unwrap();
    let reply = format!(
        "HTTP/1.1 {status}\r\nContent-Type: application/json\r\nConnection: close\r\nContent-Length: {}\r\n\r\n{payload}",
        payload.len()
    );
    input.get_mut().write_all(reply.as_bytes()).await.unwrap();
    serde_json::from_slice(&body).unwrap()
}

async fn exchange(name: &str, path: &str, status: &str, payload: Value) -> (Value, Option<String>) {
    let (socket, model) = listener(name).await;
    let raw = payload.to_string();
    timeout(Duration::from_secs(3), async {
        tokio::join!(
            mock(&socket, path, status, &raw),
            model.plan("Write JSON", "One chapter", json!({"type":"object"})),
        )
    })
    .await
    .unwrap()
}

#[test]
fn endpoints_are_fixed_and_aliases_cannot_select_a_path_or_cloud() {
    for invalid in [
        "",
        "./story",
        "a:b:c",
        "cloud",
        "story:Cloud",
        "https://example.test",
        "lmstudio:",
        "one/alias",
        "lmstudio:/alias",
        "lmstudio:../alias",
        "lmstudio:one/alias/third",
        "lmstudio:one//alias",
        "lmstudio:one/alias:cloud",
        "lmstudio:@other",
        "lmstudio:remote:cloud",
        "lmstudio:..",
        "lmstudio:a b",
        "lmstudio:a\n",
        &"x".repeat(97),
    ] {
        assert!(Model::local(invalid.into()).is_none());
    }
    assert!(matches!(
        Model::local("example-model:1.5b".into()).unwrap().service,
        Service::Ollama(11434)
    ));
    assert!(matches!(
        Model::local("lmstudio:baylee-story".into())
            .unwrap()
            .service,
        Service::Studio(1234)
    ));
}

#[tokio::test]
async fn studio_strips_the_prefix_and_sends_a_strict_json_schema() {
    let payload =
        json!({"choices":[{"finish_reason":"stop","message":{"role":"assistant","content":"{}"}}]});
    let (request, result) = exchange(
        "lmstudio:publisher/baylee-story",
        "/v1/chat/completions",
        "200 OK",
        payload,
    )
    .await;
    assert_eq!(result.as_deref(), Some("{}"));
    assert_eq!(request["model"], "publisher/baylee-story");
    assert_eq!(request["ttl"], 900);
    assert_eq!(request["stream"], false);
    assert_eq!(request["messages"][0]["role"], "system");
    assert_eq!(request["messages"][1]["content"], "One chapter");
    assert_eq!(request["response_format"]["type"], "json_schema");
    assert_eq!(request["response_format"]["json_schema"]["strict"], true);
    assert_eq!(
        request["response_format"]["json_schema"]["schema"]["type"],
        "object"
    );
    assert_eq!(request["max_tokens"], 3072);
}

#[tokio::test]
async fn ollama_requires_a_complete_bounded_json_object_without_redirects() {
    let payload = json!({"done":true,"response":"{}"});
    let (request, result) = exchange("test", "/api/generate", "200 OK", payload.clone()).await;
    assert_eq!(result.as_deref(), Some("{}"));
    assert_eq!(request["format"]["type"], "object");
    assert_eq!(request["prompt"], "One chapter");
    assert_eq!(request["stream"], false);
    let redirect = "302 Found\r\nLocation: /another";
    for (status, reply) in [
        (redirect, payload),
        ("200 OK", json!({"done":false,"response":"{}"})),
        ("200 OK", json!({"done":true,"response":"This is not JSON"})),
        ("200 OK", json!({"done":true,"response":"[]"})),
        (
            "200 OK",
            json!({"done":true,"response":format!("{}{{}}"," ".repeat(8192))}),
        ),
        (
            "200 OK",
            json!({"done":true,"response":"{}","extra":" ".repeat(32768)}),
        ),
    ] {
        assert!(
            exchange("test", "/api/generate", status, reply)
                .await
                .1
                .is_none()
        );
    }
}

#[tokio::test]
async fn a_silent_local_service_cannot_outlive_the_deadline() {
    let (_socket, model) = listener("test").await;
    let limits = Limits {
        envelope: 2048,
        output: 512,
        tokens: 128,
        seconds: 0,
    };
    let result = timeout(
        Duration::from_secs(2),
        model.generate("test", "wait", json!({}), limits),
    )
    .await;
    assert!(result.unwrap().is_none());
}
