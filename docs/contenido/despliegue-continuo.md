# Despliegue continuo

La VM se actualiza sola: cada 5 minutos consulta el último release de GitHub, resuelve el digest de las imágenes `ghcr.io/juferoga/l2m-{api,worker,front}`, verifica con cosign que las firmó el workflow `images.yml` del repo desde ese tag y despliega por digest. Si el health check falla, vuelve a lo anterior. GitHub no tiene credenciales de la nube ni acceso a la VM.

El código está en `deploy/vm/cd/`: `actualizar.sh` (el ciclo), `l2m-cd.service` y `l2m-cd.timer` (systemd), `instalar.sh` y las pruebas en `pruebas/`.

## Modelo de amenazas

| Amenaza | Control |
| --- | --- |
| Alguien crea o mueve un tag `v*` | Solo los administradores del repo pueden crear tags `v*` (ruleset). La identidad del certificado incluye el tag exacto, `.../images.yml@refs/tags/<tag>`, así que una imagen firmada para otro tag no sirve |
| Un fork publica imágenes con el mismo nombre de workflow | La identidad fija el repositorio `Juferoga/l2m` y el emisor `https://token.actions.githubusercontent.com`. Un fork firma con `https://github.com/<otro>/l2m/...` y la verificación falla |
| Tags mutables en el registro | El tag solo sirve para descubrir. Se resuelve una vez a digest del índice multiarquitectura, se verifica ese digest y el Compose arranca `imagen@sha256:...`. Si después alguien reasigna `1.1.0`, la VM no se entera ni le importa |
| Imagen subida a mano a GHCR con un token robado | No tiene firma keyless del workflow ni procedencia SLSA. `cosign verify` y `cosign verify-attestation` fallan y no se despliega nada |
| Mezclar imágenes de dos releases | Las tres se verifican con la identidad del mismo tag. Si una falla, no se despliega ninguna |
| Credenciales de la nube robadas en CI | No existen: el despliegue es pull. GitHub Actions solo publica en GHCR con el `GITHUB_TOKEN` del job |
| Un release roto | Health check con tiempo límite y reversión automática. El release fallido queda en `fallido.env` y no se reintenta |

Fuera del alcance: un administrador del repo comprometido puede cortar un release malicioso que pasa todas las verificaciones. La defensa ahí es la protección de ramas y la revisión de PR.

## Por qué pull y no push

Un workflow que entra por SSH a la VM necesita una llave o una cuenta de servicio de la nube guardada en GitHub. Quien robe ese secreto, o logre correr código en un workflow con acceso a él, controla la VM. Con pull:

- GitHub no guarda nada de la nube.
- La VM solo sale a `api.github.com` y `ghcr.io`, sin autenticarse; no abre puertos nuevos.
- La decisión de desplegar la toma la VM con su propia política de verificación, no el pipeline.
- La misma VM sirve para Oracle o Google Cloud sin tocar CI.

El costo es la latencia: entre el release y el despliegue pasan hasta 5 minutos y medio.

## Cadena de verificación

```mermaid
sequenceDiagram
    autonumber
    participant Admin as Administrador
    participant GH as GitHub Actions
    participant GHCR as ghcr.io
    participant VM as VM (l2m-cd.timer)
    participant Sig as Sigstore
    Admin->>GH: push del tag v1.1.0 (ruleset)
    GH->>GHCR: imágenes amd64 y arm64, índice 1.1.0
    GH->>Sig: certificado OIDC images.yml@refs/tags/v1.1.0
    GH->>GHCR: firma cosign y procedencia SLSA del digest
    Admin->>GH: publica el release v1.1.0
    loop cada 5 minutos
        VM->>GH: GET /releases/latest
        GH-->>VM: tag_name v1.1.0
        VM->>GHCR: l2m-x:1.1.0 a sha256 del índice
        VM->>GHCR: cosign verify y verify-attestation por digest
        VM->>Sig: certificado, Rekor y raíz TUF
        alt las tres imágenes verificadas
            VM->>VM: actual.env por digest, compose pull y up
            VM->>VM: /health con db y cache ok, contenedores en marcha
            opt salud fallida
                VM->>VM: restaura anterior.env y vuelve a levantar
            end
        else alguna falla
            VM->>VM: no despliega nada, sale con error
        end
    end
```

