# Rust 企业级 RAG AI Agent — 项目规划与学习路线

> 本文档既是工程规划，也是一份**学习路线**。每个阶段会同时给出：
> 1. **做什么**（功能目标 + 可演示的产出）
> 2. **学什么**（对应的 Rust 知识点 + RAG 概念）
> 3. **怎么验**（验证方式，新手不能没有反馈）
> 4. **简历视角**（这一段在简历/面试里怎么讲）

---

## 0. 项目定位（求职视角）

我们不是在做"又一个 LangChain 套壳"。简历上要让面试官看到的是：

- **Rust 工程能力**：异步、错误处理、模块化、工程化能落地。
- **AI 系统理解**：知道 RAG 不是"塞文档进 prompt"那么简单，懂分段、嵌入、向量检索、Rerank、流式输出、多轮上下文管理、引用追溯。
- **企业级思维**：配置/日志/监控/权限/可观测性/部署一条龙。

> 一句话简历描述（终态）：
> 「基于 Rust + Axum + SeaORM + Qdrant 的企业级 RAG AI Agent，支持多源文档接入、向量+关键字混合检索、Rerank、流式生成、多轮会话与 RBAC 权限控制，集成 Prometheus / OpenTelemetry 可观测体系，Docker 一键部署。」

---

## 1. 终态架构（目标蓝图）

```
                ┌──────────────────────────────────────────────┐
                │           Client (Web / CLI / API)           │
                └────────────────────────┬─────────────────────┘
                                         │ HTTPS / SSE
                ┌────────────────────────▼─────────────────────┐
                │           Axum API Gateway                   │
                │  · JWT 认证   · 限流   · tracing 上下文      │
                └─────┬──────────────────────────────┬─────────┘
                      │                              │
            ┌─────────▼─────────┐         ┌──────────▼─────────┐
            │  Ingest Service   │         │   Chat Service     │
            │ 文档接入/切分/    │         │ 检索→Rerank→Prompt │
            │ 向量化            │         │ →LLM→流式输出      │
            └─────┬───────┬─────┘         └──┬─────┬─────┬─────┘
                  │       │                  │     │     │
       ┌──────────▼──┐ ┌──▼────────┐  ┌──────▼─┐ ┌─▼───┐ ┌▼──────┐
       │ PostgreSQL  │ │  Qdrant   │  │  Redis │ │ LLM │ │Embed  │
       │ 文档/会话/  │ │  向量库   │  │ 会话/  │ │ API │ │ API   │
       │ 权限元数据  │ │           │  │ 缓存   │ │     │ │       │
       └─────────────┘ └───────────┘  └────────┘ └─────┘ └───────┘
```

第一阶段我们只搭最左边的骨架，每个阶段往里填一块。

---

## 2. 阶段划分总览

| 阶段 | 主题 | 工期参考 | 能演示什么 |
|---|---|---|---|
| 0 | 环境 & Cargo Workspace 骨架 | 0.5 天 | `cargo run` 打印日志 |
| 1 | Axum HTTP 服务 + 错误层 + 配置 | 1-2 天 | `curl /health` 返回 JSON |
| 2 | LLM Client（OpenAI 兼容 HTTP） | 1-2 天 | `curl /chat` 返回真实 LLM 回答 |
| 3 | 文档加载 + Chunk 切分 | 1-2 天 | 上传 .md/.txt 输出切分结果 |
| 4 | Embedding + Qdrant 向量入库 | 2 天 | 上传文档后向量库可见 |
| 5 | 检索 + Prompt 拼接 + 流式回答 | 2-3 天 | RAG 问答首版能跑 |
| 6 | PostgreSQL + SeaORM 元数据 | 2 天 | 知识库/文档表 CRUD |
| 7 | 多轮会话记忆（Redis） | 1 天 | 连续对话上下文不丢 |
| 8 | JWT 鉴权 + RBAC + 文档级权限 | 2 天 | 不同用户看到不同知识 |
| 9 | tracing + Prometheus + 健康检查 | 1-2 天 | Grafana 看到 QPS / 延迟 |
| 10 | Docker / docker-compose 一键部署 | 1 天 | `docker compose up` 全栈起 |
| ★ | 加分项：Rerank / 混合检索 / Candle 本地推理 | 自由 | 简历亮点 |

