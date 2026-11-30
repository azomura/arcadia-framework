# Приложение, модули и DI

[Оглавление](README.md)

## Жизненный цикл

| API | Поведение |
| --- | --- |
| `ApplicationFactory::load_config(load)` | Инициализирует общий логгер до запуска замыкания конфигурации. При ошибке конфигурации пишет CRITICAL, закрывает файловую запись и возвращает `Ok(None)`. |
| `ApplicationFactory::load_config_with_logger(builder, load)` | Та же схема со своим `LoggerBuilder`. |
| `ApplicationFactory::create(module)` | Строит контейнер и роутер через `Module::into_parts`, затем запускает синхронные хуки инициализации. |
| `ApplicationFactory::create_async(module).await` | Дополнительно инициализирует доступные в корневом контейнере async-фабрики. Создание частей модуля выполняется раньше. |
| `ApplicationFactory::configure(module)` | Синхронно возвращает builder для middleware, формата ответов и Swagger. |
| `ApplicationFactory::bootstrap(module).await` | Собирает модули и дожидается их асинхронного запуска. Ошибка возвращается вызывающему коду. |
| `ApplicationFactory::try_create_async(module, configure).await` | Регистрирует корневые провайдеры через `configure`, собирает модули и дожидается их асинхронного запуска. Ошибка возвращается вызывающему коду. |
| `app.swagger(document)` / `swagger_with(document, options)` | Монтирует документацию. Второй вариант возвращает `io::Result<Application>`. |
| `app.container()` | Доступ к корневому контейнеру. |
| `app.into_router()` | Возвращает Axum Router с внешним логированием запросов и слоем ответов. TCP peer в тестах надо добавлять в extensions вручную. |
| `app.listen(SocketAddr).await` | Привязывает TCP, включает `ConnectInfo<SocketAddr>`, запускает graceful shutdown. Возвращает `io::Result<()>`. |
| `app.documentation(enabled)` | Управляет отметкой адреса документации в startup-логе. Маршруты Swagger монтируются через `swagger` или `swagger_with`. |

После настройки builder вызов `.build().await` запускает модули и возвращает
`Application`. Для запуска HTTP-сервера сразу используйте `.listen(address).await`.
В обоих случаях приложение ждёт завершения задач запуска модулей.

Хуки `Lifecycle` синхронные. При старте сначала выполняются все
`on_module_init`, затем все `on_application_bootstrap`. При остановке хуки
обходятся в обратном порядке регистрации. Для каждого провайдера последовательно
вызываются `before_application_shutdown`, `on_module_destroy` и
`on_application_shutdown`. Хуки отключения запускаются после завершения сервера.
При использовании готового Router жизненный цикл сервера ведёт приложение-хост.

Источники. [factory.rs](../../runtime/src/application/factory.rs),
[startup.rs](../../runtime/src/application/startup.rs),
[hooks.rs](../../runtime/src/application/hooks.rs),
[lifecycle.rs](../../runtime/src/application/lifecycle.rs).

## Модули

`#[module(...)]` применяется к структуре без generic-параметров с именованными полями,
включая `struct AppModule {}`. Для `imports(FeatureModule)` обычно добавляют
`#[derive(Default)]` импортируемому модулю. Пустая unit-структура `struct App;`
приведёт к ошибке макроса.

| Опция `#[module]` | Действие |
| --- | --- |
| `controllers(A, B)` | Объявляет типы контроллеров с `Controller + Injectable`. |
| `imports(A, B)` | Импортирует модули через `Default`. |
| `providers(A, B)`, `request(A)`, `transient(A)` | Типовые провайдеры со scope Singleton, Request и Transient соответственно. |
| `exports(A, B)` | Делает зарегистрированные типы доступными при импорте текущего модуля. |
| `values(TOKEN => expr)` | Регистрирует значение под типизированным токеном. |
| `factories(TOKEN => factory)` | Регистрирует синхронную фабрику под токеном со scope Singleton. |
| `request_factories(TOKEN => factory)`, `transient_factories(TOKEN => factory)` | Создают binding с указанным временем жизни. Фабрика получает `&Container`. |
| `token_exports(TOKEN)` | Экспортирует токены. |
| `lifecycle(Hook)` | Регистрирует хуки существующего провайдера, реализующего `Lifecycle`. |
| `globals(ModuleType)` | Подключает модуль через `Default` и `GlobalModule`. |
| `dynamic(expr)` | Импортирует значение модуля, полученное из выражения. |

Поле с `#[import]` импортирует созданный экземпляр модуля. Поле с
`#[import(global)]` регистрирует настроенный экземпляр в текущем контексте
до обычных импортов. Провайдеры, экспортированные таким модулем, доступны
другим импортам того же корневого модуля. Поля без атрибута регистрируются
как экземпляры контроллеров. После регистрации полей выполняются группы
`#[module]` в порядке, заданном макросом. Провайдеры, экспорты и lifecycle
регистрируются до группы `controllers(...)`.

