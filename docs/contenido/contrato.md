# Contrato entre componentes

El front solo habla con `/api/*` y `/health`. El API es dueño del esquema (Flyway V1 a V13) y nunca ejecuta el motor. El worker consume la cola, ejecuta el motor y guarda el resultado. MySQL es la fuente de verdad; Valkey es cola y caché.

## Convenciones

- JSON en camelCase. Fechas en UTC, ISO 8601 con milisegundos. Los campos `null` se omiten, salvo `journeys.tour` en `/api/me`, `tour` y `activity.lastActivityAt` en `/api/users` y `score`, `easy` y `distribution` en el resumen de la encuesta, que siempre vienen y pueden ser `null`.
- `sourceLanguage`: `cobol` | `delphi`. `targetLanguage`: `java` | `node` | `python` | `go` | `rust`.
- `status`: `queued` | `running` | `done` | `failed`. `severity`: `info` | `warning` | `error` | `blocking`.
- `blocking` (desde el motor 3.0.9) marca un pendiente que cambia el flujo de control: un `GO TO` sin traducir; un IF, EVALUATE o bloque sin traducir que contiene `GO TO`, `EXIT PARAGRAPH`/`SECTION`/`PERFORM`/`PROGRAM`, `STOP RUN` o `GOBACK`; el TODO que era el único avance de un `PERFORM UNTIL`, y una división, declaración o `DECLARATIVES` que no se reconoció. El mensaje termina con "Bloqueante: …" y el motivo. `metrics.blocking` los cuenta y `report.summary` termina en "(N bloqueantes)". Los reportes anteriores no traen `metrics.blocking`; se lee como 0.
- Ids de migración: `YYYYMMDD-<16 hex>` (64 bits de `SecureRandom`). Proyectos: `P` + el mismo formato. Al leer se acepta también el formato viejo de 8 hex. Un id que no cumple `^P?\d{8}-(?:[0-9a-f]{8}|[0-9a-f]{16})$` es 404 sin consultar la base.
- Cuerpo HTTP máximo: 6 MiB (`HTTP_MAX_BODY_SIZE`; nginx del front con `client_max_body_size 6m` en `/api/`).
- Rate limit: 30 creaciones por minuto por IP (IPv6 agrupado por /64) y otras 30 por dueño, de modo que rotar IPs no sirve para una misma cuenta. Se aplica por anotación al método, así que cubre variantes de ruta como `/api/projects/` o `//api/projects`. Telemetría: 120 por minuto por IP. Eventos del recorrido guiado: 30 por minuto por usuario (`JOURNEY_RATE_LIMIT_PER_MINUTE`). Revelado de correos: 20 por hora por admin (`REVEAL_RATE_LIMIT_PER_HOUR`). Respuestas de encuestas: 10 por hora por usuario (`SURVEY_RATE_LIMIT_PER_HOUR`).

### Cabeceras

| Cabecera | Dirección | Uso |
| --- | --- | --- |
| `Remote-User`, `Remote-Name` | proxy → API | Identidad. Solo cuenta si la conexión TCP viene de `HTTP_TRUSTED_PROXIES` |
| `Idempotency-Key` | cliente → API | Opcional en `POST /api/migrations`, `POST /api/projects` y `POST /api/projects/{id}/remigrate`; 1 a 128 caracteres de `[A-Za-z0-9._:-]` |
| `Idempotent-Replayed: true` | API → cliente | La respuesta es la de una solicitud anterior con la misma llave |
| `X-Total-Count` | API → cliente | Total filtrado en las listas paginadas |
| `Retry-After` | API → cliente | En 429 y en 503 `busy`, en segundos |
| `ETag`, `If-None-Match` | ambos | Detalle de jobs y proyectos terminados; 304 si coincide |
| `Vary: Remote-User, Cookie` | API → cliente | En toda respuesta que depende del usuario |

CORS permite `GET`, `POST`, `PUT` y `OPTIONS`, acepta `Idempotency-Key` y expone `X-Total-Count` e `Idempotent-Replayed`.

| Respuesta | `Cache-Control` |
| --- | --- |
| Detalle terminado, propio | `private, max-age=86400, immutable` |
| Detalle terminado con `scope=all` | `private, no-cache` (revalida con `ETag`, así una bajada de rol corta el acceso en la siguiente petición) |
| Detalle en curso, listas, creación | `no-store` |
| `GET /api/me`, `GET /api/users`, `POST /api/users/{id}/reveal`, `GET /api/journeys/tour/{key}/summary`, `GET /api/surveys/{key}/summary` | `private, no-store` |
| `GET /api/metrics/summary` | `private, no-cache` |
| `GET /api/rules`, `GET /api/samples`, `GET /api/samples/projects` | `public, max-age=60` |
| `GET /api/samples/projects/{id}/zip` | `private, max-age=3600` |

### Errores

Siempre `ErrorResponse { error, message, details[] }`, sin eco del código recibido.

