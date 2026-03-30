# 错误、诊断与回溯

很多团队把 tracing 只当日志系统用，其实它在错误诊断上的价值非常大。

## 1. `#[instrument(err)]`

这是最直接的起点：

```rust
use anyhow::{Result, anyhow};
use tracing::instrument;

#[instrument(err)]
fn parse_user_id(raw: &str) -> Result<u64> {
    raw.parse::<u64>()
        .map_err(|_| anyhow!("invalid user id"))
}
```

当返回 `Err` 时，会自动生成错误事件。

## 2. 让错误链更有上下文

`anyhow` 和 `thiserror` 与 `tracing` 很搭。常见建议：

- 领域错误用 `thiserror`
- 应用边界层用 `anyhow::Context`

例子：

```rust
use anyhow::Context;

let body = std::fs::read_to_string(path)
    .with_context(|| format!("failed to read config file: {path}"))?;
```

这样最终错误不仅告诉你“失败了”，还告诉你“失败发生在什么操作、什么文件”。

## 3. `tracing-error`

如果你想更深入地把 span 上下文和错误诊断串起来，可以使用 `tracing-error`。

典型组合：

```rust
use tracing_error::ErrorLayer;
use tracing_subscriber::prelude::*;

tracing_subscriber::registry()
    .with(ErrorLayer::default())
    .with(tracing_subscriber::fmt::layer())
    .init();
```

它的核心价值是：把错误发生时的 span 上下文也带进诊断信息里。

## 4. 常见错误日志策略

### 可恢复错误

例如：

- 用户输入非法
- 某个记录不存在
- 下游短暂失败后走了降级

通常记成：

- `warn!`
- 或 `info!` + 业务状态字段

### 不可恢复错误

例如：

- 关键依赖初始化失败
- 数据损坏
- 核心后台任务崩溃

通常记成：

- `error!`
- 并尽快退出或触发告警

## 5. 不要把错误都打两遍

一个常见问题是：

- 低层函数已经 `error!`
- 上层拿到 `Err` 又 `error!`
- 最顶层还再打一次 `error!`

结果就是一件事产生三条红色日志。

更好的策略：

- 底层用 `?` 返回，并补充 context
- 在真正的边界层记录一次错误
- 中间层只有在“决定重试、降级、吞掉错误”时才额外记录

## 6. 超时、重试和熔断要有字段

不要只写：

```rust
warn!("request timeout");
```

更推荐：

```rust
warn!(
    request_id,
    timeout_ms = 3000,
    retry_count = 2,
    dependency = "profile-service",
    "request timeout"
);
```

这样你在日志平台里才能做真正有效的检索与分析。
