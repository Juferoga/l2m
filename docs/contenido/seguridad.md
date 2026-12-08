# Seguridad

Legacy2Modern recibe código de terceros, lo guarda y devuelve código nuevo. La regla de fondo: el código recibido es texto. Nada en el camino de producción lo compila, lo interpreta ni lo ejecuta.

## Resumen STRIDE

| Categoría | Amenaza | Mitigación principal | Estado |
| --- | --- | --- | --- |
| Suplantación | Usar el sistema sin autorización o como otro usuario | oauth2-proxy con Google delante de todo; el API solo cree `Remote-User` si viene del proxy; roles | Implementado en la VM de Google Cloud (`deploy/vm`), donde corre producción; falta en el Terraform de AWS |
| Manipulación | Alterar jobs o resultados en la base o la caché | Base y Valkey en red interna, Valkey con contraseña, claves de caché por SHA-256 | Falta ACL por usuario en Valkey |
| Repudio | No saber quién envió qué | Cada job guarda dueño, `trace_id`, fecha y eventos; cambios de rol auditados | Sin proxy todos son `anonymous` |
| Fuga de información | Código en errores, logs o caché; leer jobs ajenos (IDOR) | Errores sin eco, logs sin contenido, filtro por dueño en SQL, ids de 64 bits, retención de 30 días | Sin cifrado en reposo on-premise |
| Denegación de servicio | Entradas que cuelgan el parser, ráfagas, zips maliciosos | Límites de tamaño, líneas, anidamiento y tiempo; rate limit; DLQ; WAF; lector de zip acotado | Implementado |
| Elevación de privilegios | Que el código enviado se ejecute en el servidor | El motor no ejecuta; contenedores sin root, de solo lectura, sin capabilities ni salida a internet | Implementado |

| # | Riesgo | Mitigación principal |
| --- | --- | --- |
| R1 | Código malicioso en la entrada | Motor que solo genera texto, límites, pánicos aislados, fuzz |
| R2 | Validación de entrada | Validación en API y motor, errores sin eco, SQL parametrizado |
| R3 | Control de acceso | Proxy de identidad, roles, aislamiento por dueño |
| R4 | Denegación de servicio | Rate limit por IP y dueño, timeouts, DLQ, semáforo de subidas |
| R5 | Cadena de suministro | Lockfiles, imágenes fijadas, runner propio |
| R6 | Secretos | Variables de entorno, generados al preparar, Secrets Manager |
| R7 | XSS | CodeMirror, escape de Angular, CSP estricta en scripts con nonce para estilos |
| R8 | Privacidad del código | TLS, cifrado en AWS, TTL de caché, retención de jobs |
| R9 | Zip malicioso | Lectura en memoria con conteo real de bytes |
| R10 | Login abierto | Aislamiento en servidor, cupo por dueño, rol por defecto configurable |
| R11 | Descifrado futuro | TLS híbrido post-cuántico |
| R12 | Inyección en correos | Escape HTML y limpieza de una línea |
| R13 | Telemetría hacia Grafana Cloud | Alloy sin socket de Docker, logs filtrados por proyecto, datos personales enmascarados |
| R14 | URLs de repos públicos | No se aceptan; catálogo fijo. Diseño evaluado para el día que se acepten |
| R15 | Correos a la vista de los administradores | Ofuscados en el servidor, también el dueño en el historial; revelado solo por `ADMIN_EMAILS`, limitado y auditado; búsqueda limitada |

## R1. Código malicioso en la entrada

Alguien puede enviar COBOL o Delphi pensado para tumbar el traductor (anidamiento extremo, expresiones gigantes, bytes inválidos) o que haría algo si se ejecutara (`EXEC SQL`, `CALL "SYSTEM"`, `asm`).

