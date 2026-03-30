# Rust Tracing mdBook

这是一个独立发布的 `mdBook` 项目，内容聚焦 Rust `tracing` 生态，从基础概念到生产级可观测性实践。

## 本地运行

```bash
mdbook serve --open
```

## 构建静态站点

```bash
mdbook build
```

## 配套示例

```bash
cd examples/tracing-production-app
RUST_LOG=info,tracing_production_app=debug cargo run
```
