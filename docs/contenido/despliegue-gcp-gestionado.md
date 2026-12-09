# Google Cloud gestionado

Diseño de la misma pila sobre servicios administrados de Google Cloud, al nivel de [AWS](despliegue-cloud-aws.md). Terraform en `infra/gcp-gestionado/`. Pasa `terraform validate`, `tflint` y `trivy config`; no se ha aplicado en una cuenta real. Producción sigue en la [VM de Compute Engine](despliegue-gcp.md) y no cambia con este diseño.

[![Arquitectura de Legacy2Modern en Google Cloud con servicios administrados](arquitectura-gcp-gestionado.svg)](arquitectura-gcp-gestionado.svg)

Fuente editable: [`arquitectura-gcp-gestionado.drawio`](arquitectura-gcp-gestionado.drawio).

## Servicios

| Servicio | Archivo | Configuración |
| --- | --- | --- |
| Cloud Load Balancing | `edge.tf` | Balanceador de aplicaciones externo global (`EXTERNAL_MANAGED`), una IP anycast, certificado administrado por Google, política TLS `MODERN` (TLS 1.2 como mínimo) y redirección de HTTP a HTTPS. El backend es un NEG serverless que apunta al servicio `app`, con cabeceras HSTS y `nosniff` |
| Cloud Armor | `edge.tf` | Límite de `POST /api/migrations` (300 por IP cada 5 min), protocolo y escáneres conocidos en bloqueo, firma `cve-canary` para Log4Shell. SQLi, XSS y RCE en vista previa: el cuerpo legítimo trae SQL embebido y etiquetas `<script>` |
| Cloud Run `app` | `run.tf` | Un servicio con cinco contenedores: Caddy (ingreso), oauth2-proxy, front, API y Alloy. 1,5 vCPU y 1,875 GiB por instancia, CPU siempre asignada, de 2 a 10 instancias, ingreso solo desde el balanceador |
| Cloud Run worker pool | `run.tf` | Worker y Alloy, 0,7 vCPU y 1,25 GiB por instancia, 2 instancias fijas, sin endpoint HTTP, comprobaciones de arranque y de vida sobre `:9091/metrics` |
| Cloud SQL para MySQL 8.4 | `data.tf` | Enterprise, `db-custom-1-3840`, alta disponibilidad regional, IP privada, TLS obligatorio, 10 GB SSD con crecimiento automático, respaldo diario 7 días y registro binario 7 días (PITR) |
| Memorystore for Valkey | `data.tf` | Valkey 9.0, nodo `CUSTOM_PICO` (1,25 GB), modo sin clúster, 1 réplica en otra zona, sin persistencia, endpoint de Private Service Connect |
| Secret Manager | `data.tf`, `iam.tf` | Siete secretos y la configuración de Alloy. Cada cuenta de servicio lee solo los suyos |
| Artifact Registry | `data.tf` | Repositorio Docker con etiquetas inmutables y limpieza a los 90 días; guarda las imágenes propias y los sidecars |
| VPC | `network.tf` | Subred regional para Direct VPC egress, rango reservado para el acceso privado a Cloud SQL, política de PSC para Memorystore, firewall de salida que solo deja 3306 y 6379 hacia la subred y el rango de Cloud SQL, registros de flujo |
| Cloud Logging y Monitoring | `observability.tf` | Logs de Cloud Run y del balanceador sin configuración; alertas de 5xx, CPU y disco de Cloud SQL y memoria de Valkey al correo de `alert_email` |

## Red y permisos

