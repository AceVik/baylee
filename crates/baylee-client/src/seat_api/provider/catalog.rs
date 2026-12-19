//! Small, curated choices for the official APIs. An arbitrary compatible
//! origin can always receive a typed model, never a guessed effort knob.
use super::{Adapter, endpoint};

pub(crate) fn models(adapter: Adapter, base: &str) -> &'static [&'static str] {
    let Ok(url) = endpoint(adapter, base, "model") else {
        return &[];
    };
    match (adapter, url.host_str().unwrap_or_default()) {
        (Adapter::OpenAi, "api.openai.com") => &["gpt-6.1-terra", "gpt-6-luna", "gpt-5.4-mini"],
        (Adapter::Anthropic, "api.anthropic.com") => {
            &["claude-sonnet-4-6", "claude-sonnet-5-5", "claude-opus-5-5"]
        }
        (Adapter::Gemini, "generativelanguage.googleapis.com") => {
            &["gemini-3.5-flash-lite", "gemini-3.6-flash"]
        }
        (Adapter::OpenAi, "api.deepseek.com") => &["deepseek-v4-pro", "deepseek-flash"],
        (Adapter::OpenAi, "api.moonshot.ai") => &["kimi-k3", "kimi-k3.1-pro"],
        (Adapter::OpenAi, "dashscope-intl.aliyuncs.com") => &["qwen3.7-plus"],
        (Adapter::OpenAi, "api.mistral.ai") => &["mistral-small-latest", "mistral-large-latest"],
        (Adapter::OpenAi, "api.minimax.io") => {
            &["MiniMax-M4", "MiniMax-M4-Highspeed", "MiniMax-M3.1-Flash"]
        }
        (Adapter::OpenAi, "api.z.ai") => &["glm-5"],
        (Adapter::OpenAi, "api.sakana.ai") => &["sakana-namazu"],
        (Adapter::OpenAi, "api.groq.com") => &["llama-3.3-70b-versatile", "llama-3.1-8b-instant"],
        (Adapter::OpenAi, "api.x.ai") => &["grok-4.7"],
        (Adapter::Bedrock, "bedrock-runtime.eu-central-1.amazonaws.com") => {
            &["eu.amazon.nova-2-lite-v1:0"]
        }
        (Adapter::Bedrock, "bedrock-runtime.us-east-1.amazonaws.com") => {
            &["us.amazon.nova-2-lite-v1:0"]
        }
        (Adapter::OpenAi, "api.platform.preferredai.jp") => &["plamo-3.1-prime"],
        _ => &[],
    }
}

// First is the seat's latency-conscious default. "none" is translated to
// each protocol's native off switch. Keep the output cap even for Nova,
// whose high effort mode forbids maxTokens.
pub(crate) fn efforts(adapter: Adapter, base: &str, model: &str) -> &'static [&'static str] {
    if !models(adapter, base).contains(&model) {
        return &[];
    }
    match model {
        "gpt-6-luna" | "gpt-6.1-terra" => &["low", "none", "medium", "high", "xhigh", "max"],
        "gpt-5.4-mini" => &["none", "low", "medium", "high", "xhigh"],
        "claude-sonnet-4-6" => &["low", "medium", "high", "max"],
        "claude-opus-5-5"
        | "claude-sonnet-5-5"
        | "MiniMax-M4"
        | "MiniMax-M4-Highspeed"
        | "MiniMax-M3.1-Flash" => &["low", "medium", "high", "xhigh", "max"],
        "gemini-3.5-flash-lite" | "gemini-3.6-flash" => &["minimal", "low", "medium", "high"],
        "deepseek-v4-pro" | "deepseek-flash" => &["none", "low", "high", "max"],
        "kimi-k3" | "kimi-k3.1-pro" => &["low", "high", "max"],
        "qwen3.7-plus" | "glm-5" => &["none", "enabled"],
        "grok-4.7" => &["low", "medium", "high", "xhigh"],
        "eu.amazon.nova-2-lite-v1:0" | "us.amazon.nova-2-lite-v1:0" => &["none", "low", "medium"],
        _ => &[],
    }
}
