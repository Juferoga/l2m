# Pruebas de carga (k6)

Scripts en `tools/load/`. Los resultados crudos quedan en `tools/load/out/` (ignorado por git) y el resumen en la clave `carga` de `docs/contenido/progreso/progreso.json`, que escribe `consolidar.py`.

## Montaje

k6 corre en una máquina aparte para no robarle CPU al sistema medido.

| | Servidor de pruebas (sistema medido) | Generador de carga |
| --- | --- | --- |
| CPU | 8 núcleos | i3-3217U, 2 núcleos / 4 hilos |
| RAM | 30 GB | 3,7 GB |
| Software | Docker Compose | Docker, `grafana/k6` (k6 v2.4.0) |

El API solo escucha en `127.0.0.1`, así que el generador llega por un túnel SSH de dos saltos a través de un portátil (`make tunel`). No se abrió ningún puerto a la red.

[![Túnel SSH de dos saltos: k6 en el generador, ssh -R al portátil y ssh -L al API del servidor de pruebas](diagramas/carga-tunel.svg)](diagramas/carga-tunel.svg)

Fuente editable: [`carga-tunel.drawio`](diagramas/carga-tunel.drawio).

El túnel fija dos límites que hay que tener presentes al leer las cifras:

- Latencia base: `GET /health` tarda p50 99 ms y p95 138 ms de punta a punta, contra 1,4 ms en el servidor. Unos 100 ms de cada petición son red.
- Ancho de banda: el generador está en Wi-Fi de 2,4 GHz. Las lecturas se estancan en 3,0 a 3,3 MB/s, sea cual sea el stack.

El ahorro de energía del Wi-Fi subía el p50 de `/health` a 1,07 s con tráfico escaso. `monitor_host.sh` lanza un `ping -i 0.2` al router durante cada corrida para mantener la radio despierta.

Para separar red de sistema, cada corrida registra lo que ve k6 y lo que ve el servidor: la media por ruta de `http_server_requests_seconds` (diferencia de `/q/metrics` antes y después) y `created_at` a `finished_at` de cada trabajo en MySQL. En las corridas de caché fría, el throughput de cliente y servidor coincide con menos del 1 % de diferencia.

### Dos stacks

- `l2m`, el desplegado, sin cambios y con el rate limit por defecto (30 por minuto). Solo se usa para lecturas y la prueba de rate limit.
- `l2mload`, desechable (`tools/load/desechable.sh up`). Mismo `docker-compose.yml` con un override: otros puertos y subred, `RATE_LIMIT_PER_MINUTE=10000000`, OpenTelemetry apagado, `WORKER_CONCURRENCY` como variable del experimento y solo `mysql`, `valkey`, `api` y `worker`. Todo lo que escribe se midió aquí. Sin trazas, sus cifras son algo optimistas; la diferencia no se midió.

Todos los escenarios usan un modelo cerrado: cada usuario virtual (VU) espera su respuesta antes de repetir, así que `throughput = VUs / latencia`. Por eso la caché fría se midió con 4, 24 y 96 VUs: con pocos se ve la latencia sin cola y con muchos el techo.

## Escenarios

`lib.js` tiene lo común. El programa de prueba es `fixtures/programa.cbl`: 40 líneas, 25 sentencias, cobertura 1,0, con un literal que cambia por iteración cuando se quiere evitar la caché. Todo `POST` lleva `Idempotency-Key`.

| Script | Qué hace | Carga |
| --- | --- | --- |
| `base.js` | `GET /health` con pausa de 100 ms | 1 VU, 60 s |
| `lectura.js` | `GET /api/rules` y `GET /api/migrations?limit=20` | Rampa de 1 a 50 VUs |
| `cache_caliente.js` | `POST` siempre con el mismo código y `GET` del detalle | 20 VUs, 60 s |
| `cache_fria.js` | `POST` con código único y polling cada 50 ms hasta `done` | VUs y concurrencia variables, 60 s |
| `proyecto.js` | `POST /api/projects` con `sampleId=cooperativa-cobol`, destino rotando entre los cinco | 4 y 12 VUs |
| `rate_limit.js` | Ráfaga de 45 `POST`, espera `Retry-After`, luego 20 s a 1 por segundo; con `BASES` alterna entre varias réplicas | 1 VU |

### Umbrales

