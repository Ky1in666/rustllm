use thiserror::Error;

/// 全应用统一错误类型。
///
/// 设计取舍：
/// - 用 `thiserror` 给每种错误一个明确变体，调用方可以 `match` 判断处理策略。
/// - 顶层应用（rag-server / rag-cli）把它转成 HTTP 响应或 CLI 退出码。
/// - 暂时不内嵌底层 crate 的错误类型（reqwest / sqlx 等），
///   而是在各自 crate 里定义子错误，再通过 `#[from]` 升到这里——
///   保持 core 不依赖外部 crate。
#[derive(Debug, Error)]
pub enum AppError {
    #[error("配置错误: {0}")]
    Config(String),

    #[error("参数无效: {0}")]
    InvalidArgument(String),

    #[error("未找到资源: {0}")]
    NotFound(String),

    #[error("未授权")]
    Unauthorized,

    #[error("LLM 调用失败: {0}")]
    Llm(String),

    #[error("向量库错误: {0}")]
    VectorStore(String),

    #[error("数据库错误: {0}")]
    Database(String),

    #[error("内部错误: {0}")]
    Internal(String),
}

pub type AppResult<T> = Result<T, AppError>;
