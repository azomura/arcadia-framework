# arcadia-framework

Website: <https://frameworks.ilnazik.dev/arcadia><br>
Repository: <https://github.com/azomura/arcadia-framework><br>
Crates.io: <https://crates.io/crates/arcadia-framework><br>
License: [MIT](https://github.com/azomura/arcadia-framework/blob/main/LICENSE)

## English

`arcadia-framework` is the runtime crate for a modular Rust backend framework
inspired by NestJS. It provides application composition, dependency injection,
controllers, request context, lifecycle hooks, middleware, guards, pipes,
interceptors, filters, WebSockets, transports, OpenAPI, testing helpers, and a
customizable tracing logger.

### Configuration

The runtime provides `BaseConfig`, `ProjectPaths`, environment selection
(`dev`, `release`, `build`, `test`), typed `ConfigSection` loading, and public
validators. It checks `.env.<environment>` first and then `.env`; missing files
return a critical configuration error.

```rust
use arcadia_framework::config::{validate_email, BaseConfig, ConfigField};

let config = BaseConfig::from_env()?;
validate_email(&ConfigField::new("ADMIN_EMAIL", "administrator email"),
               config.optional("ADMIN_EMAIL")?.as_deref())?;
```

Custom sections implement `ConfigSection`, and custom validators can be kept
in application modules while reusing `arcadia_framework::config::validators`.

### Install from crates.io

```toml
[dependencies]
arcadia-framework = "0.2.0"
arcadia-macros = "0.2.0"
```

```bash
cargo add arcadia-framework@0.2.0
cargo add arcadia-macros@0.2.0
```

### Git release

```toml
[dependencies]
arcadia-framework = { git = "https://github.com/azomura/arcadia-framework.git", tag = "v0.2.0" }
```

```bash
cargo add arcadia-framework --git https://github.com/azomura/arcadia-framework.git --tag v0.2.0
```

### Development branch

```toml
[dependencies]
arcadia-framework = { git = "https://github.com/azomura/arcadia-framework.git", branch = "dev" }
```

```bash
cargo add arcadia-framework --git https://github.com/azomura/arcadia-framework.git --branch dev
```

### Local clone

```toml
[dependencies]
arcadia-framework = { path = "../arcadia-framework/runtime" }
```

## Русский

`arcadia-framework` — runtime-crate модульного backend-фреймворка на Rust,
вдохновлённого NestJS. Он содержит композицию приложений, dependency injection,
controllers, request context, lifecycle hooks, middleware, guards, pipes,
interceptors, filters, WebSockets, transports, OpenAPI, testing helpers и
настраиваемый tracing-логгер.

### Конфигурация

Runtime предоставляет `BaseConfig`, `ProjectPaths`, выбор окружения (`dev`,
`release`, `build`, `test`), загрузку типизированных `ConfigSection` и публичные
validators. Сначала проверяется `.env.<окружение>`, затем `.env`; при отсутствии
файлов возвращается критическая ошибка конфигурации.

Собственные секции реализуются через `ConfigSection`, а свои validators можно
хранить в модулях приложения и переиспользовать функции из
`arcadia_framework::config::validators`.

### Установка из crates.io

```toml
[dependencies]
arcadia-framework = "0.2.0"
arcadia-macros = "0.2.0"
```

```bash
cargo add arcadia-framework@0.2.0
cargo add arcadia-macros@0.2.0
```

### Git-релиз

```toml
[dependencies]
arcadia-framework = { git = "https://github.com/azomura/arcadia-framework.git", tag = "v0.2.0" }
```

```bash
cargo add arcadia-framework --git https://github.com/azomura/arcadia-framework.git --tag v0.2.0
```

### Development-ветка

```toml
[dependencies]
arcadia-framework = { git = "https://github.com/azomura/arcadia-framework.git", branch = "dev" }
```

```bash
cargo add arcadia-framework --git https://github.com/azomura/arcadia-framework.git --branch dev
```

### Локальный clone

```toml
[dependencies]
arcadia-framework = { path = "../arcadia-framework/runtime" }
```

### Лицензия

Проект распространяется по лицензии [MIT](https://github.com/azomura/arcadia-framework/blob/main/LICENSE). Полный текст находится
в файле `LICENSE`.

## Customizing Swagger

Call `.swagger(document)` to expose Swagger UI at `/docs` and `/docs/` and the JSON
document at `/docs/openapi.json`. The UI ships its styles and scripts inside the HTML.
The browser measures **Try it out** requests through response completion, including network
and TLS setup when a new connection is needed. The duration is displayed after the response
headers in milliseconds, seconds, or minutes.

For custom settings, use `arcadia_framework::http::swagger::SwaggerOptions`:

```rust,ignore
let options = SwaggerOptions {
    path: "/reference".into(),
    global_prefix: "/v1".into(),
    custom_site_title: "My API".into(),
    custom_css: ".swagger-ui .topbar { background: #172841; }".into(),
    explorer: true,
    swagger_options: [
        ("docExpansion".into(), "list".into()),
        ("persistAuthorization".into(), true.into()),
    ].into_iter().collect(),
    ..SwaggerOptions::default()
};
let app = app.swagger_with(document, options)?;
```

- `ui`, `raw_json`, and `raw_yaml` control the UI and default document routes.
  `json_document_url` overrides the JSON route. `yaml_document_url` publishes YAML at
  the configured route, including paths ending in `.yml`. Swagger UI picks a configured
  route before a default one and prefers JSON when both have the same priority.
  `swagger_url` loads a separate document. With both raw formats hidden, the UI embeds
  the document unless a separate URL is configured.
- `swagger_options` passes JSON-compatible settings to Swagger UI. Provide OAuth options
  through `oauth_options` and enable the callback route with `oauth_redirect`.
- Use `custom_favicon`, `custom_css_urls`, `custom_js_urls`, `custom_js`, `custom_head`,
  and `custom_body` for branding, styles, scripts, and markup. Scripts can define
  `window.arcadiaConfigureSwagger = (options) => options` and add functions such as
  request interceptors, plugins, or presets. Only pass scripts and markup you trust.
- `custom_ui_path` loads `swagger-ui.css`, `swagger-ui-bundle.js`, and
  `swagger-ui-standalone-preset.js` from a local distribution. When enabled, OAuth also
  uses the distribution's `oauth2-redirect.html`.
- `.patch_document(|request, document| async { ... })` adjusts the OpenAPI document for a
  request. Set general metadata, choose which modules to merge, or add schemas and
  extensions on the Utoipa `OpenApi` document before registering Swagger.

## Request metadata and response formatting

Arcadia resolves the TCP peer IP and user language into `RequestMetadata`. Handlers can
read it with `RequestExtension<RequestMetadata>`. Language resolution tries
`X-User-Language`, weighted `Accept-Language`, then an optional configured fallback.
Configure supported languages and optional response headers in `RequestMetadataOptions`.
The IP comes from the connection. Behind a proxy it is the proxy's IP.

Enable request IDs explicitly and enable both built-in JSON envelopes independently:

```rust,ignore
let app = app
    .request_metadata(RequestMetadataOptions {
        request_id: Some(RequestIdOptions::default()),
        ..Default::default()
    })
    .response_formatting(ResponseFormatting::envelopes());
```

The default request ID generator produces UUID v4 IDs. The header name and generator are
configurable. Set `accept_incoming` to reuse valid client-provided IDs. Metadata
response headers support `x-*` names, `request-id`, and `content-language`.

With response formatting enabled, success JSON is returned under `data` and errors
under `error`, alongside request metadata under `meta`. Custom formatter closures receive
the status, request metadata, elapsed server time, and public payload. A selector can
limit formatting to specific routes or statuses. Size limits bound buffering, and
streaming, encoded, partial, and download responses retain their bodies. Use
`PreserveResponse` for an explicit opt-out. Swagger specifications retain their original
format.

The duration has two decimal places and is shown in milliseconds, seconds, or minutes.
It measures server processing until the handler returns a response. The selected timing
and request metadata headers can also appear on HEAD and HTTP 204 responses.

See [the HTTP example](../examples/http-api/README.md) for independent Swagger, middleware,
and response configuration files.

When using `ResponseFormatting::envelopes()`, Swagger automatically wraps documented
JSON response schemas. A controller describes its original payload with `body = MyDto`.
For custom formatters, describe the structure once in `ResponseFormatting::schemas`
using `ResponseEnvelopeSchema::flattened` or `ResponseEnvelopeSchema::nested`.
The descriptions apply to OpenAPI JSON, YAML, and definitions embedded in Swagger UI.
Use `SwaggerOptions::patch_document` to adjust the documentation for route-specific exceptions.

### Response presets

Inside an Arcadia controller, use `preset::` entries in the Utoipa response list.
Each preset supplies the status code and its default description.

```rust,ignore
#[utoipa::path(
    summary = "Read an item",
    responses(preset::Ok<ItemDto>, preset::NotFound, preset::ServiceUnavailable)
)]
```

Give a preset a custom description and OpenAPI links by putting it in a tuple.
Use `link = "operationId"` to reference one operation by ID, or `links(...)` to
set names, descriptions, or parameters explicitly. Links without a description
use the target operation's description or summary.
If the route sets `operation_id`, each preset links to that operation by
default. Explicit `link` or `links` settings override this behavior.

```rust,ignore
#[utoipa::path(
    description = "Returns the requested item.",
    responses((preset::Ok<ItemDto>, link = "getItemHistory"), preset::BadRequest)
)]
```

Presets cover the assigned 2xx, 4xx, and 5xx statuses and include `ImATeapot` for
compatibility. Use PascalCase status names such as `Created`, `TooManyRequests`,
and `InternalServerError`. A success preset without a type documents a response
without a body. Error presets use the JSON body of `HttpException` with `error`
and `message` fields. Supply a type such as `preset::Conflict<ConflictDto>` when
an endpoint returns a different JSON error body.
Success presets reuse the operation description unless they provide their own.
Error presets include a sample error code and message. Override the sample with
`example = json!(...)` in a preset tuple. When a response envelope declares a
`status` field, the generated example uses the documented HTTP status.

The document applies the configured response schemas to those payloads. HEAD,
204, and 205 presets have no body, and the schema for a 206 response stays raw.
Declare a `default` response explicitly to document an error fallback.
You can mix presets with standard Utoipa entries for custom descriptions,
headers, or media types. Presets affect only the OpenAPI document.

## Startup logging

`ApplicationFactory::load_config` installs the shared logger before invoking the
configuration loader. It logs a configuration failure as `CRITICAL`, drains
pending file logs, and returns `Ok(None)`. The caller should then exit with a
failure status. The application factory reuses the logger for the running app.

Use `load_config_with_logger` to configure the logger before startup:

```rust,ignore
let logger = LoggerBuilder::new()
    .directory("var/log")
    .console_writer(std::io::stdout)
    .console_format(|record| format!("{} {}", record.label, record.message))
    .file_format(|record| {
        format!("{} {} [{}] {} {:?}", record.timestamp, record.label,
            record.target, record.message, record.fields)
    });

let Some(config) = ApplicationFactory::load_config_with_logger(logger, load_config)? else {
    return Ok(std::process::ExitCode::FAILURE);
};
```

Formatters also receive the tracing level and span names. Use `.layer(...)`
to attach an additional tracing layer for metrics or forwarding events.
The logger uses the first installation for the process. File logging and
console logging use the automatic debug or release level, and file output
escapes ANSI introducers returned by custom formatters.

## Strict configuration

Use `BaseConfig::read_text` for required text and `read_with` for values that
need typed parsing. Missing fields fail unless the field defines a default.
Text validation rejects empty values and scalar spellings such as `true` and
`42`. Dotenv and process environment values arrive as strings, so quoting a
scalar in a dotenv file does not change this policy. Use
`validate_non_empty_text` for opaque tokens that may contain only digits.

```rust,ignore
let label = source.read_text(&field)?;
source.check_rule(|| {
    if label.contains(':') || label.contains('#') {
        Ok(())
    } else {
        Err(ConfigError::new(field.name, "must contain ':' or '#'"))
    }
})?;
```

An application can pass `ConfigOptions::from_args(std::env::args_os().skip(1))`
to `BaseConfig::from_layered_env_with`. The available flags each emit a warning
when a logger is active:

- `--allow-scalar-text` accepts boolean and numeric spellings in `read_text`.
- `--skip-config-rules` skips application rules registered through `check_rule`.
- `--skip-env-files` loads only the process environment.

Required fields and typed parsers stay checked in every mode. Rust checks
source types before the application starts.

## Grouping middleware

A configuration function can return a single `MiddlewareOptions` value.

```rust,ignore
fn middleware() -> MiddlewareOptions {
    MiddlewareOptions::new()
        .request_metadata(request_metadata())
        .pipeline(http_pipeline())
        .configure_router(configure_router)
}

let app = app.swagger_with(document, swagger_options)?
    .middleware(config::middleware());
```

You can also apply the same configuration with `.map`, or compose the individual methods.

```rust,ignore
let app = app.swagger_with(document, swagger_options)
    .map(|app| app.middleware(config::middleware()))?;

let app = app.request_metadata(request_metadata())
    .pipeline(http_pipeline())
    .configure_router(configure_router);
```

Router layers wrap the HTTP pipeline in registration order. Configure Swagger first if its
routes should be covered by the pipeline and custom router layers.
