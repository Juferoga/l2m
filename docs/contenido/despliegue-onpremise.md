# Opción A: on-premise

Para una organización que no puede sacar su código legado del centro de datos. Usa las mismas imágenes (`api/`, `worker/`, `front/`) y el mismo [contrato](contrato.md); cambian la topología, la identidad y la operación. La versión de un solo host ya existe en `deploy/vm/` (última sección).

## Topología

[![Topología on-premise por zonas: DMZ, aplicación, datos y gestión](diagramas/despliegue-onpremise.svg)](diagramas/despliegue-onpremise.svg)

Fuente editable: [`despliegue-onpremise.drawio`](diagramas/despliegue-onpremise.drawio).

## Firewall

| Origen | Destino | Puerto |
| --- | --- | --- |
| Usuarios | Balanceador | 443 |
| Balanceador | NGINX | 8080 |
| NGINX | Authelia / Keycloak | 9091 / 8443 |
| Authelia / Keycloak | LDAP / AD | 636 |
| NGINX | API | 8080 |
| API, workers | MySQL | 3306, TLS obligatorio |
| API, workers | Valkey | 6379, con ACL |
| Prometheus | API, workers | 8080 `/q/metrics`, 9091 `/metrics` |
| API, workers | Tempo o Jaeger, Loki | 4318, 3100 |
| Nodos | Registry | 443 |

Las zonas de aplicación y datos no salen a internet; el motor no lo necesita.

## Componentes

| Componente | Despliegue | Notas |
| --- | --- | --- |
| Balanceador | HAProxy x2 con keepalived, o el F5 existente | Debe reemplazar `X-Forwarded-For`, no agregar: el API lo usa para el rate limit. `HTTP_TRUSTED_PROXIES` se fija a las IP de NGINX (por defecto solo loopback) |
| Front | NGINX x2 con `front/nginx.conf` | Agregar las cabeceras de seguridad que hoy pone Caddy |
| Identidad | Authelia con LDAP o Keycloak federado con AD | Igual que `deploy/vm/authelia/`, con `authentication_backend.ldap`. El proxy entrega `Remote-User` y el API resuelve el rol ([autenticación](autenticacion.md)) |
| API | 2 o más contenedores (systemd o Kubernetes) | Sin estado. Readiness en `/q/health/ready` |
| Workers | N contenedores por nodo | `WORKER_CONCURRENCY`, `JOB_TIMEOUT_MS`, `MAX_DELIVERIES`, `CLAIM_IDLE_MS`. Solo lectura, sin capabilities, sin salida |
| MySQL 8.4 | Primario y réplica con GTID, o InnoDB Cluster si se exige failover automático | Todo lee y escribe en el primario; la réplica sirve para failover y respaldos |
| Valkey 9 | Primario, réplica y 3 Sentinel, AOF | El cliente del worker no usa Sentinel: un HAProxy TCP que verifica `role:master` da el nombre estable |
| Correo | Relay SMTP interno | El API solo habla con la API HTTPS de Mailtrap. Se deja `MAIL_ENABLED=false` o se agrega un cliente SMTP (no hecho) |

## Dimensionamiento inicial

Supuestos: 200 usuarios, picos de 30 traducciones por minuto, archivos de hasta 64 KiB. El motor tarda milisegundos; el límite es la memoria de la JVM y las escrituras en MySQL. Son cifras de partida, no medidas.

| Rol | Nodos | vCPU | RAM | Disco |
| --- | --- | --- | --- | --- |
| Balanceador | 2 | 2 | 2 GB | 20 GB |
| NGINX + Authelia | 2 | 2 | 2 GB | 20 GB |
| API | 2 | 4 | 8 GB | 40 GB |
| Workers | 2 | 2 | 4 GB | 20 GB |
| MySQL | 2 | 4 | 16 GB | 200 GB SSD |
| Valkey + Sentinel | 3 | 2 | 4 GB | 20 GB |
| Gestión (observabilidad, registry, CI) | 2 | 4 | 16 GB | 500 GB |

Con 5000 jobs diarios de 10 KiB la base crece unos 100 MB al día, de ahí la retención.

## CI/CD

No hay pipeline en el repo. El flujo propuesto usa comandos que sí existen:

[![Flujo propuesto de CI/CD on-premise en ocho pasos](diagramas/despliegue-onpremise-cicd.svg)](diagramas/despliegue-onpremise-cicd.svg)

Fuente editable: [`despliegue-onpremise-cicd.drawio`](diagramas/despliegue-onpremise-cicd.drawio).

Flyway migra al arrancar el API, así que primero sube una réplica. Los workers terminan lo que tienen en curso al recibir `SIGTERM`; un mensaje a medias lo reclama otro worker a los 60 s.

## Respaldos

| Dato | Respaldo | Objetivo |
| --- | --- | --- |
| MySQL | XtraBackup diario desde la réplica y binlogs cada 5 min, cifrados, fuera del sitio | RPO 5 min, RTO 1 h |
| Valkey | AOF y RDB diario | La caché se rehace sola; el reconciliador del outbox republica los jobs cuyo mensaje se perdió ([robustez](robustez.md)) |
| Configuración | Repo de infraestructura y Vault | Nodos reconstruibles con Ansible |

El código no borra jobs viejos. Hace falta una tarea que purgue `migration_job` y `migration_event` pasados N días, o al menos `source_code` y `result_json`.

## Referencia de un solo host: `deploy/vm/`

Corre en cualquier VM Linux con Docker, no solo en Oracle. Detalle en [Oracle Always Free](despliegue-oracle.md).

| `deploy/vm` | On-premise completo |
| --- | --- |
| Caddy | HAProxy o F5 y NGINX en DMZ |
| oauth2-proxy con Google, o Authelia con archivo | Authelia con LDAP, o Keycloak |
| Redes `edge` y `app` (`internal: true`) | DMZ y zonas con firewall |
| Un contenedor por pieza | API x2, pool de workers, MySQL con réplica, Valkey con Sentinel |
| `preparar.sh` genera secretos en `.env` | Vault o CyberArk |
| `desplegar.sh` con `docker save` por SSH | CI/CD y registry interno |
| Volúmenes Docker | Discos dedicados con respaldo |

```bash
cd deploy/vm
MIGRADOR_HOST=l2m.interno.ejemplo TLS_PROFILE=internal ./preparar.sh
ORACLE_SSH=usuario@vm-interna ./desplegar.sh
```
