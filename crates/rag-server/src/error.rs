//! HTTP 错误层：把 `AppError` 自动转成统一 JSON 响应。
//!
//! ## 设计取舍
//! - **孤儿规则**：不能直接给 `rag_core::AppError` 实现 `axum::IntoResponse`
//!   （AppError 在外部 crate，IntoResponse 也在外部 crate）。
//!   解法是 newtype `ApiError(AppError)`，规则就破了。
//! - **`From<AppError>` for `ApiError`**：让 handler 里 `?` 直接把 AppError 抛出去
//!   也能自动变 ApiError。
//! - **响应结构**统一为 `{ "code": "...", "message": "..." }`，前端处理简单。
//!
//! 后续 LLM/向量库出错时只要一路 `?` 上抛，最终都会被这里转成合适的 4xx/5xx。

use axum::{
    http::StatusCode,
    response::{IntoResponse, Response},
    Json,
};
use serde::Serialize;
use tracing::{error, warn};

use rag_core::AppError;

#[derive(Debug)]
pub struct ApiError(pub AppError);

impl<E: Into<AppError>> From<E> for ApiError {
    fn from(value: E) -> Self {
        Self(value.into())
    }
}

#[derive(Serialize)]
struct ErrorBody {
    code: &'static str,
    message: String,
}

impl IntoResponse for ApiError {
    fn into_response(self) -> Response {
        let (status, code) = match &self.0 {
            AppError::InvalidArgument(_) => (StatusCode::BAD_REQUEST, "INVALID_ARGUMENT"),
            AppError::NotFound(_)        => (StatusCode::NOT_FOUND, "NOT_FOUND"),
            AppError::Unauthorized       => (StatusCode::UNAUTHORIZED, "UNAUTHORIZED"),
            AppError::Llm(_)             => (StatusCode::BAD_GATEWAY, "LLM_ERROR"),
            AppError::VectorStore(_)     => (StatusCode::BAD_GATEWAY, "VECTOR_STORE_ERROR"),
            AppError::Database(_)        => (StatusCode::INTERNAL_SERVER_ERROR, "DATABASE_ERROR"),
            AppError::Config(_)
            | AppError::Internal(_)      => (StatusCode::INTERNAL_SERVER_ERROR, "INTERNAL"),
        };

        // 4xx 用 warn（多半是调用方问题），5xx 用 error（多半是我们的问题）
        if status.is_server_error() {
            error!(error = %self.0, code, "请求处理失败 (5xx)");
        } else {
            warn!(error = %self.0, code, "请求被拒 (4xx)");
        }

        let body = ErrorBody { code, message: self.0.to_string() };
        (status, Json(body)).into_response()
    }
}

pub type ApiResult<T> = Result<T, ApiError>;