El motor solo tokeniza, parsea y genera texto: en `worker/src/engine/` no hay `eval`, compilación, archivos ni red. Lo peligroso se vuelve warning (`COBOL-EXEC-SQL`, `COBOL-FILE-IO`, `DELPHI-ASM`, `DELPHI-POINTER`) y comentario `TODO`, nunca código activo. El código generado sí abre los archivos LINE SEQUENTIAL que el programa declara, con la ruta de su `ASSIGN` (o de `DD_<nombre>`), igual que el original. Los `TODO` se sanean para no inyectar código; el detalle está en [Pruebas y calidad](pruebas/index.md#equivalencia).

Límites en `worker/src/engine/mod.rs`: 64 KiB, 5000 líneas, 64 niveles de anidamiento, 256 términos por expresión y 5 s, revisados por `Budget` cada 256 pasos. `translate_isolated` corre el motor en un hilo con pila de 64 MiB; un pánico deja el job `failed` con un mensaje genérico y el proceso sigue. `worker/tests/robustness.rs` lanza miles de entradas aleatorias y samples mutados sin pánico.

Cuando hace falta ejecutar (prueba de equivalencia), se hace fuera del producto, en un contenedor sin red, de solo lectura y sin capabilities. Esa prueba encontró un pánico con units Delphi que se llaman entre sí; el aislamiento lo contuvo y quedó una prueba de regresión.

Pendiente: fuzzing guiado por cobertura (`cargo fuzz`) en continuo.

## R2. Validación de entrada

`MigrationRequestValidator` exige código no vacío, máximo 64 KiB (413) y 5000 líneas, lenguajes de una lista cerrada y `fileName` con `^[A-Za-z0-9._-]+$` de hasta 100 caracteres (400), antes de guardar nada. En `application.properties`: cuerpo HTTP de 6 MiB (por el zip de proyectos), cabeceras de 16 KiB, `fail-on-unknown-properties=true`, y en el driver de MySQL `allowLoadLocalInfile=false` y `allowMultiQueries=false`.

`ExceptionMappers` responde `{ error, message, details[] }` sin eco del código ni trazas de pila, y cuenta cada rechazo en `migrador_request_rejected_total{reason}`. El motor vuelve a validar tamaño y líneas, así que el worker está protegido aunque alguien publique en la cola sin pasar por el API. Las consultas usan parámetros (JDBC en `JobRepository`, sqlx en `worker/src/store.rs`).

Pendiente: pruebas de contrato sobre el OpenAPI generado.

## R3. Control de acceso

En `deploy/vm/`, Caddy es la única entrada pública y todo pasa por `forward_auth` a oauth2-proxy con Google ([autenticación](autenticacion.md)). Caddy borra las cabeceras de identidad del cliente y solo copia el correo que devuelve oauth2-proxy. El API, MySQL y Valkey están en una red `internal: true` sin puertos publicados. CORS admite solo orígenes configurados y `GET, POST, PUT, OPTIONS`; la cookie es `Secure`, `HttpOnly` y `SameSite=Lax`. En AWS el ALB rechaza lo que no venga de CloudFront con la cabecera secreta.

Roles: `auditor` no crea, `migrador` no pide `scope=all`, solo `admin` gestiona usuarios. No se puede dejar el sistema sin admin ni bajar a un correo de `ADMIN_EMAILS`.

Aislamiento por dueño:

- `migration_job` y `project_job` tienen `owner` (`V3__owner.sql`) con collation `utf8mb4_bin` (`V4`), así `Alice` y `alice` son dueños distintos.
- El dueño sale de `Remote-User` solo si el socket TCP viene de `HTTP_TRUSTED_PROXIES` (por defecto solo loopback); no se mira `X-Forwarded-For`. Un valor fuera de `^[A-Za-z0-9._@+-]{1,100}$` cuenta como `anonymous`.
- Listar, ver, descargar y resumen filtran con `WHERE id = ? AND owner = ?`. Un id ajeno da 404, igual que uno inexistente.
- Las claves de caché del detalle y del resumen llevan un hash del dueño. Hacia afuera, el detalle sale `Cache-Control: private` con `Vary: Remote-User, Cookie`, para que ningún proxy intermedio sirva la respuesta de un usuario a otro.
- Los ids son `YYYYMMDD-<16 hex>` con 64 bits de `SecureRandom`.

Riesgo aceptado: la caché de resultados por contenido es compartida. Un usuario que recibe `cacheHit: true` sabe que alguien ya tradujo exactamente ese código, pero no ve quién ni el job, y solo si ya tiene el código completo. Se acepta porque ahorra trabajo repetido entre usuarios. Si un despliegue no lo acepta, puede meter el dueño en la clave u ocultar `cacheHit` y `totalMs`.

Con `L2M_ID_TOKEN=true` el API ya no cree `Remote-User` por la IP: exige el ID token de Google que oauth2-proxy entrega a Caddy y verifica firma, emisor, audiencia y vencimiento; sin token válido la petición es `anonymous` ([token firmado del proxy](autenticacion.md#token-firmado-del-proxy)). La restricción por IP sigue como segunda barrera.

Pendiente: activar `L2M_ID_TOKEN` en la VM (apagado por defecto porque cambia el `.env`); mientras tanto, si alguien pone una red entera en `HTTP_TRUSTED_PROXIES`, cualquier contenedor de esa red podría fijar `Remote-User`. La caché de roles es por réplica (hasta 30 s de retraso en las demás). El Terraform de AWS no pone login delante del front ([despliegue en AWS](despliegue-cloud-aws.md)).

## R4. Denegación de servicio

- Rate limit en `POST /api/migrations` y `POST /api/projects`, con cupo compartido: token bucket de 30 por minuto por IP y por dueño, 429 con `Retry-After`. El filtro se ata al método con `@NameBinding`, no comparando la ruta como texto, así `/api/projects/`, `;x=1` o `//api/projects` también pasan por él.
- El cupo vive en Valkey y lo comparten todas las réplicas: un script Lua lee, recarga y descuenta el bucket de forma atómica en `migrador:ratelimit:{upload|telemetry}:{cliente}`, con TTL de un minuto. Si Valkey no responde, el limitador falla abierto hacia un bucket local por réplica y no reintenta Valkey durante 5 s; cada decisión local suma `migrador_ratelimit_fallback_total{scope}`. Se eligió fallar abierto porque Valkey caído no debe tumbar las subidas (el outbox ya las acepta sin él) y el cupo local sigue frenando ráfagas, aunque multiplicado por el número de réplicas mientras dure la caída. `RateLimiterValkeyTest` comprueba dos réplicas contra un Valkey real cuando hay `TEST_VALKEY_URL`, y la prueba de carga con dos réplicas del API detrás del mismo Valkey aceptó 30 de una ráfaga de 45, 15 en cada una ([Carga](carga.md#rate-limit-con-dos-réplicas)).
- La tabla local de clientes tiene tope de 10 000 con desalojo LRU, para que rotar IPs no vacíe el cupo de todos. IPv6 se agrupa por /64.
- Timeout cooperativo en el motor y `tokio::time::timeout` alrededor. Tras 3 entregas el job va a `failed` y a la DLQ; `XAUTOCLAIM` reclama mensajes de workers caídos a los 60 s.
- `POST /api/telemetry` tiene su propio cupo (120 por minuto) y cardinalidad cerrada: nombres y rutas en lista blanca, rutas normalizadas, tope de 256 series y 100 eventos por lote. Antes cada nombre nuevo creaba un histograma y podía llevar el heap a OOM.
- Las respuestas de encuesta tienen un cupo de 10 por hora por usuario (`SURVEY_RATE_LIMIT_PER_HOUR`), aparte de la fatiga de una oferta cada 30 días que el API aplica en la misma transacción.
- Las subidas de proyecto pasan por un semáforo de 4 (`PROJECT_UPLOAD_CONCURRENCY`); sin cupo, 503 `busy` con `Retry-After`.
- Contenedores con límites de memoria, `pids_limit` y `cap_drop`. Valkey usa `volatile-lru`, que nunca expulsa la cola.
- En AWS, WAF con límite por IP real y escalado de workers por profundidad de cola.

Pendiente: el semáforo se toma después de leer el cuerpo, así que un rechazo ya gastó hasta 6 MiB por un momento. Detrás de CloudFront y ALB, que agregan a `X-Forwarded-For`, la primera dirección se puede falsificar; lo compensa el WAF. Con Valkey caído el cupo vuelve a ser por réplica.

## R5. Cadena de suministro

Lockfiles versionados (`Cargo.lock`, `package-lock.json` con `npm ci`, BOM de Quarkus fijado), registro npm oficial explícito e imágenes de infraestructura con versión exacta. El runner de equivalencia se construye solo desde `debian` y `rust` oficiales con paquetes firmados de Debian, y nunca se publica. En AWS, ECR con tags inmutables y escaneo al subir.

Las imágenes base de `api/`, `worker/`, `front/` y del runner, y las de terceros del Compose de la VM, van fijadas como `etiqueta@sha256` del índice; Dependabot actualiza etiqueta y digest juntos. Las imágenes publicadas en GHCR llevan SBOM, firma keyless de cosign y procedencia SLSA, y la VM solo despliega por digest lo que verifica con la identidad exacta del workflow y del tag ([Despliegue continuo](despliegue-continuo.md)).

Cada PR que toca `api/`, `worker/` o `front/` construye la imagen de ese componente en CI sin publicarla (job `imagen`, amd64, con la caché de `images.yml`) y la escanea con Trivy: falla si hay vulnerabilidades `HIGH` o `CRITICAL` con versión corregida (`--ignore-unfixed`). El resumen del job muestra la tabla y, en `push` a las ramas protegidas, el SARIF sube a code scanning con la categoría `trivy-image-<componente>`. Se eligió bloquear solo lo que tiene arreglo porque lo que no lo tiene no se resuelve con un PR y volvería rojo el CI sin acción posible; eso queda visible en code scanning. Las etapas finales corren `apk upgrade` para recoger los parches de Alpine que todavía no llegaron a la imagen base fijada por digest. El front usa `nginxinc/nginx-unprivileged` y corre como el usuario 101 en el puerto 8080; solo `apk upgrade` pasa por root durante la construcción.

El job `worker` corre `cargo audit` contra la base de RustSec: una vulnerabilidad conocida en `Cargo.lock` lo hace fallar. Los avisos de crates sin mantenimiento (hoy `chrono`, RUSTSEC-2026-0543, sin reemplazo publicado) se muestran pero no bloquean.

## R6. Secretos

Todas las credenciales entran por variables de entorno; `.env`, `*.tfstate*` y `secrets/` están ignorados. `deploy/vm/preparar.sh` genera los secretos con `openssl rand` (`umask 077`) y el Compose exige que existan (`${VAR:?}`). En AWS, Secrets Manager con la contraseña de Aurora administrada y rotada, leída solo por el rol de ejecución. Ningún log incluye código ni credenciales.

`gitleaks` revisa todo el historial de git en el job `security` del CI (`.github/workflows/ci.yml`, reglas en `.gitleaks.toml`) y falla si encuentra un secreto. En GitHub están activos el secret scanning y su push protection, que rechaza un push con un secreto conocido antes de que entre al historial.

Pendiente: que el API se niegue a arrancar con las credenciales de desarrollo fuera de local, `gitleaks` en pre-commit y Vault en on-premise.

## R7. XSS en el front

El código se muestra en CodeMirror 6 como texto; no hay `innerHTML` ni `bypassSecurityTrust*` en `front/src`, y el resto usa la interpolación de Angular. El API responde con `Content-Security-Policy: default-src 'none'; frame-ancestors 'none'`, `nosniff`, `X-Frame-Options: DENY` y `Referrer-Policy: no-referrer`. Caddy y CloudFront agregan HSTS y `Permissions-Policy` al front.

### CSP del front

El nginx del front envía con cada `index.html`:

```
default-src 'self';
script-src 'self' https://gc.zgo.at;
style-src 'self' 'nonce-<aleatorio por petición>';
style-src-attr 'unsafe-inline';
img-src 'self' data: https://legacy2modern.goatcounter.com;
font-src 'self';
connect-src 'self' https://legacy2modern.goatcounter.com;
worker-src 'none'; object-src 'none'; base-uri 'self'; form-action 'self'; frame-ancestors 'none'
```

- **Scripts:** solo los archivos del propio build y `count.js` de GoatCounter, sin `'unsafe-inline'` ni `'unsafe-eval'`. El build de producción desactiva `inlineCritical`, que metía el CSS crítico con un `onload` en línea; así `index.html` no tiene ningún script ni manejador en línea y no hace falta `autoCsp` ni hashes.
- **Estilos:** Angular inserta los estilos de cada componente como `<style>`. nginx reemplaza `__CSP_NONCE__` en `index.html` (atributo `ngCspNonce` de `mg-root`) por `$request_id`, 128 bits aleatorios por petición, y pone el mismo valor en la cabecera; `index.html` nunca se cachea. Angular lo lee con `CSP_NONCE` y se lo pone a sus `<style>`. CodeMirror lo recibe por `EditorView.cspNonce` (lo usa si el navegador no tiene `adoptedStyleSheets`) y Plotly escribe sus reglas con `insertRule` en una hoja `plotly.js-style-global` que el front crea antes con el nonce. Los atributos `style` sí quedan permitidos (`style-src-attr`), porque Plotly y d3 los ponen en cada elemento de la gráfica; un atributo `style` no puede cargar recursos fuera de `img-src` y `font-src` ni usar selectores.
- **Conexiones:** el API y la telemetría propia son del mismo origen (`/api`, `/api/telemetry`); GoatCounter cuenta con `sendBeacon` o con una imagen. No hay Grafana Faro, OTLP desde el navegador, web workers ni URLs `blob:` cargadas como recurso; las descargas usan `blob:` solo como destino de un enlace, que la CSP no restringe. Las fuentes (IBM Plex, JetBrains Mono, Material Symbols) salen del build.
- **Caddy:** en el sitio del front (`deploy/vm/Caddyfile` y `deploy/local/Caddyfile`, incluidas las rutas públicas: landing, `/ingresar`, `/privacidad`, bundles, fuentes y favicon) pone `?Content-Security-Policy` con la misma política pero `style-src 'self' 'unsafe-inline'`. El `?` hace que solo se use si la respuesta no trae una: con el nginx del repo nunca se aplica, y protege si alguien sirve el front con otra imagen. Grafana, Jaeger, oauth2-proxy y el API conservan sus propias cabeceras.

Verificación: `tools/csp/csp.sh up|correr|down` levanta un stack desechable con el front construido detrás de los dos Caddyfiles (el de la VM con TLS interno) y un proxy de login falso que responde 202 con un correo de admin, crea un trabajo y un proyecto y recorre con Playwright en Chromium, Firefox y WebKit las páginas `/`, `/ingresar`, `/privacidad`, `/migrar`, `/migrar/proyecto`, `/historial`, `/historial/proyectos`, `/reglas`, `/metricas`, `/admin/usuarios` y los dos detalles. Falla si hay un evento `securitypolicyviolation`, un mensaje de CSP en la consola, un `<style>` sin el nonce o `'unsafe-inline'` en `script-src`. `count.js` se sirve con un doble que hace las mismas llamadas, para no contar visitas reales.

Pendiente: `require-trusted-types-for 'script'`, que necesita revisar Plotly y CodeMirror, y la misma política en CloudFront para el despliegue de AWS.

## R8. Privacidad del código enviado

El código legado lleva lógica de negocio y a veces datos reales, y queda en la base, la caché y los respaldos. Hay TLS en el borde, a Aurora (`sslMode=REQUIRED`) y a ElastiCache (`rediss://`). En AWS, Aurora y ElastiCache cifran en reposo. La caché de resultados expira a los 7 días y la de jobs a las 24 h. El código no aparece en logs ni en trazas, y el motor no hace llamadas externas.

### Retención de jobs

El API borra los jobs terminados (`done` o `failed`, incluidos los que el worker mandó a la DLQ, que quedan en `failed`) cuyo `finished_at` tiene más de `MIGRADOR_RETENCION_DIAS` días, 30 por defecto. Con cada job se van su código (`source_code` o `files_json`), su resultado (`result_json`), sus eventos de `migration_event`, su fila de `job_outbox`, su llave de idempotencia y su detalle cacheado en Valkey. Un job `queued` o `running` nunca se toca, por viejo que sea.

Quien no quiera que su código quede guardado envía `retain: false` (JSON en `POST /api/migrations`, campo de texto en `POST /api/projects`). El job se procesa igual y se borra cuando lleva `MIGRADOR_RETENCION_EFIMERA_HORAS` horas terminado, 24 por defecto, tiempo para ver y descargar el resultado. El worker lee el código de la base, así que no se puede evitar guardarlo mientras se procesa.

La purga corre en un hilo del API cada `MIGRADOR_RETENCION_INTERVALO_MIN` minutos. Trabaja en lotes de `MIGRADOR_RETENCION_LOTE` jobs, cada uno en su propia transacción corta: bloquea los candidatos con `FOR UPDATE SKIP LOCKED`, los borra solo si siguen terminados y luego borra lo que cuelga de ellos. Por pasada hace como mucho `MIGRADOR_RETENCION_MAX_LOTES` lotes; lo que sobre queda para la siguiente. Varias réplicas del API pueden correrla a la vez sin pisarse. Cada pasada que borra algo deja una línea `Retencion de jobs: N migraciones y M proyectos purgados` y suma a `migrador_retention_purged_total{kind}`; los fallos de base suman a `migrador_retention_errors_total` y se reintentan en la siguiente pasada. `MIGRADOR_RETENCION_ACTIVA=false` o `MIGRADOR_RETENCION_DIAS=0` la apagan y los jobs se guardan sin límite.

La purga no toca la auditoría. Los eventos `user_registered` y `role_changed` son líneas de log con el correo en HMAC (ver [R13](#r13-telemetría-hacia-grafana-cloud)) y viven en Loki con su propia retención; `app_user` no se borra; la línea de la purga solo lleva conteos, ni ids ni dueños. Tampoco toca la caché de resultados por contenido (`migrador:result:*`), que vence sola a los 7 días, ni los respaldos de la base, que guardan copias hasta que rotan.

Pendiente: cifrado en reposo on-premise, TLS entre servicios dentro de la red Docker y la casilla de "no guardar" en el front.

## R9. Subida de proyectos en zip

Un zip puede ser una bomba de compresión, mentir en sus tamaños, traer rutas `../` o absolutas (zip slip), symlinks, entradas cifradas o miles de archivos. El zip nunca toca el disco: `MultipartForm` separa el cuerpo con un parser acotado (8 partes, campos conocidos, sin repetidos) y `ProjectArchiveReader` lo lee en memoria desde el directorio central, sin `ZipFile`:

- Más de 5 MiB da 413; más de 200 entradas, zip64, varios volúmenes o métodos distintos de stored o deflate dan 400, antes de descomprimir.
- Cada entrada se revisa antes: cifrado, symlink, rutas absolutas o con `\`, `:`, `..`, controles C0 y C1, marcas bidireccionales, nombres reservados de Windows, más de 255 caracteres u 8 niveles. Rutas repetidas tras normalizar a NFC sin distinguir mayúsculas dan `zip_duplicate`.
- `Inflater` cuenta los bytes reales producidos y consumidos, no los declarados. Aborta si la razón pasa de 100, si el total pasa de 20 MiB o un archivo de 64 KiB. Verifica CRC-32 y que no sobren bytes.
- Controles en el contenido dan `zip_control_chars`: sin esa regla, Jackson escribía cada control como `\u00XX` y 200 archivos podían ocupar más de 300 MB de heap. Marcas bidireccionales dan `zip_bidi` (Trojan Source, CVE-2021-42574). `POST /api/migrations` aplica las mismas dos reglas al campo `code`.
- Las fuentes aceptadas suman hasta 8 MiB y `files_json` se escribe con un `Writer` acotado (techo de 24 MiB).
- Solo se traducen las extensiones del lenguaje de origen. Los archivos de datos (`.csv`, `.txt`, `.dat`, `.json`, por ejemplo los que el programa abre con `ASSIGN TO`) se guardan tal cual si son texto UTF-8 sin controles (salvo tab, salto de línea, retorno y salto de página), de hasta 256 KiB cada uno y 1 MiB entre todos; no se traducen ni los ve el motor como código. Lo demás, incluidos binarios y datos que no cumplan esas reglas, se registra como ignorado sin guardar contenido y no rechaza el zip.
- La descarga trae el código generado, los fuentes originales en `legacy/` con su ruta original y los archivos de datos en su ruta original desde la raíz del proyecto, que es el directorio donde se corre el comando del README. Si una ruta ya la ocupa el código generado, gana el generado.

Los errores nombran la entrada saneada y el límite, nunca el contenido. `projectName` admite `^[A-Za-z0-9._-]{1,60}$`. El worker nunca ve el zip, solo la lista validada; al descargar, `ProjectZipWriter` descarta rutas inseguras aunque vengan del worker. `ProjectArchiveReaderTest` y `ArchiveHardeningTest` cubren cada caso con zips armados en la prueba.

Pendiente: el límite de 6 MiB vale para todas las rutas; lo ideal es uno por ruta en el proxy.

## R10. Login abierto con Google

Cualquier cuenta de Google puede entrar (`--email-domain=*`) y su primer acceso la registra con `MIGRADOR_DEFAULT_ROLE`, para que los evaluadores no tengan que dar su correo antes. El riesgo es consumo de recursos de la VM gratuita y ruido, no acceso a datos ajenos.

El login no es una frontera de seguridad: con registro abierto, autenticado solo significa "tiene cuenta de Google". La frontera está en el servidor: aislamiento por dueño en SQL, roles revisados en cada petición, topes del motor y la regla de que el API solo cree la identidad que pone el proxy. Ocultar botones en el front es comodidad.

- Cada creación cobra del cupo de la IP y del correo: rotar IPs no sirve para una cuenta y muchas cuentas desde una IP chocan con su cupo.
- `scope=all` exige `auditor` o `admin` y usa métodos de repositorio separados, nunca un `owner` nulo.
- `MIGRADOR_DEFAULT_ROLE=auditor` deja entrar a mirar sin crear. `admin` no puede ser el rol por defecto.
- Sesión de 8 h, scopes mínimos, `--trusted-proxy-ip` y `--whitelist-domain`.
- Los scopes son solo `openid email profile`. La URL de login lleva además `access_type=offline`, que no es un scope: el proveedor `google` de oauth2-proxy lo pone siempre en su URL por omisión para recibir un refresh token. Se deja porque `L2M_ID_TOKEN=true` lo necesita: el ID token de Google vence a la hora y la cookie dura 8 h, y con `OAUTH2_PROXY_COOKIE_REFRESH` oauth2-proxy lo renueva con ese refresh token; sin él, el API respondería 401 a la hora de entrar ([token firmado del proxy](autenticacion.md#token-firmado-del-proxy)). El refresh token viaja cifrado dentro de la cookie de sesión con `OAUTH2_PROXY_COOKIE_SECRET`, no se guarda en el servidor y `--pass-access-token=false` no lo reenvía.
- `last_seen_at` se escribe como máximo cada 5 minutos y la caché de roles tiene tope de 10 000.

Si aparece abuso: cerrar el registro por dominio o lista de correos, rol por defecto `auditor`, y cupo diario por dueño. Hoy una cuenta se bloquea bajándola a `auditor`.

## R11. Tráfico cifrado hoy, descifrado mañana

Un atacante puede grabar hoy el tráfico TLS y descifrarlo cuando exista un computador cuántico capaz de romper el intercambio con curvas elípticas.

Caddy 2.11 (`caddy:2.11-alpine`) negocia X25519MLKEM768, un intercambio híbrido de X25519 con ML-KEM-768 (FIPS 203): habría que romper los dos. En `deploy/vm/Caddyfile` las curvas están fijadas (`curves x25519mlkem768 x25519`); X25519 queda solo para clientes sin ML-KEM.

```bash
make pq-check
make pq-check HOST=127.0.0.1:18443
```

`tools/pq/check.sh` usa OpenSSL 3.5 (en un contenedor si el sistema no lo trae) y falla si no se negocia `X25519MLKEM768`. En el navegador, DevTools, pestaña Security.

| Tramo | Estado |
| --- | --- |
| Navegador a Caddy | Intercambio híbrido post-cuántico |
| Certificado y firma | Clásicos; las CA públicas aún no emiten ML-DSA, y la firma solo debe resistir durante el handshake |
| Caddy, front y API | HTTP dentro de la red Docker de la VM |
| API y worker a MySQL y Valkey | TLS clásico; Java 21 y los clientes actuales no ofrecen ML-KEM |

## R12. Inyección en correos

Los [correos](correos.md) llevan datos del usuario: su nombre de Google, su correo y el nombre del proyecto. Un nombre como `"><img onerror=...>` o `Nómina\r\nBcc: victima@...` podría inyectar marcado o cabeceras en el correo que reciben los administradores, las cuentas con más permisos.

- Plantillas Qute con escape HTML automático; solo los tokens de `tema.properties`, que no vienen del usuario, usan `.raw`.
- `MailText.singleLine` quita controles, separadores Unicode, ancho cero y marcas bidireccionales, y recorta (nombre 80, proyecto 60, asunto 150).
- El asunto viaja como campo JSON de la API de Mailtrap, no como cabecera SMTP.
- Los enlaces no llevan datos del usuario; `DOMAIN` se valida al arrancar y el id con `^[A-Za-z0-9-]{1,40}$`.
- `anonymous` nunca recibe correo, y los logs solo guardan `kind` y un hash de la llave del evento.
- En la VM (`deploy/vm`), el API es el único servicio de la aplicación con salida a internet, por la red `egress`.
- `MailRendererTest` prueba `<script>`, `"><img onerror>`, `\r\nBcc:` y `U+202E` en nombre y proyecto.

Pendiente: apagar el open tracking de Mailtrap, que inserta un píxel remoto. Un usuario puede llamarse "Soporte Legacy2Modern"; por eso el correo muestra siempre la dirección real.

## R13. Telemetría hacia Grafana Cloud

Alloy envía métricas, trazas y logs a un tercero. Configuración en [Observabilidad](observabilidad.md).

Para leer los logs se descartó el socket de Docker: montarlo con `:ro` protege el archivo, no la API que hay detrás, y con él Alloy podría crear un contenedor privilegiado con `/` del host montado. Alloy lee en cambio `/var/lib/docker/containers` en solo lectura, sin poder crear, parar ni inspeccionar contenedores. Corre como uid 0, porque los archivos son de root con permisos 0640, pero con `cap_drop: [ALL]`, `no-new-privileges` y sistema de archivos de solo lectura.

Ese directorio también tiene los logs de otros proyectos y los `config.v2.json` con las variables de entorno, secretos incluidos, de todos los contenedores. Alloy puede leerlos aunque no los envíe; por eso la imagen va fijada por digest y en la VM no publica puertos. Solo pasan las líneas cuyo `com.docker.compose.project` (opción `labels` del driver) es `L2M_COMPOSE_PROJECT`; el resto se cuenta en `loki_process_dropped_lines_total{reason="contenedor_ajeno"}`. Con `L2M_LOGS_OTLP=true` el API y el worker mandan sus logs por OTLP y Alloy descarta sus archivos ([Logs por OTLP](observabilidad.md#logs-por-otlp-desde-el-api-y-el-worker)); el montaje sigue para los servicios de terceros, así que el riesgo de leer `config.v2.json` no cambia todavía.

Antes de exportar, Alloy enmascara correos (también `%40`), credenciales en URL (`://usuario:clave@`), `Bearer`, `token=`, `password=`, `secret=`, `api_key=` y tokens `glc_`. De las trazas borra `client.address`, `user_agent.original`, `url.query`, `enduser.id`, `host.name` y `process.command_args`, y reemplaza el `status.message` de los spans de error del worker, que puede citar identificadores del código migrado; lo mismo hace con el campo `error` de "traducción fallida" y "proyecto fallido" en los logs. El código fuente no viaja: no se registra y el SQL de las trazas va con `?`.

Caddy registra cada acceso en JSON con la IP recortada a /24 (IPv4) o /48 (IPv6) y sin cookies, `Authorization`, cabeceras `X-Forwarded-For`/`X-Real-Ip` ni query strings, y esas líneas viajan por Alloy a Loki con la retención del plan (14 días); el detalle está en [Registro de accesos de Caddy](observabilidad.md#registro-de-accesos-de-caddy) y el aviso al público en `/privacidad`.

Los dashboards compartidos sin login (`l2m-publico` y las copias `l2m-publico-*`) solo muestran agregados: conteos, tasas, latencias, clases de estado y rutas con plantilla. No tienen paneles de logs, trazas, redes /24, User-Agent ni rutas crudas, y `importar.sh --ocultar-publicos` apaga las copias; ver [Copias públicas](observabilidad.md#copias-públicas).

El token de Grafana Cloud vive en `.env` (600) y en el entorno de Alloy, y solo escribe: con él la API de `grafana.com` responde 403. En la VM, Alloy es el segundo contenedor con salida a internet (red `egress`), junto al API.

La auditoría de `UserDirectory` (`user_registered`, `role_changed`) no escribe correos: escribe `email:` y los primeros 12 hex de un HMAC-SHA256 del correo normalizado (minúsculas, sin espacios) con la clave `AUDIT_HASH_KEY` (`AuditHasher`). El mismo correo da siempre el mismo valor, así que los eventos de una cuenta se pueden seguir en Loki, pero sin la clave no se puede probar un diccionario de correos contra el hash. `anonymous` y `ADMIN_EMAILS` quedan tal cual. Para saber a quién corresponde un hash, quien tenga la clave calcula el de un correo concreto y compara. La máscara `[email]` de Alloy sigue como segunda barrera.

| Perfil | `AUDIT_HASH_KEY` |
| --- | --- |
| `dev` y `test` | Clave fija de desarrollo si no se define |
| Compose local | `l2m-local-dev-audit-key-no-usar-en-prod` si no se define |
| `prod` sin la variable | Arranca con una clave aleatoria por proceso y un `WARN` al iniciar: los hashes no se correlacionan entre reinicios, pero no se filtra nada |
| Cualquiera, con menos de 32 caracteres | No arranca (`IllegalStateException`) |

`deploy/vm` pasa `AUDIT_HASH_KEY` al API y `preparar.sh` la genera con `openssl rand -hex 32` si falta. Pendiente: retención explícita en Grafana Cloud (el plan gratuito guarda 14 días).

## R14. URLs de repos públicos

Evaluado y no implementado. Hoy el usuario solo elige del [catálogo fijo](corpus.md#catálogo-de-repos-públicos): nada se descarga en tiempo de ejecución y el worker no tiene salida a internet. Esta sección deja el modelo de amenazas y el diseño que tendría que cumplir una versión que acepte un repo público, para no improvisarlo si se retoma.

### Amenazas

| Amenaza | Ejemplo |
| --- | --- |
| SSRF a la red interna | `http://mysql:3306`, `http://<IP interna>`, `http://valkey:6379` con un cuerpo que Valkey interprete como comandos |
| SSRF a metadatos de la nube | `169.254.169.254`, `metadata.google.internal`, `fd00:ec2::254`; con credenciales temporales de la VM o de la tarea |
| Evasión del filtro de host | `github.com@evil.tld`, `codeload.github.com.evil.tld`, IP en decimal u octal (`2852039166`, `0251.0376.0251.0376`), IPv6 mapeada (`::ffff:169.254.169.254`), mayúsculas, punto final, puntos Unicode |
| DNS rebinding | El nombre resuelve a una IP pública al validar y a una privada al conectar |
| Redirecciones | Una respuesta `302` hacia una dirección interna después de pasar el filtro |
| Agotar recursos | Tar de gigas, bomba gzip (razón 1000:1), millones de entradas, descarga lenta que retiene conexiones, ráfaga de descargas |
| Tar malicioso | Rutas `../` o absolutas, symlinks, hardlinks, dispositivos, nombres con controles o marcas bidireccionales |
| Contenido sin licencia | Código propietario filtrado en un repo público, o un repo sin `LICENSE`, que el servicio copia, guarda y transforma |
| Abuso del servicio | Usar el API como proxy anónimo hacia GitHub hasta agotar el cupo de la IP del servidor |

### Diseño seguro

1. **El usuario no escribe una URL.** Envía `owner/repo` y un commit de 40 hex, validados con `^[A-Za-z0-9-]{1,39}/[A-Za-z0-9._-]{1,100}$` y `^[0-9a-f]{40}$`. El servidor arma siempre `https://codeload.github.com/<owner>/<repo>/tar.gz/<commit>`: el host, el esquema y el puerto son constantes, así que no hay parser de URL que engañar. Una rama o tag se rechaza; el commit fijo hace el resultado reproducible y cacheable.
2. **Un descargador aparte.** Un proceso propio, en una red con salida a internet y sin acceso a la red `app`: no alcanza MySQL, Valkey ni el API por la red. El API le pide `(repo, commit)` y recibe el árbol ya validado. El worker sigue sin salida.
3. **Solo `codeload.github.com`, con la IP fijada.** El descargador resuelve el nombre una vez, descarta la respuesta si alguna IP cae en loopback, privadas RFC 1918, CGNAT `100.64.0.0/10`, link-local `169.254.0.0/16` y `fe80::/10`, ULA `fc00::/7`, `0.0.0.0/8`, multicast, reservadas, `::ffff:0:0/96` o `64:ff9b::/96`, y conecta a esa IP con SNI y `Host` de `codeload.github.com`, verificando el certificado. Mejor aún, exige que la IP esté en los rangos `web` de `https://api.github.com/meta`, cacheados. Sin seguir redirecciones: cualquier `3xx` es error. Sin variables `HTTP_PROXY`. Como segunda barrera, la red del contenedor solo permite salida TCP 443 y bloquea `169.254.169.254`.
4. **Topes antes de traducir, contando bytes reales.** Conexión 5 s y descarga 30 s en total, con velocidad mínima; 5 MiB comprimidos (si `Content-Length` es mayor, se corta sin leer); gunzip en flujo con 20 MiB descomprimidos y razón máxima de 100; en el tar solo archivos regulares, sin enlaces, dispositivos ni rutas absolutas o con `..`, hasta 8 niveles y 255 caracteres; solo las extensiones del lenguaje de origen, hasta 100 archivos con 64 KiB y 5000 líneas en total, los mismos topes que valida el catálogo (`worker/src/repo_samples.rs`). Las mismas reglas de controles y marcas bidireccionales de [R9](#r9-subida-de-proyectos-en-zip). Lo descargado nunca toca el disco.
5. **Licencia antes de guardar nada.** `GET https://api.github.com/repos/<owner>/<repo>/license?ref=<commit>` (host también fijo) y un SPDX en lista blanca: MIT, Apache-2.0, BSD-2-Clause, BSD-3-Clause, ISC, MPL-2.0, LGPL, GPL-2.0, GPL-3.0, CC-BY-4.0 y similares. `NOASSERTION`, sin licencia o repo privado se rechazan. El job guarda repo, commit y licencia, y la interfaz los muestra como hoy el catálogo.
6. **Cupo propio.** Bucket aparte en Valkey de pocas descargas por hora por dueño, semáforo de 2 descargas simultáneas y caché por `(repo, commit)` para no volver a bajar lo mismo. Un `GITHUB_TOKEN` sin permisos sube el cupo de la API de 60 a 5000 por hora.
7. **Pruebas.** Clasificador de IPs con cada codificación y rango, redirecciones rechazadas contra un servidor TLS falso, rebinding con un resolvedor falso, tars armados (bomba, enlaces, `..`, miles de entradas) y licencias fuera de la lista.

### Decisión

No se implementa por ahora; el catálogo fijo se queda. Razones:

- Un repo descargado tendría los topes de un proyecto del catálogo (100 archivos con 64 KiB y 5000 líneas en total, `worker/src/repo_samples.rs`), que dejan fuera a la mayoría de los repos reales. Del corpus, solo 6 proyectos cupieron y dieron `ok`; los demás se habrían rechazado después de descargarlos. El modo proyecto del motor admite más (200 archivos de hasta 64 KiB y 5000 líneas cada uno y 20 MiB en total, `worker/src/engine/project/mod.rs`), pero esa es la vía de la subida de zip.
- Hace falta un componente nuevo con salida a internet, que agranda la superficie de ataque, para un caso que la subida de zip ([R9](#r9-subida-de-proyectos-en-zip)) ya cubre: quien tenga el código lo baja y lo sube.
- La licencia SPDX de GitHub describe el repo, no cada archivo; un repo MIT puede traer carpetas con otra licencia. Hoy esa revisión la hace una persona al armar el catálogo.

Se retoma si los límites del motor crecen lo suficiente para proyectos reales o si aparece demanda concreta; en ese caso se implementa el diseño de arriba completo, no por partes.

## R15. Correos a la vista de los administradores

Cualquier admin ve la lista de usuarios, y el rol `admin` se puede dar desde la misma página. Con el correo completo en cada fila, un admin promovido, una sesión robada o una captura de pantalla filtran la lista de cuentas. Las cifras de actividad y el estado del [recorrido guiado](recorrido.md) que ahora trae la lista hacen más útil esa página, y por eso más valiosa.

- **Ofuscado en el servidor.** `GET /api/users` nunca manda el correo completo: `ana@example.com` sale como `an•••@ex•••.com`. Ofuscarlo en el front se descartó porque el correo seguiría en la respuesta y se ve en DevTools.
- **También en el historial.** Con `scope=all`, la lista y el detalle de migraciones y proyectos traen `owner` ofuscado (incluso el propio), `ownerName` y `ownerSelf`. Ese detalle ya no se cachea en Valkey, porque `ownerSelf` depende de quien mira. Ningún otro endpoint devuelve correos de terceros.
- **Revelado restringido.** Solo un admin que además está en `ADMIN_EMAILS` puede pedir un correo con `POST /api/users/{id}/reveal`. Otro admin recibe 403 `reveal_forbidden`. `/api/me` dice si se puede (`revealEmails`) y el front muestra el botón solo entonces. Cada admin tiene un cupo de 20 revelados por hora (`REVEAL_RATE_LIMIT_PER_HOUR`); al pasarlo, 429 `rate_limited`, así que recorrer la lista entera lleva horas y deja rastro.
- **Auditado.** Cada revelado queda en la tabla `email_reveal` (quién, a quién y cuándo), en el log `audit email_revealed actor=email:<hash> user=email:<hash>` con el HMAC de [R13](#r13-telemetría-hacia-grafana-cloud) y en `migrador_users_revealed_total`. Un pico en la métrica es la señal de que alguien está recorriendo la lista.
- **Búsqueda limitada.** Un admin sin `revealEmails` solo busca por nombre. Si `q` buscara también en el correo, bastaría probar prefijos para reconstruirlo.
- **Sin correo en las URLs.** El cambio de rol y el revelado usan el `public_id` (UUID), no el correo, así que las trazas y los logs de acceso ya no lo llevan en la ruta.
- **Sin rastro en el navegador.** El correo revelado vive solo en memoria mientras la página está abierta, nunca en `localStorage` ni `sessionStorage`, y la respuesta va con `Cache-Control: private, no-store`.
- **Cifras, no personas.** El resumen del recorrido (`GET /api/journeys/tour/{key}/summary`) solo devuelve conteos. Los eventos del embudo se guardan sin correo y con la hora truncada, para que no se puedan cruzar con el estado por usuario, que existe solo para no repetir el recorrido. La [encuesta CES](contrato.md#encuesta-ces) sigue la misma regla: `survey_response` no guarda correo, `public_id` ni id del trabajo, solo el día y un contexto grueso (lenguajes, tipo, caché, duración en cuatro tramos, versión del motor), y `user_journey` solo recuerda cuándo se ofreció para no repetirla antes de 30 días. El resumen no da cifras con menos de 5 respuestas, ni de un par de lenguajes con menos de 5 propias, y muestra los comentarios sin dato de quién los escribió. Con tan pocos usuarios, un puntaje con su fecha exacta y su par de lenguajes señalaría a alguien. Riesgo aceptado: el texto libre de un comentario puede traer un nombre o un dato que identifique; solo un admin lo lee y no se exporta a Grafana Cloud.

Riesgo aceptado, temporal: si el CD revierte la imagen a la 1.2.x, esa versión vuelve a mostrar `owner` en claro con `scope=all` y la lista de usuarios con correos completos. Dura lo que dure la reversión; la base no guarda nada distinto.

Riesgo aceptado: un admin cualquiera ve la actividad de cada usuario (cuántas migraciones, cuántas fallaron, cuándo fue la última) con el nombre de Google, que a veces basta para identificar a alguien. Se acepta porque es lo que necesita para administrar cuentas y detectar abuso ([R10](#r10-login-abierto-con-google)). Lo explica `/privacidad`, en "Qué ve un administrador".

Pendiente: una alerta sobre `migrador_users_revealed_total` y una retención explícita para `email_reveal`, que hoy no se purga.
