# Observabilidad con Grafana Cloud

Métricas, trazas y logs salen hacia Grafana Cloud (plan gratuito) por un solo colector, Grafana Alloy. Se ensayó en el servidor de pruebas con `deployment.environment=pruebas`; producción, en la VM de Google Cloud, usa la misma configuración con `gcp`.

[![Telemetría hacia Grafana Cloud: fuentes del host Docker, pipeline de Grafana Alloy por señal y backends Tempo, Mimir y Loki](diagramas/observabilidad-telemetria.svg)](diagramas/observabilidad-telemetria.svg)

Fuente editable: [`observabilidad-telemetria.drawio`](diagramas/observabilidad-telemetria.drawio).

Credenciales: `GRAFANA_OTLP_ENDPOINT` (termina en `/otlp`), `GRAFANA_INSTANCE_ID` (usuario) y `GRAFANA_OTLP_TOKEN` (token `glc_` de una access policy). Viven fuera del repo, en `~/.config/l2m/secrets.env`, y llegan al `.env` del stack con permisos 600.

## Configuración de Alloy

`observability/cloud/alloy/config.alloy`:

| Bloque | Qué hace |
| --- | --- |
| `otelcol.receiver.otlp "apps"` | OTLP en `:4317` (gRPC) y `:4318` (HTTP). El API y el worker apuntan `OTEL_EXPORTER_OTLP_ENDPOINT` a `http://alloy:4318` |
| `otelcol.processor.filter "ruido"` | Descarta spans raíz de JDBC de los planificadores (outbox, correos, limpieza), unos 7,7 por segundo sin tráfico |
| `prometheus.scrape "api"` y `"worker"` | Cada 60 s, `api:8080/q/metrics` y `worker:9091/metrics`, con `job` `l2m-api` y `l2m-worker` |
| `prometheus.relabel "filtro"` | Quita familias ruidosas y recorta cubetas de histogramas |
| `otelcol.receiver.prometheus` | Series a OTLP: `job` pasa a `service.name` e `instance` a `service.instance.id` |
| `local.file_match`, `loki.source.file` | Leen `/var/lib/docker/containers/*/*-json.log` desde el final (`tail_from_end`) |
| `loki.process "contenedores"` | Descarta líneas de otros proyectos, une las trazas de pila del API, pone `service_name`, normaliza `level`, saca `trace_id`, `span_id` y `job_id`, enmascara datos personales y secretos |
| `otelcol.receiver.loki`, `transform "logs_docker"`, `groupbyattrs` | Logs a OTLP, con `service.name` como atributo de recurso, severidad desde `level` y `trace_id`/`span_id` en los campos OTLP del registro |
| `otelcol.processor.transform "privacidad"` | Fija `deployment.environment` y limpia atributos de trazas |
| `otelcol.processor.batch`, `otelcol.exporter.otlphttp` | Lotes de hasta 10 s, envío con `otelcol.auth.basic` |

Alloy cubre las tres señales en un proceso y habla OTLP de forma nativa. En la VM (`deploy/vm`) tiene 256 MB de límite, frente a 1920 MB de Jaeger, Prometheus y Grafana. La imagen va fijada por versión y digest (`grafana/alloy:v1.22.0@sha256:9acc…3189`) y es multiarquitectura.

### Logs desde archivos

| Opción | Ventaja | Problema |
| --- | --- | --- |
| `loki.source.docker` con `/var/run/docker.sock:ro` | Descubre contenedores solo | `:ro` no limita la API de Docker: quien tiene el socket es root en el host |
| Driver `loki` o `fluentd` por contenedor | Nada montado en Alloy | El plugin se instala en el demonio; `fluentd` y `syslog` pueden impedir que arranque un contenedor si Alloy no está |
| OTLP desde el proceso (`quarkus.otel.logs.enabled`, appender de `tracing`) | Sin montajes, correlación por `trace_id` | Hay que cambiar el API y el worker |
| `/var/lib/docker/containers:ro` (la elegida) | Solo lectura; no crea ni para contenedores | Ve los logs y `config.v2.json`, con variables de entorno, de todo el host |

