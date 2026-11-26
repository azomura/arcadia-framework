# HTTP и OpenAPI

[Оглавление](README.md)

## Контроллеры и параметры

`#[controller]` применяется к inherent `impl` без generic-параметров. Структура должна
поддерживать `Clone + Send + Sync + 'static`. Допустимы короткая форма
`#[controller("/users")]` и именованные `path`, `version`, `tag`,
`description`. `version = "1"` перед `path = "/users"` образует
`/v1/users`. Вариант `version = "v1"` даёт тот же префикс.

Маршруты объявляются через `#[get("/...")]`, `#[post]`, `#[put]`,
`#[patch]`, `#[delete]`, `#[head]` или `#[options]` с литералом пути.
Путь начинается с `/`. Axum-синтаксис для параметра — `/{id}`.
Обработчик принимает `&self`, может быть синхронным или асинхронным и
возвращает тип, реализующий Axum `IntoResponse`. Остальные аргументы
становятся Axum extractors. Body extractor размещай последним.
Для одного метода с OpenAPI объявляй ровно один маршрутный атрибут.

| Извлечение | Тип |
| --- | --- |
| JSON, query и path | `http::JsonBody<T>`, `QueryParams<T>`, `PathParams<T>` |
| Заголовки, метод и низкоуровневый запрос | Реэкспортированные Axum extractors, например `axum::http::HeaderMap` |
| JSON с типизированной проверкой | `http::PipedJson<T, P>`, где `P: Pipe<T> + Default` |
| Данные из запроса | `axum::Extension<T>` или `RequestExtension<T>` |
| Контейнер запроса и зависимости | `RequestContainer`, `Injected<T>` |

`#[arcadia_macros::dto]` добавляет `Serialize` для ответа.
`#[arcadia_macros::dto(request)]` добавляет `Deserialize` для входных
данных. Ставь этот атрибут перед своими `#[serde(...)]` и дополнительными
derive. Для DTO, которые появляются в OpenAPI, добавляй
`#[derive(utoipa::ToSchema)]`.

Компоненты, которые читают контекст, используют `ExecutionContext`.
Он даёт запрос, `TransportType`, имена контроллера и обработчика,
`RouteMetadata` и `HttpArgumentsHost`. Пользовательские метаданные
указываются как `#[metadata(role = "admin")]` на методе. Ключ — идентификатор,
значение — строковый литерал. `Reflector::get` читает значение.

## Pipeline и исключения

Опции контроллера и атрибуты метода `guards(...)`, `interceptors(...)`,
`pipes(...)`, `filters(...)`, `middleware(...)` принимают типы.
Контроллерные компоненты добавляются перед компонентами метода. Макрос
создаёт эти экземпляры через `Default`. Значение с зависимостями можно
передать как экземпляр в application-level `HttpPipeline`. У pipeline
один фильтр исключений. Последний зарегистрированный фильтр заменяет ранний.

```text
middleware.before → guards → interceptors.before → request pipes → handler
response exception → filter, или interceptors.after → middleware.after
```

На входе первая ошибка завершает цепочку через фильтр. На выходе
интерсепторы и middleware обходятся в обратном порядке. Body extractor
может вернуть свой Axum rejection до вызова метода контроллера.
`RequestPipe::transform_request` меняет запрос целиком.
`Pipe<T>::transform` преобразует типизированный payload.
`Validate` и `ValidationPipe<T>` дают явную прикладную валидацию.

`HttpResult<T>` означает `Result<T, HttpException>`. У исключения есть
статус, статический код, публичное сообщение и необязательная диагностика.
Стандартное JSON-тело содержит `error` и `message`. Используй
`HttpException::bad_request`, `forbidden`, `unauthorized` или
`HttpException::new(status, code, message)`.
`with_diagnostic(details)` передаёт служебные детали в ERROR-лог на 5xx,
а HTTP-клиент получает публичное сообщение. Не добавляй в диагностику секреты.
Фильтр по умолчанию — `JsonExceptionFilter`. Приложение ставит JSON fallback
для неизвестных маршрутов.