**节奏建议**：阶段 0–5 是 MVP（最小可用产品），先把它跑通，再去做后面的"工程化"。新手最忌讳一上来就搭完美架构。

---

## 阶段 0 — 环境 & Cargo Workspace 骨架

### 做什么
- 安装 Rust（rustup）、确认 `cargo --version`。
- 用 **Cargo workspace** 把项目拆成多个 crate：
  ```
  rust-rag/
  ├── Cargo.toml              # workspace 根
  ├── crates/
  │   ├── rag-core/           # 领域模型、trait 定义、错误
  │   ├── rag-llm/            # LLM / Embedding HTTP 客户端
  │   ├── rag-store/          # 数据库 + 向量库访问
  │   ├── rag-server/         # Axum HTTP 服务（二进制）
  │   └── rag-cli/            # 命令行工具，做文档导入等
  └── .env.example
  ```
- 配 `rustfmt.toml`、`.editorconfig`、`.gitignore`。

### 学什么（Rust 知识点）
- **Crate vs Package vs Module**：一个包（package）可以包含多个 crate；一个 crate 是一个编译单元。`lib.rs` = 库 crate，`main.rs` = 二进制 crate。
- **Workspace**：根 `Cargo.toml` 的 `[workspace]` 让多个 crate 共用 `target/` 和依赖锁。**面试常问**：单仓多 crate 怎么组织——这就是答案。
- **可见性**：`pub`、`pub(crate)`、`pub(super)` 的区别。新手常因为忘加 `pub` 导致"莫名找不到"。
- **依赖版本声明**：`workspace.dependencies` 集中管理版本，避免子 crate 版本对不齐（这是企业项目里的标准做法）。

### RAG 概念
- 还没引入业务，只先建立"分层"思维：**核心模型 / 外部依赖 / 接入层** 三层是 RAG 系统的通用骨架，跟 DDD 的 Domain / Infrastructure / Application 几乎一一对应。

### 怎么验
```bash
cargo build           # 全部 crate 都能编译
cargo run -p rag-server   # 起服务（暂时只打印一行日志）
```

### 简历视角
"采用 Cargo Workspace 多 crate 架构，按 core / llm / store / server / cli 分层，便于独立测试与编译加速。"

---

## 阶段 1 — Axum HTTP 服务 + 错误层 + 配置

### 做什么
- 在 `rag-server` 写最小 Axum 应用：`/health` 返回 `{"status":"ok"}`。
- 在 `rag-core` 定义统一错误类型 `AppError`（用 **thiserror**）。
- 让 `AppError` 实现 `IntoResponse`，错误自动变成统一 JSON 响应。
- 用 **config-rs + dotenvy** 加载 `.env` + `config/default.toml`，启动时打印（脱敏后的）配置。
- 引入 **tracing + tracing-subscriber**，请求进出都有日志。

### 学什么（Rust 知识点）
- **`async`/`await` 与 Tokio**：`async fn` 返回一个 `Future`，要由"执行器"驱动；`#[tokio::main]` 帮你把 `main` 包成异步入口。**对比 Go**：Go 的 goroutine 是运行时调度的"绿色线程"，Rust 的 Future 是零成本抽象——你不 `.await` 它就什么都不做（很重要！新手常踩坑）。
- **Result + `?` 操作符**：`?` 等价于"出错就 return"。配合 `From` trait 自动把下层错误转成 `AppError`。
- **thiserror vs anyhow**：库里用 `thiserror`（结构化错误，调用方能 match），应用层（`main.rs` / handler）可以用 `anyhow`（"反正出错就返回"）。这是 Rust 错误处理的最佳实践之一。
- **`IntoResponse` trait**：Axum 用它把任意类型变成 HTTP 响应。让 `AppError` 实现它 = 错误也能 `?` 出去并直接变成 4xx/5xx JSON。
- **State 共享**：`Router::with_state` 把"应用状态"（数据库连接池、配置）通过 `State<AppState>` 注入到 handler。**为什么不用全局变量**：Rust 不鼓励全局可变状态，State 是"显式依赖注入"。
- **tracing 的 Span**：跟日志的区别是 Span 有"层级"和"时间维度"，能跟踪一个请求穿越多层调用。配合 `#[tracing::instrument]` 宏自动给函数加 span。