Lo que comprueba `actualizar.sh` en cada ciclo, en orden:

1. Toma un `flock` exclusivo en `/var/lib/l2m-cd/cd.lock`. Si otra ejecución lo tiene, sale con 75 (`SuccessExitStatus` en la unidad). `arrancar-vm.sh` toma el mismo lock.
2. Consulta `https://api.github.com/repos/Juferoga/l2m/releases/latest` sin token: 12 llamadas por hora, lejos del límite de 60. El tag debe cumplir `^v\d+\.\d+\.\d+(-[0-9A-Za-z.-]+)?$`.
3. Resuelve `ghcr.io/juferoga/l2m-<componente>:<versión>` al digest del índice con `docker buildx imagetools inspect`, que ya viene con Docker en la VM.
4. Si los tres digests son los de `actual.env`, registra `sin_cambios` y termina. Si son los de `fallido.env`, registra `release_fallido_omitido`.
5. Por cada `imagen@digest` corre:

    ```
    cosign verify \
      --certificate-identity https://github.com/Juferoga/l2m/.github/workflows/images.yml@refs/tags/<tag> \
      --certificate-oidc-issuer https://token.actions.githubusercontent.com \
      ghcr.io/juferoga/l2m-<componente>@sha256:...
    cosign verify-attestation --type slsaprovenance1 <mismas opciones> ghcr.io/juferoga/l2m-<componente>@sha256:...
    ```

    cosign 3 lee las firmas y las atestaciones en formato bundle de Sigstore guardadas como referrers OCI, que es lo que producen `cosign sign` y `actions/attest-build-provenance` con `push-to-registry`. Ninguna de las dos verificaciones acepta la otra: una imagen solo atestiguada da `no matching signatures exist`.
6. Si alguna de las seis verificaciones falla, registra `despliegue_rechazado` y sale con 1 sin tocar el Compose.
7. Descarga las tres imágenes por digest con `docker compose pull`. Si falla (red o registro), termina sin tocar nada y lo intenta en el siguiente ciclo. Después copia `actual.env` a `anterior.env`, escribe el nuevo `actual.env` con `L2M_IMAGEN_API`, `L2M_IMAGEN_WORKER` y `L2M_IMAGEN_FRONT` por digest, copia esas tres líneas al `.env` del Compose y corre `docker compose up -d` de esos tres servicios, con los mismos archivos que `arrancar-vm.sh` (`docker-compose.heatwave.yml` si `USE_HEATWAVE=true`) y el perfil `authelia` si `AUTH_PROVIDER=authelia`.
8. Espera hasta `L2M_CD_ESPERA` segundos (300 por omisión) a que los tres contenedores estén en marcha con la imagen esperada, sin healthcheck en mal estado, y a que `/health`, pedido desde el front, responda `status: ok`, `db` y `cache` en `true` y al menos un worker.

El Compose usa `image: ${L2M_IMAGEN_API:-migrador-api:${VERSION:-latest}}`. Sin las variables, la ruta de construir en la VM o con `desplegar.sh` sigue igual.

## Las imágenes en `.env`

`actual.env` vive en `/var/lib/l2m-cd`, que solo lee root, y Compose no lo carga solo. Un `docker compose up -d api` a mano interpola `L2M_IMAGEN_*` desde el `.env` del directorio del Compose. Si ahí quedaban digests viejos, el servicio volvía a esa imagen: el 2026-12-07 el API regresó a `1.1.0-rc.1` por cambiar `MAIL_ENABLED`.

Por eso `actualizar.sh` copia las tres líneas `L2M_IMAGEN_*` de `actual.env` al `.env` del Compose:

- al empezar cada ciclo, si no coinciden, aunque el resultado sea `sin_cambios`;
- al desplegar, justo antes del `up`;
- al revertir, con `anterior.env` o, si no había, con las líneas que tenía `.env` antes del despliegue.

Solo toca esas líneas; el resto del archivo queda igual. Escribe un temporal en el mismo directorio, le copia permisos y dueño del `.env` original (`chmod --reference`, `chown --reference`) y lo renombra encima, así que nadie lee un `.env` a medias. Registra `env_sincronizado`. Si no puede escribir (la unidad todavía no tiene `ReadWritePaths`, ver abajo), registra `env_no_escribible` y sigue con el despliegue como antes.

