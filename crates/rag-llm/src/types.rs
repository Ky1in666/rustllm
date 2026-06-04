//! Chat Completions 协议的请求/响应结构。
//!
//! ## 与 OpenAI 协议的对应关系
//! | 我们的字段             | OpenAI 字段              | 备注 |
//! | --------------------- | ----------------------- | ---- |
//! | `ChatRequest.messages`| `messages`               | role/content 直接复用 rag_core::ChatMessage |
//! | `ChatRequest.temperature` | `temperature`        | 0.0–2.0；RAG 场景常用 0.1–0.3 |
//! | `ChatRequest.max_tokens`  | `max_tokens`         | 上限超出会被 finish_reason=length 截断 |
//! | `ChatRequest.stream`      | `stream`              | true 时走 SSE |
//! | `ChatResponse.choices[i].message`     | `choices[i].message`     | 非流式 |
//! | `ChatChunk.choices[i].delta`          | `choices[i].delta`       | 流式增量 |
//! | `Usage.{prompt,completion,total}_tokens` | 同名 | token 计费依据 |

use rag_core::model::ChatMessage;
use serde::{Deserialize, Serialize};

/// 一次 chat 请求的统一参数。
///
/// 不直接暴露 `stream` 字段——是否流式由调用 `chat` 还是 `chat_stream` 决定。
#[derive(Debug, Clone, Serialize)]
pub struct ChatRequest {
    pub model: String,
    pub messages: Vec<ChatMessage>,

    #[serde(skip_serializing_if = "Option::is_none")]
    pub temperature: Option<f32>,

    #[serde(skip_serializing_if = "Option::is_none")]
    pub max_tokens: Option<u32>,

    #[serde(skip_serializing_if = "Option::is_none")]
    pub top_p: Option<f32>,

    /// 这个字段由实现方决定是否填，调用者无需关心。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub stream: Option<bool>,

    /// OpenAI 兼容协议：流式调用时设 `{include_usage: true}` 才能在最后一帧拿到 token 用量。
    /// 由实现方在 `chat_stream` 里默认开启，调用者无需关心。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub stream_options: Option<StreamOptions>,
}

#[derive(Debug, Clone, Copy, Serialize)]
pub struct StreamOptions {
    pub include_usage: bool,
}

impl ChatRequest {
    pub fn new(model: impl Into<String>, messages: Vec<ChatMessage>) -> Self {
        Self {
            model: model.into(),
            messages,
            temperature: None,
            max_tokens: None,
            top_p: None,
            stream: None,
            stream_options: None,
        }
    }

    pub fn with_temperature(mut self, t: f32) -> Self {
        self.temperature = Some(t);
        self
    }

    pub fn with_max_tokens(mut self, n: u32) -> Self {
        self.max_tokens = Some(n);
        self
    }
}

/// 模型停止生成的原因。`#[serde(other)]` 兜底未知值，避免新字段炸反序列化。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum FinishReason {
    Stop,
    Length,
    ToolCalls,
    ContentFilter,
    #[serde(other)]
    Other,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Usage {
    #[serde(default)]
    pub prompt_tokens: u32,
    #[serde(default)]
    pub completion_tokens: u32,
    #[serde(default)]
    pub total_tokens: u32,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ChatChoice {
    pub index: u32,
    pub message: ChatMessage,
    #[serde(default)]
    pub finish_reason: Option<FinishReason>,
}

/// 非流式响应：一次拿到完整答案 + usage。
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ChatResponse {
    #[serde(default)]
    pub id: String,
    #[serde(default)]
    pub model: String,
    pub choices: Vec<ChatChoice>,
    #[serde(default)]
    pub usage: Option<Usage>,
}

impl ChatResponse {
    /// 取第一个 choice 的文本（最常用的快捷方式）。
    pub fn first_text(&self) -> Option<&str> {
        self.choices.first().map(|c| c.message.content.as_str())
    }
}

/// 流式响应中的一个增量帧。
///
/// 协议层面是这样的（OpenAI 兼容）：
/// ```text
/// data: {"choices":[{"delta":{"content":"片"}}]}
/// data: {"choices":[{"delta":{"content":"段"}, "finish_reason":"stop"}]}
/// data: [DONE]
/// ```
///
/// 我们在 [`crate::openai`] 里把每条 `data:` 解析成 `ChatChunk`；
/// `[DONE]` 终止流。
#[derive(Debug, Clone)]
pub struct ChatChunk {
    /// 这一帧追加的文本（可能为空，比如只携带 finish_reason 的最后一帧）。
    pub delta: String,

    /// 仅在最后一帧出现。
    pub finish_reason: Option<FinishReason>,

    /// 部分厂商在最后一帧给 usage（DeepSeek / 阿里 / 智谱），有的不给（OpenAI 默认不给，
    /// 需要请求时加 `stream_options.include_usage=true`）。
    pub usage: Option<Usage>,
}
