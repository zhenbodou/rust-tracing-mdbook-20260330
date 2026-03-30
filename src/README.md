# Rust Tracing 从入门到生产实践

这本书围绕 Rust 里的 `tracing` 生态来写，目标不是只教你“怎么打印日志”，而是帮助你建立一套面向生产环境的可观测性思维：

- 什么时候该用 `event`，什么时候该用 `span`
- `Subscriber`、`Registry`、`Layer` 到底如何组合
- `EnvFilter`、JSON 日志、滚动文件、异步非阻塞写入如何落地
- `Tokio` 异步任务里的上下文传播怎么做才不丢
- 错误链、诊断、OpenTelemetry、HTTP 框架集成怎么串起来
- 生产环境里如何控制字段设计、敏感信息、采样、性能和运维成本

## 适合谁

- 刚接触 Rust，可是已经知道“仅靠 `println!` 不够了”的同学
- 已经在写服务端程序，想把日志升级为结构化追踪的同学
- 需要把 `tracing` 真正带到生产环境，而不是停留在 demo 的同学

## 你会学到的 crate

- `tracing`
- `tracing-core`
- `tracing-subscriber`
- `tracing-appender`
- `tracing-log`
- `tracing-error`
- `tracing-opentelemetry`
- `opentelemetry` / `opentelemetry-otlp`
- `tower-http::trace`
- `console-subscriber`

## 目录结构

这本书现在被放在独立目录 `tracing-book/` 中，避免污染主工程：

- `tracing-book/book.toml`：mdBook 配置
- `tracing-book/src/`：书稿正文
- `tracing-book/examples/tracing-production-app/`：本书配套的独立生产级示例工程

## 如何阅读

1. 先看“为什么是 tracing”和“核心心智模型”
2. 然后跑一下快速上手和生产示例
3. 再进入过滤、异步、错误、OpenTelemetry 与生产设计章节

## 如何运行本书

```bash
cd tracing-book
mdbook serve --open
```

如果你只想构建静态文件：

```bash
cd tracing-book
mdbook build
```

## 如何运行配套示例

```bash
cd tracing-book/examples/tracing-production-app
RUST_LOG=info,tracing_production_app=debug cargo run
```

示例会输出：

- 控制台可读日志
- `logs/` 目录下的结构化 JSON 日志
- 请求、数据库、缓存、审计事件、后台指标等完整链路

接下来我们从“为什么 `tracing` 比传统日志更适合现代 Rust 服务”开始。