No edites a mano las líneas `L2M_IMAGEN_*` de `.env`: el siguiente ciclo, a lo sumo 5 minutos después, las vuelve a dejar como `actual.env`.

### Recrear un servicio a mano

Para aplicar un cambio de `.env` (por ejemplo `MAIL_ENABLED`) en la VM de Google Cloud:

```
ssh l2m-gcp
cd ~/migrador
grep '^L2M_IMAGEN_API=' .env
sudo grep '^L2M_IMAGEN_API=' /var/lib/l2m-cd/actual.env
docker compose up -d api
docker compose ps api --format '{{.Image}}'
```

Las dos primeras búsquedas deben dar el mismo digest. Si no coinciden (CD apagado o unidad sin reinstalar), usa el estado del CD para ese comando:

```
sudo cat /var/lib/l2m-cd/actual.env > /tmp/imagenes.env
docker compose --env-file .env --env-file /tmp/imagenes.env up -d api
rm /tmp/imagenes.env
```

Con `USE_HEATWAVE=true` agrega `-f docker-compose.yml -f docker-compose.heatwave.yml`, y con `AUTH_PROVIDER=authelia`, `--profile authelia`, igual que el CD. Para no pisar un ciclo en curso, toma el mismo lock: `sudo flock /var/lib/l2m-cd/cd.lock docker compose up -d api`.

## Reversión

Si el paso 8 no se cumple a tiempo:

1. `actual.env` pasa a `fallido.env`.
2. `anterior.env` se copia a `actual.env` y se levanta de nuevo. Si no había `anterior.env` (primer despliegue continuo), se quitan las variables y vuelven las líneas `L2M_IMAGEN_*` que tenía `.env` antes del despliegue o, sin ellas, las imágenes locales `migrador-*`. En los dos casos `.env` queda igual que lo que corre.
3. Se espera la salud otra vez y se registra `revertido` o `reversion_fallida`. En los dos casos sale con 1 y la unidad queda en `failed`.

Un release nuevo, con otros digests, limpia `fallido.env` al desplegarse bien. Para reintentar el mismo release a mano: `sudo rm /var/lib/l2m-cd/fallido.env`.

### Reversión con migraciones de Flyway

El API corre Flyway al arrancar. Si el release nuevo aplicó una migración antes de fallar la salud, la base queda en una versión que el API anterior no tiene. Con la configuración por omisión de Quarkus, Flyway del API anterior falla al validar (`Detected applied migration not resolved locally: 10`) y el API no arranca. Pasó el 2026-12-07 al volver de 1.1.0 a 1.0.0, con V10 ya aplicada.

Hay dos defensas, en este orden:

1. **El API anterior tolera migraciones futuras.** `quarkus.flyway.ignore-migration-patterns=*:future` en `application.properties` y `QUARKUS_FLYWAY_IGNORE_MIGRATION_PATTERNS: "*:future"` en el servicio `api` del `docker-compose.yml` de la VM. Es configuración de ejecución, así que también aplica a imágenes ya publicadas: la imagen 1.0.0 arranca contra una base con V10 si recibe esa variable (comprobado con MySQL 8.4: Flyway avisa `Schema has a version (10) that is newer than the latest available migration (9)` y sigue). Las versiones aplicadas que faltan en el medio (`missing`) siguen fallando, que es lo correcto.
2. **Respaldo antes de desplegar y restauración como último recurso.** Antes de descargar las imágenes, `actualizar.sh` lee la versión del esquema (`MAX(installed_rank)` de `flyway_schema_history`) y guarda `mysqldump --single-transaction --add-drop-database --databases migrador` en `/var/lib/l2m-cd/respaldo.sql.gz` (evento `respaldo`). Si la reversión de imágenes tampoco pasa la salud y el esquema cambió desde el respaldo, registra `restaurando_respaldo`, detiene `api` y `worker`, restaura el respaldo, levanta lo anterior y espera la salud otra vez. Si funciona, registra `revertido ... respaldo=restaurado`.

La restauración pierde lo que se escribió en la base durante la ventana del despliegue (hasta `L2M_CD_ESPERA` segundos, dos veces). Por eso va después de intentar la reversión sin tocar la base, y solo si el esquema cambió.