`MiddlewareOptions::new().request_metadata(...).pipeline(...).configure_router(...)`
передаётся в `app.middleware(options)`. Она применяет pipeline, затем
преобразования Router в порядке регистрации. Последнее Axum-преобразование
оборачивает предыдущие слои. Те же операции доступны по отдельности через
`app.request_metadata`, `app.pipeline` и `app.configure_router`.
Монтируй Swagger до применения нужного ему router layer.

## Request ID, IP, язык и тайминг

- В `RequestMetadataOptions::default()` request ID выключен, клиентский IP
  и язык включены. IP и язык по умолчанию не публикуются в заголовках ответа.
- Для request ID используй `Some(RequestIdOptions::default())`. Стандартный
  заголовок — `X-Request-ID`, генератор — UUID v4. Входящее значение
  принимается только при `accept_incoming: true`. Допустимы 1–128 ASCII
  символов из букв, цифр, `-`, `_` и `.`. Неверный результат кастомного
  генератора заменяется UUID.
- IP берётся из `ConnectInfo<SocketAddr>`. Заголовка `X-Forwarded-For`
  недостаточно для определения доверенного peer. Хосты за прокси должны
  сами проектировать и настраивать границу доверия.
- Язык выбирается из `X-User-Language`, затем из `Accept-Language` по
  весам `q`, затем из настроенного fallback. `supported` позволяет
  ограничить набор. Приоритет у совпадения полного тега, затем основного.
  Слой добавляет `Vary` для источников языка.
- Слой кладёт `RequestMetadata` в extensions, включая метод и путь без query.
  Выходные имена метаданных ограничены `x-*`, `request-id` и
  `content-language`. Слой ставит `Cache-Control: private, no-store`
  при записи такого заголовка или изменении JSON-тела.
- `ResponseContext::elapsed` — время обработки до возврата внутреннего
  ответа. `format_duration` печатает две цифры после точки и выбирает
  `ms`, `s` или `min`. Swagger UI отдельно измеряет длительность на
  стороне браузера. Она включает сетевую задержку и может отличаться от
  серверного заголовка.

## Обёртки ответов

`ResponseFormatting::default()` оставляет тела в исходном виде.
`ResponseFormatting::envelopes()` включает `{meta, data}` для 2xx
и `{meta, error}` для 4xx/5xx, а также `X-Response-Time`.
Свой формат задают через независимые замыкания `success` и `error`
типа `Arc<dyn Fn(&ResponseContext, serde_json::Value) -> Value + Send + Sync>`.
`should_format` выбирает запросы, `max_body_bytes` ограничивает
буферизацию, по умолчанию 1 MiB. `ResponseContext::metadata()`
формирует объект со `status`, `duration`, `method`, `path` и доступными
`requestId`, `clientIp`, `language`.

Форматируются JSON и `application/*+json`, а для ошибок также пустые тела
и UTF-8 `text/plain`. Для HEAD, 204, 205, 206, неизвестной длины, потока,
вложения, сжатого тела, Content-Range и Trailer тело сохраняется.
На любой ответ можно поставить extension `PreserveResponse`.
Изменение тела сохраняет HTTP-статус, но сбрасывает зависящие от содержимого
заголовки вроде `Content-Length`, `ETag` и `Digest`.

Текущие пользовательские обёртки описываются в `ResponseFormatting::schemas`
через `ResponseSchemas` и `ResponseEnvelopeSchema::{nested, flattened}`.
При формировании OpenAPI Arcadia применяет схему только к объявленному
JSON-ответу. Операцию с проблемным телом лучше описывать вручную или
корректировать `patch_document`. Разработчик задаёт схему с той же структурой,
что и возвращаемый форматтером объект.

## OpenAPI и Swagger UI

