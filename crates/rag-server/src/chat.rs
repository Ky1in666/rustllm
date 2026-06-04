//! `/chat` 与 `/chat/stream` 端点。
//!
//! ## 请求
//! ```json
//! {
//!   "messages": [{"role":"user", "content":"用一句话介绍 RAG"}],
//!   "temperature": 0.2,
//!   "max_tokens": 256
//! }
//! ```
//!
//! ## 响应
//! - `/chat`        → 一次性 JSON：`{ "content": "...", "usage": {...}, "finish_reason": "stop" }`
//! - `/chat/stream` → SSE：每帧 `event: token` + JSON delta；最后一帧 `event: done`。

use std::convert::Infallible;
use std::sync::{Arc, Mutex};

use axum::{
    extract::State,
    response::sse::{Event, KeepAlive, Sse},
    Json,
};
use futures::stream::{self, Stream, StreamExt};
use rag_core::{model::ChatMessage, AppError};
use rag_llm::{ChatChunk, ChatRequest, ChatResponse, FinishReason, Usage};
use serde::{Deserialize, Serialize};
use tracing::instrument;

use crate::{
    error::{ApiError, ApiResult},
    state::AppState,
};

#[derive(Debug, Deserialize)]
pub struct ChatHttpRequest {
    pub messages: Vec<ChatMessage>,
    #[serde(default)]
    pub temperature: Option<f32>,
    #[serde(default)]
    pub max_tokens: Option<u32>,
}

impl ChatHttpRequest {
    fn into_llm(self, model: String) -> Result<ChatRequest, AppError> {
        if self.messages.is_empty() {
            return Err(AppError::InvalidArgument("messages 不能为空".into()));
        }
        let mut req = ChatRequest::new(model, self.messages);
        if let Some(t) = self.temperature {
            req = req.with_temperature(t);
        }
        if let Some(n) = self.max_tokens {
            req = req.with_max_tokens(n);
        }
        Ok(req)
    }
}

#[derive(Debug, Serialize)]
pub struct ChatHttpResponse {
    pub content: String,
    pub finish_reason: Option<FinishReason>,
    pub usage: Option<Usage>,
}

impl From<ChatResponse> for ChatHttpResponse {
    fn from(r: ChatResponse) -> Self {
        let (content, finish_reason) = match r.choices.into_iter().next() {
            Some(c) => (c.message.content, c.finish_reason),
            None => (String::new(), None),
        };
        Self { content, finish_reason, usage: r.usage }
    }
}

fn require_llm(state: &AppState) -> ApiResult<&dyn rag_llm::LlmClient> {
    state
        .llm
        .as_deref()
        .ok_or_else(|| ApiError(AppError::Config(
            "LLM 未配置：请在 .env 设置 RAG_LLM__API_KEY 后重启".into(),
        )))
}

/// 非流式 chat。
#[instrument(skip(state, body), fields(n_msgs = body.messages.len()))]
pub async fn chat(
    State(state): State<AppState>,
    Json(body): Json<ChatHttpRequest>,
) -> ApiResult<Json<ChatHttpResponse>> {
    let llm = require_llm(&state)?;
    let req = body.into_llm(state.config.llm.chat_model.clone())?;
    let resp = llm.chat(req).await.map_err(|e| ApiError(e.into()))?;
    Ok(Json(resp.into()))
}

/// 流式 chat（SSE）。
///
/// 协议：
/// - `event: token`，data 为 `{"delta":"..."}` —— 增量文本
/// - `event: done`,  data 为 `{"finish_reason":"stop","usage":{...}}` —— 终止帧
/// - `event: error`, data 为 `{"message":"..."}`                       —— 流中出错
#[instrument(skip(state, body), fields(n_msgs = body.messages.len()))]
pub async fn chat_stream(
    State(state): State<AppState>,
    Json(body): Json<ChatHttpRequest>,
) -> ApiResult<Sse<impl Stream<Item = Result<Event, Infallible>>>> {
    let llm = require_llm(&state)?;
    let req = body.into_llm(state.config.llm.chat_model.clone())?;

    let upstream = llm.chat_stream(req).await.map_err(|e| ApiError(e.into()))?;

    // 兼容性观察：OpenAI 标准 + include_usage=true 时，厂商可能把 finish_reason 和真实 usage
    // 拆成两帧（魔搭就是这么干的）。我们在流的整个过程里累积这两个字段，
    // 等上游结束后再统一 emit 一次 done。
    let final_state = Arc::new(Mutex::new(FinalState::default()));
    let s2 = final_state.clone();

    let token_stream = upstream.flat_map(move |item| {
        let s = s2.clone();
        let events: Vec<Result<Event, Infallible>> = match item {
            Ok(ChatChunk { delta, finish_reason, usage }) => {
                // 累积末态——usage 全 0 时不覆盖（魔搭中间帧带的就是空 usage）
                let mut g = s.lock().unwrap();
                if finish_reason.is_some() {
                    g.finish_reason = finish_reason;
                }
                if let Some(u) = usage {
                    if u.total_tokens > 0 || u.prompt_tokens > 0 || u.completion_tokens > 0 {
                        g.usage = Some(u);
                    }
                }
                drop(g);

                if delta.is_empty() {
                    Vec::new()
                } else {
                    let payload = serde_json::json!({ "delta": delta });
                    vec![Ok(Event::default().event("token").json_data(payload).unwrap())]
                }
            }
            Err(e) => {
                let payload = serde_json::json!({ "message": e.to_string() });
                vec![Ok(Event::default().event("error").json_data(payload).unwrap())]
            }
        };
        stream::iter(events)
    });

    // 上游完结后追加一次 done
    let done_tail = stream::once(async move {
        let g = final_state.lock().unwrap();
        let payload = serde_json::json!({
            "finish_reason": g.finish_reason,
            "usage": g.usage,
        });
        Ok(Event::default().event("done").json_data(payload).unwrap())
    });

    let sse_stream = token_stream.chain(done_tail);

    Ok(Sse::new(sse_stream).keep_alive(KeepAlive::default()))
}

#[derive(Default)]
struct FinalState {
    finish_reason: Option<FinishReason>,
    usage: Option<Usage>,
}