### RAG 概念
- 暂无，纯工程基建。但这一层做扎实，后面才不会被"加个字段就崩"折磨。

### 怎么验
```bash
curl http://localhost:8080/health
# {"status":"ok","version":"0.1.0"}

curl http://localhost:8080/this-route-does-not-exist
# {"code":"NOT_FOUND","message":"..."}   ← 错误层生效
```
日志里能看到带 `request_id` 的结构化日志。

### 简历视角
"基于 Axum 实现统一错误层（thiserror + IntoResponse），所有错误自动转 JSON 响应；tracing 全链路日志携带 request_id。"

---

## 阶段 2 — LLM Client（OpenAI 兼容 HTTP）

### 做什么
- 在 `rag-llm` 用 **reqwest** 实现一个 `LlmClient`：
  ```rust
  #[async_trait]
  pub trait LlmClient: Send + Sync {
      async fn chat(&self, messages: Vec<ChatMessage>) -> Result<ChatResponse, LlmError>;
      async fn chat_stream(&self, messages: Vec<ChatMessage>)
          -> Result<BoxStream<'static, Result<ChatChunk, LlmError>>, LlmError>;
  }
  ```
- 实现 `OpenAiCompatibleClient`（DeepSeek / 智谱 GLM / 阿里百炼都能复用，因为接口都是 OpenAI 格式）。
- 在 `rag-server` 加 `/chat` 路由，调用 LLM 直接返回（先不带检索）。
- 加 **流式输出**（SSE）：`/chat/stream` 用 `axum::response::sse`。

### 学什么（Rust 知识点）
- **trait + 多态**：把"调谁的 LLM"抽象成 trait，未来换 OpenAI / Claude / Candle 本地都不用改业务层。**对比 Java**：trait 像 interface，但更强（可以加默认方法、关联类型、还能做静态分发）。
- **`async_trait` 宏**：标准 Rust 的 trait 不能直接写 `async fn`（已有进展但仍不成熟），用 `#[async_trait]` 宏绕过。**面试加分点**：能解释清楚"为什么 async fn in trait 历史上是难题"——答案是 Future 类型不固定大小，trait object 装不下。
- **`Send + Sync` bound**：多线程能传递的类型才能在 Tokio 多线程运行时里跨 await 点流转。新手最早撞上的"诡异编译错误"通常都是这个。
- **`Box<dyn Stream>` / `BoxStream`**：流式响应是一个"未来会陆续吐出多个 chunk"的东西，类型本身大小不定，所以用 `Box` 装。
- **serde 的 `#[serde(rename_all = "snake_case")]`**：OpenAI 接口字段是 snake_case，Rust 习惯 camelCase 或 snake_case，rename 让两边对齐。
- **错误隔离**：HTTP 错误、JSON 解析错误、API 业务错误（4xx/5xx body）要分开建模，不要全塞 `String`——这样上层才能"超时就重试，鉴权失败就报错"。

### RAG 概念
- **Chat 接口的 messages 数组语义**：`system`（角色设定）/ `user`（用户输入）/ `assistant`（模型回复）/ `tool`（工具结果）。这是后面多轮会话和 Agent 调工具的基础。
- **流式输出**：用户体验关键。RAG 系统几乎都需要 SSE 或 WebSocket 把 token 一个个推给前端。

### 怎么验
```bash
curl -X POST http://localhost:8080/chat \
  -H 'Content-Type: application/json' \
  -d '{"messages":[{"role":"user","content":"用一句话介绍 RAG"}]}'
```
返回真实 LLM 回答；流式接口用 `curl -N` 能看到 token 一段段流出。

### 简历视角
"抽象 LlmClient trait 屏蔽不同模型供应商；基于 reqwest + futures::Stream 实现 SSE 流式输出，首字延迟 < 1s。"

---

