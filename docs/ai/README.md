# Arcadia Framework. Контекст для ИИ

Этот справочник описывает код из текущего checkout. Он предназначен для агента,
который пишет приложение на Arcadia или меняет сам фреймворк. Имена и команды
приведены для Rust 2024. Перед изменением кода сверяй детали с источниками и
корневыми [правилами проекта](../../AGENTS.md).

## Карта

| Задача | Справочник | Точки входа в код |
| --- | --- | --- |
| Собрать приложение, подключить модули и DI, понять макросы | [Приложение, модули и DI](application.md) | [runtime/src/application](../../runtime/src/application), [runtime/src/routing](../../runtime/src/routing), [macros/src](../../macros/src) |
| Добавить маршрут, middleware, метаданные, формат ответа или Swagger | [HTTP и OpenAPI](http-openapi.md) | [runtime/src/http](../../runtime/src/http), [macros/src/controller](../../macros/src/controller) |
| Загрузить конфиг, настроить запуск или логгер | [Конфигурация и логирование](configuration-logging.md) | [runtime/src/config](../../runtime/src/config), [runtime/src/core/logger](../../runtime/src/core/logger) |
| Использовать WebSocket, RPC, GraphQL, gRPC или проверить изменения | [Транспорты, тесты и примеры](transports-testing.md) | [runtime/src/transports.rs](../../runtime/src/transports.rs), [runtime/tests](../../runtime/tests), [examples](../../examples) |

## Быстрый старт с двумя зависимостями

Пример локального `Cargo.toml`. Путь считается от каталога приложения.

```toml
[dependencies]
arcadia-framework = { path = "../arcadia-framework/runtime" }
arcadia-macros = { path = "../arcadia-framework/macros" }
```

Через `arcadia_framework` доступны `axum`, `serde`, `serde_json`, `tokio`,
`tower` и `utoipa`. Эти библиотеки остаются транзитивными зависимостями.
У приложения может быть своя зависимость для API, которого runtime не
реэкспортирует. Для своих обычных событий `tracing` объявляется напрямую.
Макросы `success!` и `critical!` экспортирует сам runtime.

```rust
use arcadia_framework::{ApplicationFactory, Module, axum::Json, serde::Serialize, utoipa};
use arcadia_macros::{controller, injectable, module};

#[derive(Serialize, utoipa::ToSchema)]
#[serde(crate = "arcadia_framework::serde")]
struct Status {
    status: &'static str,
}

#[derive(Clone)]
struct StatusController;

#[injectable]
#[controller(path = "/", tag = "Status")]
impl StatusController {
    fn new() -> Self { Self }

    #[get("/")]
    #[arcadia_framework::utoipa::path(
        operation_id = "getStatus",
        description = "Returns the service status.",
        responses(preset::Ok<Status>)
    )]
    async fn status(&self) -> Json<Status> {
        Json(Status { status: "ok" })
    }
}

#[module(controllers(StatusController))]
struct AppModule {}

#[arcadia_framework::tokio::main(crate = "arcadia_framework::tokio")]
async fn main() -> std::io::Result<()> {
    ApplicationFactory::create(AppModule {})
        .swagger(AppModule::openapi())
        .listen(([127, 0, 0, 1], 3000).into())
        .await
}
```

- Атрибут `serde(crate = "arcadia_framework::serde")` направляет код derive к реэкспорту.
  Utoipa derive использует имя `utoipa` в области видимости, поэтому импорт
  `use arcadia_framework::utoipa;` нужен в файлах DTO.
- Для `#[tokio::main]` и `#[tokio::test]` при использовании реэкспорта задай
  `crate = "arcadia_framework::tokio"`. Runtime включает Tokio macros и multi-thread runtime.
- `Module` нужен в области видимости для вызова `AppModule::openapi()`.
- Для реального запуска с обязательным конфигом см. `ApplicationFactory::load_config`
  в [разделе запуска](configuration-logging.md#запуск-с-конфигурацией).

## Границы ответственности

- Workspace содержит runtime и procedural macros. Примеры — отдельные Cargo workspace.
- Модуль регистрирует провайдеры, импорты и контроллеры. Контроллер отвечает
  за HTTP и сериализацию, сервис — за предметную логику. Зависимости сервиса
  передаются через закрытые поля и конструктор.
- Декларативные ограничения макросов проверяются при компиляции. Наличие
  зарегистрированного провайдера и значения конфигурации проверяются при
  разрешении или запуске. Выведенный Rust тип такой же строгий, как явная аннотация.
- Встроенные транспортные адаптеры имеют конкретный объём. Для gRPC смотри
  интеграцию с Tonic в Tea Cinema. Для GraphQL используется переданная реализация схемы.
- Swagger и обёртки ответа включаются явными вызовами. Метаданные, HTTP pipeline
  и оформление ответа — самостоятельные механизмы.
- ChannelPass — внешний потребитель в соседнем проекте. Его имена переменных,
  глобальный конфиг и маршруты не являются API самого фреймворка.

## Как проверять утверждения

1. Начни с публичных экспортов в [runtime/src/lib.rs](../../runtime/src/lib.rs).
2. Сверь синтаксис макросов в [macros/src/lib.rs](../../macros/src/lib.rs) и месте
   разбора атрибута. Проверяй сгенерированный OpenAPI на итоговом роутере.
3. Найди интеграционную проверку в [runtime/tests](../../runtime/tests).
   Применяй изменение через обычную точку входа и покрывай регрессию тестом.
4. Запусти `cargo fmt --all -- --check`, `cargo test --workspace` и
   `cargo clippy --workspace --all-targets -- -D warnings`. Если затронут отдельный
   пример, проверь его через `--manifest-path`.
