# Конфигурация и логирование

[Оглавление](README.md)

## Выбор источника конфигурации

| API | Как ищет файлы |
| --- | --- |
| `BaseConfig::from_env()` | Инициализирует логгер. Ищет один файл в рабочем каталоге. Приоритет у `.env.<Environment>`, запасной путь — `.env`. Без файла возвращает `ENV_FILE`. |
| `BaseConfig::from_layered_env(root)` | Инициализирует логгер. Читает все найденные слои в заданном каталоге. Файлы необязательны. |
| `BaseConfig::from_layered_env_with(root, options)` | То же с явно переданными `ConfigOptions`. |
| `BaseConfig::from_optional_files(values, paths)` | Внедряет набор переменных и готовый `ProjectPaths`. Подходит для изолированных тестов. |
| `BaseConfig::from_values(values, paths)` / `from_values_at(values, root)` | Требует хотя бы один найденный файл и использует внедрённые значения. |

Порядок переопределения для layered-конфига — `.env`,
`.env.<name>`, `.env.<name>.local`, переменные процесса. Последний
источник с ключом побеждает. Имя для поиска определяется переменной процесса
`NODE_ENV`, прочитанной до загрузки слоёв, или `Environment::current()`.
Имя допускает ASCII-буквы, цифры, дефис и подчёркивание. `.env.example`
и универсальный `.env.local` не входят в список. Поиска по родительским
каталогам нет. Передавай корень приложения явно, если рабочий каталог может
меняться.

`Environment` поддерживает `Test`, `Dev`, `Release`, `Build`.
`APP_ENV=test|build|release` переопределяет режим выбора файлов, иначе
учитываются unit-test compilation и debug assertions. `NODE_ENV` меняет
имя слоя для поиска. Уровень логирования выбирает отдельный механизм.
`ProjectPaths` раскрывает `root()`, `environment()` и `env_files()`.
При поиске обнаруженные пути пишутся в `DEBUG`. Содержимое файлов
автоматически не логируется. Синтаксическая ошибка dotenv приводит к
`ConfigError` с ключом `ENV_FILE`.

## Типы, обязательные поля и правила

`ConfigField::new(name, description)` описывает обязательное значение.
`with_default` задаёт явный дефолт, `secret` помечает поле как секрет.
Метка не шифрует значение и не маскирует его при явном логировании приложением.
`ConfigError::new(key, message)` создаёт прикладную ошибку; `key()`
возвращает имя ключа, Display оформляет пару ключа и сообщения.

`BaseConfig` хранит снимок загруженных данных. Его можно клонировать
без повторного чтения файлов. `ConfigValues` хранит значения как
`OsString` и возвращает ошибку при неподдерживаемом для строки Unicode.
`optional` и `contains` читают состояние ключа. `read` применяет
явный default. `optional_read` проверяет наличие в источнике и
возвращает `None` для отсутствующего ключа, даже если у поля есть default.

| API | Назначение |
| --- | --- |
| `read_text(&field)` / `validate_text` | Обязательный непустой текст. Отклоняет написания `true`, `false` без учёта регистра и написания, распознаваемые как числа. |
| `validate_non_empty_text`, `validate_optional_text` | Проверка непрозрачной строки или опционального текста. Первую используй для токенов, которые могут состоять из цифр. |
| `read_with(&field, validate_bool)` | Принимает `true` или `false` и возвращает `bool`. |
| `read_with(&field, validate_ip)` | Возвращает `IpAddr`. Число или boolean и неверный формат IPv4/IPv6 имеют разные сообщения. |
| `read_with(&field, parse_port)` | Парсит десятичные ASCII-цифры в `u16` и проверяет диапазон 0–65535. `validate_port` проверяет уже полученный `u32`. |
| `validate_u32_range`, `validate_choice`, `validate_non_empty_list` | Проверка диапазона, списка разрешённых вариантов и непустой коллекции. |
| `validate_email`, `validate_url` | Простые проверки опциональных значений. Не используй их как полный синтаксический или сетевой валидатор. |

У `ConfigReader` есть `parse<T>`, `parse_or<T>`, `comma_separated<T>`,
`date`, `number`, `duration`. `parse_or` применяет свой fallback только
при отсутствии ключа и возвращает ошибку для присутствующего неверного
значения. Список делится по запятой, пробелы обрезаются, пустые элементы
пропускаются. Дата имеет форму `YYYY-MM-DD`. `number` требует значение
от 1 до заданного максимума. `duration` измеряется в секундах.
Для кода приложения предпочтительно сначала получить требуемый Rust-тип,
затем проверять прикладные ограничения.

```rust,ignore
use arcad::config::{BaseConfig, ConfigError, ConfigField, parse_port};

fn read_http_port(source: &BaseConfig) -> Result<u16, ConfigError> {
    let field = ConfigField::new("HTTP_PORT", "Listen port");
    let port = source.read_with(&field, parse_port)?;
    source.check_rule(|| {
        if port > 0 { Ok(()) } else { Err(ConfigError::new(field.name, "port must be positive")) }
    })?;
    Ok(port)
}
```