## 阶段 3 — 文档加载 + Chunk 切分

### 做什么
- `POST /documents` 接受文本/Markdown 上传，存到本地 `data/raw/<id>.md`（先不进数据库）。
- 实现 `chunker` 模块：把长文本切成 ~500 token 的块，**带重叠**（overlap，常用 50–100 token）。
- 切分策略 v1：按"段落 → 句子"递归切分（保证切在自然边界，不会把一句话劈半）。

### 学什么（Rust 知识点）
- **字符串 vs 字节 vs 字符**：`&str` 是 UTF-8 字节切片；`.len()` 返回字节数不是字符数；中文一个字 3 字节。新手切分中文文档最容易踩这个坑。用 `unicode-segmentation` crate 或者 `chars().count()`。
- **迭代器（Iterator trait）**：切分本质是 `Iterator<Item = Chunk>`，链式调用 `.map().filter().collect()`，零成本抽象。**面试常考**：迭代器为什么能比手写循环还快——因为编译器能展开 + 内联。
- **生命周期标注**：如果 chunk 是 `&str` 借用原文，需要 `'a`；如果是 `String` 自有，则无生命周期问题。新手建议先全部用 `String` 拥有数据，性能优化再说。
- **错误传播**：文件 IO 错误 → `std::io::Error` → `AppError`，全靠 `From` trait + `?` 把链路串起来。

### RAG 概念
- **为什么要 Chunk**：LLM 上下文有限 + 嵌入模型对长文本效果差 + 检索粒度要细。
- **Chunk 大小权衡**：太小 → 上下文丢失；太大 → 检索精度差、嵌入失真。500 tokens + 50 重叠是工业界常见起点。
- **结构化文档（Markdown / PDF）的 Chunk**：要保留标题层级当 metadata，回答时能给出"出自 X 文档第 Y 节"。

### 怎么验
```bash
curl -X POST http://localhost:8080/documents -F file=@README.md
# 返回 {"document_id":"...","chunks":12}
```

### 简历视角
"实现按段落-句子递归切分的 Chunker，正确处理 UTF-8 多字节字符，支持 Markdown 标题层级保留作为引用元数据。"

---

## 阶段 4 — Embedding + Qdrant 向量入库

### 做什么
- 在 `rag-llm` 加 `EmbeddingClient` trait，用 BGE / 智谱 / 阿里 embedding API 都能塞进来。
- 在 `rag-store` 用 Qdrant 官方 Rust SDK 建集合（collection），写入向量。
- 文档上传流程改造：上传 → 切分 → 批量 embedding → 写 Qdrant，每个点带 metadata（doc_id、chunk_idx、原文片段）。
- 用 **docker-compose** 起本地 Qdrant（http://localhost:6333）。

### 学什么（Rust 知识点）
- **批处理与并发**：嵌入要批量（一次发 32–64 条），Rust 用 `chunks(32)` + `futures::stream::iter().buffer_unordered(N)` 控制并发度——**面试加分**：能解释 `buffer_unordered` 与 `for_each_concurrent` 的语义差别。
- **Arc / 克隆便宜的客户端**：reqwest::Client 内部已经是 Arc，可以放心 clone；自己写 client 时 `Arc<Inner>` 包一下也是常见模式。
- **`?Sized` 与 trait object**：把 client 存进 `Arc<dyn EmbeddingClient + Send + Sync>` 是常见用法，**为什么需要 `?Sized`**——trait object 本身没有固定大小。
- **配置驱动**：embedding 模型名、向量维度、Qdrant URL 全走 config，不要硬编码。

### RAG 概念
- **嵌入（Embedding）**：把文本映射到固定维度的向量空间（如 1024 维），语义相近的文本向量距离近。**关键是统一**：入库和查询必须用同一个模型。
- **向量距离**：Cosine vs Dot vs L2。BGE / OpenAI 的 embeddings 都是已归一化的，cosine ≈ dot product，性能上 dot 更快。
- **向量数据库选型**：Qdrant（Rust 写的，SDK 成熟）/ Milvus（C++，分布式强）/ pgvector（Postgres 扩展，简单场景够用）。我们选 Qdrant 是因为 Rust 生态最自然。
- **HNSW 索引**：Qdrant 默认用 HNSW（分层小世界图），近似最近邻检索 ANN，O(log N) 量级。面试常被问"为什么不直接暴力比较"——百万级向量暴力查 100ms+，HNSW 1ms。

