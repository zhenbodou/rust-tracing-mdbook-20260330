# Subscriber、Registry 与 Layer

如果把 `tracing` 想象成一个管道系统：

- `tracing` 宏负责产生日志/追踪数据
- `Registry` 像总线
- `Layer` 像可插拔处理器

## 推荐写法

今天在 Rust 服务里最常见、也最推荐的写法是：

```rust
use tracing_subscriber::{layer::SubscriberExt, util::SubscriberInitExt, EnvFilter};

let env_filter = EnvFilter::try_from_default_env()
    .unwrap_or_else(|_| EnvFilter::new("info"));

let console_layer = tracing_subscriber::fmt::layer().compact();
let json_layer = tracing_subscriber::fmt::layer().json();

tracing_subscriber::registry()
    .with(env_filter)
    .with(console_layer)
    .with(json_layer)
    .init();
```

## 为什么不是只用 `fmt().init()`

下面这种写法适合极简场景：

```rust
tracing_subscriber::fmt().init();
```

但当你想同时拥有：

- 控制台文本日志
- 文件 JSON 日志
- OpenTelemetry 导出
- 每个 layer 自己的过滤规则

你就需要 `registry() + with(layer)` 的组合方式。

## Layer 的几个典型职责

### `fmt::Layer`

负责格式化输出，常用能力：

- 文本日志
- JSON 日志
- 时间戳
- 线程名、线程 ID
- 文件名、行号
- 当前 span 和 span 列表

### `EnvFilter`

负责过滤规则，例如：

```bash
RUST_LOG=info,my_app=debug,sqlx=warn
```

### 自定义 Layer

当你需要：

- 对慢查询做额外处理
- 给某些字段做脱敏
- 把特定事件发往外部系统

就可以实现自己的 layer。

## 本书独立示例里的初始化方式

本书示例工程 `tracing-book/examples/tracing-production-app/src/logging.rs` 已经采用了比较标准的生产写法：

- 一个 console layer，使用紧凑文本格式输出到 stderr
- 一个 file layer，使用 JSON 输出到滚动文件
- 一个 `EnvFilter`
- 一个 `NonBlocking` 后台线程，避免业务线程直接阻塞在文件 IO 上

核心结构大概就是：

```rust
tracing_subscriber::registry()
    .with(env_filter)
    .with(console_layer)
    .with(file_layer)
    .try_init()?;
```

这正是生产服务里最常见的组合模型。

## 什么时候需要自己写 Layer

你不需要一开始就写自定义 layer。大多数服务在很长时间里，只靠下面几种 layer 就够用：

- `fmt::Layer`
- `EnvFilter`
- `ErrorLayer`
- `tracing-opentelemetry` 提供的 OTEL layer

只有当你确实需要“拦截并加工 tracing 数据”时，才应该自己实现。

## 一条实战建议

初始化阶段的设计尽量稳定，不要把“想输出到哪里”和“业务代码如何埋点”耦合在一起。

业务代码只负责：

- 建立 span
- 打 event
- 挂字段

至于输出到控制台、文件、OTLP 还是测试捕获，交给 subscriber 组合层去决定。
