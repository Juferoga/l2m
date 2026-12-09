# Arquitectura

Cuatro piezas propias (front, API, worker con el motor y runner de equivalencia), dos de infraestructura (MySQL y Valkey) y, en el despliegue privado, un borde con Caddy y oauth2-proxy. Los formatos exactos están en el [contrato](contrato.md).

[![Arquitectura lógica de Legacy2Modern con flujos animados](diagramas/arquitectura-logica.svg)](diagramas/arquitectura-logica.svg)

Fuente editable: [`diagramas/arquitectura-logica.drawio`](diagramas/arquitectura-logica.drawio).

En local no hay Caddy ni oauth2-proxy: el front queda en `127.0.0.1:8088` y todos los usuarios son `anonymous`. El borde completo vive en `deploy/vm/` ([Autenticación](autenticacion.md), [Oracle](despliegue-oracle.md)).

## Componentes

[![Componentes de Legacy2Modern con su código, responsabilidades y conexiones](diagramas/arquitectura-componentes.svg)](diagramas/arquitectura-componentes.svg)

Fuente editable: [`diagramas/arquitectura-componentes.drawio`](diagramas/arquitectura-componentes.drawio).

| Componente | Código | Hace | No hace |
| --- | --- | --- | --- |
| Front | `front/` (Angular 22) | Editor, subida de zip, resultado, reporte, historial, reglas, métricas y usuarios | No traduce; nunca usa `innerHTML` para el código |
| API | `api/` (Java 21, Quarkus 3) | Valida, limita, resuelve identidad y rol, mira la caché, guarda job y outbox en una transacción, publica, envía correos. Dueño del esquema | No ejecuta el motor |
| Worker | `worker/src/worker.rs`, `valkey.rs`, `store.rs` | Consume la cola, toma el job con lease, aplica plazo, guarda con fencing, llena la caché, publica catálogo y latido | No expone API ni sale a internet |
| Motor | `worker/src/engine/` | `translate(request, options)` puro; modo proyecto en `engine/project/`; CLI en `cli.rs` | Sin red, sin archivos, sin ejecutar |
| Runner | `tools/legacy-runner/`, `tools/equivalence/` | Compila y ejecuta originales y traducciones para compararlos | No se despliega |
| MySQL 8.4 | | Fuente de verdad | |
| Valkey 9 | | Cola, DLQ, cachés e índice de workers | No es fuente de verdad: el outbox republica lo perdido |
| Caddy, oauth2-proxy | `deploy/vm/` | TLS, cabeceras, login con Google, `Remote-User` | No deciden roles |

## Secuencia de una migración

[![Diagrama de secuencia de una migración: front, API, Valkey, MySQL y worker](diagramas/arquitectura-secuencia-migracion.svg)](diagramas/arquitectura-secuencia-migracion.svg)

Fuente editable: [`diagramas/arquitectura-secuencia-migracion.drawio`](diagramas/arquitectura-secuencia-migracion.drawio).

El POST no espera a Valkey. La entrega es al menos una vez; el lease y el fencing hacen que un solo worker guarde resultado. Un error de la entrada (sintaxis, límite, timeout) termina el job en `failed` y confirma el mensaje; solo un worker caído o una base que no responde provoca reintentos, y la DLQ corta los mensajes venenosos. Detalle en [Robustez](robustez.md).

Todo es una traza: el `traceparent` viaja en el mensaje y el worker abre `migrador.job` con un span por fase.

## Motor por dentro

Un traductor con expresiones regulares sirve para el ejemplo del reto y falla con anidamiento, con el punto de COBOL que cierra todos los `IF`, con cadenas que contienen palabras reservadas o con la precedencia de `COMPUTE`. Tampoco sabe qué no entendió. El motor hace la primera mitad de un compilador:

| Fase | Archivos | Produce |
| --- | --- | --- |
| `lex` | `cobol/lexer.rs`, `delphi/lexer.rs` | Tokens con línea y columna; COBOL en formato fijo o libre (lo decide `>>SOURCE FORMAT` si está, si no una heurística); las demás directivas `>>` se ignoran con un warning |
| `parse` | `cobol/parser.rs`, `delphi/parser.rs` | AST de cada lenguaje |
| `transform` | `*/lower.rs`, `ir.rs`, `transform.rs`, `rules.rs` | IR común con tipos (entero, decimal con escala, texto, booleano); cada construcción registra su regla o su warning |
| `generate` | `emit/{java,node,python,go,rust}.rs` | Código del destino con nombres idiomáticos |
| `report` | `report.rs` | Reglas con líneas, warnings y cobertura |

