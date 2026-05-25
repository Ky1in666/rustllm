use tracing::info;

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    tracing_subscriber::fmt::init();
    info!("rag-cli 阶段 0 占位——阶段 3+ 会接入文档导入命令");
    Ok(())
}
