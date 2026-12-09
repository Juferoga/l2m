# Legacy2Modern

Motor que traduce COBOL y Delphi a Java Spring Boot, Node.js, Python, Go o Rust, por archivo o como proyecto `.zip`.

| | Enlace |
| --- | --- |
| Aplicación | https://l2m.juferoga.pro (ingreso con cuenta de Google) |
| Documentación | https://docs.l2m.juferoga.pro |
| Video (6 y 15 min) | https://video.juferoga.pro |
| Observabilidad en vivo | https://grafana.juferoga.pro |
| Versión actual | [v1.6.0](https://github.com/Juferoga/l2m/releases/tag/v1.6.0), imágenes firmadas con cosign y procedencia SLSA |

[![Video de presentación](https://img.youtube.com/vi/jjEA3y3OE-k/hqdefault.jpg)](https://video.juferoga.pro)

[![CI](https://github.com/Juferoga/l2m/actions/workflows/ci.yml/badge.svg?branch=main)](https://github.com/Juferoga/l2m/actions/workflows/ci.yml?query=branch%3Amain) [![Docs](https://github.com/Juferoga/l2m/actions/workflows/docs.yml/badge.svg?branch=main)](https://github.com/Juferoga/l2m/actions/workflows/docs.yml) [![Licencia](https://img.shields.io/badge/licencia-GPL--2.0--or--later-blue)](LICENSE)

### Calidad en SonarCloud (rama `main`)

| Componente | Lenguaje | Quality gate | Cobertura | Duplicación | Pruebas |
| --- | --- | --- | --- | --- | --- |
| API | Java (Quarkus) | [![Quality gate](https://sonarcloud.io/api/project_badges/measure?project=Juferoga_l2m-api&metric=alert_status)](https://sonarcloud.io/summary/overall?id=Juferoga_l2m-api&branch=main) | [![Cobertura](https://sonarcloud.io/api/project_badges/measure?project=Juferoga_l2m-api&metric=coverage)](https://sonarcloud.io/summary/overall?id=Juferoga_l2m-api&branch=main) | [![Duplicación](https://sonarcloud.io/api/project_badges/measure?project=Juferoga_l2m-api&metric=duplicated_lines_density)](https://sonarcloud.io/summary/overall?id=Juferoga_l2m-api&branch=main) | 416 |
| Motor (worker) | Rust | [![Quality gate](https://sonarcloud.io/api/project_badges/measure?project=Juferoga_l2m-worker&metric=alert_status)](https://sonarcloud.io/summary/overall?id=Juferoga_l2m-worker&branch=main) | [![Cobertura](https://sonarcloud.io/api/project_badges/measure?project=Juferoga_l2m-worker&metric=coverage)](https://sonarcloud.io/summary/overall?id=Juferoga_l2m-worker&branch=main) | [![Duplicación](https://sonarcloud.io/api/project_badges/measure?project=Juferoga_l2m-worker&metric=duplicated_lines_density)](https://sonarcloud.io/summary/overall?id=Juferoga_l2m-worker&branch=main) | 391 |
| Front | Angular | [![Quality gate](https://sonarcloud.io/api/project_badges/measure?project=Juferoga_l2m-front&metric=alert_status)](https://sonarcloud.io/summary/overall?id=Juferoga_l2m-front&branch=main) | [![Cobertura](https://sonarcloud.io/api/project_badges/measure?project=Juferoga_l2m-front&metric=coverage)](https://sonarcloud.io/summary/overall?id=Juferoga_l2m-front&branch=main) | [![Duplicación](https://sonarcloud.io/api/project_badges/measure?project=Juferoga_l2m-front&metric=duplicated_lines_density)](https://sonarcloud.io/summary/overall?id=Juferoga_l2m-front&branch=main) | 431 |

Cada insignia abre el análisis del componente. Las pruebas son las de la 1.6.0; el worker suma además 61 ignoradas que corren contra GnuCOBOL, Free Pascal y los cinco toolchains. La equivalencia (120/120 archivos y 40/40 proyectos ejecutados contra GnuCOBOL o Free Pascal) se mide aparte, en [Pruebas y calidad](docs/contenido/pruebas/index.md#cifras).

Cada traducción trae un reporte con las reglas aplicadas, los warnings y la cobertura. El motor trata la entrada como texto: no la compila ni la ejecuta.

Es una kata personal sobre el reto "Legacy2Modern". Los datos y ejemplos son ficticios. `migrador` es el nombre interno que usan los paquetes y el compose.

## Sobre el historial

El trabajo empezó el viernes 4 de diciembre de 2026, después de la jornada laboral, y hasta el 6 de diciembre se hizo en local, sin repositorio git. Ese día se organizó en commits por componente y se publicó con git flow (`feature/*` → `develop` → `release/*` → `main`); por eso los primeros PR se fusionan con minutos de diferencia: son el trabajo previo, reorganizado. Desde entonces cada cambio entra por un PR con CI. Las mediciones del 4 y el 5 de diciembre (equivalencia, pruebas y corpus) quedan fechadas en [`progreso.json`](docs/contenido/progreso/progreso.json).

## Mapa del reto

| Parte del reto | Qué se pide | Dónde |
| --- | --- | --- |
| 1. Motor | COBOL o Delphi a un lenguaje moderno, al menos 5 reglas, reporte | `worker/src/engine/`, en Rust. [Motor y reglas](docs/contenido/motor.md) |
| 2. Interfaz web | Ingresar código, elegir destino, migrar, ver resultado y reporte | `front/`, en Angular |
| 3. Arquitectura | Front, API, motor y cómo interactúan | [Arquitectura](docs/contenido/arquitectura.md) y [contrato](docs/contenido/contrato.md) |
| 4. Despliegue | On-premise y nube | [On-premise](docs/contenido/despliegue-onpremise.md), [Google Cloud](docs/contenido/despliegue-gcp.md) (donde corre producción) y su [versión gestionada](docs/contenido/despliegue-gcp-gestionado.md), [AWS](docs/contenido/despliegue-cloud-aws.md), [Oracle Always Free](docs/contenido/despliegue-oracle.md) (sin capacidad A1 al desplegar), [despliegue continuo](docs/contenido/despliegue-continuo.md) y [costos](docs/contenido/costos.md) |
| 5. Seguridad | Al menos 3 riesgos y su mitigación | [Seguridad](docs/contenido/seguridad.md) |

Además del reto: una [prueba de equivalencia](docs/contenido/pruebas/index.md#equivalencia) que compila y ejecuta el original con GnuCOBOL o Free Pascal y compara su salida con la de las cinco traducciones, un [corpus](docs/contenido/corpus.md) de código público, [robustez](docs/contenido/robustez.md) ante caídas con outbox y lease, [carga](docs/contenido/carga.md) medida con k6 y una [ronda de validación con usuarios reales](docs/contenido/validacion.md) antes de la 1.2.0. Las cifras están en [Pruebas y calidad](docs/contenido/pruebas/index.md#cifras).

## Arquitectura

```mermaid
flowchart LR
    F[Front Angular] -->|HTTPS /api| A[API Quarkus]
    A -->|job y outbox en una transacción| DB[(MySQL)]
    A -->|XADD| Q[[Valkey Stream]]
    Q -->|XREADGROUP| W[Worker Rust con el motor]
    W -->|resultado, eventos, lease| DB
```

El API valida, revisa la caché de resultados y, si no acierta, guarda el job y su outbox en la misma transacción y responde `202`. Un worker lo toma de la cola, lo reclama con un lease, ejecuta el motor con tiempo máximo y guarda el resultado. El front consulta hasta que termina.

## Cómo correrlo

Requiere Docker con Compose v2 y unos 4 GB de memoria para Docker. No hace falta ninguna cuenta ni secreto.

```bash
git clone https://github.com/Juferoga/l2m.git && cd l2m
docker compose --profile app up -d --build
```

La primera vez compila las imágenes (unos minutos). El API tarda unos segundos más en arrancar: la app está lista cuando http://localhost:8080/health responde `UP`.

| URL | Qué es |
| --- | --- |
| http://localhost:8088 | Interfaz web |
| http://localhost:8080/health | Salud del API |
| http://localhost:3000/d/migrador | Grafana |
| http://localhost:16686 | Jaeger |

**En local no hay login.** Al abrir http://localhost:8088 y pulsar «Ingresar», la app entra directo en **Modo local** con el rol `migrador`: puede migrar archivos y proyectos, ver el historial y las reglas. Lo que depende de una cuenta (el recorrido guiado guardado en el servidor, la encuesta, la administración de usuarios) queda apagado. El correo también: para enviarlo hacen falta `MAIL_ENABLED=true` y `MAILTRAP_API_TOKEN`.

Sin `--profile app` solo arranca la infraestructura. Los puertos se publican en `127.0.0.1`.

Si algo no arranca:

| Síntoma | Qué hacer |
| --- | --- |
| La página pide iniciar sesión con Google | La imagen del front es anterior a la 1.7.0: `docker compose --profile app up -d --build` |
| `port is already allocated` | Otro servicio usa el puerto: `L2M_API_PORT=18080 docker compose --profile app up -d` |
| La app muestra error 502 o «sin conexión» | El API aún está arrancando; espera a que http://localhost:8080/health responda o revisa `docker compose logs api` |

Para probar el login real con Google en local hace falta un cliente OAuth propio: pon `GOOGLE_OAUTH_CLIENT_ID`, `GOOGLE_OAUTH_CLIENT_SECRET` y `ADMIN_EMAILS` en `~/.config/l2m/secrets.env` y corre `deploy/local/login.sh` (queda en http://localhost:4180; ver [Autenticación](docs/contenido/autenticacion.md)).

El motor también funciona como CLI:

```bash
cd worker && cargo build --release
./target/release/migrador-worker translate --from cobol --to java < ../samples/cooperativa-cobol/standalone/DESAFIO.cbl
./target/release/migrador-worker project --from delphi --to rust --dir ../samples/facturacion-delphi --out /tmp/salida
```

Para desarrollar: `docker compose up -d` y luego `./mvnw quarkus:dev` en `api/`, `cargo run --release` en `worker/` y `npm start` en `front/`.

## Documentación

El sitio se genera con MkDocs desde `docs/` (configuración en `docs/mkdocs.yml`, páginas en `docs/contenido/`): `make docs-serve` lo sirve en http://127.0.0.1:8000 y `make docs-build` lo compila en modo estricto.

| Tema | Documento |
| --- | --- |
| Arquitectura y contrato | [arquitectura.md](docs/contenido/arquitectura.md), [contrato.md](docs/contenido/contrato.md) |
| Motor | [motor.md](docs/contenido/motor.md), [corpus.md](docs/contenido/corpus.md) |
| Calidad | [pruebas/index.md](docs/contenido/pruebas/index.md), [carga.md](docs/contenido/carga.md), [robustez.md](docs/contenido/robustez.md), [validacion.md](docs/contenido/validacion.md) |
| Seguridad e identidad | [seguridad.md](docs/contenido/seguridad.md), [autenticacion.md](docs/contenido/autenticacion.md), [correos.md](docs/contenido/correos.md) |
| Despliegue | [despliegue/index.md](docs/contenido/despliegue/index.md), [despliegue-gcp.md](docs/contenido/despliegue-gcp.md), [despliegue-continuo.md](docs/contenido/despliegue-continuo.md), [costos.md](docs/contenido/costos.md) |
| Observabilidad | [observabilidad.md](docs/contenido/observabilidad.md) |
| Historia y cifras | [construccion.md](docs/contenido/construccion.md), [progreso.json](docs/contenido/progreso/progreso.json) |

## Estructura

| Carpeta | Contenido |
| --- | --- |
| `api/` | API en Java 21 y Quarkus: controladores, outbox, identidad, correo, Flyway |
| `worker/` | Worker y motor en Rust |
| `front/` | Front en Angular |
| `samples/` | Programas y proyectos COBOL y Delphi con su salida esperada |
| `tools/` | Runner legado, equivalencia, corpus, caos y carga |
| `observability/local/` | Prometheus, alertas y Grafana del stack local |
| `observability/cloud/` | Alloy, dashboards y alertas de Grafana Cloud |
| `infra/` | Terraform de AWS, Oracle Cloud y Google Cloud |
| `deploy/vm/` | Despliegue en una VM con Caddy y oauth2-proxy, en Oracle o Google Cloud |
| `deploy/local/` | Login local con Caddy |
| `docs/` | Sitio MkDocs: `mkdocs.yml`, páginas en `contenido/`, `hooks/` y `overrides/` |

## Licencia

GPL-2.0-or-later. Texto completo en [LICENSE](LICENSE).
