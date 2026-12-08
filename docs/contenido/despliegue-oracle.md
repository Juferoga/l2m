# Despliegue en Oracle Cloud Always Free

Una sola VM Ampere A1 con Docker Compose y, si se quiere, MySQL HeatWave administrado. Usa las mismas imágenes y el mismo contrato que [on-premise](despliegue-onpremise.md) y [AWS](despliegue-cloud-aws.md). El Terraform está en `infra/oracle/`. Las cifras de uso salen de la configuración y de las imágenes, no de una VM medida. Costos: [Costos](costos.md).

## Red

[![Despliegue en Oracle Cloud Always Free](diagramas/despliegue-oracle.svg)](diagramas/despliegue-oracle.svg)

Fuente editable en [`diagramas/despliegue-oracle.drawio`](diagramas/despliegue-oracle.drawio).

| Puerta | Quién llega | Regla |
| --- | --- | --- |
| 80/tcp y 443/tcp y udp | Cualquiera | Lista de seguridad de la subred pública. Caddy responde el desafío ACME y sirve HTTPS y HTTP/3 |
| 22/tcp | Solo el Bastion | NSG de la VM, origen la subred privada (la del Bastion). Ninguna regla con `0.0.0.0/0` |
| 3306/tcp y 33060/tcp | Solo la VM | Lista de seguridad de la subred privada, origen la subred pública |

## Cupo Always Free

| Recurso | Cupo gratuito (2026) | Uso | Dónde |
| --- | --- | --- | --- |
| VM Ampere A1 (aarch64) | 2 OCPU y 12 GB en total para la cuenta | 1 VM con 2 OCPU y 12 GB: todo el cupo | `compute.tf` |
| Block storage | 200 GB entre arranque y volúmenes | 100 GB de arranque (`boot_volume_size_in_gbs`) | `compute.tf` |
| MySQL HeatWave | 1 sistema `MySQL.Free`, 50 GB de datos y 50 GB de respaldos | 1 sistema, sin alta disponibilidad ni clúster HeatWave ni política de respaldo propia | `database.tf` |
| Object Storage | 20 GB | 1 bucket con ciclo de vida: `backups/` 30 días, `zips/` 7 días, subidas incompletas 3 días | `storage.tf` |
| Bastion | Sin costo | 1 Bastion estándar, sesiones de hasta 3 h | `bastion.tf` |
| VCN, gateway, listas de seguridad, NSG | Sin costo | 1 VCN, 2 subredes | `network.tf` |
| IP pública reservada | Sin costo mientras esté asociada | 1 | `compute.tf` |
| 2 VM AMD micro | 1/8 OCPU y 1 GB cada una | Sin usar | |

La A1 consume todo el cupo de cómputo: si la cuenta ya tiene otra A1, baja `ocpus` y `memory_in_gbs`. Los respaldos de HeatWave van aparte de los 20 GB de Object Storage; `database.tf` no declara `backup_policy` porque el sistema `MySQL.Free` no la acepta al crearse, y al destruirlo sus respaldos automáticos se borran (`automatic_backup_retention = "DELETE"`). Los cupos cambian; confírmalos en la página de Always Free antes de aplicar.

## Variables

Las obligatorias no tienen valor por omisión. `terraform.tfvars.example` trae un ejemplo de cada una.

| Variable | Por omisión | Uso |
| --- | --- | --- |
| `tenancy_ocid`, `compartment_ocid` | | Tenancy y compartment donde se crean los recursos |
| `region`, `config_file_profile` | `us-phoenix-1`, `DEFAULT` | Región de origen y perfil de `~/.oci/config` |
| `name_prefix` | `migrador` | Prefijo de nombres y etiquetas DNS |
| `availability_domain_index` | `0` | Dominio de disponibilidad de la VM |
| `mysql_availability_domain_index` | `null` | Dominio de HeatWave; `null` usa el de la VM |
| `vcn_cidr`, `public_subnet_cidr`, `private_subnet_cidr` | Un rango por red y por subred (valores por defecto en `infra/`) | Red |
| `ocpus`, `memory_in_gbs` | `2`, `12` | Forma A1; validadas entre 1 y 2 OCPU y entre 6 y 12 GB |
| `boot_volume_size_in_gbs` | `100` | Disco de arranque, entre 50 y 200 GB |
| `ssh_public_key` | | Llave de `opc` y de las sesiones del Bastion |
| `bastion_client_cidr_allow_list` | | IP pública del administrador con `/32` |
| `bastion_max_session_ttl_in_seconds` | `10800` | Duración máxima de sesión |
| `repo_url`, `repo_ref` | `main` en `repo_ref` | Repositorio que clona la VM |
| `migrador_host`, `acme_email` | | Nombre DNS y correo de Let's Encrypt |
| `use_heatwave` | `true` | Crea HeatWave en lugar del MySQL en contenedor |
| `mysql_admin_username`, `mysql_admin_password` | `admin`, `null` | Administrador de HeatWave |
| `mysql_data_storage_in_gbs` | `50` | Fijo en el cupo gratuito |
| `bucket_name` | `migrador-backups` | Bucket de respaldos y zips |
| `backups_retention_in_days`, `zips_retention_in_days` | `30`, `7` | Ciclo de vida del bucket |
| `image_version` | `latest` | Etiqueta de las imágenes en la VM |

