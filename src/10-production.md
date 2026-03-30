# 生产环境设计准则

这一章专门讲“怎么做才像生产系统”，而不是“怎么能跑起来”。

## 1. 把 tracing 初始化做成基础设施，而不是业务代码的一部分

像本书示例工程 `tracing-book/examples/tracing-production-app/src/logging.rs` 这种封装方式就很好：

- 统一初始化入口
- 统一环境变量
- 统一输出策略
- 统一 guard 生命周期

业务代码不要自己到处 `init()`。

## 2. 统一字段词汇表

团队最好尽早统一字段命名。示例：

- `request_id`
- `trace_id`
- `span_id`
- `tenant_id`
- `user_id`
- `http_method`
- `http_route`
- `status_code`
- `elapsed_ms`
- `error`

统一后，检索、报警、看板、排障都会轻松很多。

## 3. 控制高基数字段

高基数是日志和可观测性系统里非常常见的成本陷阱。

应谨慎记录的字段：

- 原始 URL 全路径
- 搜索关键词
- 超长 SQL 原文
- 用户输入全文
- 大对象序列化结果

更好的做法：

- 记录模板化 route，而不是完整 path
- 记录 `sql.operation = "select"`，而不是整段 SQL
- 记录 `payload_size`，而不是完整 payload

## 4. 敏感信息必须默认不记录

以下字段应默认禁止直接入日志：

- 密码
- token
- Cookie
- 身份证号
- 银行卡号
- 完整手机号

如果函数参数里包含这些内容，`#[instrument]` 时要显式 `skip(...)`。

## 5. 不要为了“可观测”牺牲服务稳定性

建议：

- 文件输出用非阻塞写入
- 关键路径避免重度字符串格式化
- 对超高频 event 做级别和采样控制
- 生产环境默认不要长期打开 `trace`

## 6. 日志是要给未来的自己看的

好的 event 应该满足：

- 看得懂
- 能搜索
- 能聚合
- 能回答业务问题

差的 event 往往是：

- 消息含糊
- 没关键字段
- 同一类事件格式不统一

## 7. 退出前确保 flush

如果你使用了 `tracing-appender` 的非阻塞写入，记得在进程生命周期里持有 `WorkerGuard`。本仓库通过 `LoggingGuard` 正是在解决这个问题。

## 8. 把层级设计成“运维可调”

像这类环境变量非常适合保留：

- `RUST_LOG`
- `LOG_DIR`
- `LOG_FILE_ROTATION`
- `LOG_MAX_FILES`

因为它们可以在不改代码的前提下调整生产行为。

## 9. 我的推荐默认方案

如果你正在做 API 服务，这是一套很稳妥的默认配置：

- 控制台：紧凑文本日志
- 文件：JSON 日志
- 过滤：`EnvFilter`
- HTTP：`tower-http::trace`
- 错误：`#[instrument(err)]` + `anyhow::Context`
- 文件 IO：`tracing-appender` 非阻塞
- 可选：后续接 `tracing-opentelemetry`

这套方案已经足够支撑绝大多数中小到中大型 Rust 服务。
