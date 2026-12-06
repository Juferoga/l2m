# Robustez

Objetivo: ningún job aceptado se pierde y ninguno se guarda dos veces, aunque se caigan el API, un worker o Valkey. MySQL es la fuente de verdad; la cola es un Valkey Stream (`migrador:jobs`, grupo `workers`). Todo corre en `docker compose`, sin servicios pagos.

## Outbox en el API

`POST /api/migrations` escribe en dos sistemas: MySQL (el job) y Valkey (el mensaje). No hay transacción que abarque ambos, así que si el API muere entre uno y otro el job queda `queued` para siempre (*dual write*). La solución es un transactional outbox: el job, su evento y una fila de `job_outbox` se guardan en la misma transacción, y un hilo aparte publica.

[![Secuencia del outbox: el API guarda job, evento y outbox en una transacción, responde 202 y el hilo migrador-outbox publica en Valkey](diagramas/robustez-outbox.svg)](diagramas/robustez-outbox.svg)

Fuente editable: [`robustez-outbox.drawio`](diagramas/robustez-outbox.drawio).

| Archivo | Papel |
| --- | --- |
| `V5__outbox.sql` | Tabla `job_outbox`, `job_id` único, índice `(sent_at, available_at)` |
| `JobRepository.insert`, `ProjectRepository.insert` | Insertan job y outbox con la misma `Connection`; cualquier fallo hace `rollback()` |
| `OutboxRepository` | Bloquear pendientes, marcar enviado, reintento, limpieza, huérfanos |
| `OutboxPublisher` | Hilo, backoff, métricas y mantenimiento |
| `JobQueuePublisher` | `XADD`, y `XRANGE id id` para el reconciliador |

Decisiones:

- `FOR UPDATE SKIP LOCKED` permite varias réplicas del API sin que dos publiquen la misma fila.
- La transacción del publicador usa `READ COMMITTED`. Con `REPEATABLE READ`, el `SELECT ... FOR UPDATE` tomaba gap locks y, con Valkey caído (2 s de timeout), cada `INSERT` nuevo esperaba ese candado. La prueba de caos lo destapó; `OutboxMysqlTest` lo cubre contra MySQL real.
- El POST solo hace `wake()` (un semáforo). Publica casi al instante, pero nunca espera a Valkey.
- Backoff por fila de 200 ms a 30 s (`OUTBOX_MAX_BACKOFF_MS`).
- La consulta de caché del POST tiene timeout de 2 s (`VALKEY_TIMEOUT`) y un interruptor que, tras un fallo, deja de tocar Valkey durante 5 s.
- Entrega al menos una vez: si el API muere tras el `XADD` y antes del `COMMIT`, el mensaje sale dos veces. El worker lo absorbe con el lease.
- Valkey sincroniza el AOF cada segundo, así que un `XADD` aceptado puede perderse. El reconciliador busca jobs sin terminar, enviados hace más de 2 min, cuyo `stream_id` ya no está en el stream, y los reabre.
- Con Valkey caído el POST responde 202 y el job espera en el outbox (ver [contrato](contrato.md)).

Métricas: `migrador_outbox_pending`, `migrador_outbox_oldest_seconds`, `migrador_outbox_published_total`, `migrador_outbox_errors_total{cause}`, `migrador_outbox_cleaned_total`, `migrador_outbox_redriven_total`. Alerta sugerida: `migrador_outbox_oldest_seconds > 60`.

## Worker idempotente con lease

Un mensaje puede llegar dos veces: el outbox lo duplicó, `XAUTOCLAIM` se lo quitó a un worker lento, o un worker murió entre guardar y hacer `XACK`. El worker toma el job con un `UPDATE` condicional:

```sql
UPDATE migration_job
SET status = 'running', lease_owner = ?, lease_until = UTC_TIMESTAMP(3) + INTERVAL ? MICROSECOND,
    runs = runs + 1, started_at = UTC_TIMESTAMP(3), ...
WHERE id = ?
  AND (status = 'queued'
       OR (status = 'running' AND (lease_until IS NULL OR lease_until < UTC_TIMESTAMP(3))))
```