Los de exactitud no tienen margen: cero 5xx, cero trabajos fallidos o vencidos. Los de latencia y throughput están en 2 a 3 veces lo medido, porque entre corridas iguales se vio hasta 15 % de variación en RPS y 30 % en p95; atrapan una regresión de 5 a 10 veces.

| Escenario | Umbral | Medido |
| --- | --- | --- |
| `base` | p95 < 500 ms | 138 ms |
| `lectura` | p95 < 2500 ms; > 30 req/s | 1506 ms; 44 req/s |
| `cache_caliente` | POST p95 < 400 ms; > 150 req/s | 97 ms; 389 req/s |
| `cache_fria` (24 VUs, concurrencia 2) | p99 < 1500 ms; > 40 trabajos/s | 552 ms; 74/s |
| `proyecto` (4 VUs) | p99 < 1000 ms; > 10 proyectos/s | 342 ms; 21/s |
| `rate_limit` | Algún 429, cero 5xx, de 5 a 14 aceptadas en 20 s | 15 rechazadas en la ráfaga; 11 |

En las corridas saturadas (96 VUs) el umbral de p99 se relaja con `UMBRAL_E2E_P99`.

## Resultados

### Lectura

| Stack | RPS | p50 | p95 | Bajada | Media en el servidor |
| --- | --- | --- | --- | --- | --- |
| Desplegado | 43,7 | 914 ms | 1506 ms | 2,94 MB/s | rules 3,1 ms; lista 3,4 ms |
| Desechable | 39,5 | 1052 ms | 1465 ms | 3,33 MB/s | rules 1,6 ms; lista 20,0 ms |

El techo es el ancho de banda. `GET /api/rules` pesa 76 KB y la lista entre 9 y 90 KB, así que los req/s dependen del tamaño de la respuesta. El API usó de 6 a 10 % de un núcleo. La lista subió de 2 a 20 ms con unos 95 mil trabajos en la tabla, por el `COUNT(*)` de `X-Total-Count`.

### Caché caliente

| RPS (POST + GET) | POST p50 / p95 / p99 | Hasta `done` p95 | 5xx |
| --- | --- | --- | --- |
| 389 | 48 / 97 / 142 ms | 98 ms | 0 % |

Con acierto de caché el API crea el trabajo ya en `done`, sin pasar por el worker. El POST tarda 8 ms en el servidor. CPU: API 41 % y MySQL 33 % de un núcleo. Ese es el costo mínimo de aceptar un trabajo: una transacción con job, evento, outbox y llave de idempotencia.

### Caché fría: escalado por concurrencia del worker

Techo con 96 VUs. Trabajos por segundo medidos en MySQL; "servidor" es `created_at` a `finished_at`.

| `WORKER_CONCURRENCY` | Trabajos/s | Escala | p50 | p99 | Servidor p50 / p99 |
| --- | --- | --- | --- | --- | --- |
| 1 | 46,6 | 1,0x | 1933 ms | 4190 ms | 1800 / 4074 ms |
| 2 | 71,1 | 1,5x | 1277 ms | 2166 ms | 1156 / 2042 ms |
| 4 | 116,3 | 2,5x | 784 ms | 1378 ms | 629 / 1233 ms |
| 8 | 195,5 | 4,2x | 465 ms | 1055 ms | 284 / 924 ms |
| 16 | 278,3 | 6,0x | 328 ms | 613 ms | 59 / 351 ms |

Cero fallidos, cero timeouts, 0 % de 5xx. Con concurrencia 1 el worker usa el 9 % de un núcleo: cada trabajo pasa unos 21 ms esperando a MySQL y Valkey, no calculando. Por eso la concurrencia escala bien al principio y se aplana entre 8 y 16, cuando MySQL llega a 1,2 núcleos.

Con 24 VUs, sin cola profunda:

| `WORKER_CONCURRENCY` | Trabajos/s | p50 | p99 | Servidor p50 |
| --- | --- | --- | --- | --- |
| 1 | 51,8 | 464 ms | 602 ms | 379 ms |
| 2 | 74,1 | 311 ms | 552 ms | 246 ms |
| 4 | 115,0 | 195 ms | 411 ms | 102 ms |
| 8 | 153,3 | 156 ms | 327 ms | 43 ms |