Для деклараций в стиле registerAs используй
`const HTTP: ConfigRegistration<HttpConfig> = register_as("http", load)`.
`load(&BaseConfig) -> Result<HttpConfig, ConfigError>` — функция приложения.
`HTTP.load(&source)` вызывает её, `name()` возвращает имя регистрации.
`ConfigSection` предоставляет `Source`, `FIELDS`, `build`, `validate`
и `load` для композиции секций.

Параметры .env и процесса приходят как строки. Кавычки dotenv определяют
синтаксис файла и после разбора не становятся отдельным типом. Например
`"true"` тоже попадает под строгую текстовую проверку. Типы Rust
проверяются компилятором, в том числе в редакторе с Rust Analyzer.

## Запуск с конфигурацией

```rust,ignore
let options = ConfigOptions::from_args(std::env::args_os().skip(1));
let Some(config) = ApplicationFactory::load_config(|| load_backend_config(options))? else {
    return Ok(std::process::ExitCode::FAILURE);
};
```

`load_backend_config` строит типизированный снимок из `BaseConfig`.
Фреймворк инициализирует логгер до замыкания. Ошибка конфигурации
логируется как CRITICAL и приводит к `Ok(None)) после закрытия файловой
записи. Ошибка установки логгера возвращается как `Err(LoggerError)`.
Это API для запуска процесса. Для тестов валидаторов передавай
детерминированный `BaseConfig` напрямую. Если приложению нужен глобальный
снимок, оно само хранит его через `OnceLock` или передаёт через DI.

`ConfigOptions::from_args` распознаёт три независимых флага.
Они применяются только если переданы в `from_layered_env_with`.
Каждый включённый флаг выдаёт WARN.

| Флаг после `cargo run --` | Действие |
| --- | --- |
| `--allow-scalar-text` | Разрешает скалярные написания в `read_text`, всё ещё требует непустое значение. |
| `--skip-config-rules` | Пропускает правила, переданные через `check_rule`. |
| `--skip-env-files` | Использует только переменные процесса. |

Обязательные значения и typed parsing остаются активными. Эти флаги
можно комбинировать. Они не отключают типизацию Rust.

## Логгер

- Arcad пишет в stderr и отдельный файл. По умолчанию используется
  `logs/`, абсолютный путь доступен через `Logger::path()`.
  Имя содержит UTC timestamp с наносекундами, окружение и PID.
  Файл создаётся через create-new без перезаписи старых.
- В dev минимальный уровень DEBUG. В release и test минимальный уровень INFO.
  Для целей `h2`, `hyper_util`, `tonic` и `tower` действует минимум INFO.
  Встроенная классификация учитывает debug assertions, `cfg(test)` и
  `RUST_TEST_THREADS`. Интеграционный тест, использующий Arcad как
  библиотеку, может попасть в dev. `RUST_LOG` не меняет эти настройки,
  `NO_COLOR` отключает ANSI.
- `success!(...)` создаёт INFO с меткой SUCCESS. `critical!(...)`
  создаёт ERROR с меткой CRITICAL. Для обычных событий API `tracing`
  используется напрямую в приложении.
- Первый вызов `init_global(directory)` или `LoggerBuilder::install()`
  устанавливает общий логгер. Следующие вызовы возвращают тот же объект.
  `init` и `init_with_options` возвращают отдельно владеющий `Logger`.
  В одном процессе действует один глобальный tracing subscriber.
- `Logger::flush_and_close()` дренирует очередь файла и закрывает запись.
  Это операция перед завершением процесса, а не способ сменить настройки.
- Автоматический лог запроса показывает метод, путь без query, статус,
  миллисекунды с двумя цифрами после точки и TCP IP:порт. 4xx пишутся как
  WARN, 5xx как ERROR, обычные успешные ответы отмечаются SUCCESS.
  Если исключение содержит diagnostics, на 5xx они идут в лог.

`LoggerBuilder` задаёт `directory`, `console_writer`,
`console_format`, `file_format` и подключает дополнительные `layer`.
Кастомный форматтер получает `LogRecord` с timestamp, Rust tracing level,
меткой Arcad, target, spans, message и парами полей в Debug-представлении.
Для независимой фильтрации дополнительного слоя используй per-layer tracing
filter. Стандартная фильтрация stderr и файла остаётся автоматической.
Кастомный файловый формат экранирует ANSI introducer.

```rust,ignore
let logger = LoggerBuilder::new()
    .directory("var/log")
    .console_writer(std::io::stdout)
    .console_format(|record| format!("{} {}", record.label, record.message))
    .file_format(|record| format!("{} [{}] {} {:?}", record.timestamp, record.target,
                                  record.message, record.fields));
let config = ApplicationFactory::load_config_with_logger(logger, load_backend_config)?;
```

Источники. [config](../../runtime/src/config),
[startup.rs](../../runtime/src/application/startup.rs),
[logger](../../runtime/src/core/logger),
[request_logger.rs](../../runtime/src/routing/request_logger.rs).
