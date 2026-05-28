//! 应用全局状态：所有 handler 共享的依赖。
//!
//! 阶段 2 起持有 `Arc<dyn LlmClient>`——后续阶段会陆续加入 EmbeddingClient、Qdrant、PG pool。
//! 全部 `Arc` 包装 → `Clone` 便宜 → axum `State<AppState>` 自动注入。

use std::sync::Arc;

use rag_llm::LlmClient;

use crate::config::AppConfig;

#[derive(Clone)]
pub struct AppState {
    pub config: Arc<AppConfig>,
    /// 未配置 api_key 时为 None——/chat 端点会返回 503。
    pub llm: Option<Arc<dyn LlmClient>>,
}

impl AppState {
    pub fn new(config: Arc<AppConfig>, llm: Option<Arc<dyn LlmClient>>) -> Self {
        Self { config, llm }
    }
}
