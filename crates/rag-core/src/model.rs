//! 领域模型：跟具体存储、传输无关的纯数据结构。

use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

/// LLM 对话消息的角色。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Role {
    System,
    User,
    Assistant,
    Tool,
}

/// 一条 chat 消息——RAG / Agent 都基于这个结构组装上下文。
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ChatMessage {
    pub role: Role,
    pub content: String,
}

impl ChatMessage {
    pub fn system(content: impl Into<String>) -> Self {
        Self { role: Role::System, content: content.into() }
    }
    pub fn user(content: impl Into<String>) -> Self {
        Self { role: Role::User, content: content.into() }
    }
    pub fn assistant(content: impl Into<String>) -> Self {
        Self { role: Role::Assistant, content: content.into() }
    }
}

/// 一个文档（已入库）的元数据快照。
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Document {
    pub id: Uuid,
    pub kb_id: Uuid,
    pub title: String,
    pub source: String,
    pub created_at: DateTime<Utc>,
}

/// 文档切分后的一个片段——RAG 检索的最小单元。
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Chunk {
    pub id: Uuid,
    pub doc_id: Uuid,
    pub idx: u32,
    pub text: String,
    pub token_count: u32,
    /// 标题路径，例如 ["产品手册", "第三章", "支付流程"]——用于回答时给出可读引用。
    pub title_path: Vec<String>,
}

/// 检索命中的一条结果。
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Retrieved {
    pub chunk: Chunk,
    pub score: f32,
}
