# Arcad

A modular Rust backend framework inspired by NestJS. Arcad provides modules,
dependency injection, HTTP controllers, Swagger and optional gRPC.

Модульный Rust-фреймворк в стиле NestJS. Arcad поддерживает модули,
внедрение зависимостей, HTTP-контроллеры, Swagger и опциональный gRPC.

## Install / Установка

Use the Git repository while the crates are being prepared for publication.
До публикации пакетов подключайте их из Git.

```toml
[dependencies]
arcad = { git = "https://github.com/azomura0/arcad.git" }
arcad-macros = { git = "https://github.com/azomura0/arcad.git" }
```

To start a gRPC server, enable the `grpc` feature on `arcad`.
Для запуска gRPC включите feature `grpc` у `arcad`.

## Quick start / Быстрый старт

```rust
use arcad::{ApplicationFactory, tokio};
use arcad_macros::module;

#[module]
struct AppModule {}

#[tokio::main]
async fn main() -> std::io::Result<()> {
    ApplicationFactory::configure(AppModule {}).listen(([127, 0, 0, 1], 3000).into()).await
}
```

- [Examples / Примеры](./examples)
- [Framework reference / Справочник](./docs/ai)
- [Changelog / История изменений](./CHANGELOG.md)
- [MIT](./LICENSE)
