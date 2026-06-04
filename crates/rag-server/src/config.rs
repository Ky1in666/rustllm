//! 应用配置：把分散在 TOML、环境变量、默认值里的东西汇成一个强类型结构体。
//!
//! ## 加载优先级（后面覆盖前面）
//! 1. `config/default.toml`（提交到仓库的默认值）
//! 2. `config/{RUN_MODE}.toml`（如 `production.toml`，可选）
//! 3. 环境变量 `RAG_*`，用 `__` 表示嵌套（如 `RAG_SERVER__PORT=9090`）
//!
//! ## 设计要点
//! - 用强类型 + serde 反序列化，启动时一次性校验，避免运行时拿到 String 再解析。
//! - LLM API key 在 `Debug` 里脱敏，避免误打日志泄密。
//! - 顶层用 `Arc<AppConfig>` 共享给所有 handler——只读、便宜、线程安全。
//!
//! 部分字段（chunker / qdrant.collection 等）阶段 1 还没消费——加 `#[allow(dead_code)]`
//! 暂时静默，阶段 4 起会陆续用上。
#![allow(dead_code)]

use std::sync::Arc;

use config::{Config, Environment, File};
use serde::Deserialize;

use rag_core::AppError;

#[derive(Debug, Clone, Deserialize)]
pub struct AppConfig {
    pub server: ServerConfig,
    pub llm: LlmConfig,
    pub qdrant: QdrantConfig,
    pub chunker: ChunkerConfig,
}

#[derive(Debug, Clone, Deserialize)]
pub struct ServerConfig {
    pub host: String,
    pub port: u16,
}

/// LLM + Embedding 的接入参数。
///
/// 国内 OpenAI 兼容 API（DeepSeek / 智谱 / 阿里百炼 / Kimi）共用同一套字段，
/// 阶段 2 才真正消费这些值。
#[derive(Clone, Deserialize)]
pub struct LlmConfig {
    #[serde(default = "default_llm_base_url")]
    pub base_url: String,
    #[serde(default)]
    pub api_key: SecretString,
    pub chat_model: String,

    #[serde(default = "default_llm_base_url")]
    pub embedding_base_url: String,
    #[serde(default)]
    pub embedding_api_key: SecretString,
    pub embedding_model: String,
    pub embedding_dim: u32,

    #[serde(default = "default_timeout")]
    pub timeout_secs: u64,
}

#[derive(Debug, Clone, Deserialize)]
pub struct QdrantConfig {
    #[serde(default = "default_qdrant_url")]
    pub url: String,
    pub collection: String,
}

#[derive(Debug, Clone, Deserialize)]
pub struct ChunkerConfig {
    pub target_tokens: u32,
    pub overlap_tokens: u32,
}

fn default_llm_base_url() -> String { "https://api.deepseek.com/v1".into() }
fn default_qdrant_url() -> String { "http://localhost:6334".into() }
fn default_timeout() -> u64 { 60 }

/// 包一层 SecretString，让 Debug 输出脱敏。
/// 用 newtype + 自定义 Debug 是 Rust 标准做法（也有 `secrecy` crate，
/// 这里手写一个让你看清原理）。
#[derive(Clone, Default, Deserialize)]
#[serde(transparent)]
pub struct SecretString(String);

impl SecretString {
    pub fn expose(&self) -> &str { &self.0 }
    pub fn is_empty(&self) -> bool { self.0.is_empty() }
}

impl std::fmt::Debug for SecretString {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        if self.0.is_empty() {
            f.write_str("\"<unset>\"")
        } else {
            // 只露最后 4 位，方便区分多个 key
            let tail = self.0.chars().rev().take(4).collect::<String>();
            let tail: String = tail.chars().rev().collect();
            write!(f, "\"<redacted ...{tail}>\"")
        }
    }
}

impl std::fmt::Debug for LlmConfig {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("LlmConfig")
            .field("base_url", &self.base_url)
            .field("api_key", &self.api_key)
            .field("chat_model", &self.chat_model)
            .field("embedding_base_url", &self.embedding_base_url)
            .field("embedding_api_key", &self.embedding_api_key)
            .field("embedding_model", &self.embedding_model)
            .field("embedding_dim", &self.embedding_dim)
            .field("timeout_secs", &self.timeout_secs)
            .finish()
    }
}

impl AppConfig {
    pub fn load() -> Result<Arc<Self>, AppError> {
        let run_mode = std::env::var("RUN_MODE").unwrap_or_else(|_| "development".into());

        let cfg = Config::builder()
            .add_source(File::with_name("config/default"))
            .add_source(File::with_name(&format!("config/{run_mode}")).required(false))
            // RAG_SERVER__PORT=9090 → server.port = 9090
            //   - prefix_separator("_") 把前缀 "RAG_" 跟字段分开
            //   - separator("__")     把字段嵌套层级分开（如 LLM__CHAT_MODEL → llm.chat_model）
            .add_source(
                Environment::with_prefix("RAG")
                    .prefix_separator("_")
                    .separator("__")
                    .try_parsing(true),
            )
            .build()
            .map_err(|e| AppError::Config(format!("加载配置源失败: {e}")))?;

        let parsed: AppConfig = cfg
            .try_deserialize()
            .map_err(|e| AppError::Config(format!("配置反序列化失败: {e}")))?;

        Ok(Arc::new(parsed))
    }
}
