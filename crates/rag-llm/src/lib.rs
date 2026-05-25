//! rag-llm
//!
//! LLM 与 Embedding 的 HTTP 客户端。第一阶段对接 OpenAI 兼容协议
//! （DeepSeek / 智谱 GLM / 阿里百炼 / Kimi 都遵守这套）。
//!
//! 阶段 2 会在这里填上 `LlmClient` / `EmbeddingClient` 的真正实现，
//! 现在仅占位，让 workspace 能整体编译。

pub fn placeholder() -> &'static str {
    "rag-llm crate ready"
}
