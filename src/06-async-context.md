# 异步、Tokio 与上下文传播

Rust 里真正让人又爱又怕的，是异步上下文。`tracing` 在同步代码里很好理解，但一旦 `await`、`spawn`、并发分支一起出现，很多人马上会遇到“日志还在，链路却断了”。

## 1. `#[instrument]` 对 async 很友好

```rust
use tracing::instrument;

#[instrument]
async fn handle_request(request_id: &str) {
    // ...
}
```

它会为整个 async 函数建立 span，跨 `await` 继续存在。

## 2. `tokio::spawn` 默认不会自动继承你想要的业务语义

假设你在请求处理中开了一个后台任务：

```rust
tokio::spawn(async move {
    // ...
});
```

如果你不显式附带 span，这个任务常常会脱离你原本的请求上下文。

正确姿势：

```rust
use tracing::{info_span, Instrument};

let span = info_span!("cache.refresh", cache_key = "user:42");

tokio::spawn(async move {
    // ...
}.instrument(span));
```

## 3. 动态补录字段

有些字段函数一开始拿不到，但后面才知道，比如认证完成后才拿到 `user_id`。这时可以先预留一个空字段，再动态写入：

```rust
#[instrument(fields(user_id = tracing::field::Empty))]
async fn handle_request() {
    let user_id = "u-42";
    tracing::Span::current().record("user_id", tracing::field::display(user_id));
}
```

这个技巧在 HTTP 中间件、认证、租户解析场景非常常见。

## 4. 父子 span 关系的设计建议

一个典型请求可以这样建模：

- `http.request`
- `request.handle`
- `db.query`
- `cache.refresh`
- `audit.publish`

这比在同一层打很多 `info!` 更容易排查问题。

## 5. 本书示例里的做法

配套示例 `tracing-book/examples/tracing-production-app/src/main.rs` 中，`render_response` 会启动一个缓存刷新任务：

```rust
let cache_span = info_span!("cache.refresh", cache_key = %cache_key);

tokio::spawn(async move {
    // ...
}.instrument(cache_span));
```

这样即使这个任务被调度到别的 worker 线程，日志依然能保留正确的上下文。

## 6. 什么时候应该建新的 span

一般来说，满足下面任一条件就应该考虑新建 span：

- 它本身是一个明确操作阶段
- 它有独立的耗时意义
- 它可能失败或重试
- 你希望未来对它做单独过滤、统计或导出

例如：

- 数据库查询
- RPC 调用
- 消息投递
- 缓存回填
- 外部 API 调用

## 7. 避免的两个坏味道

### 坏味道一：所有事情都只打 event

结果是日志很多，但没有结构化链路。

### 坏味道二：每个小函数都建 span

结果是 span 爆炸，层级太深，反而看不清重点。

经验法则是：给“业务阶段”和“外部边界”建 span，不给纯粹的小工具函数滥建 span。