Con `USE_HEATWAVE=true` no hay MySQL en el Compose y no se respalda (`respaldo_omitido`); HeatWave tiene sus propios respaldos. Si `mysqldump` falla, también registra `respaldo_omitido` y despliega igual: la primera defensa sigue activa.

Para que la primera defensa alcance, las migraciones deben ser compatibles hacia atrás durante al menos un release (expandir y después contraer):

- columnas nuevas con `DEFAULT` o que acepten `NULL`, para que el API anterior pueda insertar sin conocerlas;
- tablas e índices nuevos, sí; renombrar o borrar columnas y tablas, en un release posterior, cuando ninguna versión que pueda volver las use.

V10 (`retain BOOLEAN NOT NULL DEFAULT TRUE` e índices) cumple esa regla.

Las pruebas de `pruebas/correr.sh` cubren: release con migración que falla la salud y vuelve sin restaurar porque el API anterior tolera el esquema, el mismo caso con un API anterior que no lo tolera y se restaura el respaldo, salud fallida sin cambio de esquema que no restaura, MySQL inaccesible que despliega sin respaldo y HeatWave sin respaldo.

Para restaurar el respaldo a mano en la VM:

```
cd ~/migrador
docker compose stop api worker
sudo gzip -dc /var/lib/l2m-cd/respaldo.sql.gz | docker compose exec -T mysql sh -c 'MYSQL_PWD="$MYSQL_ROOT_PASSWORD" exec mysql -uroot'
docker compose up -d api worker
```

## Estado y registros

| Archivo en `/var/lib/l2m-cd/` | Contenido |
| --- | --- |
| `actual.env` | Tag y las tres imágenes por digest que corren |
| `anterior.env` | Lo que corría antes del último despliegue |
| `fallido.env` | El último release que no pasó el health check |
| `estado.json` | Fecha, resultado y tag de la última ejecución |
| `respaldo.sql.gz` | `mysqldump` de la base `migrador` tomado antes del último despliegue |

Cada línea del registro es `clave=valor` y va a journald:

```
$ journalctl -u l2m-cd.service -n 20 -o cat
nivel=info evento=release tag=v1.1.0 canal=estable
nivel=info evento=verificado componente=api referencia=ghcr.io/juferoga/l2m-api@sha256:...
nivel=info evento=desplegando tag=v1.1.0
nivel=info evento=desplegado tag=v1.1.0
```

Alloy ya recoge los logs de los contenedores, no los de journald; para alertar sobre `nivel=error` basta `systemctl is-failed l2m-cd.service` o leer `estado.json`.

## Instalar en la VM

Requisitos: Docker con los plugins `buildx` y `compose`, `jq`, `curl` y `flock`. cloud-init de `infra/gcp` y de `infra/oracle` ya los instala. `instalar.sh` descarga cosign v3.1.6 desde el release oficial y lo instala en `/usr/local/bin/cosign` solo si el sha256 coincide con el que está escrito en el script (amd64 y arm64, comparados con `cosign_checksums.txt` y con el digest del asset en GitHub).

En la VM de Google Cloud que ya existe, por IAP:

```
ssh l2m-gcp
cd /opt/migrador/repo
git pull --ff-only
sudo deploy/vm/cd/instalar.sh
sudo systemctl start l2m-cd.service
journalctl -u l2m-cd.service -n 30 -o cat
```

`git pull` es necesario porque el `docker-compose.yml` debe tener las variables `L2M_IMAGEN_*`. Por omisión el CD usa el Compose de `/opt/migrador/repo/deploy/vm`, el de `arrancar-vm.sh`. Si la VM se desplegó con `desplegar.sh` en `~/migrador`, crea `/etc/migrador/cd.env` con:

```
L2M_CD_DIR_VM=/home/<ssh_user>/migrador
```

y vuelve a correr `desplegar.sh` una vez desde este código para que ese Compose tenga las variables. A partir de ahí no uses `desplegar.sh` para las imágenes de la aplicación: volvería a las locales. `arrancar-vm.sh` sí respeta `actual.env`.

`/etc/migrador/cd.env` también acepta `L2M_CD_CANAL=prerelease` y `L2M_CD_ESPERA`. Para quitarlo: `sudo systemctl disable --now l2m-cd.timer`.

