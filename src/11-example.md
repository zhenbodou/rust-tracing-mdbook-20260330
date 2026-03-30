# 生产级示例拆解

本书里的 `tracing-book/examples/tracing-production-app/src/main.rs` 不是一个“只打印两行日志”的玩具例子，而是故意模拟了真实服务里的几个关键环节：

- 服务启动
- 请求处理
- 数据库查询
- 缓存刷新任务
- 审计消息投递
- 后台指标循环
- 异常请求

## 1. 为什么这个示例接近生产

它体现了几件很重要的事：

- 用统一初始化函数接管 subscriber
- 控制台和文件输出分层
- 请求级 span 和子阶段 span 明确分离
- 后台任务通过 `.instrument(span)` 保留上下文
- 错误通过 `Result + anyhow::Context + #[instrument(err)]` 传播
- 结构化字段贯穿请求、数据库、缓存和消息系统

## 2. 请求链路结构

示例大致会形成这样的调用树：

```text
server.run
  http.request
    request.handle
      db.load_user_profile
      response.render
        cache.refresh
      audit.publish
```

这个结构的价值在于：当你看到某个错误或慢请求时，可以直接定位它属于哪条请求、哪个子阶段。

## 3. 动态写入 `user_id`

示例里先建 span，再在拿到用户信息后动态记录：

```rust
#[instrument(fields(user_id = tracing::field::Empty))]
async fn handle_request(...) {
    tracing::Span::current().record("user_id", tracing::field::display(user_id));
}
```

这非常适合：

- 鉴权后才能确认身份的请求
- 中间件链里晚于入口阶段才出现的上下文数据

## 4. 对慢查询单独打警告

数据库函数里不是只在失败时打日志，而是对“慢但未失败”的情况也有可观测性：

```rust
if elapsed > Duration::from_millis(50) {
    warn!(elapsed_ms = elapsed.as_millis() as u64, "slow database query");
}
```

这类事件在生产排障里非常有价值，因为很多问题不是错误，而是退化。

## 5. 子任务如何继承上下文

缓存刷新任务是单独 `spawn` 的：

```rust
let cache_span = info_span!("cache.refresh", cache_key = %cache_key);

tokio::spawn(async move {
    // ...
}.instrument(cache_span));
```

如果缺少这一步，你在 JSON 日志里很容易看见“缓存刷新完成”，却不知道它属于哪次请求。

## 6. 你可以怎样扩展这个示例

如果你想继续往生产靠近，可以继续加：

- `tower-http::trace` 接 HTTP server
- `tracing-error::ErrorLayer`
- `tracing-log` 接老库日志
- `tracing-opentelemetry` 接 OTLP
- request id middleware
- 脱敏 layer
- 慢请求统一告警 layer

## 7. 建议你亲手做的实验

运行示例后，试试修改这些值再观察日志变化：

1. 改 `RUST_LOG`，观察不同 target 的输出量
2. 把慢查询阈值改低，观察 warn 事件频率
3. 注释掉 `.instrument(cache_span)`，感受上下文丢失
4. 把 `LOG_FILE_ROTATION` 改成 `minutely` 或 `hourly`
5. 给 `handle_request` 增加一个新的业务字段，比如 `tenant_id`

这些练习会让你真正建立 tracing 的“生产直觉”。