[![Fases del motor: de COBOL y Delphi a una IR común y cinco emisores](diagramas/arquitectura-motor-fases.svg)](diagramas/arquitectura-motor-fases.svg)

Fuente editable: [`diagramas/arquitectura-motor-fases.drawio`](diagramas/arquitectura-motor-fases.drawio).

Dos orígenes y cinco destinos son siete piezas, no diez traductores. Lo propio de cada destino vive en su emisor: los decimales son `BigDecimal` en Java, `Decimal` en Python y enteros escalados en Node (`BigInt`), Go (`int64` con intermedios `math/big`) y Rust (`i64` con intermedios `i128`). Los helpers de formato y redondeo solo se emiten si el programa los usa.

Límites en `engine/mod.rs`: 64 KiB, 5000 líneas, anidamiento 64, 256 términos por expresión y 5 s. `translate_isolated` corre en un hilo con pila de 64 MiB; un pánico se convierte en `failed` y el proceso sigue.

### Modo proyecto

El API extrae el zip en memoria y guarda `files_json`; el worker nunca ve el zip.

[![Modo proyecto: del zip a un archivo por módulo con reporte](diagramas/arquitectura-modo-proyecto.svg)](diagramas/arquitectura-modo-proyecto.svg)

Fuente editable: [`diagramas/arquitectura-modo-proyecto.drawio`](diagramas/arquitectura-modo-proyecto.drawio).