Con concurrencia 8 el throughput lo fija el cliente (24 VUs / 156 ms). Con 4 VUs y concurrencia 2, el costo de un trabajo en el servidor es de 26 ms de POST a `done` (p50); el cliente ve 119 ms.

### Proyectos

| VUs | Proyectos/s | p50 / p99 | Servidor p50 / p99 | 503 `busy` | 5xx |
| --- | --- | --- | --- | --- | --- |
| 4 | 21,3 | 188 / 342 ms | 47 / 98 ms | 0 | 0 % |
| 12 | 25,9 | 291 / 547 ms | 99 / 327 ms | 27 | 0 % |

Con 12 VUs se supera el cupo de 4 subidas simultáneas (`PROJECT_UPLOAD_CONCURRENCY`) y el API responde 503 con `Retry-After`. Es la contrapresión prevista; el script espera y reintenta.

### Rate limit

Contra el stack desplegado. Es un cubo de 30 fichas que se rellena a 0,5 por segundo; todo el tráfico del túnel llega con una sola IP.

| Fase | Peticiones | 202 | 429 |
| --- | --- | --- | --- |
| Ráfaga | 45 | 30 | 15 |
| Tras `Retry-After` | 1 | 1 | 0 |
| 20 s a 1 por segundo | 20 | 11 | 9 |

Cada 429 trae `Retry-After` y `{ "error": "rate_limited" }`. Todas las peticiones usan la misma `Idempotency-Key`, así que la corrida deja un solo trabajo en el historial.

### Rate limit con dos réplicas

El cupo vive en Valkey, así que dos réplicas del API deben repartir 30 por minuto entre las dos, no 30 cada una. `tools/load/replicas.sh` levanta un stack aparte con `docker compose --scale api=2` (override en `tools/load/replicas/`: puertos 38081 y 38082, otra subred, rate limit por defecto y sin OpenTelemetry), y `rate_limit.js` reparte las peticiones por turnos entre las dos con `BASES=http://127.0.0.1:38081,http://127.0.0.1:38082`. El conteo por réplica sale de la diferencia de `http_server_requests_seconds_count` de cada una.

```bash
SERVIDOR=<host> tools/load/replicas.sh up
SERVIDOR=<host> tools/load/replicas.sh correr ratelimit-dos-replicas
SERVIDOR=<host> tools/load/replicas.sh valkey stop
SERVIDOR=<host> PETICIONES=70 SOSTENIDO=0 tools/load/replicas.sh correr control-sin-valkey
SERVIDOR=<host> tools/load/replicas.sh down
```

Con Valkey, la misma corrida que contra una réplica, dos veces seguidas con resultado idéntico:

| Fase | 202 | 429 |
| --- | --- | --- |
| Ráfaga de 45 | 30 | 15 |
| Tras `Retry-After` | 1 | 0 |
| 20 s a 1 por segundo | 10 | 10 |

| Réplica | 202 | 429 |
| --- | --- | --- |
| :38081 | 15 | 18 |
| :38082 | 26 | 7 |

En la ráfaga cada réplica aceptó 15: entre las dos agotaron un único cubo de 30. En la fase sostenida el cubo gana una ficha cada 2 s y las peticiones alternan cada segundo, así que todas las fichas caen en la misma réplica y la otra recibe 429 aunque ella sola no gastó nada: la prueba directa de que el cubo es uno. Todos los 429 traen `Retry-After` y cero 5xx. En Valkey queda una sola clave, `migrador:ratelimit:upload:<ip>`.

Control con Valkey detenido, cuando el limitador cae al cubo local de cada réplica: de 71 peticiones se aceptaron 63, 31 y 32 por réplica. Es el cupo multiplicado por el número de réplicas que el cubo compartido evita.

### Recursos

El generador no pasó del 40 % de CPU ni de 730 MB de RAM en ningún escenario, así que no limitó los resultados; sí lo hicieron la red y, con pocos VUs, el modelo cerrado. El servidor de pruebas llegó al 52 % de CPU y 83 °C (caché fría, concurrencia 16). `run.sh` aborta la corrida si se pasa de `LIMITE_TEMP` (90 °C).

## Cuellos de botella