### 怎么验
```bash
docker compose up -d qdrant
curl -X POST http://localhost:8080/documents -F file=@some-doc.md
# 然后访问 http://localhost:6333/dashboard 能看到向量
```

### 简历视角
"基于 Qdrant 构建向量索引，支持 1024 维 cosine 相似度检索；嵌入流水线使用 buffer_unordered 控制并发，吞吐 200+ chunks/s。"

---

## 阶段 5 — 检索 + Prompt 拼接 + 流式回答（MVP 完成！）

### 做什么
- `POST /chat` 改造：
  1. 把 user 问题做 embedding
  2. Qdrant top-k 检索（k=5）
  3. 拼成 prompt：`系统提示 + 检索到的片段 + 用户问题`
  4. 调 LLM，流式返回，response 里附带 `citations`（哪些 chunk 被用了）
- 在系统提示里强约束："仅基于以下材料回答，无依据时说不知道"。

### 学什么（Rust 知识点）
- **组合 vs 继承**：把"检索 → 拼接 → 生成"做成 `RagPipeline` 结构体，每个阶段是独立可测的方法。Rust 没有继承，靠组合 + trait 完成"多态 + 复用"。
- **测试**：为每个步骤写单元测试。`#[tokio::test]` 跑异步测试；用 trait 替身（mock）注入假的 LLM/Embedding 客户端，避免测试时打真 API。**面试常被问**："Rust 怎么 mock"——答：trait + mockall crate 或手写 fake 实现。
- **流式 + 引用**：先把 citations 信息发一个 SSE event，再开始流式 token。

### RAG 概念
- **Top-k**：检索几条片段。k 太小召回不够，太大上下文挤爆。常用 5。
- **Prompt 模板**：把"角色 + 检索内容 + 用户问题 + 输出格式要求"组装成稳定模板。生产里通常用专门的 prompt 库（minijinja / askama），我们先手写，等模板多了再上模板引擎。
- **Hallucination（幻觉）控制**：通过强约束 prompt + 必须给引用，让模型在没材料时承认不知道。
- **召回 / 准确率**：检索的两个核心指标。MVP 先跑通，阶段★的 Rerank 才是提升它的杀手锏。

### 怎么验
```bash
# 先入库一篇你熟的文档（比如简历或某篇博客）
curl -X POST :8080/chat \
  -d '{"messages":[{"role":"user","content":"<问那篇文档里的事实>"}]}'
# 看回答是否引用正确、流式输出顺畅
```

### 简历视角（MVP 完成的描述）
"端到端 RAG 链路：用户问题 → embedding → Qdrant top-k 检索 → 上下文拼接 → LLM 流式回答（带引用），首字延迟 < 1.5s。"

---

## 阶段 6 — PostgreSQL + SeaORM 元数据

### 做什么
- 起本地 Postgres（docker-compose）。
- 用 **SeaORM Migration** 建表：`users`、`knowledge_bases`、`documents`、`chunks`（chunk 可以只存元数据，向量本体在 Qdrant）、`conversations`、`messages`。
- 文档上传改造：先写 `documents` 拿到 ID，再切分写 `chunks`（同步写 Qdrant），事务保证一致。
- 加列表 / 详情接口（`GET /documents` / `GET /documents/:id`）。

### 学什么（Rust 知识点）
- **SeaORM 的 ActiveModel 模式**：`ActiveModel` 表示"待插入/更新的可变状态"，`Model` 表示"已读出的不可变快照"。**对比 Java JPA**：JPA 是 dirty checking 自动，SeaORM 是显式 `Set(value)`。
- **连接池**：`DatabaseConnection` 内部就是连接池，`Arc` 包一下放进 AppState，多 handler 共用。
- **事务**：`db.begin().await?` 拿到 `DatabaseTransaction`；中间任一步失败 `?` 抛出，事务自动回滚（drop 时 rollback）。
- **`Result<T, E>` 与 `?` 配合事务**：要小心"先写 Postgres 再写 Qdrant 失败"导致的不一致——Saga 或 outbox 模式入门，这是分布式数据一致性的经典话题，**面试加分点**。

