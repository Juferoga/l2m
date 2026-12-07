# Métricas del front

El front mide por dos canales independientes. Uno cuenta **uso del producto** (qué pantallas y acciones se usan) y el otro mide **salud técnica** (qué tan rápido carga, qué falla). Están separados a propósito: tienen dueños, destinos y reglas de privacidad distintos, y mezclarlos obligaría a tratar todo con la regla más estricta o a filtrar datos técnicos a un tercero.

| | Canal 1 · Uso del producto | Canal 2 · Salud técnica |
|---|---|---|
| Destino | GoatCounter (`legacy2modern.goatcounter.com`), servicio externo | `POST /api/telemetry`, API propia → Prometheus → Grafana |
| Código | `src/app/core/analytics.ts` | `src/app/core/telemetry.ts`, `timing-interceptor.ts`, `outcome-interceptor.ts`, `error-handler.ts` |
| Pregunta que responde | ¿Qué se usa? ¿Qué pares de lenguajes? ¿Dónde se abandona? | ¿Qué tan rápido? ¿Qué falla y dónde? |
| Se apaga con DNT, GPC u opt-out | Sí | No (ver [Privacidad](#privacidad)) |
| En desarrollo | Nunca se carga | Activa (va al API local) |

## Canal 1 · GoatCounter

### Carga

`Analytics.start()` se llama en `provideAppInitializer` (`app.config.ts`). El script no está en `index.html`: el servicio lo inserta solo cuando hay algo que contar y la medición está permitida.

```html
<script async src="https://gc.zgo.at/count.js"
  data-goatcounter="https://legacy2modern.goatcounter.com/count"
  data-goatcounter-settings='{"no_onload": true}'></script>
```

- `no_onload`: el script no cuenta solo al cargar. Cada vista se cuenta a mano en cada `NavigationEnd` del router con `window.goatcounter.count({ path, title })`.
- El script es `async`. Lo que se cuenta antes de que esté listo queda en una cola (máximo 50) y se envía en orden en el `load`.
- Si un bloqueador lo impide (`error` del script) o carga sin `goatcounter.count`, el servicio se marca como fallido, vacía la cola, quita la etiqueta y no vuelve a intentar en esa sesión. No escribe nada en la consola. El navegador sí puede mostrar su propio aviso de red bloqueada; eso no se puede evitar desde la página.
- Cada llamada a `count` va dentro de `try/catch`.

### Normalización de rutas

`analyticsPath(url)`:

1. Quita query (`?…`) y hash (`#…`).
2. Deja pasar solo segmentos de una lista fija: `migrar`, `proyecto`, `historial`, `proyectos`, `reglas`, `metricas`, `admin`, `usuarios`, `ingresar`, `privacidad`.
3. Cualquier otro segmento se vuelve `:id`. Así se cubren los ids de trabajo (`20261204-1a2b3c4d5e6f7a8b`, 8 o 16 hex), los de proyecto (`P20261205-…`) y cualquier cosa inesperada (un correo, un nombre de archivo), sin depender de una regex.

| URL real | `path` enviado | `title` enviado |
|---|---|---|
| `/` , `/#traza` | `/` | Inicio |
| `/ingresar?volver=%2Fmigrar` | `/ingresar` | Ingresar |
| `/historial/20261204-1a2b3c4d5e6f7a8b` | `/historial/:id` | Detalle de migración |
| `/historial/proyectos/P20261205-1a2b3c4d5e6f7a8b` | `/historial/proyectos/:id` | Detalle de proyecto |
| `/reglas?regla=COBOL-MOVE` | `/reglas` | Reglas |
| `/admin/usuarios` | `/admin/usuarios` | Usuarios |

El título sale de un mapa fijo por página (`analyticsTitle`), nunca de `document.title`. El `referrer` se reduce al origen (`https://otro-sitio.com`) en la primera vista y va vacío en las demás; si viene del mismo sitio, vacío.

GoatCounter también lee `location.search` para extraer `ref`/`utm_*`. Las URLs de la app solo llevan `volver` (una ruta interna) y `regla` (id público del catálogo), ninguna con datos personales.

### Eventos

Lista cerrada en el tipo `AnalyticsEvent` y en la constante `ANALYTICS_EVENTS`. `isAnalyticsEvent()` es el guardián: `Analytics.event()` descarta cualquier nombre que no esté en la lista, aunque el tipo se salte con un `as`. Se envían con `event: true`; `path` y `title` son el nombre del evento.

`<par>` = `<origen>-<destino>`, con origen `cobol | delphi` y destino `java | node | python | go | rust` (10 pares).

| Evento | Cuándo | Ejemplo |
|---|---|---|
| `migrar/enviar/<par>` | Clic en Migrar (archivo) que pasa la validación local | `migrar/enviar/cobol-java` |
| `migrar/terminado/<done\|failed>` | El trabajo llega a estado terminal en la pantalla Migrar | `migrar/terminado/done` |
| `migrar/cache` | El trabajo terminado vino de la caché (`cacheHit`) | `migrar/cache` |
| `proyecto/enviar/<par>` | Clic en Migrar proyecto que pasa la validación | `proyecto/enviar/delphi-go` |
| `proyecto/terminado/<done\|failed>` | El proyecto llega a estado terminal | `proyecto/terminado/failed` |
| `proyecto/cache` | Proyecto terminado desde caché | `proyecto/cache` |
| `ejemplo/<archivo\|proyecto>/<origen>` | Se carga un ejemplo del menú | `ejemplo/proyecto/cobol` |
| `descargar/<archivo\|proyecto>` | Descarga del resultado (Migrar, Detalle, Migrar proyecto o Detalle de proyecto) | `descargar/archivo` |
| `descargar/reporte` | Descarga del reporte en Markdown desde Migrar | `descargar/reporte` |
| `copiar-resultado` | Copia del código generado (Migrar o Detalle) | `copiar-resultado` |
| `regla/ver/<origen>` | Clic en una regla del catálogo distinta a la abierta | `regla/ver/cobol` |
| `trazabilidad/abrir` | El usuario fija el popover de trazabilidad (clic en una línea trazada o en un botón de línea del reporte). La fijación automática de la demo de la landing no cuenta | `trazabilidad/abrir` |
| `trazabilidad/catalogo` | Clic en "Ver en el catálogo ↗" dentro del popover | `trazabilidad/catalogo` |
| `error/<código>` | El API responde un `ErrorResponse` con `error` de la lista de abajo; `otro` si el código no está en la lista | `error/zip_path` |
| `login` | Ingreso exitoso | `login` |
| `logout` | Salida | `logout` |
| `rol/<admin\|migrador\|auditor>` | Una vez por sesión, al conocer el rol (`Analytics.once`, marca en `sessionStorage`) | `rol/auditor` |
| `grafana/abrir` | Clic en "Servicios en Grafana" de Métricas | `grafana/abrir` |

Códigos de `error/<código>` (de `docs/contrato.md`, `docs/seguridad.md` y `core/errors.ts`): `validation_error`, `not_found`, `busy`, `unavailable`, `sample_not_found`, `idempotency_in_progress`, `idempotency_key_reused`, `last_admin`, `admin_pinned`, `invalid_archive`, `invalid_multipart`, `payload_too_large`, `zip_invalid`, `zip_empty`, `zip_too_large`, `zip_uncompressed_too_large`, `zip_too_many_entries`, `zip_file_too_large`, `zip_file_too_many_lines`, `zip_ratio`, `zip_path`, `zip_depth`, `zip_symlink`, `zip_encrypted`, `zip_duplicate`, `zip_control_chars`, `zip_bidi`, `zip_sources_too_large`, `zip_files_json_too_large`, y `otro`. Los cuenta `outcomeInterceptor` para cualquier petición, así que no hace falta llamarlo desde cada pantalla. El `message` y los `details` del API nunca se leen.

Decisiones:

- **Reglas sin id.** Los ids del catálogo son públicos, pero la lista cambia con la versión del motor y no se puede cerrar en un tipo. Se cuenta `regla/ver/<origen>`. Qué reglas se aplican de verdad ya está en Grafana (`migrador_rules_applied_total{rule}`).
- **Ejemplos sin id.** Igual que las reglas: el catálogo de ejemplos lo sirve el API. Se cuenta el lenguaje de origen.
- **Sin tema.** La app solo tiene tema claro, así que no hay `tema/<claro|oscuro>`.
- **Sin evento de opt-out.** Contar a quien pide no ser contado no tiene sentido.

### Agregar un evento

1. Agregarlo al tipo `AnalyticsEvent` y a `ANALYTICS_EVENTS` en `core/analytics.ts`.
2. Llamar `inject(Analytics).event('…')` donde ocurre.
3. Documentarlo en esta tabla.

Nunca interpolar texto del usuario: solo valores de uniones cerradas (lenguajes, estados, roles, códigos).

## Canal 2 · Telemetría propia

Contrato: `POST /api/telemetry` con `{ events: TelemetryEvent[] }`, máximo 100 por lote, valores entre 0 y 600 000, cupo de 120 peticiones por minuto por IP. Cada evento tiene `type` (`event`, `api` o `vital`), `name?`, `page?`, `route?`, `value?`. El API cierra `name`, `page` y vitals con listas blancas y agrupa lo demás en `other`.

| `type` | Métrica en Prometheus | Usa |
|---|---|---|
| `event` | `migrador_front_events_total{event,page}` | `name`, `page` |
| `api` | `migrador_front_api_latency_seconds{route}` | `route`, `value` (ms) |
| `vital` | `migrador_front_web_vital{metric,page}` | `name`, `page?`, `value` |

### Envío

- Buffer en memoria; `fetch` con `keepalive` cada 5 s, en lotes de 100.
- Al ocultar la pestaña (`visibilitychange` → `hidden`) y en `pagehide`: se cierran los vitals finales y se vacía **todo** el buffer con `sendBeacon`, lote por lote. Si el navegador rechaza el beacon, ese lote sale por `fetch` con `keepalive`.
- Nunca mide su propia petición.

### Eventos (`type: "event"`)

| `name` | Cuándo |
|---|---|
| `page_view` | Cada `NavigationEnd` |
| `sample_loaded` | Ejemplo cargado en Migrar |
| `migrate_submit` | Envío de una migración de archivo |
| `copy_output` | Copia del resultado en Migrar |
| `download_output` | Descarga del resultado en Migrar |
| `project_sample_loaded` | Ejemplo de proyecto elegido |
| `project_submit` | Envío de un proyecto |
| `project_download` | Descarga del zip de un proyecto |
| `idempotency_retry` | El API respondió `409 idempotency_in_progress`; `Api` reintenta con la misma llave (hasta 3 veces) |
| `idempotency_replay` | Respuesta con `Idempotent-Replayed: true` |
| `js_error_type`, `js_error_reference`, `js_error_range`, `js_error_syntax`, `js_error_chunk`, `js_error_http`, `js_error_dom`, `js_error_other`, `js_error_unknown` | Error de JavaScript no capturado, por tipo |

`page` es el de `pageName()`: `inicio`, `ingresar`, `migrar`, `migrar-proyecto`, `historial`, `detalle`, `historial-proyectos`, `proyecto`, `reglas`, `metricas`, `usuarios` y `privacidad`.

### Errores de JavaScript

`provideBrowserGlobalErrorListeners()` lleva `error` y `unhandledrejection` de `window` al `ErrorHandler` de Angular, y `TelemetryErrorHandler` (`core/error-handler.ts`) lo reemplaza: cuenta el error y después llama al manejador original, que lo sigue mostrando en la consola. Los tres orígenes pasan por un solo punto, así que no se cuentan dos veces.

- Tipo por `error.name`: `TypeError` → `type`, `ReferenceError` → `reference`, `RangeError` → `range`, `SyntaxError` → `syntax`; `HttpErrorResponse` sin capturar → `http`; `DOMException` → `dom`; otro `Error` → `other`; algo que no es `Error` (un `reject('texto')`) → `unknown`.
- `chunk`: falla al cargar un chunk perezoso (típico después de un despliegue). Se reconoce por el patrón del mensaje, que se lee en memoria y no se envía.
- Nunca se envía mensaje ni stack.
- Máximo 5 por tipo por carga de página (`ERRORS_PER_TYPE`), para que un error en bucle no gaste el cupo de 120 por minuto.

### Vitals (`type: "vital"`)

Implementados con `PerformanceObserver`, sin la librería `web-vitals` (no era dependencia y no hace falta para estas cinco).

| `name` | Qué mide | Cuándo se envía |
|---|---|---|
| `TTFB` | `responseStart` de la navegación, ms | Al iniciar |
| `FCP` | Primer pintado con contenido, ms | Al observarlo |
| `LCP` | Último candidato a mayor pintado, ms | Al ocultar la pestaña o salir (una vez). |
| `CLS` | Mayor ventana de sesión de desplazamientos (1 s entre cambios, 5 s máximo), sin los que siguen a una entrada del usuario | Al ocultar o salir (una vez). |
| `INP` | Interacción más lenta ignorando una de cada 50 (percentil 98), con `event` (`durationThreshold: 16`) y `first-input`, ms | Al ocultar o salir, si hubo interacciones |
| `page_ready` | De `NavigationStart` a la app estable (`ApplicationRef.whenStable()`, sin peticiones ni render pendientes) después de `NavigationEnd`, ms. Lleva `page`. Si empieza otra navegación antes, se descarta | En cada navegación |
| `migrate_duration_done`, `migrate_duration_failed` | Del clic en Migrar a ver el trabajo en `done` o `failed`, ms | Una vez por envío |
| `project_duration_done`, `project_duration_failed` | Lo mismo para proyectos | Una vez por envío |

Los valores negativos, no finitos o mayores a 600 000 se descartan en el cliente, igual que hace el API. Si el envío termina en error HTTP o se abandona la pantalla, no se registra duración.

### Limitaciones

- El contrato no tiene etiquetas libres. El estado de las duraciones va en el nombre (`migrate_duration_done`) y el tipo de error también (`js_error_type`).
- Un nombre o página que el API no tenga en su lista blanca cae en `other`. Al agregar un evento o una página, hay que agregarlo también en el API.
- Las duraciones de migración y `page_ready` comparten histograma con los vitals; sus buckets llegan a 600 000 ms.

## Privacidad

### Qué se mide y qué no

Nunca sale del navegador, por ningún canal: correo, nombre, código fuente o generado, nombres de archivos o proyectos, ids de trabajos y proyectos, texto de búsqueda, mensajes y stacks de error, cookies. El rol solo va como conteo (`rol/<rol>`), sin nada que lo ate a una persona.

### Cuándo no se carga GoatCounter

`Analytics.blocker()` devuelve por qué está apagado:

| Valor | Condición |
|---|---|
| `dev` | El sitio es `null`: build de desarrollo (`fileReplacements`) o Angular en modo desarrollo (`isDevMode()`) |
| `dnt` | `navigator.doNotTrack === '1'` |
| `gpc` | `navigator.globalPrivacyControl` verdadero |
| `optout` | `localStorage['mg.analytics.optout'] === '1'` |

Con cualquiera de ellos no se inserta el script y no se encola nada. El opt-out se aplica al instante: activarlo vacía la cola y corta los envíos aunque el script ya esté cargado; desactivarlo reanuda sin recargar.

Ni GoatCounter ni la app ponen cookies. `localStorage` guarda solo la preferencia (`mg.analytics.optout`) y `sessionStorage` solo los eventos de una vez por sesión ya enviados (`mg.analytics.once`, por ejemplo `rol/migrador`).

### `/privacidad`

Pantalla pública (sin guard) que explica los dos canales, qué no se mide y el estado en el navegador actual, con el interruptor "No medirme". Si DNT, GPC o el build de desarrollo ya lo apagan, lo dice; el interruptor sigue disponible para guardar la preferencia. Enlazada desde el pie de la landing.

### Por qué la telemetría propia no se apaga con el opt-out

Es de primera parte (va a nuestro API, no a un tercero), anónima por construcción (listas cerradas, sin ids, sin texto libre, sin identificador de usuario o sesión) y operacional: sin ella no se ve si una versión rompió la carga de chunks o si el API se volvió lento para todos. DNT y GPC hablan de rastreo entre sitios y de venta de datos, y esto no es ninguna de las dos cosas. La página de privacidad lo dice explícitamente. Si algún día se agrega algo que identifique a la persona, este canal tendría que respetar el mismo opt-out.

## Desarrollo y producción

| | `ng serve` / `development` / `mock` | `ng build` (producción) |
|---|---|---|
| `core/goatcounter.ts` | Reemplazado por `core/goatcounter.dev.ts` (`null`) | `https://legacy2modern.goatcounter.com/count` |
| GoatCounter | Nunca se carga | Se carga si no hay bloqueo |
| Telemetría propia | Al API local | Al API |

Doble barrera: el `fileReplacements` de `angular.json` y `isDevMode()` en la fábrica de `GOATCOUNTER_SITE`. Un `ng serve` que ya estaba corriendo antes de agregar el reemplazo sigue protegido por la segunda.

Las pruebas nunca tocan la red: proveen `GOATCOUNTER_SITE` a mano, simulan `window.goatcounter` y el `load`/`error` del script (jsdom no descarga scripts), y reemplazan `fetch`, `sendBeacon` y `PerformanceObserver`.

## CSP

`nginx.conf` envía la Content-Security-Policy del front ([Seguridad, R7](https://docs.l2m.juferoga.pro/seguridad/#csp-del-front)). Para GoatCounter incluye:

```
script-src  'self' https://gc.zgo.at;
connect-src 'self' https://legacy2modern.goatcounter.com;
img-src     'self' https://legacy2modern.goatcounter.com;
```

`count.js` envía con `sendBeacon` y, si no puede, con una imagen; por eso hace falta en `connect-src` y en `img-src`. La telemetría propia es del mismo origen (`'self'`).

## Cómo verificar

### GoatCounter

1. Abrir el build de producción en un dominio real. `count.js` no cuenta en `localhost` ni dentro de un iframe.
2. Revisar que DNT y GPC estén apagados en el navegador, y que `/privacidad` diga "Activa".
3. En DevTools → Red, filtrar `count`: debe aparecer `gc.zgo.at/count.js` y luego peticiones a `legacy2modern.goatcounter.com/count?p=%2Fhistorial%2F%3Aid…`. Ninguna `p` debe llevar ids reales.
4. En `https://legacy2modern.goatcounter.com` las vistas salen por ruta normalizada y los eventos en la lista de rutas marcados como evento.
5. Activar "No medirme" en `/privacidad`, navegar y confirmar que no salen más peticiones.

### Grafana

Las métricas tienen prefijo `migrador_` y salen de `/q/metrics` del API.

```promql
sum by (event, page) (increase(migrador_front_events_total[1h]))
sum by (event) (increase(migrador_front_events_total{event=~"js_error_.*"}[1h]))
sum by (event) (increase(migrador_front_events_total{event=~"idempotency_.*"}[1h]))
migrador_front_web_vital{metric=~"LCP|INP|CLS|page_ready"}
migrador_front_web_vital{metric=~"migrate_duration_.*|project_duration_.*"}
```

En el navegador: DevTools → Red, filtrar `telemetry`. Cada 5 s sale un `POST /api/telemetry` (si hay algo que enviar) y, al cambiar de pestaña, un beacon con `LCP`, `CLS` e `INP`.