| HTTP | `error` | Cuándo |
| --- | --- | --- |
| 400 | `validation_error` | Campo inválido, parámetro fuera de rango, `Idempotency-Key` mal formada (se rechaza antes de leer el cuerpo) |
| 400 | `invalid_display` | `display` distinto de `logger` o `stdout` (ver [Migraciones](#migraciones)) |
| 400 | `invalid_json` | Cuerpo que no es JSON o trae campos extra |
| 400 | `zip_*`, `sample_not_found` | Proyecto rechazado (ver [Proyectos](#proyectos)) |
| 401 | `unauthenticated` | `MIGRADOR_AUTH_REQUIRED=true` y no hay identidad de confianza |
| 403 | `forbidden` | El rol no permite la acción |
| 403 | `reveal_forbidden` | Un admin que no está en `ADMIN_EMAILS` pide ver un correo completo |
| 404 | `not_found` | No existe o es de otro dueño; ambos casos son indistinguibles |
| 404 | `sample_not_downloadable` | El ejemplo de proyecto no existe o es del corpus (solo los de la casa se descargan) |
| 404 | `survey_target_not_found` | La migración o el proyecto de una respuesta de encuesta no existe o es de otro dueño |
| 409 | `idempotency_in_progress` | Otra solicitud con la misma llave no se pudo resolver; reintentar con la misma llave |
| 409 | `last_admin`, `admin_pinned` | Cambio de rol no permitido (ver [Usuarios](#usuarios-identidad-y-roles)) |
| 409 | (descarga) | Proyecto que aún no está `done` |
| 409 | `survey_target_not_done` | Respuesta de encuesta sobre un trabajo que no terminó en `done` |
| 409 | `survey_not_due` | La encuesta ya se ofreció a ese usuario en los últimos `SURVEY_CES_INTERVAL_DAYS` días |
| 413 | `payload_too_large`, `zip_too_large` | Código de más de 64 KiB o zip de más de 5 MiB |
| 422 | `idempotency_key_reused` | Misma llave con otra solicitud |
| 429 | `rate_limited` | Cupo agotado (creaciones, telemetría, eventos del recorrido, revelado de correos o respuestas de encuestas); trae `Retry-After` |
| 503 | `busy` | Más de 4 subidas de proyecto simultáneas (`PROJECT_UPLOAD_CONCURRENCY`); `Retry-After` de 5 s |
| 503 | `unavailable` | MySQL caído. Con Valkey caído la creación sigue respondiendo 202: el outbox publica cuando vuelve |

## Migraciones

| Ruta | Respuesta |
| --- | --- |
| `POST /api/migrations` | 202 con el `Job` en `queued`, o en `done` con `cacheHit: true` si el resultado ya estaba en caché |
| `GET /api/migrations?limit&offset&status&scope` | `Job[]` sin `sourceCode` ni `events` |
| `GET /api/migrations/{id}?scope` | `Job` completo; 404 |

Entrada `MigrationRequest { sourceLanguage, targetLanguage, code, fileName?, retain?, display? }`. El API valida y el worker vuelve a validar:

- `code` no vacío, máximo 64 KiB en UTF-8 y 5000 líneas, sin caracteres de control salvo tab, `\n`, `\r` y `\f`, sin bidi (U+202A a U+202E, U+2066 a U+2069).
- `fileName` opcional, hasta 100 caracteres, `^[A-Za-z0-9._-]+$`.
- `retain` opcional, `true` por defecto. Con `false` el job se borra a las `MIGRADOR_RETENCION_EFIMERA_HORAS` de terminar en vez de a los `MIGRADOR_RETENCION_DIAS`. Ver [retención](seguridad.md#retención-de-jobs).
- `display` opcional: a dónde escribe el código generado lo que en el programa original es `DISPLAY` o `WriteLn`. `logger` (por defecto) usa el logger del destino, que agrega nivel y hora y en Python (`logging`) y Go (`log`) escribe a stderr; `stdout` escribe a la salida estándar tal cual, lo que conviene en programas interactivos (`ACCEPT`, `ReadLn`) o cuando otro proceso lee esa salida. Ausente o vacío vale `logger`; otro valor es 400 `invalid_display` con `details: ["display: debe ser logger | stdout"]`. Se guarda en `display_mode` y sale en `request.display`.

```json
{
  "id": "20261204-1a2b3c4d5e6f7a8b",
  "createdAt": "...", "updatedAt": "...", "startedAt": "...", "finishedAt": "...",
  "status": "done",
  "request": { "sourceLanguage": "cobol", "targetLanguage": "java", "fileName": "VALIDA.cbl", "codeSha256": "...", "lines": 6, "display": "logger" },
  "sourceCode": "IF AMOUNT > 0 ...",
  "metrics": { "totalMs": 3, "phasesMs": { "lex": 0, "parse": 1, "transform": 1, "generate": 1, "report": 0 },
               "linesIn": 6, "linesOut": 5, "statements": 3, "statementsTranslated": 3, "rulesApplied": 2, "warnings": 0, "blocking": 0, "coverage": 1.0 },
  "result": {
    "engineVersion": "3.5.0",
    "fileName": "Valida.java",
    "code": "...",
    "report": {
      "rulesApplied": [ { "id": "COBOL-IF", "title": "IF / ELSE / END-IF a if/else", "count": 1, "lines": [1] } ],
      "warnings": [ { "line": 7, "code": "COBOL-GOTO", "severity": "blocking", "message": "..." } ],
      "summary": "3 de 3 sentencias traducidas, 2 reglas, 0 advertencias"
    }
  },
  "traceId": "...",
  "cacheHit": false,
  "events": [ { "jobId": "...", "ts": "...", "phase": "parse", "level": "info", "message": "...", "durationMs": 1 } ]
}
```

- `coverage = statementsTranslated / statements`. Lo no traducido produce un warning y una marca `TODO(legacy2modern): <código> (linea N)` con la sentencia original (hasta 40 líneas o 4 KiB), saneada para que no pueda cerrar el comentario ni inyectar código. En Delphi la marca todavía no lleva la línea de origen.
- `EXEC SQL` se traduce a consultas parametrizadas; la conexión se inyecta y nunca hay credenciales en el código generado.
- `phase`: `lex` | `parse` | `transform` | `generate` | `report`. Al guardar el resultado se agrega el evento "Resultado registrado (done|failed)".

### Listas y paginación

`limit` de 1 a 200 (50 por defecto), `offset` de 0 a 100000, `status` opcional. Orden `created_at DESC, id DESC`, así ninguna página repite ni salta filas. El total con el mismo filtro va en `X-Total-Count`; un `offset` más allá del total devuelve `[]`.

`scope=mine` (por defecto) o `scope=all`. `all` solo para `auditor` y `admin`. Aplica a listas, detalle y descarga de migraciones y proyectos.

Con `scope=all`, cada elemento de la lista y el detalle traen el dueño sin exponer su correo:

| Campo | Contenido |
| --- | --- |
| `owner` | Correo ofuscado, también el propio ([regla](#get-apiusers)); `anonymous` tal cual |
| `ownerName` | Nombre visible de `app_user`; se omite si no hay |
| `ownerSelf` | `true` si el job es de quien mira |

Con `scope=mine` no aparece ninguno de los tres.

### Idempotency-Key

La llave vale por dueño y vence a las 24 h. Se guarda en la misma transacción que el job y su outbox. Se compara el sha256 de una forma canónica de la solicitud (lenguajes, `fileName`, `code` normalizado y `display`; en proyectos, `projectName`, nombre y sha256 del zip, o `sampleId`, y `display`). Reintentar con la misma llave y otra salida es 422.

| Caso | Respuesta |
| --- | --- |
| Llave nueva | 202 con el job nuevo |
| Misma llave, misma solicitud | 202 con el mismo job en su estado actual e `Idempotent-Replayed: true`; no se encola de nuevo |
| Misma llave, otra solicitud | 422 `idempotency_key_reused` |
| Dos solicitudes simultáneas | La segunda espera en la clave primaria de MySQL y responde como un reintento. 409 `idempotency_in_progress` solo si no logra ver la fila ganadora |

## Proyectos

| Ruta | Respuesta |
| --- | --- |
| `POST /api/projects` | 202 `ProjectJob` sin `result.files[].content` ni eventos |
| `GET /api/projects?limit&offset&status&scope` | Lista sin `result` |
| `GET /api/projects/{id}?scope` | `ProjectJob` completo con `events` |
| `GET /api/projects/{id}/download?scope` | `application/zip`, `Content-Disposition: attachment; filename="<projectName>-<target>.zip"`; 409 si no está `done` |
| `POST /api/projects/{id}/remigrate?scope` | 202 `ProjectJob` nuevo, igual que `POST /api/projects` |
| `GET /api/samples/projects` | `[{ id, sourceLanguage, title, files: [{ path, content }], descargable, nivel?, cobertura?, estado?, motor?, fecha?, archivos?, lineas?, origen?, github? }]` |
| `GET /api/samples/projects/{id}/zip` | `application/zip`, `Content-Disposition: attachment; filename="<id>.zip"`; solo ejemplos de la casa, 404 `sample_not_downloadable` para los del corpus o un id desconocido |

Entrada `multipart/form-data`: `sourceLanguage`, `targetLanguage`, `projectName?` (`^[A-Za-z0-9._-]{1,60}$`), `retain?` (`true` \| `false`, igual que en migraciones), `display?` (`logger` \| `stdout`, igual que en migraciones) y uno de `file` (zip) o `sampleId`. Ambos o ninguno es 400 `validation_error`; un `sampleId` desconocido, 400 `sample_not_found`; el `sourceLanguage` debe coincidir con el del ejemplo. Sin `projectName` se usa el id del ejemplo.

El API valida y extrae el zip en memoria; el worker nunca lo ve y nada del zip se ejecuta.

Los ejemplos se enriquecen por `id` con `api/src/main/resources/samples/project-meta.json`: `nivel` (`basico` \| `medio` \| `dificil`), `cobertura` por destino (o `null` si no hay dato), `estado`, `motor` y `fecha` del reporte, `archivos` y `lineas` si el worker no los trae y, en los del corpus, `github` (carpeta fijada al commit). `descargable` es `true` solo en los que no traen `origen`. Los campos nuevos son opcionales y el resto del formato no cambia. El archivo se regenera con `make -C tools/corpus ejemplos`; la regla del nivel está en [Corpus](corpus.md#nivel-cobertura-y-descarga).

La descarga arma el zip en memoria con los archivos del ejemplo y un `README.txt` que explica cómo subirlo en Migrar proyecto; se niega (404) si pasaría de 1 MiB. Como el resto de `/api`, pide sesión detrás de Caddy y con `MIGRADOR_AUTH_REQUIRED=true`.

`remigrate` recibe JSON `{ targetLanguage }` y crea un proyecto nuevo con los archivos ya guardados del original (`files_json`), su `sourceLanguage`, su nombre, su `retain` y su `display`, sin volver a subir el zip; sirve igual para proyectos creados desde un ejemplo. El original debe ser visible con las reglas del detalle (`scope=all` solo para admin) y el nuevo queda a nombre de quien lo pide. Un destino inválido o igual al del original es 400 `validation_error`; un original que no existe o es de otro dueño, 404. Lleva el mismo rate limit, el mismo límite de cargas simultáneas (503 `busy`) y la misma `Idempotency-Key` que la creación.

| Límite | Valor |
| --- | --- |
| Zip | 5 MiB, 200 entradas, 20 MiB descomprimido, razón de compresión por entrada 100 (medida contra los bytes realmente consumidos) |
| Archivo | 64 KiB y 5000 líneas; fuentes aceptadas 8 MiB en total |
| Rutas | Sin absolutas, `..`, `\`, symlinks ni cifrado; profundidad 8; sin segmentos terminados en punto o espacio ni nombres reservados de Windows; duplicados tras NFC y sin distinguir mayúsculas |
| Contenido | UTF-8 o Latin-1 (se normaliza a UTF-8); mismos caracteres prohibidos que en migraciones; `0x1A` finales se quitan |
| `files_json` | 2 × (tamaño crudo + 32 por entrada), techo de 24 MiB |
| Tiempo en el worker | 30 s por proyecto |

Extensiones: COBOL `.cbl .cob .cpy .cobol`, Delphi `.pas .dpr .inc`. Las demás se ignoran y aparecen en `report.ignored[]`. Se ignoran también directorios ocultos y `__MACOSX`.

Razones de rechazo (`error` y etiqueta `reason` de `migrador_request_rejected_total`): `zip_invalid` (incluye Zip64), `zip_empty`, `zip_too_large`, `zip_uncompressed_too_large`, `zip_too_many_entries`, `zip_file_too_large`, `zip_file_too_many_lines`, `zip_ratio`, `zip_path`, `zip_depth`, `zip_symlink`, `zip_encrypted`, `zip_duplicate`, `zip_control_chars`, `zip_bidi`, `zip_sources_too_large`, `zip_files_json_too_large`.

```json
{
  "id": "P20261205-1a2b3c4d5e6f7a8b", "status": "done", "createdAt": "...", "updatedAt": "...", "finishedAt": "...",
  "request": { "sourceLanguage": "cobol", "targetLanguage": "java", "projectName": "cooperativa", "files": 6, "lines": 420, "display": "logger" },
  "metrics": { "totalMs": 40, "files": 6, "linesIn": 420, "linesOut": 610, "statements": 180, "statementsTranslated": 178,
               "rulesApplied": 14, "warnings": 2, "blocking": 0, "coverage": 0.99 },
  "result": {
    "engineVersion": "3.5.0",
    "files": [ { "path": "pom.xml", "content": "..." }, { "path": "src/main/java/app/migrated/Coopmain.java", "content": "..." } ],
    "entrypoint": "src/main/java/app/migrated/Coopmain.java",
    "report": {
      "perFile": [ { "path": "COOPMAIN.cbl", "output": ["src/main/java/app/migrated/Coopmain.java"], "statements": 30,
                     "statementsTranslated": 30, "coverage": 1.0, "rulesApplied": [], "warnings": [ { "line": 12, "code": "...", "severity": "warning", "message": "..." } ] } ],
      "rulesApplied": [ { "id": "COBOL-CALL", "title": "...", "count": 3, "lines": [] } ],
      "warnings": [ { "path": "CIERRE.cbl", "line": 40, "code": "...", "severity": "warning", "message": "..." } ],
      "graph": {
        "nodes": [ { "id": "COOPMAIN", "path": "COOPMAIN.cbl", "kind": "program" }, { "id": "SOCIO", "path": "copy/SOCIO.cpy", "kind": "copybook" } ],
        "edges": [ { "from": "COOPMAIN", "to": "CALCINT", "kind": "call" }, { "from": "CALCINT", "to": "SOCIO", "kind": "copy" } ]
      },
      "ignored": [ "README.txt" ],
      "summary": "6 archivos, 178 de 180 sentencias traducidas, 14 reglas, 2 advertencias"
    }
  },
  "cacheHit": false
}
```

- Las métricas de proyecto no traen `phasesMs`.
- Nodos: `program` | `copybook` | `unit`. Aristas: `call` | `copy` | `uses`.
- Un `CALL`, `COPY` o `uses` sin destino en el zip produce `COBOL-CALL-MISSING`, `COBOL-COPY-MISSING` o `DELPHI-UNIT-MISSING` y un `TODO`, nunca un error.
- Esqueleto por destino: Maven con Spring Boot (`pom.xml`, `src/main/java/app/migrated/`), `package.json` ESM con `src/*.js`, `pyproject.toml` con el paquete `app/`, `go.mod` con un paquete por programa, `Cargo.toml` con `src/*.rs`. Todos con un `README.md` de cómo ejecutarlo.

CLI equivalente, sin MySQL ni Valkey: `migrador-worker project --from cobol --to java --dir <carpeta> --out <salida> [--report]`. Solo escribe dentro de `--out`, que debe no existir o estar vacía.

## Catálogo, ejemplos y resumen

| Ruta | Respuesta |
| --- | --- |
| `GET /api/rules` | `{ engineVersion, rules: [{ id, sourceLanguage, title, description, projectOnly, example: { legacy, java, node, python, go, rust } }], warnings: [{ code, sourceLanguage, severity, message }] }` |
| `GET /api/samples` | `[{ id, sourceLanguage, title, code }]` |
| `GET /api/metrics/summary` | Resumen del dueño sobre sus últimos 1000 jobs |

`projectOnly` es `true` para `COBOL-CALL`, `COBOL-COPYBOOK` y `DELPHI-UNIT`. `COBOL-CALL` también se aplica en archivo suelto: genera un stub que falla al ejecutarse y emite `COBOL-CALL-MISSING`. El catálogo completo está en [Motor y reglas](motor.md).

Resumen: `{ totals{ jobs, done, failed, cacheHits, linesIn, linesOut, warnings, projects, projectsDone, projectsFailed }, durationMs{ p50, p95, max }, bySource{}, byTarget{}, byTargetProjects{}, byRule{}, byWarning{}, perDay[{ day, total, done, failed }] }`. Percentil: índice `ceil(p/100*n)-1` sobre la lista ordenada.

## Usuarios, identidad y roles

La identidad sale solo de `Remote-User` (y `Remote-Name` para el nombre visible) cuando la conexión viene de un proxy de confianza y el valor cumple `^[A-Za-z0-9._@+-]{1,100}$`. En Oracle, Caddy hace `forward_auth` a oauth2-proxy, copia `X-Auth-Request-Email` a `Remote-User` y borra cualquier `Remote-*` o `X-Auth-Request-*` que mande el cliente. El correo se pasa a minúsculas y es el `owner` de lo que el usuario crea. El flujo completo está en [Autenticación](autenticacion.md).

Sin identidad de confianza el usuario es `anonymous`, con el rol de `MIGRADOR_ANONYMOUS_ROLE`, y no se registra. Con `MIGRADOR_AUTH_REQUIRED=true` toda ruta bajo `/api` responde 401; `/health` sigue abierto. Detrás de Caddy, una navegación sin sesión recibe 302 a `/oauth2/start?rd=<ruta>`.

| Rol | Puede |
| --- | --- |
| `admin` | Todo lo de `migrador`, `scope=all` y administrar usuarios |
| `migrador` | Crear migraciones y proyectos y ver lo suyo |
| `auditor` | Ver lo suyo y, con `scope=all`, todo en solo lectura. No crea |

| Endpoint | `migrador` | `auditor` | `admin` |
| --- | --- | --- | --- |
| `GET /api/me` | 200 | 200 | 200 |
| `POST /api/migrations`, `POST /api/projects`, `POST /api/projects/{id}/remigrate` | 202 | 403 | 202 |
| Listas, detalle y descarga (`scope=mine`) | lo suyo | lo suyo | lo suyo |
| Listas, detalle y descarga con `scope=all` | 403 | todos | todos |
| `GET /api/metrics/summary` | lo suyo | lo suyo | lo suyo |
| `GET /api/users`, `PUT /api/users/{id}/role` | 403 | 403 | 200 |
| `POST /api/users/{id}/reveal` | 403 | 403 | 200 si está en `ADMIN_EMAILS`; si no, 403 `reveal_forbidden` |
| `POST /api/journeys/tour/{key}/events` | 204 | 204 | 204 |
| `GET /api/journeys/tour/{key}/summary` | 403 | 403 | 200 |
| `POST /api/surveys/{key}/responses` | 204 | 403 | 204 |
| `GET /api/surveys/{key}/summary` | 403 | 403 | 200 |
| `GET /api/rules`, `GET /api/samples*`, `POST /api/telemetry` | 200 / 204 | 200 / 204 | 200 / 204 |

`anonymous` se comporta según su rol efectivo, o recibe 401 en todo con `MIGRADOR_AUTH_REQUIRED=true`.

Registro automático: la primera petición con identidad inserta el usuario con `MIGRADOR_DEFAULT_ROLE` (`migrador` o `auditor`; con `admin` el API no arranca). Los correos de `ADMIN_EMAILS` quedan `admin` y se promueven si ya existían. `last_seen_at` se escribe como máximo cada `MIGRADOR_TOUCH_INTERVAL` segundos. Cada réplica cachea los roles `MIGRADOR_ROLE_CACHE_TTL` segundos (15 por defecto, máximo 30).

### `GET /api/me`

```json
{
  "user": "ana@ejemplo.test", "role": "migrador", "authenticated": true, "displayName": "Ana",
  "revealEmails": false,
  "journeys": { "tour": { "key": "principal", "version": 1, "status": "completed", "step": 4 } },
  "surveys": { "ces": { "due": true } }
}
```

En local: `{"user":"anonymous","role":"migrador","authenticated":false,"revealEmails":false,"journeys":{"tour":null},"surveys":{"ces":{"due":false}}}`.

- `revealEmails` es `true` solo para un `admin` que además está en `ADMIN_EMAILS`. El front lo usa para mostrar el botón de revelar correo.
- `journeys.tour` es el estado del [recorrido guiado](#recorrido-guiado) `principal`: `status` `started` \| `completed` \| `skipped` y `step`, el paso más alto alcanzado. Siempre viene; es `null` si el usuario nunca lo empezó.
- `surveys.ces.due` dice si toca ofrecer la [encuesta CES](#encuesta-ces): `true` para un `migrador` o `admin` sin oferta en los últimos `SURVEY_CES_INTERVAL_DAYS` días. Siempre viene.
- Sin sesión, o si falla la lectura del estado, `journeys.tour` es `null`, `surveys.ces.due` es `false` y `revealEmails` es `false`. `/api/me` no falla por eso.
- Los campos nuevos son aditivos: un cliente que no los conoce sigue funcionando.

### `GET /api/users`

`limit`, `offset` y `q` (hasta 100 caracteres, sin distinguir mayúsculas). Orden `created_at, email`, total en `X-Total-Count`.

```json
[ { "id": "0b8f2c1e-...", "email": "an•••@ej•••.test", "role": "migrador", "displayName": "Ana",
    "createdAt": "...", "lastSeenAt": "...", "pinned": false, "self": false,
    "activity": { "migrations": 14, "projects": 2, "failed": 1, "lastActivityAt": "..." },
    "tour": { "status": "completed", "step": 4, "version": 1 } } ]
```

- `id` es el `public_id` de `app_user`, un UUID. Es el que usan `PUT /api/users/{id}/role` y `POST /api/users/{id}/reveal`; el correo ya no viaja en la URL.
- `email` sale siempre ofuscado. La parte local y el dominio sin el TLD (lo anterior al último punto) muestran `min(2, largo - 1)` caracteres seguidos de `•••`; con largo 1 queda solo `•••`. El TLD se conserva. El correo completo solo sale por [`reveal`](#post-apiusersidreveal).

    | Correo | Ofuscado |
    | --- | --- |
    | `ana@example.com` | `an•••@ex•••.com` |
    | `jo@gmail.com` | `j•••@gm•••.com` |
    | `a@x.io` | `•••@•••.io` |
    | `rosa@mail.example.co` | `ro•••@ma•••.co` |

- `pinned` indica que el correo está en `ADMIN_EMAILS`. `self` es `true` en la fila de quien llama.
- `activity` cuenta las migraciones y proyectos del usuario (`owner` = correo), los `failed` de ambos y la fecha del último. Sale de una sola consulta agregada por página.
- `tour` es el estado del recorrido `principal`, `null` si nunca lo empezó. `activity.lastActivityAt` es `null` si no tiene jobs.
- `q`: un admin con `revealEmails` busca en correo o nombre; uno sin `revealEmails`, solo en el nombre, para que la búsqueda no sirva para adivinar correos letra por letra.

### `PUT /api/users/{id}/role`

`{id}` es el `id` de la lista. Hasta la 1.2.x la ruta llevaba el correo; durante esta versión se sigue aceptando si el parámetro contiene `@`, para pestañas abiertas con el front anterior, con los mismos permisos. Sin `@` se lee como UUID. Cuerpo `{"role":"admin"|"migrador"|"auditor"}`. Responde 200 con el usuario en la forma de la lista; el mismo rol que ya tiene también es 200. Deja el log `audit role_changed actor=... user=... from=... to=...`.

| Caso | Respuesta |
| --- | --- |
| El usuario nunca entró, o el `id` es inválido o no existe | 404 `not_found` |
| `role` ausente, desconocido o campos extra | 400 `validation_error` / `invalid_json` |
| Quitar `admin` al último admin | 409 `last_admin` (se decide con `SELECT ... FOR UPDATE` sobre los admins) |
| Bajar a un correo de `ADMIN_EMAILS` | 409 `admin_pinned` |

### `POST /api/users/{id}/reveal`

Sin cuerpo. Responde 200 `{"id":"0b8f2c1e-...","email":"ana@ejemplo.test"}` con `Cache-Control: private, no-store`.

| Caso | Respuesta |
| --- | --- |
| Admin en `ADMIN_EMAILS` | 200 |
| Admin fuera de `ADMIN_EMAILS` | 403 `reveal_forbidden` |
| Otro rol | 403 `forbidden` |
| `id` inexistente | 404 `not_found` |
| Más de 20 revelados en una hora por el mismo admin | 429 `rate_limited` con `Retry-After` |

Cada revelado inserta una fila en `email_reveal` (quién, a quién y cuándo), deja el log `audit email_revealed actor=email:<hash> user=email:<hash>` y suma a `migrador_users_revealed_total`. El front muestra el correo en esa fila hasta salir de la página y nunca lo guarda en storage. Riesgo y mitigaciones en [Seguridad](seguridad.md#r15-correos-a-la-vista-de-los-administradores).

## Recorrido guiado

Rutas del [recorrido guiado](recorrido.md). Por ahora solo existe la llave `principal`; otra da 404 `not_found`.

| Ruta | Quién | Respuesta |
| --- | --- | --- |
| `POST /api/journeys/tour/{key}/events` | Cualquier usuario con sesión | 204 |
| `GET /api/journeys/tour/{key}/summary` | `admin` | 200 con cifras agregadas |

### `POST /api/journeys/tour/{key}/events`

```json
{ "version": 1, "events": [ { "step": 0, "action": "started" }, { "step": 1, "action": "step" }, { "step": 4, "action": "completed" } ] }
```

- `version` de 1 a 999, `step` de 0 a 50, de 1 a 20 eventos. `action`: `started` \| `step` \| `completed` \| `skipped` \| `replayed`. Fuera de eso, 400 `validation_error` con el campo en `details` (por ejemplo `events[0].step: debe ser menor que o igual a 50`); un campo desconocido, 400 `invalid_json`; sin sesión, 401.
- `measure` es opcional. Con `false` (el usuario activó "No medirme", Do Not Track o Global Privacy Control) se actualiza el estado pero no se guarda ningún evento ni se cuenta en la métrica; el front tampoco manda `step` ni `replayed` en ese caso.
- Cada evento es una fila de `journey_event` con el rol de quien lo manda, sin correo y con `created_at` truncado a la hora, para que no se pueda cruzar por tiempo con `user_journey`.
- Además actualiza el estado del usuario en `user_journey`:

| `action` | Efecto en el estado |
| --- | --- |
| `started` | Crea el estado en `started`. Si había uno de una versión menor, lo reinicia con la nueva |
| `step` | Sube el paso alcanzado mientras siga en `started`. Sin estado previo no crea nada |
| `completed`, `skipped` | Estado final con fecha de cierre. Sin estado previo, o con uno de versión menor, lo crea ya terminado |
| `replayed` | Solo cuenta el evento: el usuario lo repitió desde el botón de ayuda |

Un estado terminado no cambia en la misma versión, tampoco de `skipped` a `completed`. Un lote con una versión menor que la del estado guardado no lo toca, pero sus eventos sí se guardan.

Cupo de 30 peticiones por minuto por usuario (`JOURNEY_RATE_LIMIT_PER_MINUTE`); al pasarlo, 429 `rate_limited` con `Retry-After`. Cada evento suma a `migrador_journey_events_total{kind,key,action}`.

### `GET /api/journeys/tour/{key}/summary`

```json
{
  "key": "principal", "version": 1, "users": 12, "started": 1, "completed": 6, "skipped": 2,
  "steps": [ { "step": 0, "reached": 9 }, { "step": 1, "reached": 8 } ],
  "activation": [
    { "group": "completed", "users": 6, "withSuccess": 5 },
    { "group": "skipped", "users": 2, "withSuccess": 1 },
    { "group": "started", "users": 1, "withSuccess": 0 },
    { "group": "none", "users": 3, "withSuccess": 0 }
  ]
}
```

- `version` es la más alta con estados guardados; sin ninguno, 1 y todo en 0.
- `started`, `completed` y `skipped` cuentan usuarios por estado actual en esa versión: `started` son los que lo dejaron a medias.
- `steps` va del paso 0 al más alto alcanzado; `reached` es cuántos llegaron al menos hasta ahí. Sin estados, `[]`.
- `activation` trae siempre los cuatro grupos, en este orden y con ceros si hace falta: `completed`, `skipped`, `started` y `none`. `none` son los que nunca lo empezaron y los que solo tienen estado de una versión anterior. `withSuccess` cuenta cuántos tienen al menos una migración o proyecto en `done`.
- `users` es la suma de los cuatro grupos.
- Solo cifras: ni correos ni ids. Un rol distinto de `admin` recibe 403. `Cache-Control: private, no-store`.

## Encuesta CES

Una sola pregunta tras una migración terminada con éxito: «¿Qué tan fácil fue migrar tu código?», de 1 (muy difícil) a 7 (muy fácil), con un comentario opcional. Producto y reglas de cuándo se ofrece en [Encuesta](encuesta.md). Por ahora solo existe la llave `ces`; otra da 404 `not_found`.

| Ruta | Quién | Respuesta |
| --- | --- | --- |
| `POST /api/surveys/{key}/responses` | `migrador` o `admin` | 204 |
| `GET /api/surveys/{key}/summary` | `admin` | 200 con cifras agregadas |

### `POST /api/surveys/{key}/responses`

```json
{ "version": 1, "outcome": "answered", "score": 6, "comment": "opcional", "jobId": "20261208-1a2b3c4d5e6f7a8b" }
```

- `version` debe ser 1. `outcome`: `answered` \| `dismissed` («Ahora no»). `score` de 1 a 7, obligatorio con `answered` y prohibido con `dismissed`. `comment` hasta 500 caracteres; se le quitan los caracteres de control y en blanco queda sin comentario; con `dismissed` se ignora. Exactamente uno de `jobId` o `projectId` (1 a 40 caracteres). Fuera de eso, 400 `validation_error` con cada problema en `details`; un campo desconocido, 400 `invalid_json`.
- Sin sesión, 401; un `auditor`, 403.
- El trabajo tiene que ser de quien llama: si no existe o es de otro, 404 `survey_target_not_found`; si no está `done`, 409 `survey_target_not_done`.
- Fatiga: una oferta por usuario cada `SURVEY_CES_INTERVAL_DAYS` días (30). Responder y «Ahora no» cuentan igual. Si no toca, 409 `survey_not_due`, sin guardar nada; el front lo trata como hecho. La comprobación y la escritura van en la misma transacción, así que dos envíos a la vez no cuentan doble.
- La oferta queda en `user_journey` con `kind = 'survey'`, `journey_key = 'ces'`, `status` `answered` \| `dismissed` y `updated_at` en el momento de la oferta.
- Con `answered` se inserta además una fila en `survey_response` con el puntaje, el comentario y un contexto que el API saca del trabajo, no del cliente: lenguajes de origen y destino, `kind` (`file` \| `project`), si vino de caché, la duración en cuatro tramos (`<5s`, `5-30s`, `30s-2m`, `>2m`; de `createdAt` a `finishedAt`, o `metrics.totalMs` si falta la fecha de fin), la versión del motor de `result.engineVersion` y solo el día (`created_on`). Sin correo, sin `public_id` y sin id del trabajo.

Cupo de 10 peticiones por hora por usuario (`SURVEY_RATE_LIMIT_PER_HOUR`); al pasarlo, 429 `rate_limited` con `Retry-After`. Cada oferta registrada suma a `migrador_survey_responses_total{survey,outcome}`.

### `GET /api/surveys/{key}/summary`

```json
{
  "version": 1, "responses": 12, "dismissed": 4, "score": 5.6, "easy": 0.75,
  "distribution": [0, 1, 0, 2, 1, 4, 4],
  "pairs": [ { "source": "cobol", "target": "java", "responses": 7, "score": 5.9 } ],
  "comments": [ { "on": "2026-12-08", "score": 3, "text": "Me costó encontrar el reporte" } ]
}
```

- `responses` cuenta las respuestas de la versión; `dismissed`, los usuarios cuya última oferta fue «Ahora no».
- Con menos de 5 respuestas solo vienen los contadores: `score`, `easy` y `distribution` en `null`, `pairs` y `comments` vacíos.
- `score` es el promedio con un decimal; `easy`, la proporción de 5 a 7 con dos decimales; `distribution`, cuántas respuestas hubo de cada puntaje, del 1 al 7.
- `pairs` trae solo los pares de lenguajes con al menos 5 respuestas propias, de más a menos respuestas.
- `comments` son los últimos 20 con texto, solo con el día y el puntaje.
- Un rol distinto de `admin` recibe 403. `Cache-Control: private, no-store`.

## Telemetría

`POST /api/telemetry` recibe `{ events: [...] }` con hasta 100 eventos y responde 204. Cada evento es `{ type, name?, page?, route?, value? }`:

- `type`: `event` | `api` | `vital`.
- `name` y `page` solo se aceptan si están en la lista blanca de `TelemetryService` (eventos de uso, `idempotency_retry`, `idempotency_replay`, `js_error_*`; vitals web más `page_ready`, `migrate_duration_{done,failed}` y `project_duration_{done,failed}`).
- `route` es una plantilla con método, como `GET /api/migrations` o `PUT /api/users/:id/role`; los ids se reemplazan y nunca viaja un correo.

Termina en `migrador_front_events_total{event,page}`, `migrador_front_api_latency_seconds{route}` y `migrador_front_web_vital{metric,page}` (histograma de 0,001 a 600 000, tope de 512 series).

## Salud

`GET /health` responde `{ status: "ok" | "degraded", db, cache, workers }`. `workers` sale del ZSET `migrador:workers:index`, sin recorrer el keyspace.

## Cola y worker

[![Ciclo de vida de un job: queued, running, done y failed con sus transiciones](diagramas/ciclo-job.svg)](diagramas/ciclo-job.svg)

Fuente editable: [`ciclo-job.drawio`](diagramas/ciclo-job.drawio).

| Etiqueta | Cuándo |
| --- | --- |
| POST | `POST`: `job` y `job_outbox` en una transacción |
| caché | Acierto de caché en el API |
| lease | `UPDATE` condicional con lease |
| retoma | Lease vencido: otro worker lo retoma |
| guarda | Resultado guardado con lease propio |
| error o DLQ | Error de sintaxis, límite o timeout, o 3 entregas sin lease vigente (DLQ) |

- Outbox: el POST no habla con Valkey. El hilo `migrador-outbox` lee `job_outbox` con `FOR UPDATE SKIP LOCKED` en lotes de 100, hace `XADD migrador:jobs * id <id> [kind project] traceparent <w3c>` y marca la fila. Con Valkey caído reintenta con backoff de 200 ms a 30 s. Un reconciliador vuelve a publicar cada 5 s los jobs cuyo mensaje lleva más de 2 min (`OUTBOX_REDRIVE_AFTER_MS`) y ya no está en el stream. Las filas enviadas se borran a las 24 h.
- Consumo: grupo `workers`, `XREADGROUP`. El worker toma el job con `UPDATE ... SET status='running', lease_owner=?, lease_until=ahora+LEASE_MS, runs=runs+1 WHERE id=? AND (status='queued' OR (status='running' AND lease_until < ahora))`. Si no cambia ninguna fila, o el job ya terminó, hace `XACK` sin trabajar.
- Fencing: el resultado solo se guarda `WHERE status='running' AND lease_owner=?`. Un worker que perdió el lease descarta su trabajo.
- Reclamo: `XAUTOCLAIM` de mensajes inactivos más de 60 s (`CLAIM_IDLE_MS`). `LEASE_MS` vale 45 s y siempre es menor que 3/4 de ese tiempo. Tras 3 entregas el job pasa a `failed` y se copia a `migrador:jobs:dlq`, solo si nadie tiene un lease vigente.
- Tiempo máximo: 5 s por archivo (`error: "timeout"`), 30 s por proyecto. Los archivos de un proyecto se traducen en paralelo (`PROJECT_FILE_CONCURRENCY`, 4 por defecto) con salida idéntica a la serie.
- El mensaje solo lleva el id: el worker lee el job completo de MySQL, con su `display_mode`.
- El `traceparent` une el span HTTP del API con `migrador.job` en el worker y sus hijos `migrador.<fase>`.

Por qué cada pieza: [Robustez](robustez.md).

## Caché (Valkey)

| Clave | Escribe | TTL | Contenido |
| --- | --- | --- | --- |
| `migrador:result:<sha256>` | worker | 7 días | `{ result, metrics }`. Clave `sha256(engineVersion\|source\|target\|code)`; con `display: stdout`, `sha256(engineVersion\|source\|target\|code\|stdout)` |
| `migrador:result:project:<sha256>` | worker | 7 días | Igual, `sha256(engineVersion\|source\|target\|projectName\|files_json)`, y `\|stdout` al final con `display: stdout` |
| `migrador:engine:version` | worker al iniciar | sin TTL | Versión vigente, para que el API calcule la clave |
| `migrador:catalog`, `migrador:samples`, `migrador:samples:projects` | worker al iniciar | sin TTL | Catálogo y ejemplos |
| `migrador:workers:<id>` y ZSET `migrador:workers:index` | worker cada 10 s | 30 s | Latido `{ id, version, concurrency, startedAt }` |
| `migrador:api:summary:<tag>` | API | 15 s | Resumen del dueño |
| `migrador:api:job:<id>:<tag>`, `migrador:api:project:<id>:<tag>` | API | 24 h | Detalle terminado con eventos, solo con `scope=mine`. Con `scope=all` no se cachea, porque `ownerSelf` depende de quien mira; sigue con `ETag` y `private, no-cache` |

Con `logger` la clave es la de antes del campo `display`, así que la caché que ya existía sigue valiendo; `stdout` agrega el sufijo y nunca comparte resultado con `logger`. El API y el worker calculan la misma clave byte a byte.

`<tag>` son los primeros 16 hex de `sha256(owner)`. La caché de resultados se comparte entre dueños: el mismo código da el mismo resultado. Si hay acierto al recibir el POST, el API crea el job en `done` sin encolar; si no, el worker vuelve a mirar antes de traducir.

## Correos

- Usuario nuevo: se encola en la misma transacción que el `INSERT` en `app_user`, una fila por cada correo de `ADMIN_EMAILS` salvo el propio. El botón lleva a `https://<DOMAIN>/admin/usuarios`.
- Proyecto terminado: va al `owner` si es un correo, con origen, destino y, si terminó bien, archivos, sentencias traducidas y warnings. El botón lleva a `https://<DOMAIN>/historial/proyectos/<id>`. El front debe mantener estas dos rutas.
- Las migraciones de un archivo no mandan correo. El worker no participa: el API detecta los proyectos terminados leyendo `project_job`.

Detalle y plantillas en [Correos](correos.md).

## Modelo de datos

[![Modelo de datos en MySQL: tablas de trabajos, outbox, idempotencia, usuarios, correo, recorrido guiado y revelado de correos con sus llaves y relaciones](diagramas/modelo-datos.svg)](diagramas/modelo-datos.svg)

Fuente editable: [`modelo-datos.drawio`](diagramas/modelo-datos.drawio).

| Tabla | Columnas clave |
| --- | --- |
| `migration_job` | `id`, `status`, `source_language`, `target_language`, `file_name`, `code_sha256`, `source_code` MEDIUMTEXT, `metrics_json`, `result_json`, `error`, `trace_id`, `cache_hit`, `owner`, `lease_owner`, `lease_until`, `runs`, `retain`, `display_mode` (`logger` \| `stdout`, V13, `logger` por defecto), fechas. Índices `(created_at)`, `(status, created_at)`, `(status, finished_at)`, `(owner, created_at)`, `(owner, status, created_at)` |
| `project_job` | Igual, con `project_name`, `archive_sha256`, `files_json` y `result_json` LONGTEXT |
| `migration_event` | `job_id`, `ts`, `phase`, `level`, `message` (2000), `duration_ms`. Índice `(job_id, id)` |
| `job_outbox` | `job_id` único, `kind` (`file` \| `project`), `traceparent`, `available_at`, `attempts`, `publications`, `sent_at`, `stream_id`, `last_error` |
| `idempotency_key` | PK `(owner, idem_key)`, `request_sha256`, `job_id`, `kind`, `expires_at`. Índice `(job_id)` |
| `app_user` | PK `email` (minúsculas, collation binaria), `public_id` UUID único (V11; NULL en filas que escribió la 1.2.x hasta que el API lo rellena), `display_name`, `role`, `last_seen_at`, `updated_by` (`registro`, `ADMIN_EMAILS` o el admin) |
| `user_journey` | PK `(email, kind, journey_key)`, `version`, `status` (`started`, `completed`, `skipped`; en encuestas `answered`, `dismissed`), `step_reached`, `started_at`, `updated_at`, `finished_at`. `kind`: `tour` \| `survey`. En una encuesta, `updated_at` es la última oferta |
| `survey_response` | `survey_key`, `version`, `score` (1 a 7), `comment` (500, NULL), `source_language`, `target_language`, `kind`, `cached`, `duration_bucket`, `engine_version` (NULL), `created_on` (solo el día). Sin correo ni id del trabajo. Índice `(survey_key, version, created_on)` (V12) |
| `journey_event` | `kind`, `journey_key`, `version`, `step`, `action`, `role`, `created_at`. Sin correo. Índices `(kind, journey_key, version, action, step)` y `(created_at)` |
| `email_reveal` | `actor` (correo del admin), `target_public_id`, `revealed_at`. Índices `(target_public_id, revealed_at)` y `(revealed_at)` |
| `mail_outbox` | `event_key` único, `kind` (`user_registered` \| `project_result`), `ref_id`, `recipient`, `status` (`pending`, `sent`, `skipped`, `dropped`, `failed`), `attempts`, `message_id`, `last_error` |
| `mail_state` | `projects_since`: desde cuándo se notifican proyectos |

`owner`, `lease_*`, `runs` y `retain` no salen en el JSON, salvo `owner` ofuscado con `scope=all`. `result_json` se guarda entero porque siempre se lee y escribe entero.

## Métricas Prometheus

Prefijo `migrador_`.

| Origen | Métricas |
| --- | --- |
| API (`/q/metrics`) | `jobs_submitted_total{source,target}`, `cache_requests_total{cache,result}`, `request_rejected_total{reason}`, `outbox_pending`, `outbox_oldest_seconds`, `outbox_published_total`, `outbox_errors_total{cause}`, `outbox_cleaned_total`, `outbox_redriven_total`, `idempotency_expired_total`, `role_changes_total{from,to}`, `users_registered_total{role}`, `users_revealed_total`, `journey_events_total{kind,key,action}`, `survey_responses_total{survey,outcome}`, `mail_sent_total{kind}`, `mail_failed_total{kind,outcome}`, `mail_dropped_total{reason}`, `mail_enqueued_total{kind}`, `mail_pending`, `retention_purged_total{kind}`, `retention_errors_total`, las de telemetría del front y las HTTP de Quarkus |
| Worker (`:9091/metrics`) | `jobs_total{status,source,target}`, `jobs_in_flight`, `queue_depth`, `dlq_depth`, `job_duration_seconds{status}`, `phase_duration_seconds{phase}`, `rules_applied_total{rule}`, `warnings_total{code}`, `lines_processed_total{direction}`, `coverage_ratio`, `cache_requests_total{cache="result",result}`, `db_operation_duration_seconds{operation}`, `jobs_skipped_total{reason}` |

## Variables del API

| Variable | Defecto | Uso |
| --- | --- | --- |
| `MIGRADOR_AUTH_REQUIRED` | `false` (`true` en `deploy/vm`) | 401 sin identidad |
| `MIGRADOR_DEFAULT_ROLE` | `migrador` | Rol de un usuario nuevo |
| `MIGRADOR_ANONYMOUS_ROLE` | `migrador` | Rol de `anonymous` sin login obligatorio |
| `ADMIN_EMAILS` | vacío | Correos que siempre son `admin` |
| `MIGRADOR_ROLE_CACHE_TTL` | `15` | Segundos de caché de roles |
| `MIGRADOR_TOUCH_INTERVAL` | `300` | Segundos entre escrituras de `last_seen_at` |
| `AUDIT_HASH_KEY` | aleatoria en `prod`, fija en `dev` y `test` | Clave del HMAC de correos en la auditoría, mínimo 32 caracteres. Ver [Seguridad](seguridad.md#r13-telemetría-hacia-grafana-cloud) |
| `HTTP_TRUSTED_PROXIES` | | Origen aceptado para `Remote-User` |
| `RATE_LIMIT_PER_MINUTE`, `TELEMETRY_RATE_LIMIT_PER_MINUTE` | `30`, `120` | Cupos |
| `JOURNEY_RATE_LIMIT_PER_MINUTE`, `REVEAL_RATE_LIMIT_PER_HOUR` | `30`, `20` | Eventos del recorrido por usuario y revelados de correo por admin |
| `SURVEY_RATE_LIMIT_PER_HOUR`, `SURVEY_CES_INTERVAL_DAYS` | `10`, `30` | Respuestas de encuesta por usuario y días entre dos ofertas de la encuesta CES |
| `PROJECT_UPLOAD_CONCURRENCY`, `PROJECT_UPLOAD_RETRY_AFTER` | `4`, `5` | Subidas simultáneas |
| `OUTBOX_REDRIVE_AFTER_MS`, `OUTBOX_RETENTION_HOURS` | `120000`, `24` | Reconciliador y limpieza |
| `MIGRADOR_RETENCION_ACTIVA`, `MIGRADOR_RETENCION_DIAS` | `true`, `30` | Purga de jobs terminados; `false` o `0` la apagan. Ver [retención](seguridad.md#retención-de-jobs) |
| `MIGRADOR_RETENCION_EFIMERA_HORAS` | `24` | Vida de un job terminado con `retain: false` |
| `MIGRADOR_RETENCION_LOTE`, `MIGRADOR_RETENCION_MAX_LOTES`, `MIGRADOR_RETENCION_INTERVALO_MIN` | `500`, `20`, `60` | Tamaño de lote, lotes por pasada y minutos entre pasadas |
| `MAILTRAP_API_TOKEN`, `MAIL_ENABLED`, `MAIL_FROM`, `MAIL_DAILY_CAP`, `MAIL_MAX_ATTEMPTS`, `MAIL_PROJECT_LOOKBACK_HOURS`, `MAIL_RETENTION_DAYS`, `MAIL_PREVIEW_DIR`, `DOMAIN` | ver [Correos](correos.md) | Sin token o con `MAIL_ENABLED=false` no se envía nada |

Riesgos y mitigaciones: [Seguridad](seguridad.md).