`Module` задаёт `register(self, &mut ModuleContext)`, `openapi()`,
`exports()`, `into_router()` и `into_parts()`. Для ручной интеграции
`ModuleContext` дополнительно имеет `new`, `container`, `module_ref`,
`discovery`, `controller`, `controller_instance`, `merge`, `import`,
`forward_ref`, `import_global`, `finish`, `provide`, `provide_scoped`,
`export`, `value`, `factory`, `async_factory`, `export_token`, `lifecycle`.

Для модулей с асинхронной инициализацией используй `ModuleContext::on_start`
и `ApplicationFactory::try_create_async`. Задачи из обычных и глобальных
импортов выполняются после регистрации провайдеров. Задачи `on_shutdown`
выполняются в обратном порядке после остановки `listen` или при ошибке
запуска. Очистка должна допускать вызов после частичной инициализации.

`DynamicModule::new` принимает функцию регистрации. `ForwardRef` и
`forward_ref` откладывают создание импортируемого значения, но не разрешают
цикл конструирования провайдеров. `GlobalModule` регистрирует
провайдеры в текущем `ModuleContext` напрямую. Для передачи bindings
через границы обычного импорта действуют правила экспорта.

Макрос объединяет OpenAPI для импортированных типовых модулей, полей
`#[import]`, полей `#[import(global)]` и контроллеров. Опции `dynamic(...)` и `globals(...)`
регистрируют маршруты, но макрос не добавляет их документы автоматически.
При такой композиции проверь итоговый `openapi()` и при необходимости
объедини документы явно.

Источники. [module.rs](../../macros/src/module.rs),
[routing/context.rs](../../runtime/src/routing/context.rs),
[routing/dynamic.rs](../../runtime/src/routing/dynamic.rs).

## Контейнер

- `#[injectable]` применяется к `impl` с `fn new(...)`. Поддерживаемые
  параметры конструктора — `Arc<T>`, `Option<Arc<T>>`, `Lazy<T>` и
  `#[inject(TOKEN)]` для обязательных и опциональных `Arc<T>`.
  Ленивая инъекция токенов и `Option<Lazy<T>>` не поддерживаются.
  Конструктор не принимает `self`. Контроллер может разместить `new` и
  маршруты в одном или двух `impl`.
- `Container::register<T>(scope)` регистрирует `Injectable`,
  `register_type_factory(scope, factory)` — фабрику, `insert(value)` —
  готовое значение. `resolve<T>` и `try_resolve<T>` возвращают `Arc<T>`
  или `Option<Arc<T>>`. Принудительное разрешение отсутствующего
  провайдера приводит к panic.
- `Scope::Singleton` кэширует экземпляр на binding. `Scope::Transient`
  вызывает фабрику при каждом разрешении. `Scope::Request` использует
  кэш `Container::request_scope()`. Группа `controllers(...)` регистрирует
  контроллер как request-scoped. При построении маршрутов также создаётся
  начальный экземпляр, поэтому обязательные зависимости должны быть доступны
  уже при регистрации. Экземпляры контроллеров, переданные через поля модуля,
  работают как состояние Router. В обработчике доступны `Injected<T>`
  и `RequestContainer` для разрешения зависимостей из scope запроса.
- `ProviderToken<T>::new("NAME")` объявляет именованный ключ.
  `register_factory`, `insert_token`, `resolve_token`,
  `try_resolve_token`, `override_token`, `override_token_factory`,
  `export_token` работают с токенами. Имена токенов должны быть
  уникальны в видимом графе. Универсальный параметр Rust сохраняет тип ключа,
  а фактическая таблица индексируется именами.
- Импорты переносят экспортированные bindings, а фабрика сохраняет доступ
  к контейнеру происхождения. В HTTP request scope импортированный
  провайдер использует кэш текущего запроса. Экспорт незарегистрированного
  binding приводит к ошибке. Порядок подключения важен, если два импорта
  экспортируют один и тот же ключ.
- `register_async_factory` и `ModuleContext::async_factory` регистрируют
  async singleton. Используй `resolve_async<T>().await` или
  `create_async` там, где требуется дождаться инициализации. Синхронный
  конструктор не может сам ожидать async-фабрику. Контейнер проверяет циклы
  синхронного и асинхронного разрешения.
- `ModuleRef` — фасад для `get`, `resolve`, `try_resolve`, `contains`,
  `resolve_token`, `resolve_async`, `create<T: Injectable>` и
  `request_scope`. `Lazy<T>::get()` разрешает зависимость по вызову.
- `DiscoveryService::providers()` возвращает `ProviderDescriptor` с
  именем, scope и опциональным именем токена. `find(name)` ищет по имени.
  Не используй порядок результатов как стабильный контракт.

HTTP extractors DI находятся в `application::request`. `Injected<T>`,
`RequestContainer` и `RequestExtension<T>` читают extensions запроса.
Отсутствие нужного extension даёт 500. `InjectedToken<T, P>::resolve`
явно принимает контейнер и токен.

Источники. [injectable.rs](../../macros/src/injectable.rs),
[container.rs](../../runtime/src/application/container.rs),
[resolution.rs](../../runtime/src/application/container/resolution.rs),
[asynchronous.rs](../../runtime/src/application/container/asynchronous.rs),
[request.rs](../../runtime/src/application/request.rs).
