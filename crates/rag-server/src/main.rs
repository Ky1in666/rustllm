//! rag-server 入口。
//!
//! 启动序列：
//! 1. 加载 `.env` → 注入到进程环境变量
//! 2. 初始化 tracing（默认 info；可用 RUST_LOG 覆盖）
//! 3. 加载配置（TOML + 环境变量），打印脱敏摘要
//! 4. 构建 AppState、Router
//! 5. tokio::net::TcpListener 监听，axum::serve 跑

use std::{net::SocketAddr, sync::Arc, time::Duration};

use anyhow::Context;
use rag_llm::{LlmClient, OpenAiCompatibleClient};
use tracing::info;

mod chat;
mod config;
mod error;
mod routes;
mod state;

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    // ① .env：本地开发用，生产容器靠真实环境变量；不存在不报错
    let _ = dotenvy::dotenv();

    // ② 日志：默认 info,rag_*=debug；用 RUST_LOG 可覆盖
    tracing_subscriber::fmt()
        .with_env_filter(
            tracing_subscriber::EnvFilter::try_from_default_env()
                .unwrap_or_else(|_| "info,rag_server=debug,rag_llm=debug".into()),
        )
        .with_target(true)
        .init();

    // ③ 配置（强类型，启动期校验）
    let cfg = config::AppConfig::load().context("加载配置失败")?;
    info!(
        version = env!("CARGO_PKG_VERSION"),
        host = %cfg.server.host,
        port = cfg.server.port,
        chat_model = %cfg.llm.chat_model,
        embedding_model = %cfg.llm.embedding_model,
        embedding_dim = cfg.llm.embedding_dim,
        qdrant = %cfg.qdrant.url,
        "rag-server 启动",
    );

    // ④ LLM 客户端：缺 key 不算致命，启动后 /chat 返回错误而已
    let llm: Option<Arc<dyn LlmClient>> = if cfg.llm.api_key.is_empty() {
        tracing::warn!(
            "LLM api_key 未配置——/chat 端点将返回 500。请在 .env 设置 RAG_LLM__API_KEY",
        );
        None
    } else {
        let client = OpenAiCompatibleClient::new(
            &cfg.llm.base_url,
            cfg.llm.api_key.expose(),
            Duration::from_secs(cfg.llm.timeout_secs),
        )
        .context("构建 LLM 客户端失败")?;
        info!(base_url = %cfg.llm.base_url, "LLM 客户端就绪");
        Some(Arc::new(client))
    };

    // ⑤ 状态 + 路由
    let state = state::AppState::new(cfg.clone(), llm);
    let app = routes::build_router(state);

    // ⑥ 起服务
    let addr: SocketAddr = format!("{}:{}", cfg.server.host, cfg.server.port)
        .parse()
        .context("解析监听地址失败")?;
    let listener = tokio::net::TcpListener::bind(addr)
        .await
        .with_context(|| format!("绑定 {addr} 失败"))?;
    info!(%addr, "HTTP 监听中");

    axum::serve(listener, app).await.context("HTTP 服务异常退出")?;
    Ok(())
}
