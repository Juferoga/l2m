# Correos transaccionales

Dos correos en HTML, con versión en texto plano, enviados por la API de Mailtrap:

| Correo | Cuándo | A quién |
| --- | --- | --- |
| Nuevo usuario registrado | Una cuenta de Google entra por primera vez y se crea su fila en `app_user` | Cada correo de `ADMIN_EMAILS`, menos el propio usuario |
| Proyecto listo o fallido | Un `project_job` termina en `done` o `failed` | El dueño, si es un correo autenticado; nunca `anonymous` |

Los jobs de archivo suelto no mandan correo.

## Outbox propio

Enviar dentro de la petición tiene el problema del *dual write* (ver [robustez](robustez.md)): si Mailtrap está lento la petición espera, si el proceso muere tras el `COMMIT` el correo se pierde y un reintento a ciegas lo duplica. Por eso hay una tabla `mail_outbox` (Flyway `V9`) y un hilo `migrador-mail` aparte de la cola de jobs, porque un envío HTTP es mucho más lento que un `XADD`.

[![Secuencia del outbox de correos: API, worker, MySQL, hilo migrador-mail y Mailtrap](diagramas/secuencia-correos.svg)](diagramas/secuencia-correos.svg)

Fuente editable: [`secuencia-correos.drawio`](diagramas/secuencia-correos.drawio).

Cada fila pendiente termina en uno de estos estados:

| Condición | Estado |
| --- | --- |
| Destinatario inválido o `anonymous` | `dropped` (`invalid_recipient`) |
| El usuario o el proyecto ya no existe | `dropped` (`missing_source`) |
| `MAIL_ENABLED=false` o sin token | `skipped`, con vista previa si hay carpeta |
| Enviados hoy ≥ `MAIL_DAILY_CAP` | `dropped` (`daily_cap`) |
| Mailtrap 2xx | `sent`, con `message_id` |
| 5xx, 429 o error de red | `pending`, `attempts+1` y backoff |
| Otro 4xx o `MAIL_MAX_ATTEMPTS` agotado | `failed` |

### Por qué los proyectos usan un relevo

El registro de usuario lo hace el API, así que el correo entra en la misma transacción que el `INSERT` en `app_user` (prueba `aFailingMailInsertRollsBackTheNewUser`).

El cierre de un proyecto lo escribe el worker. Un `TRIGGER` sobre `project_job` falla en MySQL 8.4 con binlog y sin `SUPER` (`ERROR 1419`) salvo con `log_bin_trust_function_creators`, frágil en HeatWave y en Flyway. La fila terminada de `project_job` ya es un registro durable del evento: el relevo la copia al outbox con `INSERT ... SELECT ... WHERE NOT EXISTS`, protegido por la llave única `event_key`. Si el API estaba caído, el correo se encola al volver, siempre que el proyecto sea posterior a V9 y esté dentro de `MAIL_PROJECT_LOOKBACK_HOURS`. Cuesta hasta 2 s de latencia.

## Idempotencia

- `event_key` única: `user:<sha256(correo)[0..32]>:<sha256(admin)[0..16]>` por usuario y administrador, y `project:<id>` por proyecto (el *fencing* del worker garantiza que termina una sola vez).
- `MailOutboxRepository.enqueue` devuelve `false` ante la llave duplicada sin abortar la transacción del registro.
- Solo se procesan filas `pending`. `FOR UPDATE SKIP LOCKED` evita que dos réplicas tomen la misma.
- Entre el `200` de Mailtrap y el `COMMIT` queda una ventana de milisegundos: si el proceso muere ahí, el correo sale dos veces. Mailtrap no ofrece llave de idempotencia, así que la garantía es "al menos una vez".
- Las filas terminadas se guardan 30 días (`MAIL_RETENTION_DAYS`), más que la ventana del relevo, para no reencolar un proyecto ya avisado.

## Límites de Mailtrap

| Límite | Plan gratis | Legacy2Modern |
| --- | --- | --- |
| Diario | 150 | `MAIL_DAILY_CAP`, 100 por día UTC |
| Mensual | 4.000 | 100 × 31 = 3.100 |

Pasado el tope, el correo se descarta (`dropped`, `daily_cap`) en vez de aplazarse: un aviso de hace dos días no sirve. El margen de 50 cubre el conteo aproximado entre réplicas. Alerta sugerida: `increase(migrador_mail_dropped_total{reason="daily_cap"}[1d]) > 0`.

## Métricas

`migrador_mail_sent_total`, `migrador_mail_failed_total` (`outcome="retry"|"gave_up"`), `migrador_mail_dropped_total` (por `reason`), `migrador_mail_enqueued_total` (filas del relevo) y el gauge `migrador_mail_pending`. `kind` es `user_registered` o `project_result`.

## Privacidad

