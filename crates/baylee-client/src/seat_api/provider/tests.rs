use super::{Adapter, Error, endpoint, post, settings, wire};
use serde_json::{Value, json};
use std::io::{BufRead, BufReader, Read, Write};
use std::net::TcpListener;
use std::time::Duration;
use url::Url;

#[test]
fn rejects_ambiguous_destinations_or_models() {
    for base in [
        "http://127.0.0.1",
        "https://api.example.org@evil.test",
        "https://example.org#other",
        "https://example.org?key=oops",
        "https://example.org/path/../tenant",
        "https://example.org/%2E/",
        "https://example.org\\tenant",
        "https://example.org/\n",
    ] {
        assert_eq!(
            endpoint(Adapter::OpenAi, base, "model"),
            Err(Error::Configuration)
        );
    }
    for model in ["", "..", "x/y", "x:y", "x?key", "x#", "foo bar"] {
        assert_eq!(
            endpoint(Adapter::Gemini, "https://example.org", model),
            Err(Error::Configuration)
        );
    }
    assert!(settings().build().https_only());
}

#[test]
fn preserves_custom_provider_paths_and_existing_routes() {
    for (adapter, base, expected) in [
        (
            Adapter::Bedrock,
            "https://bedrock-runtime.eu-central-1.amazonaws.com",
            "/model/model-1/converse",
        ),
        (
            Adapter::OpenAi,
            "https://api.openai.com",
            "/v1/chat/completions",
        ),
        (
            Adapter::OpenAi,
            "https://example.org/tenant/v2/chat/completions/",
            "/tenant/v2/chat/completions",
        ),
        (
            Adapter::OpenAi,
            "https://api.deepseek.com",
            "/chat/completions",
        ),
        (
            Adapter::Anthropic,
            "https://api.anthropic.com/v1",
            "/v1/messages",
        ),
        (
            Adapter::Anthropic,
            "https://example.org/corp",
            "/corp/v1/messages",
        ),
        (
            Adapter::Gemini,
            "https://generativelanguage.googleapis.com/v1beta/",
            "/v1beta/models/model-1:generateContent",
        ),
    ] {
        let url = endpoint(adapter, base, "model-1").unwrap();
        assert_eq!(url.path(), expected);
        let body: Value =
            serde_json::from_slice(&wire::body(adapter, &url, "model-1", "JSON", "seat", None))
                .unwrap();
        match adapter {
            Adapter::Bedrock => {
                assert_eq!(body["system"][0]["text"], "JSON");
                assert_eq!(body["messages"][0]["content"][0]["text"], "seat");
                assert!(body["inferenceConfig"]["maxTokens"].is_number());
            }
            Adapter::Gemini => {
                assert_eq!(body["systemInstruction"]["parts"][0]["text"], "JSON");
                assert_eq!(body["contents"][0]["parts"][0]["text"], "seat");
            }
            Adapter::Anthropic => {
                assert_eq!(body["system"], "JSON");
                assert_eq!(body["messages"][0]["content"], "seat");
            }
            Adapter::OpenAi => {
                assert_eq!(body["messages"][0]["content"], "JSON");
                assert_eq!(body["messages"][1]["content"], "seat");
                let field = if base == "https://api.openai.com" {
                    "max_completion_tokens"
                } else {
                    "max_tokens"
                };
                assert!(body[field].is_number());
            }
        }
    }
}

fn chat(base: &str, model: &str) -> Value {
    let adapter = Adapter::OpenAi;
    let url = endpoint(adapter, base, model).unwrap();
    assert_eq!(url.as_str(), format!("{base}/chat/completions"));
    let bytes = wire::body(
        adapter,
        &url,
        model,
        "Answer in JSON",
        "seat",
        super::efforts(adapter, base, model).first().copied(),
    );
    serde_json::from_slice(&bytes).unwrap()
}

