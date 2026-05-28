//! 应用全局状态：所有 handler 共享的依赖。
//!
//! 当前阶段只装了配置；阶段 2 起会陆续加入 LlmClient、EmbeddingClient、Qdrant、PG pool。
//! 全部 `Arc` 包装 → `Clone` 便宜 → axum `State<AppState>` 自动注入。

use std::sync::Arc;

use crate::config::AppConfig;

#[derive(Clone)]
pub struct AppState {
    pub config: Arc<AppConfig>,
    // 后续阶段：
    // pub llm: Arc<dyn LlmClient + Send + Sync>,
    // pub embed: Arc<dyn EmbeddingClient + Send + Sync>,
    // pub qdrant: Arc<QdrantStore>,
    // pub db: DatabaseConnection,
}

impl AppState {
    pub fn new(config: Arc<AppConfig>) -> Self {
        Self { config }
    }
}
