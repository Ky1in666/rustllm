//! HTTP 路由定义。
//!
//! 阶段 1 提供：
//! - `GET  /health`       存活探针
//! - `GET  /version`      版本/构建信息
//! - `GET  /demo/error`   故意抛错，验证统一错误响应
//!
//! 阶段 2 新增：
//! - `POST /chat`         非流式 LLM 调用
//! - `POST /chat/stream`  SSE 流式 LLM 调用
//!
//! 全局 fallback 处理未匹配路由。

use axum::{
    extract::State,
    http::StatusCode,
    response::IntoResponse,
    routing::{get, post},
    Json, Router,
};
use serde::Serialize;
use tower_http::trace::{DefaultMakeSpan, DefaultOnResponse, TraceLayer};
use tracing::Level;

use rag_core::AppError;

use crate::{
    chat::{chat, chat_stream},
    error::{ApiError, ApiResult},
    state::AppState,
};

pub fn build_router(state: AppState) -> Router {
    Router::new()
        .route("/health", get(health))
        .route("/version", get(version))
        .route("/demo/error", get(demo_error))
        .route("/chat", post(chat))
        .route("/chat/stream", post(chat_stream))
        .fallback(not_found)
        .layer(
            TraceLayer::new_for_http()
                .make_span_with(DefaultMakeSpan::new().level(Level::INFO))
                .on_response(DefaultOnResponse::new().level(Level::INFO)),
        )
        .with_state(state)
}

#[derive(Serialize)]
struct HealthBody {
    status: &'static str,
    version: &'static str,
}

#[tracing::instrument(skip(_state))]
async fn health(State(_state): State<AppState>) -> Json<HealthBody> {
    Json(HealthBody {
        status: "ok",
        version: env!("CARGO_PKG_VERSION"),
    })
}

#[derive(Serialize)]
struct VersionBody {
    name: &'static str,
    version: &'static str,
    chat_model: String,
    embedding_model: String,
}

#[tracing::instrument(skip(state))]
async fn version(State(state): State<AppState>) -> Json<VersionBody> {
    Json(VersionBody {
        name: env!("CARGO_PKG_NAME"),
        version: env!("CARGO_PKG_VERSION"),
        chat_model: state.config.llm.chat_model.clone(),
        embedding_model: state.config.llm.embedding_model.clone(),
    })
}

/// 故意抛一个错——验证统一错误响应。
#[tracing::instrument]
async fn demo_error() -> ApiResult<Json<()>> {
    Err(ApiError(AppError::InvalidArgument(
        "这是一个示例错误，用于验证统一错误层".into(),
    )))
}

async fn not_found() -> impl IntoResponse {
    let body = serde_json::json!({
        "code": "NOT_FOUND",
        "message": "路由不存在",
    });
    (StatusCode::NOT_FOUND, Json(body))
}