Cada vez que cambie `deploy/vm/cd/` en la VM, vuelve a correr `sudo <dir>/cd/instalar.sh` (en la VM de Google Cloud, `sudo ~/migrador/cd/instalar.sh`): regenera `l2m-cd.service` con el `ReadWritePaths` y las capacidades que pide esa versión de `actualizar.sh`.

Para VMs nuevas, `enable_cd = true` en `infra/gcp` agrega `instalar.sh` a cloud-init. Cambiar esa variable no reemplaza ni modifica la VM existente, porque `metadata["user-data"]` está en `ignore_changes`; por eso la VM actual se instala a mano con los pasos de arriba.

### Endurecimiento de la unidad

`l2m-cd.service` es `oneshot` con `NoNewPrivileges`, `ProtectSystem=strict`, `ProtectHome=read-only`, `PrivateTmp`, `PrivateDevices`, protecciones de kernel, `RestrictNamespaces`, `MemoryDenyWriteExecute` y solo `CAP_DAC_OVERRIDE`, `CAP_DAC_READ_SEARCH` y `CAP_CHOWN`: las dos primeras para leer y reescribir el `.env` del Compose aunque pertenezca a otro usuario, la última para devolverle su dueño. Escribe en `/var/lib/l2m-cd` (`StateDirectory`) y en el directorio del Compose (`ReadWritePaths`, que `instalar.sh` llena con `L2M_CD_DIR_VM` de `/etc/migrador/cd.env` o con el directorio padre de `cd/`), donde reemplaza `.env`. En `/var/lib/l2m-cd` también quedan la configuración de Docker (`DOCKER_CONFIG`) y la caché de TUF de cosign (`TUF_ROOT`).

Es defensa en profundidad, no aislamiento: quien habla con `/run/docker.sock` equivale a root. Lo que protege de verdad es que el script solo arranca imágenes verificadas.

## Cortar un release

El workflow `images.yml` corre con el push de un tag `v*`; solo los administradores pueden crearlo.

1. Rama `release/X.Y.Z` desde `develop`, PR a `main` con CI en verde, merge.
2. Tag anotado sobre el merge en `main` y push:

    ```
    git switch main && git pull --ff-only
    git tag -a vX.Y.Z -m "vX.Y.Z"
    git push origin vX.Y.Z
    ```

3. Espera a que termine `Images` (`gh run watch`): seis builds nativos, tres índices, firmas y procedencia. El resumen del job muestra cada `imagen@digest`.
4. Publica el release cuando las imágenes ya existen:

    ```
    gh release create vX.Y.Z --verify-tag --generate-notes
    ```

    Si el release se publica antes, la VM registra `digest_no_resuelto` y lo intenta en el siguiente ciclo.
5. En 5 minutos la VM lo despliega. Se ve en `journalctl -u l2m-cd.service` o en `/var/lib/l2m-cd/estado.json`.

Para un prerelease (`vX.Y.Z-rc.N`) los pasos son los mismos con `gh release create ... --prerelease`. `releases/latest` no lo devuelve; solo lo toma una VM con `L2M_CD_CANAL=prerelease`, pensado para pruebas.

## Pruebas

`deploy/vm/cd/pruebas/correr.sh` pone `docker`, `cosign` y `curl` falsos en el `PATH` y cubre: sin release, GitHub caído, sin cambios, imágenes sin firma, firma de otro tag, firma de un fork, una de tres sin firma, una de tres sin procedencia, digest que no existe, tag con caracteres raros, camino feliz, descarga fallida sin cambiar el estado, primer despliegue, canal de prerelease, salud fallida con reversión a `anterior.env` y sin él, concurrencia con `flock`, VM sin `.env`, `.env` sincronizado tras desplegar y recreación a mano con el digest vigente, `.env` viejo corregido sin redesplegar, `.env` restaurado al revertir sin `anterior.env` y directorio del Compose de solo lectura. Corre en el job `compose` de CI junto con `shellcheck`.

```
deploy/vm/cd/pruebas/correr.sh
```

Las imágenes `v1.0.0` se publicaron antes de que existiera la firma, así que sirven de prueba negativa real: `cosign verify` contra `ghcr.io/juferoga/l2m-api:1.0.0` falla y `actualizar.sh` se niega a desplegarlas.
