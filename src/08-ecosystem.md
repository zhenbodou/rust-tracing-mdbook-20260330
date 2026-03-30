# tracing 生态 crate 地图

这一章给你一张实战导向的地图，知道每个 crate 负责什么，避免一上来就被名字绕晕。

## 核心层

### `tracing`

你平时最直接使用的 crate。

提供：

- `info!` / `warn!` / `error!`
- `span!` / `info_span!`
- `#[instrument]`
- `Instrument` trait

### `tracing-core`

底层抽象，一般业务项目不直接依赖。

你只需要知道：

- 它是整个生态的基础接口层
- 大多数时候由上层 crate 间接使用

### `tracing-attributes`

提供 `#[instrument]` 等属性宏。通常作为 `tracing` 的默认能力存在，你不一定会单独显式加它。

## 收集与输出层

### `tracing-subscriber`

最重要的配套 crate，没有之一。

负责：

- `Registry`
- `Layer`
- `fmt`
- `EnvFilter`

几乎所有服务端项目都会用到它。

### `tracing-appender`

负责：

- 滚动文件日志
- 非阻塞写入
- `WorkerGuard`

只要你想把 tracing 输出到文件，这个 crate 基本都会出现。

### `tracing-log`

当项目或第三方库还在用 `log` crate 时，它可以做桥接，把 `log` 事件转进 `tracing` 体系。

适合：

- 渐进式迁移老项目
- 混合生态接入

## 诊断层

### `tracing-error`

把错误和 span 上下文串起来，增强诊断体验。

### `color-eyre` / `eyre`

它们不是 tracing 官方 crate，但和 `tracing-error` 组合非常常见，适合 CLI、后台任务、服务启动阶段的诊断。

## 异步与性能观察层

### `console-subscriber`

如果你在调 `Tokio` 异步任务卡顿、资源等待、任务调度问题，这个工具很有帮助。

它能让你看到：

- task 生命周期
- poll 次数
- 资源等待
- 锁竞争

它更偏“异步运行时诊断”，不是通用业务日志方案。

## Web / RPC 集成层

### `tower-http::trace`

HTTP 服务里非常常用。

适合：

- `axum`
- `tower`
- 基于 tower middleware 的服务

它能自动给请求建立 span，并在响应完成时打出事件。

### `axum`

虽然它不是 tracing crate，但与 tracing 的配合非常自然。常见搭配是：

- `TraceLayer`
- 自定义 request span 字段
- 把 request id、user id、route、status code 统一落到 span

## 分布式追踪层

### `tracing-opentelemetry`

把 tracing 数据桥接到 OpenTelemetry。

### `opentelemetry`

OpenTelemetry API 和 SDK 的核心 crate。

### `opentelemetry-otlp`

通过 OTLP 协议把 trace 导到 collector、Jaeger、Tempo、Datadog、Honeycomb 等系统。

## 我建议的学习顺序

按实战价值排序，优先掌握：

1. `tracing`
2. `tracing-subscriber`
3. `tracing-appender`
4. `tower-http::trace`
5. `tracing-error`
6. `tracing-opentelemetry`
7. `console-subscriber`

先把单进程服务的结构化日志做扎实，再进入分布式追踪，会顺很多。