### RAG 概念
- **元数据 vs 向量**：向量库存"语义"，关系库存"事实"（谁的、什么时候、属于哪个知识库、权限）。两个 ID 一一对应。
- **多知识库（Knowledge Base）**：一个用户可以有多个知识库；查询时按 KB 过滤——这是企业 RAG 的常见组织方式。

### 怎么验
- `sea-orm-cli migrate up` 跑迁移成功。
- 上传文档后 Postgres 有记录、Qdrant 也有点，数量一致。

### 简历视角
"基于 SeaORM ActiveModel + Migration 实现知识库/文档/会话元数据管理；事务保证 Postgres 与 Qdrant 的写入一致。"

---

## 阶段 7 — 多轮会话记忆（Redis）

### 做什么
- 引入 Redis 存最近 N 轮对话（按 conversation_id key）。
- `/chat` 接受 `conversation_id`：每次把历史 + 新问题一起发给 LLM。
- 历史长了要"摘要压缩"：超过阈值时让 LLM 把早期对话总结成一段话存回去。

### 学什么（Rust 知识点）
- **`deadpool-redis` / `redis-rs`** 的连接池用法。
- **序列化策略**：`serde_json` 还是 `bincode`？Redis 里存 JSON 更易调试，存 bincode 更省空间——典型的 tradeoff。
- **超时与重试**：`tokio::time::timeout` 包一层，避免 Redis 挂掉拖垮整个请求。

### RAG 概念
- **短期记忆（窗口） vs 长期记忆（摘要）**：业界常用混合策略——最近 K 轮原文 + 更早内容的摘要。
- **会话隔离**：不同用户的会话不能串。这一步把 "RAG 检索结果" 也看作上下文一部分。

### 简历视角
"基于 Redis 的混合记忆策略：保留最近 K 轮原文 + LLM 摘要压缩历史，平衡上下文长度与信息保真。"

---

## 阶段 8 — JWT 鉴权 + RBAC + 文档级权限

### 做什么
- 用 **jsonwebtoken** crate 做登录签发 + 中间件校验。
- Axum middleware 解析 token → 注入 `CurrentUser` extractor。
- RBAC：`role` 表 + `permission` 表 + `role_permission` 关联；用户操作时校验。
- 文档级 ACL：`document_acl` 表（user_id / kb_id / can_read / can_write）；检索时把 ACL 条件下推到 Qdrant 的 filter（payload filter）。

### 学什么（Rust 知识点）
- **Axum Extractor**：实现 `FromRequestParts` trait，在 handler 签名里写 `user: CurrentUser` 就自动校验。**强大之处**：把"通用前置逻辑"和"业务"完全解耦。
- **中间件 / Tower Layer**：限流、CORS、压缩都是 Layer，可叠加。`ServiceBuilder` 像洋葱一样套。

### RAG 概念
- **检索时权限下推**：不能"查完再过滤"——可能本来 top-5 都没权限的，剩下 0 条。要在向量查询时就把 ACL 条件作为 filter。Qdrant payload filter 支持。
- **审计日志**：谁查了什么、看到了哪些片段，全要落审计表。企业落地必备。

### 简历视角
"JWT + RBAC 多级权限模型；向量检索阶段下推 ACL filter，避免"看见再过滤"的越权风险。"

---

## 阶段 9 — tracing + Prometheus + 健康检查

### 做什么
- `metrics` + `metrics-exporter-prometheus` 暴露 `/metrics`。
- 关键指标：QPS、延迟分位（P50/P95/P99）、LLM token 用量、Qdrant 检索耗时、错误率。
- 健康检查：`/health/live`（进程存活）、`/health/ready`（依赖都通）。
- OpenTelemetry：tracing 数据导出到 Jaeger/Tempo（可选）。