- Cloud SQL solo tiene IP privada, por acceso privado a servicios, y exige TLS (`ENCRYPTED_ONLY`). Memorystore entra por Private Service Connect con un endpoint en la subred de Cloud Run, que no cobra hora. Cloud Run llega a los dos con Direct VPC egress y `PRIVATE_RANGES_ONLY`: lo que no es privado (el JWKS de Google, Mailtrap, Grafana Cloud) sale directo por internet, así que no hace falta Cloud NAT.
- Las instancias llevan una etiqueta de red y un firewall de salida les niega todo salvo 3306 y 6379 hacia la subred y el rango de Cloud SQL. Valkey no tiene autenticación ni TLS porque el cliente del API y del worker no renueva tokens de IAM; el aislamiento es la red. Cifrar el tramo exige que ambos confíen en la CA de la instancia (pendiente).
- El servicio `app` solo acepta tráfico del balanceador (`INGRESS_TRAFFIC_INTERNAL_LOAD_BALANCER`). Tiene `allUsers` como invocador porque la autenticación no es de IAM sino de oauth2-proxy.
- Cuentas de servicio separadas. `app`: `logWriter`, `metricWriter` y `secretAccessor` sobre sus secretos. `worker`: lo mismo, sin la contraseña del usuario maestro ni la de oauth2-proxy. Ninguna toca Cloud SQL ni Memorystore por IAM.
- El worker se conecta con `migrador_worker`, un usuario distinto del `migrador` que usa el API. Terraform lo crea; tras el primer arranque del API (Flyway crea las tablas) hay que quitarle los permisos de más y dejarle `SELECT, INSERT, UPDATE` sobre `migration_job` y `migration_event`.
- Las contraseñas las genera Terraform y quedan en el estado. El estado debe ir en un bucket de Cloud Storage con cifrado y acceso restringido, nunca en el repositorio.

## Decisiones

### Worker en un pool de Cloud Run, no en GKE Autopilot

El worker consume el stream con `XREADGROUP` bloqueante: tiene que estar vivo aunque no haya trabajo, así que no escala a cero. Un servicio de Cloud Run con instancia mínima serviría, pero está pensado para peticiones y se factura más caro. Un pool de Cloud Run (worker pool, disponible de forma general desde abril de 2026) es el recurso para consumidores sin HTTP.

| Opción | Cómputo del worker al mes (2 instancias) | Qué decide |
| --- | --- | --- |
| Worker pool de Cloud Run | 49,48 USD | Sin HTTP, sin clúster. Escalado manual; el autoescalador (CREMA) existe pero no lista Redis Streams entre los disparadores verificados |
| Servicio de Cloud Run, mínimo 2, CPU siempre asignada | 79,37 USD | Exige un puerto HTTP que el worker no necesita y factura la CPU a 0,000018 USD por vCPU-s frente a 0,000011244 del pool |
| GKE Autopilot | 54,46 USD, más 73 USD de cuota de clúster | El crédito de GKE (74,40 USD) cubre un clúster por cuenta de facturación. KEDA sí trae un disparador de Redis Streams, pero hay que operar manifiestos, actualizaciones de clúster y KEDA para un proceso que usa el 9 % de un núcleo |

