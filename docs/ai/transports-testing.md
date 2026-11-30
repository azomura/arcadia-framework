# Транспорты, тесты и примеры

[Оглавление](README.md)

## Транспортные адаптеры

Публичные адаптеры находятся в `arcadia_framework::transports`. HTTP уже
обслуживается через Axum Router. Дополнительные транспорты монтируются в
маршрутизатор явно или запускаются приложением отдельным сервером.

### WebSocket

Реализуй `WebSocketGateway: Clone + Send + Sync + 'static`.
`on_message(Message)` возвращает boxed future с `Option<Message>`.
Опциональные callbacks `on_connect`, `on_disconnect`, `on_error`
получают `&WebSocketContext`.
`websocket_router(gateway)` или `WebSocketServer::new(gateway).router()`
дают Router с upgrade на `GET /`. Для отдельного префикса смонтируй
его через Axum. `websocket_router_with(server)` принимает собранный сервер.

`WebSocketServer<G>` имеет builder-методы `guard`, `pipe`,
`interceptor` и `filter`. На входящий пакет применяются guards,
pipes и interceptors.before, затем вызывается gateway. Для возвращённого
сообщения `interceptor.after` идёт в обратном порядке. Отказ guard
или ошибка pipe вызывают `on_error` и необязательный фильтр.
Ping обрабатывается как Pong. Внутренний контейнер WebSocket-сервера
создаётся в конструкторе и формирует scope на соединение. Не ожидай
автоматической передачи HTTP root container.

`WebSocketContext` раскрывает `connection_id`, `container`, `hub`
и тестовый конструктор `new_for_test`.
`RoomHub` хранит активные соединения и комнаты. `register(id)`
выдаёт receiver, `unregister` удаляет соединение, `connected`
показывает количество. `join` / `leave` меняют членство,
`broadcast(room, message)` рассылает сообщение, `close_all`
отправляет закрытие зарегистрированным соединениям.
В live-сервере регистрация и удаление связаны с сессией.
`JsonMessage<T>::parse` десериализует text или binary frame и
возвращает ошибку для неподходящих сообщений.

Источники. [websocket.rs](../../runtime/src/transports/websocket.rs),
[session.rs](../../runtime/src/transports/session.rs),
[hub.rs](../../runtime/src/transports/hub.rs).

### RPC и GraphQL

- `MicroserviceRouter::register(pattern, handler)` связывает строковый
  pattern с async handler `Value -> Future<Output = Value>`.
  `dispatch(RpcRequest { pattern, payload }).await` возвращает
  `Option<RpcResponse { payload }>`, где `None` означает неизвестный pattern.
  Это локальная таблица диспетчеризации. Сетевой протокол, брокер,
  подписки, таймауты и повторные попытки принадлежат адаптеру приложения.
- `GraphqlSchema::execute(GraphqlRequest)` предоставляет исполнение.
  `GraphqlRequest` содержит `query` и `variables` с дефолтом.
  `graphql_router(schema)` принимает JSON на `POST /` и возвращает
  JSON с ключом `data`. Парсинг GraphQL, схема, авторизация и обработка
  ошибок выполняются выбранным исполнителем.

Источник. [rpc.rs](../../runtime/src/transports/rpc.rs).

### gRPC

Включите feature `grpc` у `arcadia-framework`. Корневой модуль реализует
`GrpcModule::grpc_routes` и возвращает `tonic::service::Routes`.
Контроллеры можно разрешить из контейнера после запуска модулей.

```rust
ApplicationFactory::configure(AppModule {}).listen_grpc(config.address).await?;
```

`listen_grpc` открывает TCP-порт, обрабатывает Ctrl+C и вызывает хуки
завершения приложения. Для интеграционных тестов `serve_grpc` принимает
уже открытый `TcpListener` и future завершения.

Пример Tea Cinema использует Tonic поверх Arcadia. Источник контракта —
`examples/tea-cinema/contracts/proto/movie.proto`. `build.rs` запускает
`tonic_prost_build` с vendored `protoc`. Генерируемый Rust лежит в
`OUT_DIR` сборки Cargo и подключается через `tonic::include_proto!`;
это не исходник, который следует редактировать вручную.

Gateway принимает HTTP, валидирует параметры, вызывает Tonic-клиент
и отображает upstream-ошибки в HTTP. Movie-service предоставляет
сгенерированный Tonic trait, а Arcadia отвечает за композицию модулей
и DI. Контроллер делегирует в сервис, сервис работает с репозиторием.
Контракт изменяется в proto, а версии клиента и сервера проверяются вместе.