### 学什么（Rust 知识点）
- **`metrics` 宏家族**：`counter!()`、`histogram!()`、`gauge!()`，一行埋点。
- **结构化日志字段**：`tracing::info!(user_id = %uid, "...")`，`%` 是 Display，`?` 是 Debug。

### RAG 概念
- **AI 系统的可观测性**：除常规 web 指标，还要监控**模型相关**：每次请求的 token 数、检索命中率、回答中"我不知道"的比例（异常飙升 = 知识库缺）。这块在简历里特别值钱。

### 简历视角
"全链路 tracing + Prometheus 指标，覆盖 LLM token 消耗、Qdrant 检索 P99、回答置信度等业务指标，结合 Grafana 实现 SRE 级可观测。"

---

## 阶段 10 — Docker / docker-compose 一键部署

### 做什么
- 多阶段 Dockerfile：`cargo build --release` 阶段 + `gcr.io/distroless/cc` 运行阶段，最终镜像 < 50MB。
- `docker-compose.yml`：app + postgres + qdrant + redis + prometheus + grafana。
- README 一键起。

### 学什么（Rust 知识点）
- **静态链接 + musl**：可选构建产物，体积更小、依赖更少。
- **构建缓存**：用 `cargo-chef` 让依赖层先缓存，业务代码改动不重编依赖（CI 提速 5-10x，**面试讲这个细节会让人眼前一亮**）。

### 简历视角
"多阶段 Docker 构建 + cargo-chef 缓存依赖层，CI 构建时间从 8min 降到 90s；docker-compose 一键拉起完整观测栈。"

---

## ★ 加分项（按时间情况选做）

| 项 | 加分点 | 工期 |
|---|---|---|
| **Hybrid Search**：BM25 关键字 + 向量混合检索（RRF 融合） | RAG 工程深度 | 1-2 天 |
| **Rerank**：用 bge-reranker 或 LLM 做 cross-encoder 重排 | 检索精度 +10-20% | 1 天 |
| **Candle 本地 Embedding**：用 Rust 原生推理 BGE-small | 纯 Rust 亮点 | 2-3 天 |
| **WASM 插件**：让用户写 WASM 扩展自定义检索/后处理 | 架构亮点 | 3+ 天 |
| **Eval 评测脚本**：用一组 Q&A 自动评 RAG 质量 | 工程闭环 | 1 天 |
| **前端 Demo**：极简 React/Vue 聊天页（接 SSE） | 演示效果 | 1 天 |

---

## 6. 学习资源（精选，不用都看）

- **Rust 语法**：The Rust Book（中文版）→ Rust By Example → Rustlings 练习。
- **Async**：tokio.rs/tokio/tutorial（官方教程，最权威）。
- **Axum**：官方 examples 仓库，从 `hello-world` 看到 `sse`。
- **SeaORM**：官方文档 + 自带的 `sea-orm-cli generate entity` 能反向生成代码读着学。
- **RAG 概念**：Pinecone / Qdrant 官方博客的 "RAG best practices" 系列。
- **简历讲故事**：看一些 GitHub 上 star 多的 Rust 项目 README 怎么写的，学结构。

---

## 7. 协作约定（写给我自己 = AI）

- 每个阶段开工前，先列**知识点清单**与**最小验证步骤**，再动手写代码。
- 写代码时**同步讲解**：每引入一个新 crate / 宏 / trait 都解释为什么。
- 每阶段结束给一份**面试讲解稿**：「这一段我做了什么 + 为什么这么做 + 还能怎么优化」。
- 节奏控制：一次只推进一个阶段；阶段中间出 bug 优先讲清根因再修，不要"打哪指哪"——这是新手最容易养成的坏习惯。

---

## 8. 下一步

阶段 0 准备好就动手：

1. 我来初始化 Cargo Workspace + 子 crate 骨架。
2. 同步给你讲：workspace 是什么、为什么这么拆、`pub(crate)` 跟 `pub` 区别、`.gitignore` 为什么必须忽略 `target/` 和 `.env`。
3. 跑通 `cargo build` 后再进入阶段 1。

要不要现在就开始阶段 0？或者你想先调整哪个阶段的设计、加/减某些技术点，先告诉我。

