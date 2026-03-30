# 5 分钟快速上手

## 最小依赖

```toml
[dependencies]
tracing = "0.1"
tracing-subscriber = { version = "0.3", features = ["fmt", "env-filter"] }
```

## 第一步：初始化 subscriber

```rust
use tracing_subscriber::EnvFilter;

fn init_tracing() {
    tracing_subscriber::fmt()
        .with_env_filter(EnvFilter::from_default_env())
        .init();
}
```

然后设置环境变量：

```bash
RUST_LOG=info
```

## 第二步：发出 event

```rust
use tracing::{debug, info, warn};

fn work(user_id: &str) {
    info!(user_id, "start work");
    debug!(user_id, "loading profile");
    warn!(user_id, "quota is almost exhausted");
}
```

## 第三步：给函数加 `#[instrument]`

这是入门后立刻应该掌握的功能。

```rust
use tracing::instrument;

#[instrument]
fn load_user(user_id: &str) {
    // ...
}
```

它会自动创建一个 span，函数参数也会默认进入字段。

如果某些参数不适合记录，比如密码、大对象、连接池句柄，就用 `skip`：

```rust
#[instrument(skip(pool, password))]
async fn login(pool: &PgPool, username: &str, password: &str) {
    // ...
}
```

## 第四步：记录错误

```rust
use anyhow::{Result, anyhow};
use tracing::instrument;

#[instrument(err)]
fn parse_id(raw: &str) -> Result<u64> {
    raw.parse::<u64>()
        .map_err(|_| anyhow!("invalid id: {raw}"))
}
```

`#[instrument(err)]` 会在函数返回 `Err` 时自动生成错误事件。

## 第五步：运行本书自带的独立示例工程

这本书在 `tracing-book/examples/tracing-production-app` 下提供了一个完整示例：

```bash
cd tracing-book/examples/tracing-production-app
RUST_LOG=info,tracing_production_app=debug cargo run
```

你会看到：

- 控制台输出简洁文本日志
- `logs/` 下输出 JSON 结构化日志
- 一个请求里包含数据库、缓存、审计事件、后台指标等子链路

## 初学者最常犯的三个错误

1. 只写消息字符串，不写结构化字段
2. 每个函数都打很多 event，却没有划分关键 span
3. 在 async 任务里 `spawn` 之后丢失上下文

接下来的章节会把这些问题逐个补齐。
