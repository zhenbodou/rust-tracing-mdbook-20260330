# 排障清单与速查表

## 常见问题

### 1. 没有任何日志输出

先检查：

- 是否调用了初始化函数
- `RUST_LOG` 是否过严
- 是否在程序过早退出前就结束了

## 2. 退出后文件日志不完整

高概率是你没有持有 `WorkerGuard`。如果用了 `tracing-appender::non_blocking`，就必须在进程生命周期里保留 guard。

## 3. 出现 “subscriber already initialized”

通常是重复调用了 `init()`。应用进程里一般只初始化一次。

## 4. async 任务里上下文丢了

重点检查：

- 是否 `tokio::spawn(...)` 后没有 `.instrument(span)`
- 是否希望动态补录的字段没有 `record`

## 5. JSON 日志字段不好搜

检查：

- 关键业务信息是否写成了消息字符串，而不是字段
- 字段命名是否稳定
- 是否需要 `flatten_event(true)`

## 6. 日志太多，生产成本太高

可以从下面几处优化：

- 收紧 `RUST_LOG`
- 给高频模块降级
- 只对关键路径保留 `debug`
- 对 trace/span 导出做采样

## 速查表

### 最常用宏

- `trace!`
- `debug!`
- `info!`
- `warn!`
- `error!`
- `info_span!`
- `debug_span!`
- `#[instrument]`

### 最常用 crate 组合

```toml
[dependencies]
tracing = "0.1"
tracing-subscriber = { version = "0.3", features = ["fmt", "env-filter", "json", "registry"] }
tracing-appender = "0.2"
anyhow = "1"
thiserror = "2"
tokio = { version = "1", features = ["full"] }
```

### 最常用运行命令

```bash
cd tracing-book && mdbook serve --open
cd tracing-book && mdbook build
cd tracing-book/examples/tracing-production-app && RUST_LOG=info,tracing_production_app=debug cargo run
```

### 最推荐的学习路径

1. 先掌握 `event`、`span`、`#[instrument]`
2. 再掌握 `Registry + Layer + EnvFilter`
3. 再掌握异步上下文传播
4. 再掌握错误诊断与生产字段设计
5. 最后再接 OpenTelemetry

## 最后一句经验

把 tracing 用好，关键不在于“打了多少日志”，而在于你是否给系统建立了稳定、清晰、可检索、可传播的上下文结构。