InnoDB bloquea la fila: de dos workers simultáneos, uno cambia 1 fila y el otro 0. El lease evita que un job quede bloqueado si su worker muere. Al terminar, el resultado se guarda solo si el lease sigue siendo propio (fencing):

```sql
UPDATE migration_job SET status = ?, result_json = ?, ..., lease_until = NULL
WHERE id = ? AND status = 'running' AND lease_owner = ?
```

`lease_owner` es `<workerId>:<12 hex al azar>`, distinto en cada toma. En la misma transacción se inserta el evento "Resultado registrado", que es lo que cuenta la prueba de caos.

[![Decisión del worker por cada mensaje: XACK si no existe o ya terminó, DLQ tras más de 3 entregas sin lease vigente, UPDATE condicional, traducción y guardado con fencing](diagramas/robustez-lease.svg)](diagramas/robustez-lease.svg)

Fuente editable: [`robustez-lease.drawio`](diagramas/robustez-lease.drawio).

Tiempos: `CLAIM_IDLE_MS` es 60 s y `LEASE_MS` 45 s, limitado a 3/4 del anterior (`config::lease_ms`). El trabajo más largo es un proyecto (30 s) más las escrituras. Cuando `XAUTOCLAIM` entrega un mensaje ajeno, el lease anterior ya venció; si el dueño seguía vivo, su escritura falla por fencing. No hay heartbeat de lease: con un tope duro de 30 s por trabajo, un lease fijo más largo basta.

`V6__lease.sql` agrega `lease_owner`, `lease_until` y `runs` a `migration_job` y `project_job`. Métrica: `migrador_jobs_skipped_total{reason="finished"|"leased"|"missing"|"lease_lost"}`.

## Idempotency-Key

Si el API confirma la transacción y muere antes de responder, el cliente reintenta y se crea otro job: desde fuera no se distingue "no entró" de "entró sin respuesta". La primera corrida de caos lo mostró con 5 filas de más. El cliente manda `Idempotency-Key`, una por trabajo, igual en cada reintento. La llave se guarda en la misma transacción que el job y el outbox (`V7__idempotency.sql`, clave primaria `(owner, idem_key)`).

[![Flujo de Idempotency-Key: mismo sha256 devuelve el mismo job, otro sha256 da 422 y una carrera relee al ganador o responde 409](diagramas/robustez-idempotencia.svg)](diagramas/robustez-idempotencia.svg)

Fuente editable: [`robustez-idempotencia.drawio`](diagramas/robustez-idempotencia.drawio).

- Por dueño: con llaves globales un usuario podría adivinar la de otro y recibir su job.
- Se compara el sha256 de los campos que definen el trabajo (lenguajes, nombre, código; en proyectos, el zip o el `sampleId`), no el cuerpo crudo: el boundary multipart cambia en cada envío.
- Misma llave con otra solicitud es un error del cliente, por eso 422 y no el job viejo.
- En una carrera, el segundo `INSERT` espera el lock del primero, recibe clave duplicada, relee y devuelve el job ganador. Solo responde 409 si no ve fila (rollback del ganador o deadlock).
- El `INSERT` del job usa `READ COMMITTED`: antes se borra la llave vencida, y en `REPEATABLE READ` ese `DELETE` toma un gap lock que provocaba deadlocks entre pedidos simultáneos.
- Las llaves duran 24 h; el mantenimiento del outbox borra las vencidas en lotes de 1000.

## Qué pasa si se cae cada pieza

