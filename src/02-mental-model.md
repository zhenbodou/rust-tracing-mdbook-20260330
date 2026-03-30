# 核心心智模型

如果你只记住一张图，请记住这条链路：

`你的代码 -> tracing 宏 -> Subscriber/Registry -> Layer -> 输出目标`

## 1. Event

`event` 是离散事件。常见宏有：

- `trace!`
- `debug!`
- `info!`
- `warn!`
- `error!`

例子：

```rust
use tracing::info;

info!(user_id = "u-42", plan = "pro", "user login success");
```

这里有两部分：

- 结构化字段：`user_id`、`plan`
- 人类可读消息：`"user login success"`

生产环境里，字段比消息更重要，因为字段可被机器检索、聚合和过滤。

## 2. Span

`span` 表示一段执行区间。它可以嵌套，也可以挂字段。

```rust
use tracing::{info, info_span};

let span = info_span!("http.request", request_id = "req-1001");
let _entered = span.enter();
info!("handling request");
```

可以把 span 理解为“当前上下文容器”。之后发出的 event，会默认附着在这个 span 里。

## 3. Subscriber

`Subscriber` 负责接收 tracing 产生的数据。你通常不会手写一个完整 subscriber，而是使用 `tracing-subscriber` 里的现成组件。

在现代写法里，更多是：

- 用 `Registry` 当根容器
- 用多个 `Layer` 叠加功能

## 4. Layer

`Layer` 是最值得掌握的概念之一。它让你把功能拆开：

- 一个 layer 负责控制台输出
- 一个 layer 负责 JSON 文件
- 一个 layer 负责 EnvFilter
- 一个 layer 负责发往 OpenTelemetry

组合方式通常是：

```rust
tracing_subscriber::registry()
    .with(layer_a)
    .with(layer_b)
    .with(layer_c)
    .init();
```

## 5. Target

每条 event/span 都有一个 `target`，默认通常是模块路径。你也可以手动指定：

```rust
tracing::info!(target: "app::billing", order_id = 42, "payment accepted");
```

`target` 很适合按模块或子系统过滤日志。

## 6. Fields

字段是 `tracing` 的核心资产。好的字段命名通常具备这些特点：

- 稳定
- 语义明确
- 便于搜索和聚合
- 避免泄露敏感信息

常见字段：

- `request_id`
- `trace_id`
- `user_id`
- `http_method`
- `http_route`
- `status_code`
- `db_system`
- `elapsed_ms`

## 7. Dispatcher / 当前上下文

`tracing` 在运行时会有一个“当前 subscriber/dispatcher”的概念。初始化完成后，宏发出的 event/span 都会流向它。

这也是为什么大多数应用只会调用一次初始化函数，否则就会遇到重复初始化错误。

## 8. 为什么说 span 比 event 更有价值

单条 event 只能告诉你一个点。

span 可以让你知道：

- 谁调用了谁
- 调用持续多久
- 当前请求下包含哪些子操作
- 某条错误发生时，它属于哪个请求、哪个用户、哪个任务

## 一套最实用的思考方式

设计埋点时可以按这三个问题来做：

1. 哪些操作天然应该是 span
2. 哪些状态变化应该记成 event
3. 哪些字段是排障时必须保留的

例如 HTTP 服务：

- 请求处理过程是 span
- SQL 查询是 span
- 审计消息投递是 span
- 超时、降级、重试、成功、失败是 event

下一章开始真正上手代码。