#[test]
fn clock_and_json_options_follow_the_selected_host() {
    let nova = endpoint(
        Adapter::Bedrock,
        "https://bedrock-runtime.eu-central-1.amazonaws.com",
        "eu.amazon.nova-2-lite-v1:0",
    )
    .unwrap();
    assert_eq!(nova.path(), "/model/eu.amazon.nova-2-lite-v1:0/converse");
    assert!(endpoint(Adapter::Bedrock, "https://example.org", "x/../y").is_err());
    for (base, model) in [
        ("https://api.x.ai/v1", "grok-4.7"),
        ("https://api.groq.com/openai/v1", "llama-3.3-70b-versatile"),
    ] {
        let body = chat(base, model);
        assert!(body["max_completion_tokens"].is_number());
        assert!(body.get("max_tokens").is_none());
    }
    let kimi = chat("https://api.moonshot.ai/v1", "kimi-k3");
    assert_eq!(kimi["reasoning_effort"], "low");
    assert!(kimi.get("thinking").is_none());
    assert!(kimi["max_tokens"].is_number());
    let mini = chat("https://api.minimax.io/v1", "MiniMax-M4");
    assert_eq!(mini["reasoning_effort"], "low");
    assert!(mini["max_completion_tokens"].is_number());
    assert!(mini.get("max_tokens").is_none());
    let qwen = chat(
        "https://dashscope-intl.aliyuncs.com/compatible-mode/v1",
        "qwen3.7-plus",
    );
    assert_eq!(qwen["enable_thinking"], false);
    assert_eq!(qwen["response_format"]["type"], "json_object");
    let deepseek = chat("https://api.deepseek.com", "deepseek-v4-pro");
    assert_eq!(deepseek["thinking"]["type"], "disabled");
    assert!(deepseek.get("reasoning_effort").is_none());
    let terra = chat("https://api.openai.com/v1", "gpt-6.1-terra");
    assert_eq!(terra["reasoning_effort"], "low");
    let glm = chat("https://api.z.ai/api/paas/v4", "glm-5");
    assert_eq!(glm["thinking"]["type"], "disabled");
    let mistral = chat("https://api.mistral.ai/v1", "mistral-small-latest");
    assert_eq!(mistral["response_format"]["type"], "json_object");
    for (base, model) in [
        ("https://api.sakana.ai/v1", "sakana-namazu"),
        ("https://api.platform.preferredai.jp/v1", "plamo-3.1-prime"),
        ("https://other.example.org/v1", "kimi-k3"),
    ] {
        let body = chat(base, model);
        assert_eq!(body.as_object().unwrap().len(), 3);
        assert_eq!(body["model"], model);
        assert_eq!(body["messages"][0]["content"], "Answer in JSON");
        assert!(body["max_tokens"].is_number());
    }
}

#[test]
fn effort_is_scoped_and_translated_to_each_protocol() {
    for (adapter, base, model, effort, pointer, expected) in [
        (
            Adapter::OpenAi,
            "https://api.openai.com/v1",
            "gpt-6-luna",
            "high",
            "/reasoning_effort",
            "high",
        ),
        (
            Adapter::Anthropic,
            "https://api.anthropic.com/v1",
            "claude-sonnet-4-6",
            "medium",
            "/output_config/effort",
            "medium",
        ),
        (
            Adapter::Gemini,
            "https://generativelanguage.googleapis.com/v1beta",
            "gemini-3.5-flash-lite",
            "minimal",
            "/generationConfig/thinkingConfig/thinkingLevel",
            "MINIMAL",
        ),
        (
            Adapter::Bedrock,
            "https://bedrock-runtime.eu-central-1.amazonaws.com",
            "eu.amazon.nova-2-lite-v1:0",
            "low",
            "/additionalModelRequestFields/reasoningConfig/maxReasoningEffort",
            "low",
        ),
    ] {
        assert!(super::efforts(adapter, base, model).contains(&effort));
        let url = endpoint(adapter, base, model).unwrap();
        let body: Value = serde_json::from_slice(&wire::body(
            adapter,
            &url,
            model,
            "JSON",
            "seat",
            Some(effort),
        ))
        .unwrap();
        assert_eq!(
            body.pointer(pointer).and_then(Value::as_str),
            Some(expected)
        );
        assert!(super::efforts(adapter, "https://example.org", model).is_empty());
        assert!(super::efforts(adapter, base, "custom-model").is_empty());
    }
}