| Se cae | Comportamiento |
| --- | --- |
| API durante el POST, antes del `COMMIT` | Rollback, nada guardado; el cliente reintenta |
| API tras el `COMMIT` y antes del 202 | El reintento con la misma llave recibe el mismo job |
| API tras el `XADD` y antes de marcar enviado | Se publica dos veces; el worker descarta el duplicado |
| Valkey al crear | 202 `queued`; se publica con backoff cuando vuelve. El primer POST espera 2 s, los siguientes unos 10 ms |
| Valkey con mensajes publicados | El reconciliador republica los que no están en el stream |
| Worker a mitad de un job | `XAUTOCLAIM` lo reentrega y el lease vencido permite retomarlo una vez |
| Worker lento | Pierde el fencing y descarta su resultado |
| Worker tras guardar y antes del `XACK` | El siguiente ve `done` y confirma sin trabajar |
| MySQL | 503: sin la fuente de verdad no se acepta trabajo |
| Tres entregas fallidas | DLQ solo si nadie tiene lease vigente y el job no terminó |

## Prueba de caos

`tools/chaos/caos.sh` levanta un stack aparte (`tools/chaos/docker-compose.yml`, puertos `38080`, `33306` y `36379`) en el servidor de pruebas:

1. MySQL, Valkey, el API y 2 workers limitados a 0,15 CPU para que los jobs duren lo suficiente como para matarlos a la mitad. `CLAIM_IDLE_MS=10000`, `LEASE_MS=8000`, reconciliador a 20 s.
2. `tools/chaos/carga.py` envía 200 trabajos con 12 clientes: 160 archivos COBOL de unas 1000 líneas y 40 proyectos zip, todos únicos para no acertar en caché. Cada trabajo lleva su `Idempotency-Key` y el cliente reintenta con backoff.
3. Con un tercio aceptado, `docker kill` del API y reinicio a los 4 s.
4. A mitad del procesamiento, `docker kill` de un worker y de Valkey; con Valkey caído se envían 5 POST más, dos veces cada uno con la misma llave.
5. Cuando no queda nada `queued` ni `running`, se cuenta con SQL.

Un job procesado dos veces tendría dos eventos "Resultado registrado":

```sql
SELECT COUNT(*) FROM (
  SELECT job_id FROM migration_event
  WHERE message LIKE 'Resultado registrado%'
  GROUP BY job_id HAVING COUNT(*) > 1) d;
```

