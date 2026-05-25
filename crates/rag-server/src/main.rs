use tracing::info;

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    // 1. 加载 .env（不存在不报错——生产容器里靠真实环境变量）
    let _ = dotenvy::dotenv();

    // 2. 初始化日志：默认 info 级，支持通过 RUST_LOG 覆盖
    tracing_subscriber::fmt()
        .with_env_filter(
            tracing_subscriber::EnvFilter::try_from_default_env()
                .unwrap_or_else(|_| "info,rag_server=debug".into()),
        )
        .with_target(true)
        .init();

    info!(version = env!("CARGO_PKG_VERSION"), "rag-server 启动");
    info!("阶段 0 占位：HTTP 路由将在阶段 1 接入");

    // 3. 占位：阶段 1 会在这里启动 Axum 监听
    let _ = rag_core::AppResult::<()>::Ok(());
    let _ = rag_llm::placeholder();
    let _ = rag_store::placeholder();

    Ok(())
}