## Imágenes ARM

El cupo solo existe en `VM.Standard.A1.Flex`, que es aarch64, y las micro AMD no alcanzan para la pila. Todas las imágenes son `linux/arm64`.

| Componente | Base | Nota |
| --- | --- | --- |
| `api/Dockerfile` | `maven:3.9-eclipse-temurin-21`, `eclipse-temurin:21-jre-alpine` | La etapa de Maven usa `--platform=$BUILDPLATFORM`: el JAR no depende de la arquitectura y compila a velocidad nativa |
| `worker/Dockerfile` | `rust:1-alpine`, `alpine:3.22` | En arm64 compila a `aarch64-unknown-linux-musl`; la prueba `migrador-worker version` corre en la build |
| `front/Dockerfile` | `node:24-alpine`, `nginx:1.29-alpine-slim` | `package-lock.json` trae los binarios `linux-arm64-musl`. `FROM --platform=$BUILDPLATFORM` en la etapa de build evitaría compilar Angular bajo emulación |

Las imágenes de terceros (Caddy, oauth2-proxy, MySQL, Valkey, Alloy; Jaeger, Prometheus y Grafana con el perfil `observabilidad-local`; Authelia con el perfil `authelia`) publican arm64.

Hay tres formas de construir:

1. En la VM, como hace `deploy/vm/arrancar-vm.sh` desde cloud-init. Es nativo, pero con 2 OCPU el build de Rust tarda varios minutos y compite con la pila.
2. En un equipo ARM como Apple Silicon. `make images-arm64` corre `docker buildx build --platform linux/arm64 --load` con tags `legacy2modern/<componente>:arm64-test`. `deploy/vm/desplegar.sh` hace lo mismo con tags `migrador-*` y envía las imágenes con `docker save | ssh | docker load`, sin registro.
3. En x86 con QEMU (`docker run --privileged --rm tonistiigi/binfmt --install arm64` y luego `buildx`). El worker tarda decenas de minutos en 8 núcleos. `cargo-zigbuild` sería más rápido, pero exige un Dockerfile aparte.

`make images-arm64-check` comprueba que el API (`java -version`) y el worker (`version`) arrancan bajo emulación.

## Memoria

Los `mem_limit` del Compose son variables (`API_MEM_LIMIT`, etc.):

| Servicio | Límite | Con HeatWave |
| --- | --- | --- |
| caddy | 128 MB | 128 MB |
| oauth2-proxy | 64 MB | 64 MB |
| authelia (perfil opcional) | 192 MB | 192 MB |
| front | 64 MB | 64 MB |
| api | 2048 MB | 2048 MB |
| worker | 1024 MB | 1024 MB |
| mysql | 2048 MB | no se levanta |
| valkey | 512 MB | 512 MB |
| alloy | 256 MB | 256 MB |
| jaeger, prometheus, grafana (perfil `observabilidad-local`) | apagados (768, 768 y 384 MB) | apagados |
| Suma | 6272 MB | 4224 MB |

Con MySQL en contenedor quedan 6,1 GB para contenedores, cerca de 1 GB para Oracle Linux, Docker y firewalld, y unos 4,9 GB de margen y caché de disco. Con HeatWave quedan unos 6,9 GB libres. Alloy en lugar de Jaeger, Prometheus y Grafana libera 1,6 GB; `OBSERVABILIDAD_LOCAL=1` los devuelve y suma 1,9 GB.

- MySQL: `innodb-buffer-pool-size` de 1 GB sobre 2 GB de límite.
- Valkey: `maxmemory` de 384 MB sobre 512 MB.
- API: `MaxRAMPercentage=70` en `JAVA_TOOL_OPTIONS`, unos 1,4 GB de heap.
- Construir en la VM usa de 1 a 3 GB temporales. Si falla por memoria, construye en la máquina local.