Источники. [build.rs](../../examples/tea-cinema/build.rs),
[contracts](../../examples/tea-cinema/contracts),
[Gateway](../../examples/tea-cinema/gateway-service/src),
[Movie-service](../../examples/tea-cinema/movie-service/src).

## Примеры и команды

```powershell
# Проверить независимые workspace из корня Arcadia
cargo check --manifest-path examples/http-api/Cargo.toml --all-targets --locked
cargo check --manifest-path examples/tea-cinema/Cargo.toml --all-targets --locked

# HTTP-демо
cargo run --manifest-path examples/http-api/Cargo.toml --locked

# В отдельных терминалах для Tea Cinema
Set-Location examples/tea-cinema/movie-service
cargo run --manifest-path ../Cargo.toml --locked --bin movie-service
# Из корня репозитория в отдельном терминале
Set-Location examples/tea-cinema/gateway-service
cargo run --manifest-path ../Cargo.toml --locked --bin gateway-service
```

- [HTTP API](../../examples/http-api/README.md) показывает request ID,
  IP, язык, обёртки ответов, серверный тайминг и Swagger. Локальный
  порт по умолчанию 3100. Демонстрационные маршруты ошибок остаются в примере.
- [Tea Cinema](../../examples/tea-cinema/README.md) содержит отдельно
  запускаемые Edge HTTP и gRPC сервисы. Порты по умолчанию 3000 и 50051.
  Каждый сервис читает свой рабочий каталог и свою конфигурацию.
  Gateway может требовать значения для Passport и cookie signing.
  Не копируй секреты в репозиторий.

## Интеграционные тесты

`TestingModule::new(module)` принимает подмены до `compile()`.
`override_provider` / `override_provider_factory` подменяют типовую
зависимость. `override_token` / `override_token_factory` предназначены
для именованных providers. `compile_async().await` дополнительно
инициализирует async providers. У `CompiledModule` доступны `get`,
`resolve`, `resolve_async`, `create`, `resolve_token`, `module_ref`,
`router`, `request_context` и `close`. `close` запускает shutdown hooks.
Сам `TestingModule` собирает модуль, а `ApplicationFactory` собирает
приложение с внешними HTTP-слоями. Для проверки формата ответов и request
metadata используй путь через `Application::into_router()`.

HTTP-тесты вызывают Router через `arcadia_framework::tower::ServiceExt::oneshot`.
Для сценария с TCP IP подложи `ConnectInfo(SocketAddr)` в extensions.
Проверяй код, заголовки и тело. Для OpenAPI тестируй сам опубликованный
JSON/YAML и конфигурацию HTML, если меняется выбор URL или настройки UI.
Для запуска, окружения и файловых логов предпочитай отдельный процесс
и временную директорию. Изменение env теста не должно менять окружение
соседних тестов.

| Изменение | Где искать регрессии |
| --- | --- |
| Запуск, фабрики, scope и shutdown | [runtime/tests/application](../../runtime/tests/application) |
| Пути, компоненты HTTP, обёртки и Swagger | [runtime/tests/http](../../runtime/tests/http) |
| Композиция модулей и discovery | [runtime/tests/routing](../../runtime/tests/routing) |
| Слои dotenv и типы | [runtime/tests/config](../../runtime/tests/config) |
| Глобальный логгер, формат записи и startup | [runtime/tests/core](../../runtime/tests/core), [logger_custom.rs](../../runtime/tests/logger_custom.rs) |
| Разбор и генерация макросов | [macros/src](../../macros/src), [runtime/tests/macros](../../runtime/tests/macros) |
| WebSocket, RPC и GraphQL | [runtime/tests/transports](../../runtime/tests/transports) |

```powershell
cargo fmt --all
cargo fmt --all -- --check
cargo check --workspace --all-targets --locked
cargo test --workspace --locked
cargo clippy --workspace --all-targets --locked -- -D warnings
cargo test -p arcadia-framework --test http_swagger --locked
cargo test -p arcadia-framework --test config --locked
cargo test -p arcadia-framework --test transports --locked
```

Cargo target names объявлены в [runtime/Cargo.toml](../../runtime/Cargo.toml).
На Windows текущие процессы приложения или rust-analyzer могут удерживать
исполняемый файл или DLL proc-macro. При LNK1104 сначала установи владельца
блокировки или проверь в отдельном target. Не завершай чужой процесс и
не удаляй незнакомые артефакты без подтверждения.
