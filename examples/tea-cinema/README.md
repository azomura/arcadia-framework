# TeaCinema на Arcadia

В этом примере два отдельных процесса. `gateway-service` принимает HTTP, а `movie-service`
обслуживает gRPC. Они используют исходный контракт `contracts/proto/movie.proto`, включая
имена пакета, методов и номера полей. Типы клиента и сервера генерирует Tonic.

## Запуск

Из корня Arcadia откройте два терминала. У каждого сервиса свой рабочий каталог и свой dotenv:

```powershell
# Терминал 1
Set-Location examples/tea-cinema/movie-service
cargo run --locked --manifest-path ../Cargo.toml --bin movie-service

# Терминал 2
Set-Location examples/tea-cinema/gateway-service
cargo run --locked --manifest-path ../Cargo.toml --bin gateway-service
```

```powershell
Invoke-RestMethod 'http://127.0.0.1:3000/movies?category=drama&limit=1'
Invoke-RestMethod 'http://127.0.0.1:3000/movies/the-last-platform' -Headers @{'X-Request-ID'='catalog-1'}
```

Swagger UI доступен по адресу http://127.0.0.1:3000/docs/, а спецификация OpenAPI —
по адресу http://127.0.0.1:3000/docs/openapi.json.

В каталоге две записи в памяти. Gateway читает `HTTP_HOST`, `HTTP_PORT`, `HTTP_CORS`
и `MOVIE_GRPC_URL`. Movie-service читает `GRPC_HOST` и `GRPC_PORT`.
По умолчанию оба сервиса слушают loopback, gateway на порту 3000 и movie-service на 50051.

Слои загружаются в порядке `.env` → `.env.<NODE_ENV>` → `.env.<NODE_ENV>.local` →
переменные процесса. Если `NODE_ENV` отсутствует, используется окружение Arcadia.
Файлы необязательны. В `HTTP_CORS` перечислите через запятую разрешённые origin.
Фабрика Passport читает `PASSPORT_SECRET_KEY`, конфиг cookie — `COOKIES_SECRET`.
Маршруты каталога остаются публичными.

## Устройство бэкенда

```text
gateway-service/src/
  main.rs
  core/app_module.rs
  modules/movie/
    module.rs
    controller.rs
    grpc.rs
  core/config/ {env/, interface/, validators/, mod.rs}
  shared/middleware/request_id.rs
movie-service/src/
  main.rs
  core/app_module.rs
  core/bootstrap/grpc.rs
  modules/movie/
    module.rs
    controller.rs
    service.rs
    repository.rs
  core/config/ {env/, interface/, validators/, mod.rs}
contracts/proto/movie.proto
```

`AppModule` импортирует функциональные модули. Их декларации перечисляют контроллеры,
провайдеры и экспорты. `#[injectable]` разрешает зависимости конструкторов. HTTP-контроллер
работает с query, path и контекстом запроса. Middleware проверяет `X-Request-ID`, а gRPC-клиент
передаёт его как metadata. gRPC-контроллер разбирает запрос и вызывает сервис. Сервис выполняет
поиск и фильтрацию через репозиторий.

`config/mod.rs` — точка входа. В `env` именованные фабрики `register_as("http", …)`,
 `register_as("movie", …)` и `register_as("grpc", …)` читают настройки и вызывают валидаторы.
`interface` объявляет
типизированный конфиг, alidators преобразует и проверяет значения.
Каждый сервис загружает собственную секцию через BaseConfig Arcadia.

## Карта исходного проекта

| Сервис | Архитектура NestJS / Go | Что сохранять в бэкенде на Arcadia |
| --- | --- | --- |
| gateway-service | HTTP, AppModule в core, модули функций, gRPC-клиенты, DTO, guards, фильтры | HTTP-контроллеры с атрибутами маршрутов, общий pipeline, отдельные клиенты и DTO |
| auth-service | gRPC Auth и Account, модули auth/account/telegram/otp/token/users, Prisma, Redis, messaging | Границы модулей и DI. Конфиг этого сервиса ближе всего к запрошенной структуре |
| users-service | gRPC GetMe/CreateUser/PatchUser, сервис и репозиторий, TypeORM, клиент Account | Контроллер, сервис, репозиторий и gRPC-клиент в отдельных файлах |
| movie-service | gRPC Movie и Category, отдельные сервисы и репозитории, Drizzle и Redis | Функциональные модули и контракты. В примере реализован Movie с репозиторием в памяти |
| booking-service | gRPC бронирования и резервирования мест, SQL-команды и запросы | Транспортный контроллер, бизнес-сервис, репозиторий и границы транзакций |
| payment-service | gRPC Payment и Refund, отдельные модули и репозитории, Prisma | Раздельные модули платежей и возвратов, адаптер провайдера в инфраструктуре |
| theater-service | gRPC Theater/Hall/Seat, use cases, порты и Prisma-адаптеры | `application`, `domain`, `infrastructure`, `interfaces/grpc` внутри каждого модуля |
| screening-service | gRPC Screening, use cases и порты, MongoDB, gRPC-адаптеры каталога и кинотеатров | Такая же послойная структура внутри модуля расписания |
| notification-service | RabbitMQ, notification module, инфраструктура для email и SMS | Доставка через брокер, адаптеры каналов и отдельный конфиг |
| bot-service | Telegraf, обработчики start/contact, gRPC Auth | Обработчики Telegram и отдельный Auth-клиент |
| media-service | Go, HTTP и gRPC, сценарии загрузки/чтения/удаления, S3 | Общий protobuf-контракт и отдельный процесс со своим хранилищем |

В исходнике структура различается по сервисам. В частности, у auth-service кроме
`env`, `interfaces` и `validators` есть `loaders`. Здесь для всех будущих сервисов принят
запрошенный единый вариант `env` / `interface` / `validators`.

Пример покрывает два метода Movie и их HTTP-маршруты. Category, остальные сервисы,
реальные хранилища, авторизация и доставка уведомлений в Rust пока не перенесены.
В этом примере gRPC-контроллер реализует trait, сгенерированный Tonic, а его регистрацию
в контейнере описывает `#[module]`.
