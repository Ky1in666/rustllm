//! LLM 调用错误。
//!
//! 设计取舍：
//! - **本 crate 独立错误类型**：包含 reqwest / serde / IO 等具体下层错误。
//!   这样 rag-core 不被外部 crate 污染。
//! - **API 错误细分**：4xx 鉴权 / 4xx 限流 / 5xx 服务端 / 上下文超长，
//!   方便上层做"重试 vs 直接告诉用户"的决策。
//! - **`From<LlmError> for AppError`**：让 `?` 一路抛到 HTTP 边界。

use rag_core::AppError;

#[derive(Debug, thiserror::Error)]
pub enum LlmError {
    #[error("HTTP 网络错误: {0}")]
    Http(#[from] reqwest::Error),

    #[error("响应反序列化失败: {0}")]
    Decode(#[from] serde_json::Error),

    #[error("LLM API 鉴权失败 (状态码 {status})：{body}")]
    Unauthorized { status: u16, body: String },

    #[error("LLM API 触发限流 (状态码 {status})：{body}")]
    RateLimited { status: u16, body: String },

    #[error("LLM API 服务端错误 (状态码 {status})：{body}")]
    Server { status: u16, body: String },

    #[error("请求被拒 (状态码 {status})：{body}")]
    BadRequest { status: u16, body: String },

    #[error("流式响应被截断或格式错误: {0}")]
    Stream(String),

    #[error("配置错误: {0}")]
    Config(String),
}

impl LlmError {
    /// 根据 HTTP 状态码 + 响应体自动归类——四五百一抓一大把，写一处就够。
    pub fn from_status(status: reqwest::StatusCode, body: String) -> Self {
        let code = status.as_u16();
        match code {
            401 | 403 => Self::Unauthorized { status: code, body },
            429       => Self::RateLimited { status: code, body },
            400..=499 => Self::BadRequest { status: code, body },
            500..=599 => Self::Server { status: code, body },
            _         => Self::Server { status: code, body },
        }
    }
}

/// 升到全局错误层。所有变体统一变成 `AppError::Llm`，
/// 由 rag-server 的 `IntoResponse` 决定 HTTP 状态码（默认 502 Bad Gateway）。
impl From<LlmError> for AppError {
    fn from(err: LlmError) -> Self {
        AppError::Llm(err.to_string())
    }
}
