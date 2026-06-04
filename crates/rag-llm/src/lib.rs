//! rag-llm
//!
//! LLM 与 Embedding 的客户端。第一阶段对接 OpenAI Chat Completions 兼容协议
//! （DeepSeek / 智谱 GLM / 阿里百炼 / Kimi 等共用同一套字段）。
//!
//! ## 模块划分
//! - [`types`]  请求 / 响应 / 流式 chunk 的纯数据结构（serde）
//! - [`error`]  LlmError 及其向 AppError 的转换
//! - [`client`] LlmClient trait 抽象
//! - [`openai`] OpenAI 兼容 HTTP 实现

pub mod client;
pub mod error;
pub mod openai;
pub mod types;

pub use client::LlmClient;
pub use error::LlmError;
pub use openai::OpenAiCompatibleClient;
pub use types::{ChatChoice, ChatChunk, ChatRequest, ChatResponse, FinishReason, StreamOptions, Usage};
