# rust-rag

基于 Rust 的企业级 RAG AI Agent 项目。

详细设计与学习路线见 [PLAN.md](./PLAN.md)。

## 目录结构

```
rust-rag/
├── Cargo.toml              # workspace 根
├── crates/
│   ├── rag-core/           # 领域模型 / trait / 错误（无外部依赖）
│   ├── rag-llm/            # LLM + Embedding 客户端（OpenAI 兼容）
│   ├── rag-store/          # Postgres + Qdrant 持久化
│   ├── rag-server/         # Axum HTTP 服务（二进制）
│   └── rag-cli/            # 命令行工具（二进制）
├── config/
│   └── default.toml        # 默认配置
├── .env.example            # 环境变量模板
├── PLAN.md                 # 项目规划与学习路线
└── README.md
```

## 快速开始

```bash
# 1. 复制环境变量模板并填入真实 API key
cp .env.example .env
$EDITOR .env

# 2. 编译
cargo build

# 3. 启动 server（当前阶段仅打印日志）
cargo run -p rag-server
```

## 阶段进度

- [x] **阶段 0**：Cargo Workspace 骨架
- [x] **阶段 1**：Axum 服务 + 错误层 + 配置加载
- [ ] 阶段 2：LLM Client（OpenAI 兼容 + 流式）
- [ ] 阶段 3：文档加载 + Chunk 切分
- [ ] 阶段 4：Embedding + Qdrant
- [ ] 阶段 5：检索 + Prompt + 流式回答（MVP）
- [ ] 阶段 6+：见 PLAN.md