Con HeatWave, el margen se reparte desde `.env`: `API_MEM_LIMIT=3072m WORKER_MEM_LIMIT=2048m WORKER_CONCURRENCY=4`.

## HeatWave

`deploy/vm/docker-compose.heatwave.yml` mueve `mysql` al perfil `mysql-local` (no arranca), apunta `DB_URL` del API y `DATABASE_URL` del worker a `${MYSQL_HOST}` con TLS obligatorio (`sslMode=REQUIRED`, `ssl-mode=required`) y quita la dependencia de `api` sobre `mysql` con `depends_on: !override`, que exige Compose 2.24 o posterior. `MYSQL_PORT`, `MYSQL_SSL_MODE` y `MYSQL_SSL_MODE_WORKER` son opcionales.

```
echo 'MYSQL_HOST=10.20.2.x' >> deploy/vm/.env
docker compose -f docker-compose.yml -f docker-compose.heatwave.yml up -d
HEATWAVE=1 deploy/vm/desplegar.sh
```

`arrancar-vm.sh` crea la base y el usuario `migrador` con el administrador, desde un cliente `mysql` en contenedor. Flyway crea las tablas. `MYSQL_PASSWORD` es la clave de `migrador`; la del administrador solo se usa en ese paso.

## Bastion

Ninguna regla abre el 22 a internet. El Bastion se crea con `target_subnet_id` en la subred privada y su punto de enlace llega a la VM por el NSG con origen la subred privada, regla que OCI exige. `bastion_client_cidr_allow_list` debe ser tu IP pública con `/32`. Las sesiones caducan (máximo 3 h), así que se crean bajo demanda y no en Terraform. El comando sale en `bastion_port_forward_command`:

```
oci bastion session create-port-forwarding \
  --bastion-id <bastion_id> --target-resource-id <instance_id> \
  --target-private-ip <instance_private_ip> --target-port 22 \
  --ssh-public-key-file ~/.ssh/id_ed25519.pub --session-ttl 10800 \
  --wait-for-state SUCCEEDED
```

El resultado trae `ssh -N -L 2222:<ip>:22 <session-ocid>@host.bastion.us-phoenix-1.oci.oraclecloud.com`; con el túnel abierto, `ssh -p 2222 opc@127.0.0.1`. Para HeatWave es igual con `--target-port 3306` y la IP de `mysql_host`, sin `--target-resource-id`. `cloud-init.yaml` deja `sshd` sin contraseñas ni root, solo `opc`, e instala `fail2ban`.

## Reclamación por inactividad

Oracle puede reclamar instancias Always Free inactivas: según su documentación, si durante 7 días el percentil 95 de CPU queda bajo el 20 % y, en las A1, también la red y la memoria. La instancia se detiene y hay que arrancarla a mano; la IP reservada se conserva. Verifica el criterio vigente.

Una kata con poco tráfico cae en ese caso. Mitigaciones, de más a menos efectiva:

1. Pasar la cuenta a Pay As You Go. Oracle no reclama en cuentas de pago y el cupo sigue gratis. Va con un presupuesto de 1 USD con alertas, y `variables.tf` limita OCPU y memoria a 2 y 12.
2. Memoria sostenida: la pila usa de 4,1 a 6,1 GB, más del 20 % de 12 GB. Si Oracle cuenta la memoria, basta. Compruébalo en Monitoring tras una semana.
3. Un monitor externo que llame a `/health` cada pocos minutos. No garantiza el 20 %.
4. Alarma en OCI Monitoring si la VM pasa a `STOPPED`, con los datos copiados al bucket para recrearla con `terraform apply`.

Quemar CPU a propósito no se recomienda.

## Aplicar