1. El techo de unos 280 trabajos/s lo marca MySQL, no la CPU del worker. Cada trabajo hace varias transacciones pequeñas con `fsync`. Es una hipótesis: no se perfiló MySQL ni se probó `innodb_flush_log_at_trx_commit`.
2. Cada `POST` es una escritura transaccional, aunque acierte la caché.
3. `GET /api/migrations` contaba todas las filas del dueño en cada página.
4. `/health` hacía `SCAN MATCH migrador:workers:*`, que recorre todo Valkey. Con 114 mil claves de caché pasó de 2,6 a 80 ms.
5. La caché de resultados no tenía tope: 114 mil claves y 733 MB al final, con `maxmemory` en 0.
6. El Wi-Fi, para las lecturas y la latencia de punta a punta. No es una propiedad del sistema.

Ninguno produjo errores.

## Correcciones

Medidas en el stack desplegado con `curl` local (sin túnel), 200 peticiones, tras recrear el volumen de datos: 114 000 claves con TTL en Valkey y 95 000 trabajos de un dueño de prueba, borrados al terminar.

`/health` usa ahora un índice de workers. Cada latido hace `ZADD migrador:workers:index`; el API lee el ZSET y limpia los viejos ([Robustez](robustez.md)).

| `/health` con 114 000 claves | Media | p99 |
| --- | --- | --- |
| Antes (`SCAN`) | 79,4 ms | 107,4 ms |
| Después (ZSET) | 3,6 ms | 5,7 ms |
| Después, sin las claves | 2,7 ms | 4,1 ms |

El `COUNT(*)` ya usaba un índice (`idx_migration_job_owner_created`, solo índice según `EXPLAIN`) y tarda 11 ms con 95 000 filas; ningún índice lo vuelve constante. Lo que cambió es que no se cuenta cuando no hace falta: si la página trae menos filas que `limit`, es la última y el total es `offset + filas` (`Page.of`). El historial normal ya no cuenta. Si un dueño real llegara a ese volumen, el paso siguiente sería un contador por dueño mantenido en la misma transacción.

Valkey arranca con `--maxmemory ${VALKEY_MAXMEMORY:-512mb} --maxmemory-policy volatile-lru`. Toda la caché tiene TTL y se puede expulsar. La cola se recorta con `XADD MAXLEN ~ 100000` y la DLQ con `MAXLEN ~ 10000`. Si no quedara nada expulsable, el `XADD` falla y el outbox reintenta sin perder el trabajo.

## Limitaciones

- El túnel pone un piso de unos 100 ms, un techo de 3 MB/s y jitter de hasta 300 ms. Sirve para tendencias y escalado. Para la capacidad pura de lectura, mira las columnas "servidor".
- Una sola corrida por punto. Diferencias menores al 15 % no son significativas.
- El servidor de pruebas compartía los 8 núcleos con otros contenedores, sin aislar.
- El programa de prueba es pequeño. Con archivos de 5000 líneas, el cuello se mueve hacia el motor.

## Cómo repetirlo

Requisitos: SSH desde el portátil a las dos máquinas, Docker en ambas y la imagen `grafana/k6` en el generador. Los scripts no traen hosts por omisión; hay que definir dos variables con el host o alias SSH de cada máquina, y fallan si falta alguna:

| Variable | Máquina | La usan |
| --- | --- | --- |
| `SERVIDOR` | Servidor de pruebas (sistema medido) | `Makefile`, `run.sh`, `desechable.sh` |
| `GENERADOR` | Generador de carga (k6) | `Makefile`, `run.sh` |

Desde `tools/load/`:

```bash
export SERVIDOR=<host-servidor> GENERADOR=<host-generador>
make tunel
./desechable.sh up
make todo
./desechable.sh down
make tunel-stop
```

`make todo` corre todos los escenarios y `consolidar` en unos 40 minutos. Cada objetivo se puede correr solo, por ejemplo `make fria C=4 VUS_FRIA=48`.

| Archivo | Papel |
| --- | --- |
| `run.sh <script> <etiqueta> <base_url>` | Monitores, vigilante de temperatura, k6 en el generador y `resumir.py` |
| `monitor_host.sh` | CPU, RAM, temperatura y `docker stats` cada 3 s, más el `ping` del Wi-Fi |
| `desechable.sh up\|workers N\|estado\|down` | Ciclo de vida del stack `l2mload` |
| `resumir.py` | Junta k6, CSV, `/q/metrics` y MySQL en `out/<etiqueta>-resumen.json` |
| `consolidar.py` | Escribe la clave `carga` de `progreso.json` |
