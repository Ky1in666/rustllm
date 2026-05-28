//! LlmClient trait——业务层只依赖这个抽象，不感知具体提供商。
//!
//! ## 为什么 chat 与 chat_stream 拆两个方法
//! - 流式与非流式的返回类型本来就不同（`ChatResponse` vs `Stream<ChatChunk>`）。
//! - 部分实现可能只支持一种（比如 mock 测试只需要非流式），分开方便给默认实现。
//!
//! ## BoxStream<'static, _> 的工程含义
//! - `Stream` 是 trait，每个具体实现的真实类型不同——必须装箱（trait object）。
//! - `'static` 表示流不借用调用者的局部数据，可以在跨 await / 跨任务时安全传递。
//! - `Send` 让流可以被 Tokio 多线程运行时调度。

use async_trait::async_trait;
use futures::stream::BoxStream;

use crate::{
    error::LlmError,
    types::{ChatChunk, ChatRequest, ChatResponse},
};

#[async_trait]
pub trait LlmClient: Send + Sync {
    /// 同步（一次拿完整答案）。
    async fn chat(&self, req: ChatRequest) -> Result<ChatResponse, LlmError>;

    /// 流式——返回一个事件流。每个事件是一帧增量；调用者负责拼接。
    async fn chat_stream(
        &self,
        req: ChatRequest,
    ) -> Result<BoxStream<'static, Result<ChatChunk, LlmError>>, LlmError>;
}