1. Requisitos: cuenta con región de origen `us-phoenix-1`, `terraform` 1.5 o posterior, CLI de OCI (`oci setup config`) y un DNS donde crear un registro A.
2. Copia los OCID del compartment y del tenancy.
3. `cd infra/oracle && cp terraform.tfvars.example terraform.tfvars` y edítalo. El archivo, el estado y `.terraform/` están en `.gitignore`. `mysql_admin_password` y las claves viajan en el user data y quedan en el estado: protégelo.
4. `terraform init` y `terraform plan`. El plan debe crear una sola A1 de 2 OCPU y 12 GB, un `MySQL.Free`, un bucket y nada fuera del cupo. Sin capacidad A1, ver [Problemas conocidos](#problemas-conocidos).
5. `terraform apply`. HeatWave tarda unos 15 minutos; la VM se crea cuando el endpoint existe.
6. Registro A de `migrador_host` hacia la salida `public_ip`.
7. Por el Bastion, `journalctl -u migrador-bootstrap -f`. `arrancar-vm.sh` genera `.env` con `preparar.sh` (toma `GOOGLE_OAUTH_CLIENT_ID`, `GOOGLE_OAUTH_CLIENT_SECRET` y `ADMIN_EMAILS` de `bootstrap.env`; ver [autenticación](autenticacion.md)), construye las imágenes, crea la base en HeatWave y levanta el Compose. `preparar.sh` también genera `OAUTH2_PROXY_COOKIE_SECRET` y `AUDIT_HASH_KEY` (la clave del HMAC de correos en la auditoría) si faltan en `.env`.
8. El primer acceso con Google registra la cuenta; los correos de `ADMIN_EMAILS` entran como admin. Con `AUTH_PROVIDER=authelia`, las credenciales quedan en `/opt/migrador/repo/deploy/vm/secrets/credenciales.txt`: guárdalas y borra el archivo.
9. Con repo privado, cloud-init no puede clonar con `repo_url` simple. Usa un token de solo lectura en la URL o despliega con `desplegar.sh` desde la máquina local (`ORACLE_SSH` apuntando a la sesión del Bastion).
10. `terraform destroy` borra el bucket solo si está vacío.

Respaldos al bucket con instance principal, sin llaves de API:

```
oci os object put --auth instance_principal --namespace <bucket_namespace> \
  --bucket-name <bucket_name> --name backups/$(date +%F).sql.gz --file respaldo.sql.gz
```

## Problemas conocidos

| Síntoma | Causa | Solución |
| --- | --- | --- |
| `Out of host capacity` al crear la VM | Oracle no tiene A1 libre en ese dominio | Reintentar a mano rotando `availability_domain_index` (0 a 2) y la forma (1 OCPU y 6 GB, o 2 y 12) |
| HeatWave no se crea por falta de cupo `MySQL.Free` en el dominio de la VM | El cupo gratuito de MySQL existe en un solo dominio del tenancy; en este es PHX-AD-3 | Fijar `mysql_availability_domain_index = 2`. Las subredes son regionales, así que la VM y la base pueden quedar en dominios distintos |
| La A1 falla por cuota aunque haya cupo | El tenancy tiene una política de cuotas que solo autoriza A1 por dominio | Añadir a la política `standard-a1-core-regional-count` y `standard-a1-memory-regional-count`, además de las sentencias por dominio |

Para reintentar, cambia `availability_domain_index` y la forma en `terraform.tfvars` o pásalos con `-var`, que tiene prioridad, y vuelve a correr `terraform apply`. Deja varios minutos entre intentos: aplicar seguido hace que el tenancy responda `Too many requests`. Con `mysql_availability_domain_index` fijo en el archivo, HeatWave no se mueve entre intentos.

## Observabilidad

En la VM no hay Prometheus, Jaeger ni Grafana. Grafana Alloy recibe las trazas por OTLP, hace scrape de `/q/metrics` y `:9091/metrics`, lee los logs de los contenedores del proyecto y lo envía todo a Grafana Cloud con `deployment.environment=oracle`. Detalle en [Observabilidad](observabilidad.md).

- `GRAFANA_OTLP_ENDPOINT`, `GRAFANA_INSTANCE_ID` y `GRAFANA_OTLP_TOKEN` viven en `~/.config/l2m/secrets.env`, o en `bootstrap.env` con cloud-init. `preparar.sh` las copia a `.env` sin imprimirlas, `desplegar.sh` se detiene si faltan y el Compose las exige (`${VAR:?}`).
- `desplegar.sh` sube `observability/cloud/alloy/config.alloy` a `migrador/alloy/` (la misma del servidor de pruebas, con `L2M_ENVIRONMENT=oracle` y `L2M_COMPOSE_PROJECT=migrador`), reinicia `alloy` para que tome cambios del archivo montado y, después del `up`, detiene `jaeger`, `prometheus` y `grafana` si corrían, sin borrar sus volúmenes.
- Alloy está en las redes `app` (scrape y OTLP) y `egress` (salida a Grafana Cloud), no publica puertos y monta `/var/lib/docker/containers` en solo lectura. Riesgo: [seguridad, R13](seguridad.md#r13-telemetría-hacia-grafana-cloud).
- `OBSERVABILIDAD_LOCAL=1 ./desplegar.sh` vuelve a la pila local. Sin ese perfil, `/grafana` y `/jaeger` en Caddy responden 502. El API y el worker siguen enviando a Alloy, así que Jaeger queda vacío salvo que cambies `OTEL_EXPORTER_OTLP_ENDPOINT`.
