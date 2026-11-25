# Arcadia HTTP example

Run this standalone example from the repository root.

```powershell
cargo run --locked --manifest-path examples/http-api/Cargo.toml
```

Open Swagger at http://127.0.0.1:3100/docs/. Change the listener port with `HTTP_PORT`.
The demo endpoints don't perform writes to a database.

| Method and path | Status | Purpose |
| --- | --- | --- |
| `GET /` | 200 | JSON success envelope |
| `POST /messages` | 201 | JSON created envelope |
| `DELETE /messages/1` | 204 | Empty body with metadata headers |
| `GET /errors/400` | 400 | Client error envelope |
| `GET /errors/403` | 403 | Forbidden response |
| `GET /errors/404` | 404 | Error envelope for a missing message |
| `GET /errors/500` | 500 | Server error envelope |

```powershell
curl.exe -i http://127.0.0.1:3100/ -H "X-Request-ID: demo-001" -H "X-User-Language: ru-RU"
curl.exe -i http://127.0.0.1:3100/errors/500 -H "Accept-Language: de-DE, en;q=0.5"
curl.exe -i -X DELETE http://127.0.0.1:3100/messages/1
```

The example opts into `X-Request-ID`, `X-Client-IP`, `Content-Language`, and
`X-Response-Time`. Change header names, supported languages, or the generator in
`src/config/middleware.rs`. Customize the two JSON envelopes in
`src/config/response.rs`, and Swagger in `src/config/swagger.rs`.

Trusted frontends can pass the user's language in `X-User-Language` or forward the
browser's `Accept-Language`. The example resolves the TCP peer IP and ignores forwarded IP headers.