Документация маршрута задаётся через `#[utoipa::path(...)]` или
`#[arcadia_framework::utoipa::path(...)]` внутри Arcadia-контроллера.
Макрос добавляет метод, путь и данные контроллера. Синтетические Utoipa
items генерируются в области `Controller::openapi`. Маршруты и модульные
документы разрешают типы Axum и Utoipa через runtime Arcadia. Штатные Utoipa tuples
и response types можно смешивать с пресетами:

```rust,ignore
#[arcadia_framework::utoipa::path(
    operation_id = "getItem",
    description = "Returns the requested item.",
    responses(
        (preset::Ok<ItemDto>, link = "getItemHistory"),
        preset::BadRequest,
        (preset::NotFound, example = json!({"error": "missing_item", "message": "Unknown item"}))
    )
)]
```

Пресеты описывают статусы 2xx, 4xx и 5xx. Полный список и псевдонимы —
в [status.rs](../../macros/src/controller/openapi/presets/status.rs).
`preset::Created<T>` документирует DTO, `preset::NoContent` —
ответ без тела. Пресет ошибки без параметра типа использует схему
`HttpException` и пример с `error` и `message`. Для своего HTTP-тела
задай DTO как `preset::Conflict<ConflictDto>`. HEAD, 204 и 205 запрещают
payload в пресете. Схема 206 сохраняет исходное тело.
Пресет меняет только документацию. Статус и тело реального ответа
выбирает обработчик. Запись `default` возникает только при явном объявлении.

Успешный пресет наследует `description` операции, если своего описания нет.
При заданном `operation_id` его пресеты получают ссылку на эту операцию.
`link = "otherOperation"` или `links(...)` переопределяют ссылку. Пустое
описание ссылки заполняется из описания или summary целевой операции.
OpenAPI Links описывают отношения операций, а не поле JSON-ответа.
Схема обёртки использует код статуса как пример `status` в метаданных.

### Опции публикации

| Опции | Назначение |
| --- | --- |
| `path`, `global_prefix`, `ui` | URL Swagger UI, префикс всех маршрутов документации и включение страницы |
| `raw_json`, `json_document_url` | Включение JSON и конкретный локальный путь |
| `raw_yaml`, `yaml_document_url` | Включение дефолтного YAML или конкретный путь, который сам включает YAML |
| `swagger_url`, `swagger_options`, `explorer` | Источник документа UI, JSON-настройки Swagger UI и показ Explorer |
| `custom_site_title`, `custom_favicon`, `custom_css`, `custom_css_urls` | Заголовок страницы и оформление |
| `custom_js`, `custom_js_urls`, `custom_ui_path`, `custom_head`, `custom_body` | JS, свой дистрибутив UI и HTML-фрагменты |
| `oauth_redirect`, `oauth_options` | Необязательный маршрут OAuth redirect и аргументы `initOAuth` |
| `patch_document_on_request` / `patch_document(...)` | Асинхронное изменение документа на основе `Request::Parts` |

После `.swagger(...)` по умолчанию доступны `/docs`, `/docs/` и
`/docs/openapi.json`. CSS и JS встроены в страницу, YAML и OAuth route
выключены. При выключенных raw routes документ может встраиваться в HTML.
Порядок выбора URL UI — явный `swagger_url`, настроенный JSON, настроенный YAML,
дефолтный JSON, дефолтный YAML. Низкоуровневый `swagger_options` и хук
`window.arcadiaConfigureSwagger(options)` позволяют переопределить конфигурацию.
Пути должны начинаться с `/`. Дублирующиеся маршруты и невалидные пути
возвращают ошибку из `swagger_with`. Локальный YAML-путь может иметь
расширение `.yaml` или `.yml`.

Переданные отдельные CSS, JS, HTML и пути к своим Swagger assets должны
происходить из доверенной конфигурации приложения.

Источники. [controller](../../macros/src/controller),
[pipeline](../../runtime/src/http/pipeline), [request_metadata](../../runtime/src/http/request_metadata),
[response](../../runtime/src/http/response), [swagger](../../runtime/src/http/swagger).
