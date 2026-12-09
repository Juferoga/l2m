# Despliegue en Google Cloud

La misma pila de [Oracle](despliegue-oracle.md) en una VM amd64 de Compute Engine: Docker Compose, Caddy, oauth2-proxy, Alloy y MySQL en contenedor. El Terraform está en `infra/gcp/` y el despliegue usa los scripts de `deploy/vm/`. Costos: [Costos](costos.md#despliegue-actual-google-cloud). Para una versión sobre servicios administrados (Cloud Run, Cloud SQL, Memorystore) ver [Google Cloud gestionado](despliegue-gcp-gestionado.md), que aún no está encendida.

[![Despliegue en Google Cloud: VM e2-standard-2 de Compute Engine con Caddy, oauth2-proxy, front, API, Valkey, worker, MySQL en contenedor y Alloy hacia Grafana Cloud; SSH solo por túnel de IAP](diagramas/despliegue-gcp.svg)](diagramas/despliegue-gcp.svg)

Fuente editable: [`despliegue-gcp.drawio`](diagramas/despliegue-gcp.drawio).

## Por qué Google Cloud

- Oracle no tiene capacidad A1 en la región de la cuenta (`Out of host capacity`, ver [problemas conocidos](despliegue-oracle.md#problemas-conocidos)).
- La prueba gratuita de Google Cloud da 300 USD de crédito durante 90 días.
- Durante la prueba Google no cobra nada mientras la cuenta no se pase a una cuenta de pago completa. Al acabarse el crédito o los 90 días, las VM se detienen y, si la cuenta no se actualiza, los recursos se borran pasado el periodo de gracia.

No hay base de datos administrada: MySQL corre en el contenedor `mysql` del Compose, como en Oracle con `use_heatwave = false`.

## Qué crea `infra/gcp/`

| Recurso | Detalle | Archivo |
| --- | --- | --- |
| APIs | `compute`, `iap`, `iam`, `cloudresourcemanager` con `google_project_service` | `services.tf` |
| VPC y subred | `<name_prefix>-vpc`, subred regional | `network.tf` |
| Firewall | 80/tcp, 443/tcp y 443/udp desde `0.0.0.0/0`; 22/tcp solo desde el rango de IAP de Google | `network.tf` |
| IP externa estática | Nivel Premium, asociada a la VM | `network.tf` |
| Cuenta de servicio | `<name_prefix>-vm`, solo `roles/logging.logWriter` y `roles/monitoring.metricWriter`; no usa la cuenta por omisión de Compute | `iam.tf` |
| VM | Ubuntu 24.04 LTS amd64, `e2-standard-2`, 40 GB `pd-balanced`, Shielded VM (arranque seguro, vTPM, integridad) | `compute.tf` |
| cloud-init | Docker y el plugin de Compose desde el repositorio de Docker, `sshd` sin contraseñas ni root, `fail2ban`, `/etc/migrador/bootstrap.env`, clon del repo en `/opt/migrador/repo` y `~/migrador` listo para `desplegar.sh` | `cloud-init.yaml` |

El acceso SSH usa una llave en los metadatos de la VM (`block-project-ssh-keys`, sin OS Login) para el usuario `ssh_user`, que es el único que admite `sshd` y está en el grupo `docker`. El puerto 22 solo recibe tráfico del túnel de IAP, el equivalente del Bastion de Oracle.

## Variables

| Variable | Por omisión | Uso |
| --- | --- | --- |
| `project_id` | | Proyecto con la facturación de la prueba asociada |
| `region`, `zone` | `us-central1`, `us-central1-a` | Ubicación |
| `name_prefix` | `l2m` | Prefijo de nombres |
| `subnet_cidr` | Rango de la subred (valor por defecto en `infra/`) | Subred |
| `machine_type`, `boot_disk_gb` | `e2-standard-2`, `40` | Tamaño de la VM y del disco |
| `ssh_user`, `ssh_public_key_path` | `~/.ssh/id_ed25519.pub` en la ruta | Usuario y llave; la privada es la misma ruta sin `.pub` |
| `repo_url`, `repo_ref` | `main` en `repo_ref` | Repositorio que clona la VM |
| `migrador_host`, `acme_email` | | Nombre DNS y correo de Let's Encrypt |
| `image_version` | `latest` | Etiqueta de las imágenes si se construye en la VM |
| `app_env` | `gcp` | `APP_ENV` y `L2M_ENVIRONMENT` en `bootstrap.env` |
| `run_bootstrap` | `false` | Correr `arrancar-vm.sh` al primer arranque |
| `enable_cd` | `false` | Instalar el [despliegue continuo](despliegue-continuo.md) al primer arranque; no afecta una VM ya creada |

## Costo estimado

Precios de lista de Google Cloud para us-central1, sin impuestos, con 730 horas al mes. Fuentes: [precios de VM](https://cloud.google.com/compute/vm-instance-pricing), [precios de discos](https://cloud.google.com/compute/disks-image-pricing) y [precios de red](https://cloud.google.com/vpc/network-pricing). Confírmalos en la [calculadora](https://cloud.google.com/products/calculator) antes de decidir.

| Componente | Precio unitario | USD al mes |
| --- | --- | --- |
| `e2-standard-2` (2 vCPU y 8 GB) | 0,067006 USD por hora | 48,9 |
| Disco `pd-balanced` de 40 GB | 0,10 USD por GB al mes | 4,0 |
| IP externa estática en uso | 0,005 USD por hora | 3,7 |
| Salida a internet, tráfico de demo | Por GB, según destino | 1 a 3 |
| Total | | 58 a 60 |

E2 no tiene descuento por uso sostenido. Con `e2-standard-4` (16 GB) la VM sube a unos 98 USD al mes.

El crédito de prueba de 300 USD cubre los 90 días con margen. Antes de que venza hay que correr `terraform destroy` en `infra/gcp/` o pasar el despliegue a Oracle.

## Memoria

`e2-standard-2` tiene 8 GB. Los `mem_limit` del Compose con MySQL local suman unos 6,1 GB ([tabla](despliegue-oracle.md#memoria)) y Ubuntu con Docker usa cerca de 0,7 GB. Los límites son topes, no consumo, pero el margen es corto. Si hay presión de memoria, baja `API_MEM_LIMIT` y `WORKER_MEM_LIMIT` en `.env` o cambia `machine_type`.

## Aplicar

Requisitos: `gcloud`, `terraform` 1.5 o posterior, Docker con `buildx` en la máquina que despliega y un DNS donde crear un registro A.

1. Autenticación. `terraform` usa las credenciales de aplicación (ADC); `gcloud` usa las de usuario para el túnel de IAP:

    ```
    gcloud auth login
    gcloud auth application-default login
    gcloud config set project <project_id>
    gcloud auth application-default set-quota-project <project_id>
    ```

    El proyecto debe tener asociada la cuenta de facturación de la prueba (`gcloud billing projects link <project_id> --billing-account=<id>` si se creó desde la CLI). El dueño del proyecto ya tiene los permisos de IAP; otro usuario necesita `roles/iap.tunnelResourceAccessor`.

2. Terraform:

    ```
    cd infra/gcp
    cp terraform.tfvars.example terraform.tfvars
    terraform init
    terraform plan
    terraform apply
    ```

    `terraform.tfvars`, el estado y `.terraform/` están en `.gitignore`. El plan debe crear 4 APIs, 1 VPC, 1 subred, 2 reglas de firewall, 1 IP, 1 cuenta de servicio con 2 roles y 1 VM.

3. Registro A de `migrador_host` hacia la salida `public_ip`. Si el host es el mismo de Oracle, el cliente OAuth de Google no cambia; si es otro, agrega `https://<migrador_host>/oauth2/callback` a sus URI de redirección.

4. SSH por IAP. `terraform output -raw ssh_command` da el comando de `gcloud compute ssh --tunnel-through-iap`. Para los scripts, agrega el bloque de `ssh_config` a `~/.ssh/config` y espera a que termine cloud-init:

    ```
    terraform output -raw ssh_config >> ~/.ssh/config
    ssh l2m-gcp cloud-init status --wait
    ```

5. Despliegue desde la máquina local con los scripts de Oracle. `desplegar.sh` construye para `PLATFORM` (por omisión `linux/arm64`, el de Oracle) y llega a la VM por el alias que diga `ORACLE_SSH`. Sin `HEATWAVE=1` usa el MySQL del contenedor:

    ```
    cd deploy/vm
    MIGRADOR_HOST=<migrador_host> ACME_EMAIL=<acme_email> ./preparar.sh
    grep -q '^APP_ENV=' .env || printf 'APP_ENV=gcp\nL2M_ENVIRONMENT=gcp\n' >> .env
    ORACLE_SSH=l2m-gcp PLATFORM=linux/amd64 ./desplegar.sh
    ```

    `preparar.sh` solo crea `.env` si no existe; si ya hay uno de Oracle, se reutiliza tal cual y la base nueva se inicializa con sus claves. `APP_ENV` y `L2M_ENVIRONMENT` etiquetan la telemetría como `gcp`; sin ellas el Compose usa `oracle`. En un equipo ARM como Apple Silicon la imagen amd64 del worker se compila con emulación y tarda decenas de minutos; desde un equipo x86 es nativo, pero `PLATFORM=linux/amd64` sigue siendo necesario.

6. `ORACLE_SSH=l2m-gcp ./retirar.sh` detiene el Compose. `terraform destroy` borra todo, incluida la IP, que se cobra aun sin VM asociada.

## Construir en la VM

Con `run_bootstrap = true`, cloud-init corre `deploy/vm/arrancar-vm.sh` como en Oracle: genera `.env` en `/opt/migrador/repo/deploy/vm`, construye en la VM (amd64 nativo) y levanta el Compose. `GOOGLE_OAUTH_CLIENT_ID`, `GOOGLE_OAUTH_CLIENT_SECRET`, `ADMIN_EMAILS` y las variables de Grafana Cloud no viajan en Terraform: hay que agregarlas a `/etc/migrador/bootstrap.env` y volver a correr `sudo /opt/migrador/repo/deploy/vm/arrancar-vm.sh`. Las dos rutas usan el proyecto de Compose `migrador` con `.env` distintos: elige una y no mezcles `desplegar.sh` con el arranque en la VM.

## Despliegue continuo

Con un release publicado, la VM puede actualizar sola el API, el worker y el front desde GHCR, por digest y con la firma verificada. Instalación y operación en [Despliegue continuo](despliegue-continuo.md).

El CD solo cambia las tres imágenes. Los cambios del `Caddyfile`, del `docker-compose.yml` o del `.env` se aplican a mano en el directorio del Compose (`/opt/migrador/repo/deploy/vm`, o `~/migrador` si se desplegó con `desplegar.sh`):

```
cd /opt/migrador/repo && git pull --ff-only && cd deploy/vm
grep -q '^AUDIT_HASH_KEY=' .env || printf 'AUDIT_HASH_KEY=%s\n' "$(openssl rand -hex 32)" >> .env
docker compose -f docker-compose.yml up -d --no-deps --force-recreate caddy api
```

`--force-recreate` hace falta para Caddy: el `Caddyfile` está montado como archivo y `git pull` lo reemplaza por otro, así que un `caddy reload` dentro del contenedor seguiría leyendo el viejo. `AUDIT_HASH_KEY` es la clave del HMAC de correos en la auditoría ([seguridad](seguridad.md#r13-telemetría-hacia-grafana-cloud)); sin ella el API usa una clave aleatoria por proceso. `preparar.sh` ya la genera en un `.env` nuevo.