Resultado: 205 aceptados, 205 filas, 0 perdidos, 0 procesados dos veces, 0 en la DLQ, 2 jobs retomados por lease vencido y los 5 segundos envíos con Valkey caído respondidos como replay. Las cifras vigentes están en [Pruebas y calidad](pruebas/index.md#cifras). Las corridas con Valkey caído encontraron dos esperas en el POST: la caché bloqueaba hasta 10 s (se resolvió con timeout e interruptor) y los gap locks del publicador sumaban 2 s más (se resolvió con `READ COMMITTED`).

## Pruebas automáticas

| Prueba | Qué cubre |
| --- | --- |
| `OutboxTransactionTest` (H2) | Job, evento y outbox se confirman juntos; un acierto de caché no crea outbox |
| `OutboxPublisherTest` (H2) | Valkey caído, backoff, lotes, limpieza, reconciliador y gauge |
| `OutboxMysqlTest` (MySQL real, con `TEST_MYSQL_URL`) | `SKIP LOCKED` y `READ COMMITTED` en InnoDB; espera del segundo `INSERT` de una llave |
| `IdempotencyTest` (H2) | Replay, 422, otro dueño, vencimiento, carrera de 8 hilos, llaves inválidas |
| `CacheServiceTest` | El interruptor evita esperar timeouts |
| `worker/tests/idempotency.rs` (MySQL y Valkey reales) | Mismo mensaje en paralelo = una ejecución; lease vencido, lease vigente, dueño viejo, DLQ |
| `worker/tests/parallel_project.rs` | Salida idéntica con 1, 2, 4 y 8 hilos |
| `PaginationTest` | Páginas sin repetidos ni saltos con timestamps iguales |

Contra el stack de caos (`KEEP=1`):

```bash
TEST_MYSQL_ADMIN_URL=mysql://root:migrador-root@127.0.0.1:33306 \
TEST_VALKEY_URL=redis://:l2m-caos@127.0.0.1:36379 cargo test --test idempotency
TEST_MYSQL_URL='jdbc:mysql://127.0.0.1:33306/migrador?connectionTimeZone=UTC' ./mvnw test -Dtest=OutboxMysqlTest
```

La del API debe correr con el contenedor del API detenido; si no, su publicador se lleva las filas de prueba.

## Paralelismo dentro de un proyecto

Tres tramos son independientes por archivo: el lexer, la expansión de `COPY` más el parser, y la generación. La resolución de `CALL` y `uses` (orden topológico) y el armado final siguen en serie. `worker/src/engine/project/parallel.rs` reparte índices con un contador atómico entre hasta `PROJECT_FILE_CONCURRENCY` hilos (4 por defecto) y guarda cada resultado en su posición, así la salida no depende de qué hilo termina primero. El presupuesto del proyecto (tokens, bytes, deadline) usa contadores atómicos compartidos.

`worker/tests/parallel_project.rs` compara el JSON completo con 1, 2, 4 y 8 hilos, y `tools/bench/paralelismo.sh` compara el SHA-256 de lo escrito. En el servidor de pruebas (8 núcleos, mediana de 15 corridas), un proyecto sintético de 91 archivos baja de 287 ms a 142 ms con 4 hilos; con 8 casi no mejora porque domina la parte en serie.

## Memoria de Valkey

Valkey guarda caché, que se puede perder, y cola, que no. Con `volatile-lru` solo se expulsan claves con TTL, así que toda la caché lleva TTL y lo que no lo lleva está acotado. Con `allkeys-lru` Valkey podría expulsar el stream o el catálogo.

| Clave | TTL | Nota |
| --- | --- | --- |
| `migrador:result:<sha256>`, `migrador:result:project:<sha256>` | 7 días | La que más crece |
| `migrador:api:job:<id>:<dueño>`, `migrador:api:project:<id>:<dueño>` | 1 día | |
| `migrador:api:summary:<dueño>` | 15 s | |
| `migrador:workers:<id>` | 30 s | Latido cada 10 s |
| `migrador:workers:index` (ZSET) | Sin TTL | Workers de los últimos 2 min |
| `migrador:jobs` | Sin TTL | `MAXLEN ~ 100000`; `XDEL` al terminar |
| `migrador:jobs:dlq` | Sin TTL | `MAXLEN ~ 10000` |
| `migrador:attempts` | Sin TTL | Un campo por mensaje en curso |
| Catálogo, samples, versión del motor | Sin TTL | Unos KB |

La idempotencia (`idempotency_key`), el rate limit (memoria del API, LRU de 10 000 clientes) y el outbox de correos (`mail_outbox`) no viven en Valkey. `maxmemory` es 512 MB en local y 384 MB en Oracle.

Si Valkey se llena, primero expulsa resultados viejos, que se recalculan. Si no queda nada expulsable, `XADD` falla con `OOM`, el job ya está en MySQL y el outbox reintenta. Si `MAXLEN ~` recorta mensajes sin leer, el reconciliador los republica.

`/health` cuenta workers vivos con `ZRANGEBYSCORE` sobre `migrador:workers:index` y `MGET` de sus claves, en vez de `SCAN` sobre todo el keyspace (80 ms con 114 mil claves de caché). Un worker cuenta solo si su clave con TTL existe, así que un desfase de reloj de hasta 90 s no cambia la respuesta.

## Límites

- Un worker lento que perdió el lease puede ejecutar parte de un job, pero no guarda; sus eventos de fase pueden quedar en la bitácora.
- La prueba de caos usa `docker kill`. No simula particiones de red ni discos lentos y no mata MySQL.
- Si alguien sube `JOB_TIMEOUT_MS` por encima de `LEASE_MS`, el fencing evita resultados dobles pero el job podría ejecutarse dos veces.
- `Idempotency-Key` es opcional; un cliente que no la manda puede duplicar un job.
