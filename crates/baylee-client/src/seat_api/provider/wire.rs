//! Small, stateless JSON exchanges. No provider tools, reasoning traces,
//! or conversation handles are returned to the game.
use super::{Adapter, Error};
use serde_json::{Value, json};
use url::Url;

const REPLY_TOKENS: u32 = 4096;

pub(super) fn body(
    adapter: Adapter,
    url: &Url,
    model: &str,
    system: &str,
    prompt: &str,
    effort: Option<&str>,
) -> Vec<u8> {
    let mut request = match adapter {
        Adapter::OpenAi => {
            // See baylee-seat::llm::openai::reply_limit. Compatible servers
            // generally expect the older token-limit field.
            let host = url.host_str().unwrap_or_default();
            let field = if matches!(
                host,
                "api.openai.com" | "api.minimax.io" | "api.x.ai" | "api.groq.com"
            ) {
                "max_completion_tokens"
            } else {
                "max_tokens"
            };
            let mut body = json!({
                "model": model,
                "messages": [
                    {"role":"system","content":system},
                    {"role":"user","content":prompt}
                ]
            });
            body[field] = json!(REPLY_TOKENS);
            // Some otherwise compatible servers reject response_format.
            // Ask for JSON in the system prompt on every host and validate
            // every reply locally instead of paying for a second request.
            if matches!(
                host,
                "api.openai.com"
                    | "api.deepseek.com"
                    | "dashscope-intl.aliyuncs.com"
                    | "api.mistral.ai"
            ) {
                body["response_format"] = json!({"type":"json_object"});
            }
            body
        }
        Adapter::Anthropic => json!({
            "model":model,
            "system":system,
            "messages":[{"role":"user","content":prompt}],
            "max_tokens":REPLY_TOKENS
        }),
        Adapter::Bedrock => json!({
            "system":[{"text":system}],
            "messages":[{"role":"user","content":[{"text":prompt}]}],
            "inferenceConfig":{"maxTokens":REPLY_TOKENS}
        }),
        Adapter::Gemini => json!({
            "systemInstruction":{"parts":[{"text":system}]},
            "contents":[{"role":"user","parts":[{"text":prompt}]}],
            "generationConfig":{"responseMimeType":"application/json","maxOutputTokens":REPLY_TOKENS}
        }),
    };
    if let Some(level) = effort {
        match adapter {
            Adapter::OpenAi if model == "qwen3.7-plus" => {
                request["enable_thinking"] = json!(level == "enabled");
                if level == "enabled"
                    && let Some(fields) = request.as_object_mut()
                {
                    fields.remove("response_format");
                }
            }
            Adapter::OpenAi if model.starts_with("deepseek-") && level == "none" => {
                request["thinking"] = json!({"type":"disabled"});
            }
            Adapter::OpenAi if model == "glm-5" => {
                let mode = if level == "none" {
                    "disabled"
                } else {
                    "enabled"
                };
                request["thinking"] = json!({"type":mode});
            }
            Adapter::OpenAi => request["reasoning_effort"] = json!(level),
            Adapter::Anthropic => request["output_config"] = json!({"effort":level}),
            Adapter::Gemini => {
                request["generationConfig"]["thinkingConfig"] =
                    json!({"thinkingLevel":level.to_ascii_uppercase()});
            }
            Adapter::Bedrock if level != "none" => {
                request["additionalModelRequestFields"] =
                    json!({"reasoningConfig":{"type":"enabled","maxReasoningEffort":level}});
            }
            Adapter::Bedrock => {}
        }
    }
    serde_json::to_vec(&request).expect("JSON value with string keys")
}

fn content(adapter: Adapter, data: &Value) -> Option<String> {
    if !data["error"].is_null() {
        return None;
    }
    let blocks = match adapter {
        Adapter::OpenAi => {
            let choice = &data["choices"][0];
            if !matches!(choice["finish_reason"].as_str(), None | Some("stop"))
                || !choice["message"]["refusal"].is_null()
            {
                return None;
            }
            return Some(choice["message"]["content"].as_str()?.to_owned());
        }
        Adapter::Anthropic => {
            if !matches!(
                data["stop_reason"].as_str(),
                Some("end_turn" | "stop_sequence")
            ) {
                return None;
            }
            &data["content"]
        }
        Adapter::Bedrock => {
            if data["stopReason"] != "end_turn" {
                return None;
            }
            &data["output"]["message"]["content"]
        }
        Adapter::Gemini => {
            let candidate = &data["candidates"][0];
            if candidate["finishReason"] != "STOP" {
                return None;
            }
            &candidate["content"]["parts"]
        }
    };
    let mut text = String::new();
    for block in blocks.as_array()? {
        if block["thought"] == true
            || (adapter == Adapter::Anthropic && block["type"] != "text")
            || (adapter == Adapter::Bedrock && block.get("reasoningContent").is_some())
        {
            continue;
        }
        text.push_str(block["text"].as_str()?);
    }
    Some(text)
}

pub(super) fn reply(adapter: Adapter, bytes: &[u8]) -> Result<String, Error> {
    let data: Value = serde_json::from_slice(bytes).map_err(|_| Error::InvalidReply)?;
    let text = content(adapter, &data).ok_or(Error::InvalidReply)?;
    let text = text.trim();
    let answer = text
        .strip_prefix("```json")
        .or_else(|| text.strip_prefix("```"))
        .and_then(|s| s.strip_suffix("```"))
        .map_or(text, str::trim);
    if answer.len() > 64 * 1024
        || !matches!(serde_json::from_str::<Value>(answer), Ok(Value::Object(_)))
    {
        return Err(Error::InvalidReply);
    }
    Ok(answer.to_owned())
}