Cálculo con los precios de [Costos](costos.md#google-cloud-gestionado-estimación): 0,7 vCPU y 1,25 GiB por instancia, 730 h.

Por qué no hace falta escalar con la cola. Medido en [Carga](carga.md#caché-fría-escalado-por-concurrencia-del-worker): con `WORKER_CONCURRENCY=2` (el valor por omisión) un worker procesa 71 trabajos por segundo y con 8, 196; cada trabajo gasta unos 21 ms esperando a MySQL y Valkey, no calculando, y el techo lo pone MySQL (1,2 núcleos a 195 trabajos por segundo). Dos instancias con concurrencia 2 rinden hasta unos 140 trabajos por segundo (2 x 71), más de lo que aguanta Cloud SQL de 1 vCPU. Más instancias no suben el throughput; solo la base lo haría. Las cifras salen de un MySQL local, así que con Cloud SQL, a algo más de latencia por consulta, el margen es menor y habrá que repetir la medición.

Qué pasa si una instancia muere. El mensaje queda pendiente en el grupo, otro worker lo reclama con `XAUTOCLAIM` al vencer el lease y el fencing evita que el viejo guarde el resultado ([Robustez](robustez.md)). Que Cloud Run reemplace una instancia no pierde jobs.

Si algún día hace falta escalar, la ruta es subir `worker_instances` o desplegar CREMA con un disparador de Prometheus sobre `migrador_queue_depth`, que obliga a llevar esa métrica a Managed Service for Prometheus (las métricas de Cloud Monitoring tardan más de 2 minutos en estar disponibles). El umbral razonable es la cola creciendo con la base todavía holgada.

### Un solo servicio para edge, front y API

El API confía en `Remote-User` o en el ID token solo si la conexión viene de `HTTP_TRUSTED_PROXIES` ([Autenticación](autenticacion.md)). Entre servicios de Cloud Run por la red privada, el que recibe no ve la IP de quien llama (Google documenta `0.0.0.0` para las llamadas por Private Google Access), así que separar el proxy y el API en dos servicios rompe esa barrera. En un solo servicio con contenedores por `localhost` la IP del proxy es `127.0.0.1` y el contrato de cabeceras no cambia. El costo es que front, proxy y API escalan juntos; los tres salen del mismo release.

`edge/Caddyfile` es el de `deploy/vm/` sin TLS (lo termina el balanceador), sin Grafana ni Jaeger, con las rutas `/api` y `/health` hacia el API por `127.0.0.1:8081` y el resto hacia el front. Con `MIGRADOR_ID_TOKEN_ENABLED=true` el API exige el ID token de Google además de la IP.

### oauth2-proxy y no IAP

| | IAP | oauth2-proxy (elegido) |
| --- | --- | --- |
| Acceso | Roles de IAM por usuario o grupo | Cualquier cuenta de Google, como hoy |
| Rutas públicas | Se activa por backend: no hay "sesión opcional" para la landing | `@publico_front` ya separa landing, bundles y `/health` |
| 401 en `/api` | Redirige a Google; un XHR recibe una respuesta opaca | JSON 401 que el front sabe leer |
| Identidad en el API | `X-Goog-IAP-JWT-Assertion` firmado con ES256, emisor `https://cloud.google.com/iap`, audiencia por servicio | ID token RS256 de Google: ya está implementado y probado |
| Operación | Nada que parchear | Un contenedor de 128 MiB que parchear |

IAP encaja si el acceso se cierra a una organización o a una lista; con el login abierto a cualquier cuenta de Google, no. El API tendría además que verificar ES256 con otro emisor y otra audiencia. Convendría revisarlo si el producto deja de ser abierto.

### Cloud SQL, no Aurora ni MySQL en contenedor

Cloud SQL para MySQL 8.4 mantiene la misma versión que corre hoy. Enterprise (no Enterprise Plus) alcanza: el esquema tiene pocas tablas y la base se satura por `fsync` antes que por CPU. Alta disponibilidad regional duplica el cómputo (98,63 USD frente a 49,31) y es lo que justifica el cambio: conmutación automática en otra zona sin perder transacciones confirmadas. PITR usa el registro binario; los respaldos automáticos tienen 7 copias. Se usa IP privada por acceso privado a servicios porque Cloud SQL con PSC obliga a crear el endpoint y la lista de proyectos permitidos por cada instancia, sin ventaja para una sola base.

### Memorystore for Valkey

Valkey 9.0 es la última versión general de Memorystore (el repositorio prueba contra 9.2.1). Modo sin clúster: una sola base de datos y sin hash slots, así que `XREADGROUP`, `XAUTOCLAIM` y el script Lua del rate limit funcionan como en el Compose. Un nodo `CUSTOM_PICO` (1,25 GB) con una réplica en otra zona basta: Valkey no es fuente de verdad, el outbox republica lo que se pierda, y la caché de resultados dura 24 h. Sin persistencia por la misma razón.

### Artifact Registry y firmas

Cloud Run no lee de GHCR: despliega desde Artifact Registry. El flujo reutiliza el de [despliegue continuo](despliegue-continuo.md): resolver el digest en GHCR, verificar con cosign que lo firmó `images.yml` y la procedencia SLSA, copiarlo con `crane copy` o `docker buildx imagetools create` al repositorio y desplegar por esa etiqueta inmutable. Binary Authorization no se activa: pide atestaciones firmadas con una llave de KMS, un paso de firma propio que duplicaría la verificación de cosign. La verificación queda en la canalización de despliegue, igual que en la VM. Si se adopta, hay que evaluar antes su verificación de firmas de Sigstore.

### Observabilidad: Grafana Cloud para la app, Google para la plataforma

Alloy sigue como sidecar con la misma configuración (`observability/cloud/alloy/config.alloy`, montada desde Secret Manager) y manda métricas, trazas y logs de la aplicación a Grafana Cloud, donde ya están los tableros y las alertas de `observability/cloud/` y el plan gratis. Cloud Run ya manda stdout a Cloud Logging, y Cloud SQL, Memorystore y el balanceador publican sus métricas en Cloud Monitoring sin costo adicional; ahí viven las alertas de plataforma. Cambiar los tableros a Cloud Monitoring y Managed Service for Prometheus costaría reescribirlos y unos 6 USD al mes en muestras, sin ganar nada que Grafana no dé.

### Otras decisiones

- Direct VPC egress y no un conector de Serverless VPC Access: el conector son instancias propias (mínimo dos) que se pagan y se dimensionan; Direct VPC egress usa IP de la subred y no cuesta aparte.
- Balanceador global y no el regional: el global trae Cloud Armor, el certificado administrado y una IP anycast; el regional no es necesario para un solo origen.
- Cloud Run y no GKE para API y front: el API necesita 1 vCPU siempre encendida por sus hilos de outbox, correos y purga ([Robustez](robustez.md)), y Cloud Run da zonas, revisiones y reversión sin operar un clúster.

## Qué se gana y qué se pierde frente a la VM

| | VM e2-standard-2 | Gestionado |
| --- | --- | --- |
| Alta disponibilidad | Una VM en una zona; si cae, el servicio cae hasta que se recrea | Cloud SQL en dos zonas, 2 instancias de `app` y de worker, réplica de Valkey |
| Respaldos | A mano: no hay respaldo automático de MySQL | Diario con retención de 7 días y recuperación a un punto en el tiempo |
| Parches | `apt`, Docker y las imágenes a mano; el CD solo cambia las tres imágenes | Plataforma, MySQL y Valkey los parchea Google en la ventana de mantenimiento |
| Escalado | Cambiar de tipo de máquina y reiniciar | Instancias del `app` de 2 a 10 sin reiniciar; la base se cambia con corte corto |
| WAF y DDoS | Caddy y fail2ban | Cloud Armor y el balanceador absorben el tráfico antes de la VPC |
| Costo | 58 a 60 USD al mes | 403 USD al mes en el mínimo; 224 en pruebas ([Costos](costos.md#google-cloud-gestionado-estimación)) |
| Portabilidad | Compose igual en Oracle, GCP o un servidor propio | Terraform, Cloud Run, Cloud SQL, Memorystore y Armor son de Google; la app sigue igual, la infraestructura no se mueve |
| Operación | Un host que conocer; SSH por IAP | Más piezas y más permisos, pero sin host |

Lo que se pierde es sobre todo costo (unas siete veces más) y portabilidad. El código de la aplicación no cambia: es el mismo contrato de variables que el Compose, así que volver a la VM o ir a AWS sigue siendo mover infraestructura, no reescribir.

## Cuándo convendría migrar

La VM sigue siendo la opción mientras el producto sea una demostración con carga baja, con el crédito de prueba o unos 60 USD al mes. Conviene pasar a esto cuando se cumpla alguna de estas condiciones:

- El servicio tiene usuarios que dependen de él y una caída de la VM (una zona, un disco, un reinicio) o la pérdida de la base de datos dejaría de ser aceptable. Es el caso que justifica pagar la alta disponibilidad y los respaldos.
- La memoria de la VM no alcanza: MySQL, el API y el worker suman unos 6,1 GB de límites sobre 8 GB y el margen ya es corto ([memoria](despliegue-gcp.md#memoria)). Subir a `e2-standard-4` cuesta unos 98 USD y sigue sin tener redundancia.
- El tráfico sube de forma sostenida a más de lo que atiende una máquina o hay picos que justifiquen instancias adicionales.
- Hay que cumplir un acuerdo de nivel de servicio o una auditoría que pida respaldos verificables, aislamiento de red y parches gestionados.
- El equipo no puede seguir parcheando y operando un host.

Antes de decidir, medir con Cloud SQL (el rendimiento por consulta cambia) y repetir la prueba de [carga](carga.md).

## Puesta en marcha

```bash
cd infra/gcp-gestionado
cp terraform.tfvars.example terraform.tfvars
terraform init
terraform apply
```

Para un ambiente de pruebas, `pruebas.tfvars.example` baja a una instancia por servicio, base zonal y sin réplica de Valkey.

Variables que no tienen valor por omisión: `project_id`, `domain`, `image_tag` (obligatoria; `latest` se rechaza porque el repositorio es inmutable), `google_oauth_client_id`, `google_oauth_client_secret`, `admin_emails`, `grafana_otlp_endpoint`, `grafana_instance_id` y `grafana_otlp_token`. Los secretos se pasan por `TF_VAR_*` o un `terraform.tfvars` fuera del repositorio.

1. Crear el proyecto con facturación y el cliente OAuth de Google ([Autenticación](autenticacion.md#cliente-oauth-de-google)). La URI de redirección es `https://<domain>/oauth2/callback`.
2. `terraform apply -target=google_artifact_registry_repository.images` y copiar a la salida `artifact_registry`, con la etiqueta `image_tag` y tras verificar la firma, las imágenes `api`, `front`, `worker` y `edge` (esta se construye con `infra/gcp-gestionado/edge/Dockerfile`), y las de `oauth2-proxy` y `alloy` con las etiquetas de `oauth2_proxy_tag` y `alloy_tag`.
3. `terraform apply`. El certificado administrado queda en aprovisionamiento hasta que el registro A de `domain` apunte a la salida `lb_ip`.
4. Con el API ya arrancado, quitarle permisos a `migrador_worker` con una conexión administrativa y dejarle `SELECT, INSERT, UPDATE` sobre `migration_job` y `migration_event`.
5. Abrir la salida `url`.

El Terraform no crea el proyecto, el cliente OAuth, la zona DNS ni el bucket del estado.

## Pendientes

| Pendiente | Por qué importa |
| --- | --- |
| Aplicar en una cuenta | Solo se validó con `terraform validate`, `tflint` y `trivy config`. Los valores que dependen del servicio (combinaciones de CPU y memoria de los sidecars, `trusted_proxies` de Caddy, intervalos de Cloud Armor) se confirman en el primer despliegue |
| Imagen `edge` | `images.yml` no la construye ni la firma todavía |
| TLS hacia Valkey | Hoy sin cifrado en el tramo; requiere que el API y el worker confíen en la CA de la instancia |
| Cloud SQL con latencia real | Las cifras de [Carga](carga.md) son de MySQL local; hay que repetirlas y recalcular el número de instancias del worker |
| Reglas WAF en vista previa | SQLi, XSS y RCE se activan tras revisar un tiempo de registros con tráfico real |
| Autoescalado del worker | CREMA aún no lista Redis Streams; si hace falta, requiere Managed Service for Prometheus |
| Costos con compromiso | Los precios son de lista; un compromiso de un año en Cloud Run, el pool y Cloud SQL los baja unos 66 USD |
