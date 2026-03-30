# 过滤、格式化与输出

这一章解决三个最实际的问题：

1. 如何精准控制日志量
2. 如何输出机器友好的结构化日志
3. 如何把日志安全地落到文件里

## 1. EnvFilter

`EnvFilter` 是 `tracing-subscriber` 里最常用的过滤器。

常见规则：

```bash
RUST_LOG=info
RUST_LOG=debug,my_app=trace
RUST_LOG=info,hyper=warn,h2=warn
```

它可以按：

- 全局级别
- target
- 模块路径

来做过滤。

如果你的 crate 叫 `mingyue`，那么：

```bash
RUST_LOG=info,tracing_production_app=debug
```

就表示：

- 默认只收 `info` 以上
- `tracing_production_app` 这个 crate 额外打开到 `debug`

## 2. 文本格式 vs JSON 格式

### 文本格式

适合本地开发和人工排查。

优点：

- 一眼就能看
- 便于终端调试

缺点：

- 机器处理不方便
- 不适合被日志平台直接结构化消费

### JSON 格式

适合生产环境。

优点：

- 结构稳定
- 日志平台容易索引
- 字段查询、聚合、统计方便

典型配置：

```rust
let file_layer = tracing_subscriber::fmt::layer()
    .json()
    .with_current_span(true)
    .with_span_list(true)
    .flatten_event(true);
```

这里几个选项很实用：

- `with_current_span(true)`：写入当前 span
- `with_span_list(true)`：写入完整 span 栈
- `flatten_event(true)`：把 event 字段展开到顶层，更方便查询

## 3. 非阻塞文件输出

在生产环境里，直接在业务线程写文件通常不是好主意。更好的做法是：

- 用 `tracing-appender`
- 用 `non_blocking`
- 通过后台线程真正落盘

典型写法：

```rust
let (writer, guard) = tracing_appender::non_blocking(file_appender);
```

`guard` 非常重要，必须保留到进程结束，否则程序退出时可能还有缓冲区没刷完。

本仓库用的是：

- `NonBlockingBuilder`
- `lossy(false)`，尽量不丢日志
- `buffered_lines_limit(...)`
- `WorkerGuard`

这是一套比 demo 更接近生产的方案。

## 4. 日志滚动切割

`tracing-appender::rolling` 提供按时间切割日志文件：

- `MINUTELY`
- `HOURLY`
- `DAILY`
- `NEVER`

在本书示例工程里已经封装成了环境变量：

- `LOG_DIR`
- `LOG_FILE_PREFIX`
- `LOG_FILE_ROTATION`
- `LOG_MAX_FILES`

这意味着你不需要改代码，只靠环境变量就能调行为。

## 5. 字段设计比格式更重要

很多团队会花很多时间争论“日志是文本还是 JSON”，但真正影响长期可维护性的，其实是字段设计。

建议优先统一这些字段：

- `request_id`
- `trace_id`
- `span_id`
- `user_id`
- `tenant_id`
- `http_method`
- `http_route`
- `status_code`
- `elapsed_ms`
- `error`

## 6. 一条很重要的生产建议

不要在消息字符串里拼业务关键字段，比如：

```rust
info!("user {} called {}", user_id, route);
```

更推荐：

```rust
info!(user_id, route, "request accepted");
```

因为前者只适合人读，后者既适合人读，也适合机器检索。
