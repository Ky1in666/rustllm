//! rag-core
//!
//! 领域核心：模型类型、trait 抽象、错误。
//! 此 crate **不依赖任何具体外部服务**（无 reqwest / 无数据库驱动），
//! 这样 LLM、向量库、HTTP 框架都可以独立替换。

pub mod error;
pub mod model;

pub use error::{AppError, AppResult};
