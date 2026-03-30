# OpenTelemetry 与分布式追踪

当你的服务开始跨进程、跨服务协作时，仅靠本地日志已经不够了。这时就该把 `tracing` 接到 OpenTelemetry。

## 1. tracing 和 OpenTelemetry 的关系

可以这样理解：

- `tracing`：Rust 应用内的埋点与事件模型
- OpenTelemetry：跨语言、跨平台的遥测标准

桥接它们的常用 crate 是：

- `tracing-opentelemetry`
- `opentelemetry`
- `opentelemetry-otlp`

## 2. 典型用途

当一个请求会经历：

- API Gateway
- 用户服务
- 订单服务
- 支付服务

你希望看到一条贯穿全链路的 trace，而不只是每个服务各写各的日志。

## 3. 基本接线思路

```rust
use tracing_subscriber::prelude::*;

let telemetry_layer = tracing_opentelemetry::layer().with_tracer(tracer);

tracing_subscriber::registry()
    .with(tracing_subscriber::EnvFilter::new("info"))
    .with(tracing_subscriber::fmt::layer())
    .with(telemetry_layer)
    .init();
```

这表示：

- 既保留本地日志
- 又把 span 发往 OpenTelemetry 后端

## 4. span 字段要考虑跨系统语义

本地日志里你可以随便起名字，但一旦进入分布式追踪，最好尽量对齐通用语义。

例如常见 HTTP 语义：

- `http.method`
- `http.route`
- `url.path`
- `server.address`
- `user.id`

不同工具对字段命名支持不同，但统一语义总是有价值的。

## 5. 不要一上来就全量采样

全量 trace 的代价通常比你想象中更大：

- 网络开销
- 后端存储成本
- 查询成本

更实际的做法往往是：

- 关键业务全量
- 高频低价值接口采样
- 错误请求强制保留

## 6. 日志和 trace 应该同时存在

一个常见误区是“有 OpenTelemetry 了，就不需要日志了”。

实际上：

- trace 适合看链路与耗时
- log 适合看细节、数据字段、诊断上下文

最佳实践通常是二者并存。

## 7. 什么时候暂时不用接 OTEL

如果你的项目还处在下面阶段，先把本地 tracing 打扎实更划算：

- 单体应用
- 单机部署
- 团队还没有 collector / Jaeger / Tempo 等基础设施
- 主要痛点还在“本地排障效率低”

先把 span 模型、字段规范、过滤策略建立起来，后续接 OTEL 会顺滑很多。
