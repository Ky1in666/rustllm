//! OpenAI 兼容协议的实现。
//!
//! 兼容的国内厂商：DeepSeek、智谱 GLM、阿里百炼、Kimi、火山方舟、硅基流动等。
//! 切换厂商只改 `base_url` + `api_key` + `model`，代码不动。
//!
//! ## 结构
//! - [`OpenAiCompatibleClient`]：持有 `reqwest::Client` + 配置，实现 [`LlmClient`] trait。
//! - 私有的 `RawStreamChunk` 跟 OpenAI 流式协议对齐，用于反序列化。
//! - 流式实现：`reqwest` 字节流 → `eventsource-stream` 切事件 → 自己解析 JSON / `[DONE]`。

use std::time::Duration;

use async_trait::async_trait;
use eventsource_stream::Eventsource;
use futures::{stream::BoxStream, StreamExt};
use reqwest::header::{HeaderMap, HeaderValue, AUTHORIZATION, CONTENT_TYPE};
use serde::Deserialize;
use tracing::{debug, instrument, warn};

use crate::{
    client::LlmClient,
    error::LlmError,
    types::{ChatChunk, ChatRequest, ChatResponse, FinishReason, StreamOptions, Usage},
};

#[derive(Clone)]
pub struct OpenAiCompatibleClient {
    http: reqwest::Client,
    base_url: String,
}

impl OpenAiCompatibleClient {
    /// `base_url` 例如 `https://api.deepseek.com/v1`，最终 URL 会拼成 `{base_url}/chat/completions`。
    pub fn new(
        base_url: impl Into<String>,
        api_key: &str,
        timeout: Duration,
    ) -> Result<Self, LlmError> {
        if api_key.is_empty() {
            return Err(LlmError::Config("api_key 为空".into()));
        }

        let mut headers = HeaderMap::new();
        let auth = format!("Bearer {api_key}");
        let mut auth_val = HeaderValue::from_str(&auth)
            .map_err(|e| LlmError::Config(format!("api_key 包含非法字符: {e}")))?;
        auth_val.set_sensitive(true); // 让日志框架尽量不打印它
        headers.insert(AUTHORIZATION, auth_val);
        headers.insert(CONTENT_TYPE, HeaderValue::from_static("application/json"));

        let http = reqwest::Client::builder()
            .timeout(timeout)
            // 流式连接握手别太久；总超时由上面的 timeout 控制
            .connect_timeout(Duration::from_secs(10))
            .default_headers(headers)
            .build()?;

        Ok(Self {
            http,
            base_url: base_url.into().trim_end_matches('/').to_string(),
        })
    }

    fn endpoint(&self) -> String {
        format!("{}/chat/completions", self.base_url)
    }
}

#[async_trait]
impl LlmClient for OpenAiCompatibleClient {
    #[instrument(skip(self, req), fields(model = %req.model, n_msgs = req.messages.len()))]
    async fn chat(&self, mut req: ChatRequest) -> Result<ChatResponse, LlmError> {
        req.stream = Some(false);

        let resp = self.http.post(self.endpoint()).json(&req).send().await?;
        let status = resp.status();
        if !status.is_success() {
            let body = resp.text().await.unwrap_or_default();
            return Err(LlmError::from_status(status, body));
        }

        let parsed: ChatResponse = resp.json().await?;
        if let Some(u) = &parsed.usage {
            debug!(
                prompt = u.prompt_tokens,
                completion = u.completion_tokens,
                total = u.total_tokens,
                "LLM 用量",
            );
        }
        Ok(parsed)
    }

    #[instrument(skip(self, req), fields(model = %req.model, n_msgs = req.messages.len()))]
    async fn chat_stream(
        &self,
        mut req: ChatRequest,
    ) -> Result<BoxStream<'static, Result<ChatChunk, LlmError>>, LlmError> {
        req.stream = Some(true);
        // OpenAI 兼容厂商默认不在流式响应中带 usage——显式打开
        req.stream_options = Some(StreamOptions { include_usage: true });

        // 排查厂商兼容性时常用：把真正发出去的请求体打到 debug 日志
        if tracing::enabled!(tracing::Level::DEBUG) {
            if let Ok(s) = serde_json::to_string(&req) {
                debug!(payload = %s, "stream 请求体");
            }
        }

        let resp = self.http.post(self.endpoint()).json(&req).send().await?;
        let status = resp.status();
        if !status.is_success() {
            let body = resp.text().await.unwrap_or_default();
            return Err(LlmError::from_status(status, body));
        }

        // bytes_stream() → eventsource() 自动按 SSE 协议切事件
        let event_stream = resp.bytes_stream().eventsource();

        // 把 eventsource 事件再映射成 ChatChunk；遇到 [DONE] 终止
        let chunks = event_stream.filter_map(|ev| async move {
            match ev {
                Err(e) => Some(Err(LlmError::Stream(e.to_string()))),
                Ok(event) => {
                    let data = event.data;
                    if data.trim() == "[DONE]" {
                        return None; // 终止信号——丢弃即可
                    }
                    debug!(raw = %data, "上游 SSE 帧");
                    Some(parse_chunk(&data))
                }
            }
        });

        Ok(chunks.boxed())
    }
}

/// 把 OpenAI 兼容流式协议里的一条 `data:` JSON 解析成 [`ChatChunk`]。
fn parse_chunk(data: &str) -> Result<ChatChunk, LlmError> {
    #[derive(Deserialize)]
    struct Raw {
        #[serde(default)]
        choices: Vec<RawChoice>,
        #[serde(default)]
        usage: Option<Usage>,
    }
    #[derive(Deserialize)]
    struct RawChoice {
        #[serde(default)]
        delta: RawDelta,
        #[serde(default)]
        finish_reason: Option<FinishReason>,
    }
    #[derive(Deserialize, Default)]
    struct RawDelta {
        #[serde(default)]
        content: Option<String>,
    }

    let raw: Raw = serde_json::from_str(data).map_err(|e| {
        warn!(payload = %data, "无法解析流式 chunk");
        LlmError::Decode(e)
    })?;

    let (delta, finish) = match raw.choices.into_iter().next() {
        Some(c) => (c.delta.content.unwrap_or_default(), c.finish_reason),
        None => (String::new(), None),
    };

    Ok(ChatChunk {
        delta,
        finish_reason: finish,
        usage: raw.usage,
    })
}