- `COPY X` se expande antes de parsear (recursivo, profundidad 8, con detección de ciclos). Cada grupo `01` de un copybook es un tipo compartido.
- `COPY X REPLACING` aplica el reemplazo al expandir, sobre el texto del copybook: pseudo-texto (`==A B==`), palabras y literales, `LEADING` y `TRAILING` sobre una palabra, y etiquetas `:TAG:` dentro de nombres y de `PIC` (`:P:-ID`, `X(:N:)`). Los pares se prueban en orden y lo reemplazado no se vuelve a reemplazar. Lo expandido cuenta en el mismo presupuesto que un `COPY` sin `REPLACING` (400 000 tokens por programa y 600 000 por proyecto). Si la cláusula no se reconoce, el copybook se incluye tal cual con un warning.
- `CALL "PROG" USING A` llama al módulo `PROG` sobre el mismo objeto (`BY REFERENCE`); `BY CONTENT` y `BY VALUE` pasan una copia. `CALL WS-PROG` despacha según el valor entre los programas posibles ([Motor](motor.md#reglas)). El programa que nadie llama es la entrada; en Java los demás son `@Service` inyectados, sin estado mutable: la WORKING-STORAGE de cada uno vive en una `Execution` por unidad de ejecución, que se conserva entre `CALL` de la misma ejecución ([Motor](motor.md#servicio-java-reentrante)). En Rust, la unidad de ejecución (`RunUnit`) guarda una sola instancia de cada programa llamado, así que los `CALL` anidados ven la misma WORKING-STORAGE ([#287](https://github.com/Juferoga/l2m/pull/287)).
- Cada `unit` de Delphi es un módulo con sus rutinas y constantes públicas. Las units estándar no generan warning.
- Lo que falta en el zip queda como warning y `TODO`. Un archivo con error de sintaxis no detiene al resto; solo el plazo de 30 s hace fallar el proyecto.

Los enlaces entre módulos viven en una tabla aparte (`Program.link`), así que el modo de un archivo genera lo mismo con o sin modo proyecto.

## Modelo de datos

Tablas y columnas en el [contrato](contrato.md#modelo-de-datos).

| Migración | Agrega |
| --- | --- |
| `V1__init.sql` | `migration_job`, `migration_event` |
| `V2__projects.sql` | `project_job` |
| `V3__owner.sql`, `V4__owner_binary.sql` | `owner` con collation binaria e índices por dueño |
| `V5__outbox.sql` | `job_outbox` |
| `V6__lease.sql` | `lease_owner`, `lease_until`, `runs` |
| `V7__idempotency.sql` | `idempotency_key` |
| `V8__app_user.sql` | `app_user` |
| `V9__mail_outbox.sql` | `mail_outbox`, `mail_state` |
| `V10__retention.sql` | `retain` e índices para la purga |
| `V11__journeys.sql` | `app_user.public_id`, `user_journey`, `journey_event`, `email_reveal` ([recorrido guiado](recorrido.md)) |
| `V12__surveys.sql` | `survey_response` ([encuesta CES](encuesta.md)) |
| `V13__display_mode.sql` | `display_mode` (`logger` por defecto o `stdout`) en `migration_job` y `project_job` |

## Escalabilidad

- El API no guarda estado salvo la caché de roles, que es por réplica. El rate limit se comparte en Valkey y solo cae a un cupo local por réplica si Valkey no responde. Varias réplicas publican el outbox a la vez gracias a `SKIP LOCKED`.
- Los workers comparten el grupo `workers` y Valkey reparte cada mensaje a uno. En AWS escalan por mensajes en cola por tarea (`infra/terraform/ecs.tf`).
- La caché de resultados usa `sha256(versión del motor | origen | destino | código)`, con `|stdout` al final si el job pide `display: stdout` (con `logger` la clave no cambia): un acierto es correcto por construcción y no hay que invalidar nada. El API mira antes de encolar y el worker antes de traducir.
- Los jobs terminados son inmutables: 24 h en Valkey y `immutable` con `ETag` hacia el navegador.
- `/health` lee un ZSET de workers en vez de recorrer el keyspace con `SCAN`.
- El motor tarda milisegundos por archivo, así que MySQL (lease, resultado y eventos con `fsync`) se satura antes que los workers. Las mediciones están en [Carga](carga.md).

## Observabilidad

Métricas del API en `/q/metrics` y del worker en `:9091/metrics` (lista en el [contrato](contrato.md#métricas-prometheus)), dashboard de Grafana en `observability/local/grafana/dashboards/migrador.json`, trazas OTLP a Jaeger en local o a X-Ray vía ADOT en AWS. El front manda su salud técnica a `POST /api/telemetry`, que termina en Prometheus, y el uso del producto a GoatCounter, sin cookies y apagado con DNT, GPC u opt-out. Separar los dos canales evita mandar datos técnicos a un tercero.

## Decisiones

| Decisión | Por qué | Costo |
| --- | --- | --- |
| API en Java 21 con Quarkus | Ecosistema habitual de quien mantiene COBOL; arranque rápido, validación, Micrometer, OpenTelemetry, Flyway y cliente Redis integrados | Más memoria que Go o Rust |
| Motor en Rust | `match` exhaustivo sobre tipos algebraicos: una construcción no contemplada es error de compilación. Sin GC, un solo binario para CLI y worker | Dos lenguajes en el backend |
| Valkey Streams en vez de Kafka o RabbitMQ | Valkey ya hacía falta para la caché; Streams dan grupos de consumidores, `XAUTOCLAIM` y DLQ | Sin retención larga; la persistencia depende de AOF |
| MySQL | Pocas tablas, transacciones para outbox y lease, administrado en todas las nubes | PostgreSQL daría JSONB indexable |
| Asíncrono aunque el motor tarde milisegundos | Aísla al API de entradas patológicas, escala workers aparte y deja historial | El front hace polling |
| Outbox transaccional | Escribir en MySQL y en Valkey no es atómico; con el outbox nada se pierde y el POST responde aunque Valkey esté caído | Entrega al menos una vez: el worker debe ser idempotente |
| Lease con fencing | Resuelve duplicados del outbox, reclamos de un worker lento y caídas antes del `XACK` | Un worker lento puede trabajar de más y descartar |
| `Idempotency-Key` opcional | El cliente no distingue "no entró" de "entró y no respondieron" | Sin llave, un reintento puede duplicar |
| oauth2-proxy con Google, Authelia opcional | Nadie tiene que repartir ni guardar contraseñas; el API solo decide roles | Login abierto a cualquier cuenta de Google ([Seguridad](seguridad.md)) |
| Correos por la API HTTPS de Mailtrap con outbox propio | Mismo patrón que la cola, sin tocar el worker ni abrir SMTP | Cupo diario del plan gratis |
| TLS híbrido post-cuántico en el borde | Caddy negocia X25519MLKEM768 sin costo; protege contra grabar hoy y descifrar mañana | Los tramos internos siguen con TLS clásico |