// Use an owned listener and synthetic token. The production URL parser
// and HTTP client independently refuse this fixture's cleartext scheme.
fn exchange(adapter: Adapter, status: u16, response: &Value) -> Result<String, Error> {
    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    let target = Url::parse(&format!(
        "http://{}/decision",
        listener.local_addr().unwrap()
    ))
    .unwrap();
    let http = settings().https_only(false).build().new_agent();
    let body = wire::body(adapter, &target, "model", "JSON", "seat", None);
    let payload = response.to_string();
    std::thread::scope(|scope| {
        let worker = scope.spawn(|| post(&http, adapter, &target, "fixture-token", &body));
        listener.set_nonblocking(true).unwrap();
        let start = std::time::Instant::now();
        let mut socket = loop {
            match listener.accept() {
                Ok((socket, _)) => break socket,
                Err(error) if error.kind() == std::io::ErrorKind::WouldBlock => {
                    assert!(!worker.is_finished() && start.elapsed() < Duration::from_secs(5));
                    std::thread::sleep(Duration::from_millis(1));
                }
                Err(error) => panic!("fixture accept failed: {error}"),
            }
        };
        socket.set_nonblocking(false).unwrap();
        socket
            .set_read_timeout(Some(Duration::from_secs(3)))
            .unwrap();
        let mut reader = BufReader::new(&mut socket);
        let mut headers = String::new();
        while !headers.ends_with("\r\n\r\n") {
            assert!(reader.read_line(&mut headers).unwrap() > 0);
        }
        let headers = headers.to_ascii_lowercase();
        assert!(headers.starts_with("post /decision "));
        assert_eq!(headers.matches("fixture-token").count(), 1);
        match adapter {
            Adapter::OpenAi | Adapter::Bedrock => {
                assert!(headers.contains("authorization: bearer fixture-token"));
            }
            Adapter::Anthropic => {
                assert!(headers.contains("anthropic-version: 2023-06-01"));
                assert!(headers.contains("x-api-key: fixture-token"));
            }
            Adapter::Gemini => assert!(headers.contains("x-goog-api-key: fixture-token")),
        }
        let mut received = vec![0; body.len()];
        reader.read_exact(&mut received).unwrap();
        assert_eq!(received, body);
        write!(socket,"HTTP/1.1 {status} mock\r\nLocation: /redirect\r\nConnection: close\r\nContent-Length: {}\r\n\r\n{payload}",payload.len()).unwrap();
        drop(socket);
        drop(listener);
        worker.join().unwrap()
    })
}

#[test]
fn each_adapter_sends_only_its_header_and_returns_only_the_answer() {
    let answer = r#"{"keep":true}"#;
    let responses = [
        (
            Adapter::Bedrock,
            json!({"stopReason":"end_turn","output":{"message":{"role":"assistant","content":[{"reasoningContent":{}},{"text":answer}]}}}),
        ),
        (
            Adapter::OpenAi,
            json!({"choices":[{"finish_reason":"stop","message":{"content":answer,"reasoning_content":"private"}}]}),
        ),
        (
            Adapter::Anthropic,
            json!({"stop_reason":"end_turn","content":[{"type":"thinking","thinking":"private"},{"type":"text","text":format!("```json\n{answer}\n```")}]}),
        ),
        (
            Adapter::Gemini,
            json!({"candidates":[{"finishReason":"STOP","content":{"parts":[{"thought":true,"text":"private"},{"text":answer}]}}]}),
        ),
    ];
    for (adapter, body) in responses {
        assert_eq!(exchange(adapter, 200, &body).unwrap(), answer);
    }
}

#[test]
fn no_redirects_or_provider_error_text_reach_the_seat() {
    let reflection = json!({"choices":[{"message":{"content":"{\"error\":\"fixture-token\"}"}}]});
    for (code, error) in [
        (200, Error::InvalidReply),
        (307, Error::Rejected),
        (401, Error::Authentication),
        (402, Error::Quota),
        (429, Error::Quota),
        (502, Error::Network),
    ] {
        assert_eq!(exchange(Adapter::OpenAi, code, &reflection), Err(error));
    }
}

#[test]
fn refuses_partial_blocked_or_non_object_replies() {
    for (adapter, body) in [
        (
            Adapter::OpenAi,
            json!({"choices":[{"finish_reason":"length","message":{"content":"{}"}}]}),
        ),
        (
            Adapter::OpenAi,
            json!({"choices":[{"message":{"content":"[]"}}]}),
        ),
        (
            Adapter::Gemini,
            json!({"candidates":[{"finishReason":"SAFETY","content":{"parts":[{"text":"{}"}]}}]}),
        ),
        (
            Adapter::Anthropic,
            json!({"stop_reason":"max_tokens","content":[{"type":"text","text":"{}"}]}),
        ),
    ] {
        assert_eq!(
            wire::reply(adapter, body.to_string().as_bytes()),
            Err(Error::InvalidReply)
        );
    }
}