- El correo de usuario lleva correo, nombre de Google, rol y fecha. El de proyecto, nombre y cifras del reporte; nunca código, rutas ni el error técnico.
- Los logs registran `kind` y `evento=<12 hex del sha256 de la llave>`, nunca el correo ni el asunto. Los errores de Mailtrap se guardan como `HTTP <código>`.
- La tabla guarda el destinatario hasta 30 días después de terminada la fila.
- La cuenta de Mailtrap tiene *open tracking* activo en `juferoga.pro`, que agrega un píxel remoto. Conviene apagarlo en *Sending Domains → Tracking settings*. *Click tracking* está apagado.
- `juferoga.pro` está verificado con DKIM (`rwmt1`, `rwmt2`), DMARC y el CNAME de retorno.

## Seguridad de las plantillas

Detalle en [seguridad](seguridad.md#r12-inyección-en-correos).

- Qute escapa todo `{d.*}` en las plantillas `.html`. Solo los tokens del tema usan `.raw`.
- `MailText.singleLine` quita controles, separadores Unicode y marcas bidi, colapsa espacios y recorta (nombre 80, proyecto 60, asunto 150). `MailText.subject` vuelve a limpiar el asunto, que viaja en JSON y no como cabecera SMTP.
- Los enlaces usan `DOMAIN`, validado al arrancar, y el id del proyecto, validado con `^[A-Za-z0-9-]{1,40}$`.
- `MailRendererTest` prueba con `<script>`, `"><img src=x onerror=...>`, `\r\nBcc:` y `U+202E`.

## Diseño

Sigue la dirección "Monolito" de `front/DESIGN.md`: tablas `role="presentation"`, CSS en línea, 600 px y una columna (las cifras se apilan bajo 620 px). El isotipo va como PNG adjunto inline (`cid:l2m-isotipo`), sin imágenes remotas ni `data:`. Hay modo oscuro con `prefers-color-scheme`; si el cliente lo ignora, quedan los colores claros en línea. El color se reserva para estados: verde `#2f6b4f`, rojo `#a4332b` y ámbar `#8a5a12`. No se cargan fuentes remotas. El pie lleva la firma del autor con enlaces de texto; las redes salen de `autor_redes` y cada URL se valida al arrancar.

Los textos están en `api/src/main/resources/templates/mail/mensajes.properties`, los colores y fuentes en `tema.properties`, la estructura común en `base.html` y cada cuerpo en `usuario-nuevo.*` y `proyecto.*`.

## Vistas previas

Generadas con datos ficticios: [usuario nuevo](correos/usuario-nuevo.html), [proyecto listo](correos/proyecto-listo.html) y [proyecto fallido](correos/proyecto-fallido.html), cada una con su `.txt` (la primera línea es el asunto). Para regenerarlas:

```bash
cd api
JAVA_HOME=/opt/homebrew/opt/openjdk@21 ./mvnw test -Dtest=MailPreviewsTest -Dmail.previews=../docs/contenido/correos
```

Con la aplicación corriendo y el envío apagado, `MAIL_PREVIEW_DIR=/ruta` escribe ahí cada correo que se habría enviado.

## Variables

| Variable | Defecto | Uso |
| --- | --- | --- |
| `MAILTRAP_API_TOKEN` | vacío | Sin él no se envía nada |
| `MAIL_ENABLED` | `true` (`false` en el compose local) | `false` deja las filas en `skipped` |
| `MAIL_FROM` | `Legacy2Modern <no-reply@juferoga.pro>` | Dominio verificado en Mailtrap |
| `MAIL_DAILY_CAP` | `100` | Tope por día UTC |
| `MAIL_PREVIEW_DIR` | vacío | Vistas previas con el envío apagado |
| `DOMAIN` | `localhost` (`MIGRADOR_HOST` en `deploy/vm`) | Base de los enlaces |
| `MAIL_MAX_ATTEMPTS` | `10` | Backoff de 2 s, 4 s, 8 s… hasta 15 min |
| `MAIL_PROJECT_LOOKBACK_HOURS` | `168` | Ventana del relevo |
| `MAIL_RETENTION_DAYS` | `30` | Retención de filas terminadas |
| `MAIL_AUTHOR_URL` | `https://juferoga.pro/?view=visual` | Enlace del portafolio en la firma |
| `MAIL_ENDPOINT` | `https://send.api.mailtrap.io/api/send` | Solo para pruebas |

En `deploy/vm`, `preparar.sh` copia a `.env` las variables de correo que existan en `~/.config/l2m/secrets.env`; ninguna es obligatoria. La red `app` no tiene salida, así que el API se une también a la red `egress` para llegar a Mailtrap.

## Pruebas

| Prueba | Qué cubre |
| --- | --- |
| `MailPublisherTest` | Encolado transaccional y rollback, relevo (solo `done`/`failed`, nunca `anonymous`, una vez), reintentos, errores permanentes, idempotencia, tope diario, envío apagado, vistas previas y limpieza |
| `MailRendererTest` | Contenido, escape HTML hostil, asunto sin CR/LF, recorte y restricciones de cliente de correo |
| `MailtrapClientTest` | JSON, códigos reintentables y definitivos, `DOMAIN` hostil |
| `MailOutboxMysqlTest` | Con `TEST_MYSQL_URL`: el SQL del relevo y del registro sobre MySQL 8.4 real |
