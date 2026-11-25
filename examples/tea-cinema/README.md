# TeaCinema на Arcadia

В этом примере два отдельных процесса. `gateway-service` принимает HTTP, а `movie-service`
обслуживает gRPC. Они используют исходный контракт `contracts/proto/movie.proto`, включая
имена пакета, методов и номера полей. Типы клиента и сервера генерирует Tonic.

## Запуск

Из корня Arcadia в двух терминалах:

```powershell
cargo run --locked --manifest-path examples/tea-cinema/Cargo.toml --bin movie-service
cargo run --locked --manifest-path examples/tea-cinema/Cargo.toml --bin gateway-service
```

```powershell
Invoke-RestMethod 'http://127.0.0.1:3000/movies?category=drama&limit=1'
Invoke-RestMethod 'http://127.0.0.1:3000/movies/the-last-platform' -Headers @{'X-Request-ID'='catalog-1'}
```

В каталоге две записи в памяти. Для подключения исходного NestJS movie-service задайте шлюзу
`MOVIE_GRPC_URL` с адресом его gRPC-порта. Остальные настройки — `HTTP_ADDR` и
`MOVIE_GRPC_ADDR`. Их можно задать переменными окружения или через `.env` в рабочем каталоге.

## Устройство бэкенда

```text
gateway-service/src/
  main.rs
  core/app_module.rs
  modules/movie/
    module.rs
    controller.rs
    grpc.rs
  shared/request_id.rs
movie-service/src/
  main.rs
  core/app_module.rs
  core/bootstrap/grpc.rs
  modules/movie/
    module.rs
    controller.rs
    service.rs
    repository.rs
src/config/
  mod.rs
  env/
  interface/
  validators/
contracts/proto/movie.proto
```

`AppModule` импортирует функциональные модули. Их декларации перечисляют контроллеры,
провайдеры и экспорты. `#[injectable]` разрешает зависимости конструкторов. HTTP-контроллер
работает с query, path и контекстом запроса. Middleware проверяет `X-Request-ID`, а gRPC-клиент
передаёт его как metadata. gRPC-контроллер разбирает запрос и вызывает сервис. Сервис выполняет
поиск и фильтрацию через репозиторий.

`config/mod.rs` — точка входа. `env` читает переменные и файлы, `interface` объявляет
типизированный конфиг, `validators` преобразует и проверяет значения. Когда у сервисов
появятся самостоятельные пакеты и настройки, эта структура переносится в каждый пакет.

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