Para saber de qué contenedor viene cada línea sin preguntarle a Docker, los servicios propios usan `labels: com.docker.compose.project,com.docker.compose.service` en el driver `json-file`. Alloy conserva solo las líneas del proyecto `L2M_COMPOSE_PROJECT` (`l2m` en el servidor de pruebas, `migrador` en Oracle y en local) y descarta las que no traen etiqueta; las cuenta en `loki_process_dropped_lines_total{reason="contenedor_ajeno"}`. Riesgo en [seguridad, R13](seguridad.md#r13-telemetría-hacia-grafana-cloud).

### Logs por OTLP desde el API y el worker

Con `L2M_LOGS_OTLP=true` en el `.env`, el API y el worker mandan sus logs por OTLP a Alloy, junto a las trazas. Alloy deja de leer sus archivos, así que cada línea llega una sola vez. Está apagado por defecto.

| Proceso | Cómo |
| --- | --- |
| API | `quarkus.otel.logs.enabled=true` en la compilación; el handler se prende en ejecución con `quarkus.otel.logs.handler.enabled=${L2M_LOGS_OTLP}`. Exporta a `OTEL_EXPORTER_OTLP_ENDPOINT/v1/logs` por `http/protobuf` |
| worker | Una capa de `tracing` (`telemetry::OtlpLogs`) convierte cada evento en un registro OTel: mensaje como cuerpo, campos como atributos, nivel como severidad y `trace_id`/`span_id` del span `otel`. Ignora los eventos de `opentelemetry`, `reqwest`, `hyper` y `h2` para no exportar sus propios errores |
| Alloy | `otelcol.processor.transform "logs_otlp"` pone `level` desde la severidad, copia `job` a `job_id` y aplica el mismo enmascarado que a los archivos. En `loki.process` descarta las líneas de `api` y `worker` cuando `L2M_LOGS_OTLP=true` (`loki_process_dropped_lines_total{reason="enviado_por_otlp"}`) |

Las dos copias del interruptor (procesos y Alloy) salen de la misma variable del Compose, así que no hay forma de quedar con los logs duplicados o sin logs. Las líneas siguen saliendo por stdout; `docker logs` funciona igual.

Para el dashboard no cambia nada: `service_name`, `deployment_environment`, `level`, `trace_id` y `job_id` quedan donde estaban. Cambia el cuerpo: en el worker es el mensaje y no el JSON completo, y en el API es el mensaje sin fecha ni categoría (van como atributos `code.*` y `log.logger.namespace`). Las trazas de pila del API llegan como `exception.stacktrace`, no como líneas sueltas.

Activarlo en la VM:

```bash
L2M_LOGS_OTLP=true
```

Y `docker compose up -d api worker alloy`. Para volver, `L2M_LOGS_OTLP=false` y el mismo comando. En local, con el perfil `cloud`, hay que apuntar los procesos a Alloy con `OTEL_EXPORTER_OTLP_ENDPOINT=http://alloy:4318`; Jaeger no recibe logs.

El montaje de `/var/lib/docker/containers` sigue: lo necesitan Caddy, MySQL, Valkey, oauth2-proxy y el front, que no hablan OTLP. Quitarlo exige mover esos servicios a otro driver de logs (ver la tabla anterior) y queda abierto en [#52](https://github.com/Juferoga/l2m/issues/52).

## Señales

| Señal | Origen | Destino | Etiquetas | Para qué |
| --- | --- | --- | --- | --- |
| Métricas del API | Micrometer en `/q/metrics` | Mimir | `job="l2m-api"`, `deployment_environment` | RPS, latencia por ruta, 5xx, caché, outbox, correos, telemetría del front, JVM |
| Métricas del worker | `prometheus` (Rust) en `:9091/metrics` | Mimir | `job="l2m-worker"`, `deployment_environment` | Trabajos por estado, duración por fase, cola, caché, BD |
| Trazas | SDK OTel de Quarkus y del worker | Tempo | `service.name`, `deployment.environment` | Seguir una migración del `POST` al worker por `traceparent` |
| Logs | stdout de `l2m-api`, `l2m-worker`, `l2m-mysql`, `l2m-valkey`, `l2m-front` | Loki | `service_name`, `deployment_environment`; metadata `level`, `trace_id`, `job_id` | Errores y auditoría sin entrar a la máquina, y salto a la traza |

El front no habla con Grafana Cloud. Manda sus eventos a `POST /api/telemetry` y el API los convierte en métricas de cardinalidad acotada (listas cerradas, máximo 512 combinaciones). El navegador no necesita token y no salen URLs ni IPs. Solo envía con la sesión confirmada por `/api/me`: el endpoint está detrás de `forward_auth`, así que en las páginas públicas (inicio, ingreso y privacidad) el front descarta lo medido en vez de recibir un 401. Mientras la sesión no se conoce guarda hasta 500 eventos. Esas páginas las cuenta GoatCounter.

`migrador_survey_responses_total{survey,outcome}` cuenta las ofertas de la [encuesta CES](contrato.md#encuesta-ces) que el API registra, con `outcome` `answered` o `dismissed`: dos series por encuesta. El puntaje, el contexto y los comentarios se quedan en MySQL y no salen a Grafana Cloud; se leen agregados en `GET /api/surveys/ces/summary`.

`service.name` lo fija `OTEL_SERVICE_NAME` en el Compose y, en métricas, el `job_name` del scrape. `deployment.environment` lo pone Alloy desde `L2M_ENVIRONMENT` (`local`, `pruebas`, `gcp`; `oracle` es el valor por omisión de `deploy/vm`), y en métricas también como etiqueta `deployment_environment` en cada serie, porque Grafana Cloud deja casi todos los atributos de recurso en `target_info`.

Las métricas llegan sin tipo: `prometheus.relabel` de Alloy 1.22 no pasa los `# TYPE` al receptor OTLP, ni con `honor_metadata`. Todas son gauges `unknown` con su nombre de Prometheus (`migrador_jobs_total`, `http_server_requests_seconds_bucket`). `rate()`, `increase()` y `histogram_quantile()` funcionan igual; solo se pierde el tipo en el explorador. Sin `relabel` se conservarían los tipos, pero no se podrían recortar cubetas y los web vitals solos pasarían de 10 000 series.

## Logs: formato, nivel y correlación con trazas

| Servicio | Formato en stdout | Nivel | Correlación |
| --- | --- | --- | --- |
| `l2m-api` (Quarkus) | `2026-12-06 00:40:27,018 INFO  [categoría] (hilo) traceId=<32 hex> spanId=<16 hex> mensaje`, con la traza de pila en líneas siguientes | Palabra tras la fecha (`WARNING` incluido) | `trace_id` y `span_id` desde el MDC de OpenTelemetry; vacíos fuera de una petición |
| `l2m-worker` (Rust, `tracing` JSON) | `{"timestamp":…,"level":"INFO","fields":{"message":…,"job":…},"target":…,"span":{"trace_id":…,"span_id":…}}` | `"level"` | `job_id` desde `fields.job`; `trace_id` y `span_id` desde el span `otel` |
| `l2m-mysql` | `… 0 [Warning] [MY-…] [Server] …` | `[System]`, `[Note]`, `[Warning]`, `[ERROR]` | — |
| `l2m-valkey` | `7:M 06 Dec 2026 00:36:01.018 * …` | `.` y `-` debug, `*` info, `#` warn | — |
| `l2m-alloy`, Authelia, Grafana, Prometheus | logfmt `level=…` | `level=` | — |
| Caddy, Jaeger | JSON `"level":"…"` | `"level"` | — |
| front (nginx) | access log; errores `2026/12/06 00:40:27 [error] …` | `[error]`, si no `info` | — |

El formato del API sale de `quarkus.log.console.format` en `application.properties`. `%notEmpty` no existe en el log manager de Quarkus 3.40, así que `traceId= spanId=` queda vacío en las líneas sin petición.

El worker procesa cada trabajo y proyecto dentro de un span de `tracing` llamado `otel` con el `trace_id` y el `span_id` del span OTel `migrador.job` (`telemetry::log_span`). El JSON de `tracing` lo repite en `span` y `spans`; Alloy toma el primero. Quedan sin ids las líneas fuera del procesamiento (lectura de la cola, lease ajeno, DLQ); para esas, `job_id` lleva a la traza con `{span.migrador.job.id="<job>"}`.

Qué queda en Loki:

| Dato | Tipo en Loki | Valores |
| --- | --- | --- |
| `service_name` | etiqueta (índice) | `l2m-api`, `l2m-worker`, `l2m-mysql`, … |
| `deployment_environment` (`$entorno`) | etiqueta (índice) | `local`, `pruebas`, `gcp`, `oracle` |
| `level` | structured metadata | `debug`, `info`, `warn`, `error`; también `severity_text`, `severity_number` y `detected_level` |
| `trace_id`, `span_id` | structured metadata | Líneas del API dentro de una petición y del worker mientras procesa un trabajo |
| `job_id` | structured metadata | Líneas del worker con `fields.job` |
| `log_iostream` | structured metadata | `stdout`, `stderr` |

Por OTLP, Grafana Cloud solo indexa atributos de recurso conocidos (`service.name`, `deployment.environment`, …); los atributos del registro van a structured metadata. Por eso `level` se filtra con `| level="error"` después del selector, no dentro de `{}`. Con cuatro valores es igual de barato y no crea streams. `trace_id` y `job_id` nunca deben ser etiquetas: un stream por petición.

Las líneas del API que no empiezan con fecha (trazas de pila, el banner) se unen a la anterior con `stage.multiline` (máximo 200 líneas, 3 s de espera), así un error cuenta una vez y conserva su nivel. Prueba con un Alloy y un Loki 3.7 desechables: cada formato dio su nivel, `trace_id` y `job_id` llegaron como metadata, `user=ana@example.com token=abc123` salió `user=[email] token=[secreto]` y el `error` del worker `[redactado]`.

### Ver traza desde un log (derived field)

El enlace del panel *Logs* a Tempo se configura en el datasource; un dashboard no puede crearlo. En Grafana Cloud: Connections, Data sources, `grafanacloud-<stack>-logs`, Derived fields, Add:

| Campo | Valor |
| --- | --- |
| Name | `trace_id` |
| Type | Label (structured metadata) |
| Label | `trace_id` |
| Internal link | activado, datasource `grafanacloud-<stack>-traces` |
| Query | `${__value.raw}` |
| URL label | `Ver traza` |

Save & test. Si el datasource provisionado no deja editarlo, crea uno de tipo Loki con la misma URL y usuario (Details del stack en grafana.com) y un token con `logs:read`. Sin derived field, el dashboard igual enlaza: la tabla *Líneas con traza o trabajo* abre `trace_id` en Tempo y `job_id` con TraceQL.

## Registro de accesos de Caddy

Caddy escribe un registro de accesos por petición en JSON, en stdout, para saber si las visitas raras (otros países, vistas previas de enlaces) son personas, bots o crawlers. Va por el mismo camino que el resto de los logs: `json-file` de Docker (3 archivos de 10 MB, rotados), Alloy y Loki de Grafana Cloud. No hay servicio ni volumen nuevos; los avisos y errores propios de Caddy siguen en stderr y no llevan etiqueta `tipo`.

La directiva `log` está en el snippet `registro_acceso` de `deploy/vm/Caddyfile`, importado en los cuatro sitios, con `format filter` sobre `json`. Los filtros se aplican antes de escribir, así que la IP completa nunca llega al disco:

| Campo | Qué se guarda |
| --- | --- |
| `request>remote_ip`, `request>client_ip` | IP a /24 (IPv4) o /48 (IPv6): `203.0.113.77` queda `203.0.113.0` |
| `request>remote_port` | Se borra |
| `request>uri`, `request>headers>Referer`, `resp_headers>Location` | Solo la ruta: se corta desde el primer `?` (el `code` y el `state` de `/oauth2/callback` no se guardan) |
| `Cookie`, `Authorization`, `Proxy-Authorization`, `Set-Cookie` | Se borran |
| `X-Forwarded-For`, `X-Real-Ip` de la petición | Se borran (los manda el cliente y pueden traer su IP) |
| `resp_headers>Content-Security-Policy` | Se borra, por tamaño |
| `User-Agent`, método, host, ruta, estado, tamaño, duración, TLS | Se conservan: sirven para distinguir bots |

En Alloy, `loki.process "contenedores"` pone `tipo="acceso"` (structured metadata, no etiqueta indexada) a las líneas de `l2m-caddy` cuyo `logger` empieza con `http.log.access`. Además les aplica el enmascarado de siempre, por si una ruta lleva un correo.

Consultas en Explore, sobre el datasource de Loki:

```
{service_name="l2m-caddy"} | tipo="acceso" | json | request_headers_User_Agent=~"(?i).*(bot|crawler|spider|preview).*"
{service_name="l2m-caddy"} | tipo="acceso" | json | status>=400
```

Retención: la del plan gratuito de Grafana Cloud, 14 días; después se borran solas. En el servidor, Docker conserva como máximo 30 MB por contenedor. No hay copia ni exportación aparte. El texto para el público está en `/privacidad`.

Para probarlo sin tocar producción, un Caddy desechable con el snippet y `respond "ok"` en `:8080`, y una petición con `Cookie`, `Authorization`, `X-Forwarded-For` y `?code=ABC&state=DEF`: la línea sale con `remote_ip` en `.0`, `uri` sin query y sin esas cabeceras. Un Alloy desechable con el bloque `loki.process` y `loki.echo` confirmó `tipo="acceso"` solo en la línea de acceso.

## Consumo frente al plan gratuito

Cupo a diciembre de 2026, que conviene confirmar: 10 000 series activas, 50 GB de logs, 50 GB de trazas, 14 días de retención y 3 usuarios.

| Señal | Medido | Proyección | Margen |
| --- | --- | --- | --- |
| Métricas | API: 877 series crudas, 217 tras el filtro (7 rutas). Worker: 177. Unas 10 de scrape. Total, unas 400 | Cada ruta y estado nuevos suman 19 series; cada par vital y página del front, otras 19. Uso realista de 1500 a 2500; peor caso, unas 4000 | Bajo el 40 % en el peor caso |
| Resolución | Scrape cada 60 s | 1 punto por minuto, la referencia de Grafana Cloud | Sin sobrecargo |
| Trazas | Sin tráfico, 0 spans tras el filtro (antes 924 cada 2 min). Unos 10 por migración | 1000 migraciones al día: unos 10 MB diarios, 0,3 GB al mes | Menos del 1 % |
| Logs | Unas 5 líneas por minuto en reposo, más 1 o 2 por trabajo | Unos 2 MB diarios, menos de 0,1 GB al mes | Menos del 1 % |

Recortes:

- Familias sin uso: `netty_*`, `worker_pool_*`, casi todo `redis_*`, `jvm_buffer_*`, `jvm_classes_*`, `http_server_bytes_*`, `process_files_*` y los `*_max` de Micrometer.
- `http_server_requests_seconds_bucket` y `migrador_front_api_latency_seconds_bucket`: de 61 a 16 cubetas (potencias de 2, de 1 ms a 10 s). Alcanza para p50, p95 y p99 con error menor a 2×.
- `migrador_front_web_vital_bucket`: de 84 a 17 cubetas (0,001, potencias de 4 y algunas intermedias hasta 600 000 ms). CLS queda grueso; el dashboard usa su promedio.
- Cubetas de `/health` y `/q/*`: fuera. El conteo se mantiene.

El consumo se ve en Administration, Cost management, Usage, o con la fuente `grafanacloud-usage` (`grafanacloud_instance_active_series`, `grafanacloud_logs_instance_bytes_received_per_second`).

## Privacidad

| Dónde | Qué había | Qué hace Alloy |
| --- | --- | --- |
| Logs del API, `UserDirectory` | `audit user_registered user=email:<hash>`, `role_changed actor=email:<hash> user=email:<hash>` y `email_revealed actor=email:<hash> user=email:<hash>`; el API ya no escribe el correo (ver [Seguridad](seguridad.md#r13-telemetría-hacia-grafana-cloud)) | Cualquier correo que se cuele, también con `%40`, pasa a `[email]` |
| Logs del API, errores de Redis o MySQL | URLs con `://:clave@host` | `://[credenciales]@` |
| Cualquier log | `Bearer …`, `token=`, `password=`, `secret=`, `api_key=`, tokens `glc_` | `[token]` o `[secreto]` |
| Logs del worker, "traducción fallida" y "proyecto fallido" | `error` puede citar identificadores del código migrado | `"error":"[redactado]"` |
| Logs de acceso de Caddy | IP del cliente, query de la URL, cookies y `Authorization` | Caddy los filtra antes de escribir: IP a /24 o /48, ruta sin query, sin cabeceras de sesión ([detalle](#registro-de-accesos-de-caddy)) |
| Trazas del API | `url.path` de `PUT /api/users/{email}/role` con el correo, hasta la 1.2.x (desde V11 la ruta lleva el `public_id`, aunque un front 1.2.x todavía puede mandar el correo durante esta versión); `client.address`, `user_agent.original`, `url.query` | Enmascara correos; borra IP, agente, query, `enduser.id`, `host.name` y `process.command_args` |
| Trazas del worker | `status.message` repite el mensaje del motor | `[redactado]` |
| Métricas | Rutas con plantilla, listas cerradas | Nada que limpiar |

El código fuente no sale: el API no registra cuerpos, el worker registra el id del trabajo y un resumen numérico, y el SQL de las trazas va con `?`. Queda un riesgo: ante un JSON mal formado, la excepción de Jackson puede citar un fragmento del cuerpo en el log de `ExceptionMappers`.

Prueba con un Alloy aislado y un exportador de depuración: `actor=ana.perez@example.com user=b%40x.co url=redis://:pw123@valkey:6379 password=hunter2 Bearer abc.def` salió como `actor=[email] user=[email] url=redis://[credenciales]@valkey:6379 password=[secreto] Bearer [token]`, y las líneas de otro proyecto no salieron.

## Cómo levantarlo

En local, con el perfil `cloud`:

```
cat >> .env <<'ENV'
GRAFANA_OTLP_ENDPOINT=...
GRAFANA_INSTANCE_ID=...
GRAFANA_OTLP_TOKEN=...
OTEL_EXPORTER_OTLP_ENDPOINT=http://alloy:4318
L2M_ENVIRONMENT=local
ENV
chmod 600 .env
docker compose --profile app --profile cloud up -d
```

Sin `cloud`, el API y el worker mandan a Jaeger. Docker Desktop en macOS no expone `/var/lib/docker/containers`, así que el perfil solo sirve en Linux.

En un servidor de pruebas compartido conviene un proyecto Compose propio y un override que publique `alloy` en otro puerto si el 12345 está ocupado. El `.env` (600) lleva las credenciales, `OTEL_EXPORTER_OTLP_ENDPOINT=http://alloy:4318` y `L2M_ENVIRONMENT=pruebas`.

En la VM (`deploy/vm`), en Google Cloud o en Oracle, Alloy reemplaza la pila local: [despliegue en Oracle](despliegue-oracle.md#observabilidad) y [despliegue en Google Cloud](despliegue-gcp.md).

## Verificación

En el host:

```
docker logs l2m-alloy-1 2>&1 | grep -Ei 'level=(error|warn)|401|429'
curl -s 127.0.0.1:22345/metrics | grep -E '^otelcol_exporter_(sent|send_failed)_' | sed 's/{.*}//'
curl -s 127.0.0.1:22345/metrics | grep loki_process_dropped_lines_total
```

Se espera ningún error, `otelcol_exporter_sent_spans_total`, `_log_records_total` y `_metric_points_total` creciendo, y ningún `send_failed`. La UI de Alloy en `http://127.0.0.1:22345` muestra el grafo de componentes.

Tráfico de prueba:

```
for i in 1 2 3 4 5; do
  curl -s -o /dev/null -w '%{http_code} ' -H 'Content-Type: application/json' \
    -d '{"sourceLanguage":"cobol","targetLanguage":"java","code":"       IDENTIFICATION DIVISION.\n       PROGRAM-ID. P'$i'.\n       PROCEDURE DIVISION.\n           DISPLAY \"HOLA\".\n           STOP RUN.\n"}' \
    127.0.0.1:28080/api/migrations
done
```

En el ensayo: 11 migraciones (202), una petición inválida (400) y un 404. Alloy envió 749 puntos de métricas, 61 spans y 21 líneas de log en el último tramo, sin 401 ni 429.

El token de escritura no puede leer (la API de `grafana.com` responde 403), así que la llegada se confirma en Explore.

PromQL (`grafanacloud-<stack>-prom`):

```
up{job=~"l2m-.*", deployment_environment="pruebas"}
sum by (uri) (rate(http_server_requests_seconds_count{job="l2m-api", deployment_environment="pruebas"}[5m]))
sum by (status) (increase(migrador_jobs_total{job="l2m-worker", deployment_environment="pruebas"}[1h]))
count({job=~"l2m-.*"})
```

TraceQL (`grafanacloud-<stack>-traces`). La última encuentra migraciones cuyo trabajo siguió en el worker dentro de la misma traza:

```
{resource.service.name="l2m-api" && resource.deployment.environment="pruebas"}
{resource.service.name="l2m-worker" && status=error}
{resource.service.name="l2m-api" && span.http.route="/api/migrations"} >> {resource.service.name="l2m-worker"}
```

LogQL (`grafanacloud-<stack>-logs`). La última debe volver vacía: no llegan correos:

```
{service_name=~"l2m-.*", deployment_environment="pruebas"}
{service_name="l2m-worker"} |= "traducción terminada"
{service_name="l2m-api", deployment_environment="pruebas"} | level="error" | trace_id!=""
sum by (service_name) (count_over_time({service_name=~"l2m-.*"}[5m]))
{service_name=~"l2m-.*"} |~ "[A-Za-z0-9._%+-]+@[A-Za-z0-9-]+\\.[A-Za-z]{2,}"
```

## Dashboards

En `observability/cloud/`, en JSON importable:

| Archivo | Título | Contenido |
| --- | --- | --- |
| `l2m-expo.json` | L2M · Resumen | Vista de una pantalla para la exposición (ver abajo) |
| `l2m-servicio.json` | L2M · Servicio | RPS, latencia p50, p95 y p99 por ruta, 5xx, rechazos, `up`; trabajos por estado, throughput, duración por fase, cola, latencia de BD; caché; outbox; correos; recorrido guiado y correos revelados; calidad del motor (cobertura, warnings, éxito por par de lenguajes, reglas); JVM; logs con advertencias y errores |
| `l2m-front.json` | L2M · Front | p75 del vital por página, latencia del API vista desde el navegador, funnels de migración y proyectos, visitas, reintentos idempotentes, errores JS |
| `l2m-logs.json` | L2M · Logs | Líneas por servicio y por nivel, errores y warnings por minuto (stat y serie), proporción de errores, top 10 errores con plantilla (números e identificadores como `#`), panel *Logs* y tabla con enlace de `trace_id` y `job_id` a Tempo |
| `l2m-trafico.json` | L2M · Tráfico | Accesos de Caddy: peticiones por sitio y ruta, estados, bots frente a navegadores, User-Agent, duración p95 y redes /24 únicas |

Las expresiones se validaron contra un Prometheus con las métricas reales. Usan las variables de fuente `prom` y `logs` y la variable `entorno` (`deployment_environment`), así que no dependen del nombre del stack.

`l2m-logs.json` usa las variables `logs` (Loki), `traces` (Tempo), `entorno`, `service`, `level` y el texto libre `buscar` (insensible a mayúsculas, escapado como regex). Sus consultas LogQL se validaron contra un Loki 3.7.11 desechable con líneas de muestra pasadas por el mismo Alloy.

### L2M · Tráfico

`l2m-trafico.json` (`/d/l2m-trafico`) lee el [registro de accesos de Caddy](#registro-de-accesos-de-caddy) desde Loki, con `{service_name="l2m-caddy"} | tipo="acceso"` y `| json` sobre cada línea (`tipo` es structured metadata, por eso va como filtro y no dentro de las llaves). Sirve para responder lo que las métricas no ven: quién llega a cada sitio, por qué ruta, si es una persona o un bot y qué falla antes de llegar al API. Últimas 24 h, refresco cada minuto.

Variables: `entorno` (`deployment_environment`), `sitio` (regex sobre el host; por defecto `.*`) y `bots`, una constante oculta con la regex de User-Agent que se tratan como bots o herramientas: `bot`, `crawl`, `spider`, `preview`, `curl`, `wget`, `python`, `go-http`, `headless`, `okhttp`, `monitor`, `uptime`, vistas previas de WhatsApp, Telegram y Facebook, y el User-Agent vacío. Es una heurística: un bot que se disfraza de navegador cuenta como navegador. Para ajustarla se edita la variable, no cada panel.

| Fila | Paneles |
| --- | --- |
| Resumen | Peticiones, redes /24 únicas, proporción de bots, 4xx, 5xx y duración p95 en el rango |
| Peticiones | Por sitio en el tiempo, rutas más pedidas (top 10, sin `/health`), por método, reparto por host |
| Estados | Clases 2xx a 5xx en el tiempo, código exacto en el rango, tabla de rutas con 4xx y 5xx |
| Bots y navegadores | Serie y reparto, User-Agent más frecuentes y los que son bots |
| Rendimiento y redes | Duración p95 por sitio, rutas más lentas, redes /24 únicas por día, redes con más peticiones |
| Líneas | Accesos recientes: método, sitio, ruta, estado, duración y User-Agent |

La IP ya llega enmascarada (/24 en IPv4, /48 en IPv6) y la ruta sin query, así que las redes únicas cuentan redes, no personas. La serie por día usa una ventana móvil de un día evaluada cada hora, y la retención es de 14 días. La duración es la que mide Caddy por petición, con el upstream incluido. Un 401 en `/api/*` sin sesión es esperado; un 404 repetido, casi siempre un escáner.

Las consultas se validaron contra el Loki de Grafana Cloud con los accesos reales de producción desde el 1.3.0. Hosts como una IP pelada en `sitio` son escáneres que piden sin nombre.

**Recorrido guiado y correos revelados.** `l2m-servicio.json` suma una fila con `migrador_journey_events_total{kind="tour"}` (iniciados, completados, saltados, repetidos, finalización y el funnel por acción) y `migrador_users_revealed_total` (stat y serie, con tope de aviso en 20, el límite por hora de un administrador). Los contadores se crean con el primer evento, así que los paneles muestran 0 hasta que alguien haga el recorrido o revele un correo. La fila *Calidad del motor* trae la cobertura p10, p50 y p90 y la media de `migrador_coverage_ratio`, los warnings por código, la tasa de éxito por par origen y destino, y las reglas más aplicadas. El histograma de cobertura no tiene etiquetas de lenguaje, por eso la separación por lenguaje se hace con la tasa de éxito de `migrador_jobs_total`.

### L2M · Resumen

`l2m-expo.json` (`/d/l2m-expo`) es el dashboard para mostrar el sistema en pocos minutos: una pantalla, sin filas plegables, últimas 6 h, refresco cada 30 s y una sola variable, `entorno` (`gcp` por defecto, `pruebas` para el tráfico sintético). Los indicadores usan consultas instantáneas sobre el rango completo, así que cargan rápido. Si un entorno no tiene tráfico, los conteos muestran 0 y los cocientes y percentiles muestran un texto (*Sin trabajos*, *Sin tráfico*) en vez de `NaN`. Para el service account queda marcado como favorito.

Acceso corto: Caddy responde en `GRAFANA_REDIRECT_HOST` con un 302 a `GRAFANA_REDIRECT_URL`. En producción `https://grafana.juferoga.pro` abre `l2m-publico`, una copia de solo lectura compartida sin login: los 10 paneles de métricas fijados en el entorno `gcp`, sin variables ni paneles de logs y trazas, para no exponer identidades ni atributos de las peticiones. `importar.sh` la crea y activa el enlace público. Sin esas variables el bloque queda en `grafana.localhost` y no publica nada.

El video de presentación usa el mismo mecanismo: `VIDEO_REDIRECT_HOST` responde con un 302 (sin caché) a `VIDEO_REDIRECT_URL`. En producción `https://video.juferoga.pro` apunta a la página de videos de estos docs (`/video/`), con la versión corta y la completa; publicar una versión nueva es cambiar esa variable y recrear Caddy, sin tocar los enlaces ya compartidos.

Las diapositivas de la sustentación son un build estático de Vite que vive fuera de este repo. Caddy las sirve en `PRESENTACION_HOST` (en producción `presentacion.juferoga.pro`) desde `~/migrador/presentacion`, montado en solo lectura en `/srv/presentacion`, sin listar directorios (vacío responde 404), con `noindex`, caché larga e inmutable para `/assets/*`, `no-cache` para el resto y 404 en `/guion.html`. Para publicar una versión, desde el proyecto de las diapositivas:

```bash
npm run build
rsync -a --delete --exclude guion.html dist/ l2m-gcp:~/migrador/presentacion/
```

No hace falta reiniciar Caddy para cambiar el contenido. La primera vez hay que crear el directorio como el usuario de la VM (`mkdir -p ~/migrador/presentacion`, `desplegar.sh` ya lo hace) antes de levantar Caddy, porque si falta Docker lo crea como root y `rsync` no puede escribir; luego se agrega `PRESENTACION_HOST=presentacion.juferoga.pro` al `.env` y se recrea Caddy.

| Panel | Tipo | Fuente | Qué muestra |
| --- | --- | --- | --- |
| Migraciones completadas | Stat | `migrador_jobs_total{status="done"}` | Trabajos terminados con éxito en el rango |
| Tasa de éxito | Stat | `migrador_jobs_total` | Completados sobre completados más fallidos |
| Latencia p95 del API | Stat | `http_server_requests_seconds_bucket` | p95 del API sin `/health` ni `/q/*` |
| Errores 5xx | Stat | `http_server_requests_seconds_count` | Proporción de respuestas 5xx; en rojo desde 1 % |
| Workers activos | Stat | `up{job="l2m-worker"}` | Instancias del worker scrapeadas |
| Mensajes en DLQ | Stat | `migrador_dlq_depth` | Mensajes fallidos pendientes; en naranja desde 1 |
| Throughput de trabajos por estado | Serie | `migrador_jobs_total` | Trabajos por minuto, completados y fallidos |
| Latencia p50 / p95 | Serie | `http_server_requests_seconds_bucket`, `migrador_job_duration_seconds_bucket` | API p50 y p95, y p95 del trabajo de extremo a extremo |
| Salud de la cola y el outbox | Serie | `migrador_outbox_oldest_seconds`, `migrador_dlq_depth`, `migrador_queue_depth` | Antigüedad del outbox en segundos y mensajes en DLQ y en cola |
| Migraciones por lenguaje destino | Barras | `migrador_jobs_total` por `target` | Completados por lenguaje generado |
| Logs: errores, advertencias y trazas | Logs | Loki | Errores, advertencias y líneas con `trace_id`; el derived field del datasource abre la traza |
| Últimas trazas de migración | Tabla | Tempo | Las 10 trazas más recientes que llegaron al worker; el Trace ID abre Tempo |

No hay indicador de alertas disparadas: el estado de las reglas de `L2M` no se exporta como serie de Prometheus (`GRAFANA_ALERTS` solo trae las reglas de Asserts), así que no se puede filtrar por `entorno` con una consulta.

### Importar los dashboards

`observability/cloud/importar.sh` importa los cinco JSON de dashboards, empezando por `l2m-expo.json`, por la API HTTP de Grafana, en la carpeta `L2M` (la crea si falta), con `overwrite: true`. Busca en `/api/datasources` los de tipo prometheus, loki y tempo cuyo nombre empieza por `grafanacloud-` (prefiere `-prom`, `-logs` y `-traces`, ignora `usage` y `alert-state-history`) y los deja seleccionados en las variables de cada dashboard.

1. Token: Grafana Cloud, Administration, Users and access, Service accounts, Add service account (`l2m-dashboards`, rol Admin: crear alertas por API lo exige), Add service account token, copiar el `glsa_…`. Se ve una sola vez.
2. Guardarlo fuera del repo, junto a las credenciales OTLP:

   ```
   cat >> ~/.config/l2m/secrets.env <<'ENV'
   GRAFANA_URL=https://<stack>.grafana.net
   GRAFANA_SA_TOKEN=glsa_...
   ENV
   chmod 600 ~/.config/l2m/secrets.env
   ```

3. Correr `observability/cloud/importar.sh`. Necesita `curl` y `jq`. El token no se imprime ni aparece en la línea de comandos de `curl`: va en un archivo temporal 600 que se borra al salir.

Sin `GRAFANA_URL` o `GRAFANA_SA_TOKEN` sale con código 2 y no llama a nada; con 401 o 403 avisa que el token no vale o le falta el rol. A mano sigue sirviendo Dashboards, New, Import, subir cada JSON y elegir las fuentes.
### Copias públicas

Además de `l2m-publico`, `importar.sh` arma una copia de solo lectura de cada uno de los cinco dashboards, en la misma carpeta `L2M`, con el título terminado en « · público», y le activa el enlace público sin login. Como los dashboards públicos de Grafana no admiten variables, cada copia queda sin `templating`: `$entorno` pasa a `gcp`, `${prom}`, `${logs}` y `${traces}` a los datasources concretos, y el resto de variables a su valor por defecto (`vital` a `LCP`, `service` a `l2m-.*`; los filtros de `sitio`, `level` y `buscar` se quitan). También se quitan los enlaces del dashboard y de los paneles. Al quitar paneles, las filas que quedan vacías se borran y la grilla se compacta.

| Copia | Original | Qué se quita | Por qué |
| --- | --- | --- | --- |
| `l2m-publico-expo` | `l2m-expo` | Logs de errores y advertencias, últimas trazas | Líneas crudas y trazas pueden citar correos, ids o entradas del usuario |
| `l2m-publico-servicio` | `l2m-servicio` | Logs con advertencias o errores | Líneas crudas |
| `l2m-publico-front` | `l2m-front` | Nada | Solo agregados; `page` y `route` son nombres fijos, sin ids |
| `l2m-publico-logs` | `l2m-logs` | Top 10 errores agrupados, Logs, Líneas con traza o trabajo | Mensajes de error y líneas pueden llevar texto del usuario; quedan los conteos por servicio y nivel |
| `l2m-publico-trafico` | `l2m-trafico` | Redes /24 (únicas, por día y top 10), rutas más pedidas, con 4xx y 5xx y más lentas, User-Agent (top 10 y bots), accesos recientes | Redes y User-Agent identifican a los pocos usuarios reales; `uri` es la ruta cruda, con ids y lo que mande un escáner |

En la copia de tráfico el filtro `sitio` se cambia por `host=~"(l2m|grafana|presentacion|www[.]presentacion)[.]juferoga[.]pro"` (`SITIOS_PUBLICOS` en el script) en todas las consultas, para que ni los totales ni los paneles por sitio muestren IPs de escáneres, nombres inventados u otros subdominios del dueño.

Lo que queda son agregados: conteos, tasas, latencias, clases de estado, rutas con plantilla (`/api/migrations/{id}`), proporción de bots y navegadores y web vitals. La lista de paneles que se quitan está en `COPIAS`, al principio del script, por id de panel; además se quita siempre cualquier panel de logs, de trazas o de Tempo. La API pública de Grafana no devuelve las consultas, solo los datos de cada panel.

El enlace de cada copia sale en la salida del script (`<copia>: https://<stack>.grafana.net/public-dashboards/<token>`) y en Grafana, Dashboards, Shared dashboards. Para apagarlos:

```bash
observability/cloud/importar.sh --ocultar-publicos
```

Desactiva todos los enlaces públicos del stack salvo el de `l2m-publico` (el de `grafana.juferoga.pro`); los tokens se conservan y la API pública responde 403. Correr `importar.sh` después no los vuelve a activar: solo crea el enlace de una copia que no lo tenga. Para volver a mostrarlos con los mismos enlaces, `importar.sh --mostrar-publicos`.

## Alertas

`observability/cloud/l2m-alertas.json` es el grupo de reglas `l2m` en el formato de la API de provisioning de Grafana. `importar.sh` lo sube después de los dashboards: reemplaza `__PROM_UID__` por el datasource `grafanacloud-*-prom`, crea o actualiza cada regla por su `uid` (`POST` o `PUT /api/v1/provisioning/alert-rules`) y fija el intervalo del grupo en 60 s (`PUT /api/v1/provisioning/folder/l2m/rule-groups/l2m`). Correrlo dos veces deja lo mismo. Las reglas quedan con procedencia `api`: en la interfaz se ven pero no se editan; el cambio va en el JSON.

| Alerta | Condición | Espera | Por qué |
| --- | --- | --- | --- |
| API: 5xx sobre el 1 % | `rate(http_server_requests_seconds_count{status=~"5.."}[5m])` sobre el total sin `/health` ni `/q/*`, mayor que 0,01 | 2 min | Errores del servidor que el usuario ve. Con muy poco tráfico, un solo 500 basta para disparar |
| Outbox atascado | `migrador_outbox_oldest_seconds > 300` | 1 min | Un trabajo aceptado no llega a Valkey: el usuario lo ve en cola para siempre |
| Servicio caído | `min by (job) (up{job=~"l2m-api\|l2m-worker"}) < 1`; sin datos también alerta | 2 min | Proceso caído o Alloy sin poder leer `/q/metrics` o `:9091/metrics` |
| DLQ con mensajes | `migrador_dlq_depth > 0` | inmediata | Un trabajo agotó sus intentos. Sigue disparada hasta que alguien revise y borre o reencole el mensaje de `migrador:jobs:dlq` |

Todas agrupan por `deployment_environment` y llevan las etiquetas `servicio=l2m` y `severidad` (`critica` o `advertencia`). Las notificaciones salen por la política por defecto del stack; el punto de contacto (correo, Slack) se configura en Grafana Cloud.

`migrador_outbox_oldest_seconds` ya existía en el API. `migrador_dlq_depth` es nueva: el worker la actualiza con `XLEN migrador:jobs:dlq` en el mismo latido de 10 s que `migrador_queue_depth`.

La prueba fue contra un Grafana 11.3.1 desechable con datasources `grafanacloud-prueba-*`: `importar.sh` subió dashboards y reglas dos veces seguidas sin errores y las cuatro reglas quedaron en el grupo `l2m` con intervalo de 60 s. Las expresiones pasan `promtool`.

Para el stack local, `observability/local/alertas.yml` tiene las mismas cuatro reglas con los `job` locales (`migrador-api`, `migrador-worker`). Prometheus las evalúa y las muestra en `http://127.0.0.1:9090/alerts`; no hay Alertmanager, así que no notifican.

## Trazas de CI (diseño, sin implementar)

Cada ejecución de GitHub Actions como una traza: el workflow es la raíz, cada job un hijo y cada paso un nieto. Sirve para encontrar pasos lentos, flakiness y colas de runners.

```yaml
name: Trazas de CI
on:
  workflow_run:
    workflows: ["CI"]
    types: [completed]
permissions:
  actions: read
  contents: read
jobs:
  exportar:
    runs-on: ubuntu-latest
    timeout-minutes: 5
    env:
      OTEL_RESOURCE_ATTRIBUTES: deployment.environment=ci
    steps:
      - uses: corentinmusard/otel-cicd-action@<SHA-de-40-caracteres-verificado>
        with:
          otlpEndpoint: ${{ secrets.GRAFANA_OTLP_ENDPOINT }}/v1/traces
          otlpHeaders: ${{ secrets.GRAFANA_OTLP_HEADERS }}
          otelServiceName: l2m-ci
          githubToken: ${{ secrets.GITHUB_TOKEN }}
          runId: ${{ github.event.workflow_run.id }}
```

- `otel-cicd-action` lee el run, sus jobs y pasos desde la API de GitHub y los emite por OTLP. Los nombres de entrada son los de su README; confírmalos en la versión fijada. Antes de adoptarla hay que revisar su código, comprobar que el tag apunta al commit (`gh api repos/corentinmusard/otel-cicd-action/git/ref/tags/<tag>`) y fijar el SHA, nunca el tag.
- `workflow_run` no toca el workflow de CI, registra también las ejecuciones fallidas o canceladas y corre en el contexto del repo base, sin checkout del PR: los secretos no quedan al alcance de un fork.
- Secretos: `GRAFANA_OTLP_ENDPOINT` y `GRAFANA_OTLP_HEADERS` con `Authorization=Basic <base64(instance_id:token)>`, de una access policy aparte con solo `traces:write`.
- `service.name=l2m-ci` y `deployment.environment=ci`, con rama, SHA, autor y resultado como atributos. `{resource.service.name="l2m-ci" && status=error}` lista las fallidas.
- Unos 30 a 80 spans por ejecución: con 50 al día, menos de 4000 spans diarios.
- Sin acción de terceros, el `githubreceiver` del Collector contrib recibe webhooks `workflow_run` y `workflow_job`, pero necesita un endpoint público con secreto y Alloy no lo trae.
- El metrics generator de Tempo puede derivar la duración por job y por paso.

## Pendientes

- Quitar el montaje de `/var/lib/docker/containers`: el API y el worker ya pueden mandar logs por OTLP; faltan los servicios de terceros.
- Copiar las trazas a Jaeger en desarrollo con un segundo exportador.
