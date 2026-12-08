# Cambios

Los cambios de cada versión de Legacy2Modern. El formato sigue [Keep a Changelog](https://keepachangelog.com/es-ES/1.1.0/) y las versiones, [Semantic Versioning](https://semver.org/lang/es/). La versión del motor (`worker/Cargo.toml`) es aparte y va en cada entrada.

## [1.2.0] - 2026-12-07

Motor 3.1.0. Versión de la ronda de validación con usuarios reales: un programador auditó migraciones COBOL → Java y COBOL → Node y un diseñador UI/UX revisó la interfaz. Cada hallazgo se verificó contra el código antes de corregirlo. Pruebas: API 335, worker 183, front 228. Equivalencia 115/115 por archivo y 25/25 por proyecto. Corpus con el motor 3.1.0: 0 pánicos y 0 timeouts en 21 repos; 85,6 % de archivos ok en los 7 repos de siempre (antes 83,2 %). CI completo en unos 3 minutos y medio.

### Añadido

- Archivos `LINE SEQUENTIAL` en COBOL: `OPEN`, `READ … AT END / NOT AT END`, `WRITE`, `CLOSE` y `FILE STATUS` ([#157](https://github.com/Juferoga/l2m/pull/157)).
- `FUNCTION TEST-NUMVAL` ([#154](https://github.com/Juferoga/l2m/pull/154)).
- Pendientes **bloqueantes**: un `TODO` que cambia el flujo de control (un `IF` de guarda con `EXIT`/`GO TO`, o un ciclo cuyo avance no se tradujo) se marca aparte en el reporte y en la interfaz ([#151](https://github.com/Juferoga/l2m/pull/151)).
- Directivas `>>` de COBOL, como `>>SOURCE FORMAT FREE` ([#142](https://github.com/Juferoga/l2m/pull/142)).
- Migrar un proyecto ya migrado a otro lenguaje, con un modal para nombrarlo ([#152](https://github.com/Juferoga/l2m/pull/152)).
- El ZIP del proyecto incluye las fuentes originales en `legacy/` y los archivos de datos que el programa abre ([#149](https://github.com/Juferoga/l2m/pull/149)).
- Pantalla Migrar: pendientes por revisar, el botón Migrar en la franja, reportes descargables ([#143](https://github.com/Juferoga/l2m/pull/143)) y un botón para limpiar la entrada y el resultado ([#132](https://github.com/Juferoga/l2m/pull/132)).
- SEO básico y vista previa del enlace al compartir ([#146](https://github.com/Juferoga/l2m/pull/146)).
- Corpus ampliado con 14 repos nuevos por nivel (normal, raro y loco), ranking de brechas y cobertura migrable ([#161](https://github.com/Juferoga/l2m/pull/161)).

### Corregido

- `NUMVAL` exacto: se convierte desde el texto sin pasar por coma flotante, en los cinco destinos ([#154](https://github.com/Juferoga/l2m/pull/154)).
- Nivel 88 con subíndice sobre elementos de `OCCURS` ([#147](https://github.com/Juferoga/l2m/pull/147)) y `VALUE` de un `OCCURS` replicado en cada elemento ([#150](https://github.com/Juferoga/l2m/pull/150)).
- Go: el grupo que se llama igual que el paquete de su copybook ya no choca con el import ([#163](https://github.com/Juferoga/l2m/pull/163)), y el código generado pasa `gofmt` ([#164](https://github.com/Juferoga/l2m/pull/164)).
- Muestra de trazabilidad de la landing con el `GO TO` explicado ([#144](https://github.com/Juferoga/l2m/pull/144)).
- `migrador_jobs_total` nace en 0 al arrancar el worker, así Grafana cuenta la primera migración después de un reinicio ([#160](https://github.com/Juferoga/l2m/pull/160)).
- Despliegue continuo:
  - El CD escribe los digests verificados en el `.env` del Compose, así recrear un servicio a mano no vuelve a imágenes viejas ([#162](https://github.com/Juferoga/l2m/pull/162)).
  - Un rollback después de una migración de Flyway ya no deja el API caído: el API tolera migraciones futuras y el CD respalda la base antes de desplegar ([#165](https://github.com/Juferoga/l2m/pull/165)).

### Cambiado

- CI de 9 m 53 s a unos 3 m 30 s: la capa de herramientas se parte en cuatro para descargarse en paralelo, y `ignoradas` ya no reescribe la caché ([#159](https://github.com/Juferoga/l2m/pull/159)).

## [1.1.1] - 2026-12-07

Motor 3.0.8, sin cambios en la traducción.

### Seguridad

- `serde_json` 1.0.154 a 1.0.157 en el worker por RUSTSEC-2026-0649 y RUSTSEC-2026-0650 ([#123](https://github.com/Juferoga/l2m/pull/123)).

### Añadido

- Redirección estable `video.juferoga.pro` al video de presentación, con el mismo mecanismo que Grafana ([#120](https://github.com/Juferoga/l2m/pull/120)).

### Cambiado

- README con los enlaces y la calidad de SonarCloud por componente en tablas, y el enlace al video.

## [1.1.0] - 2026-12-07

Motor 3.0.8. Pruebas: API 323, worker 143, front 187. Equivalencia 95/95 por archivo y 20/20 por proyecto.

### Añadido

- `COPY … REPLACING` en modo proyecto: pseudo-texto, palabras y literales, `LEADING` y `TRAILING`, y etiquetas `:TAG:` en nombres y `PIC`. Proyecto de equivalencia `transferencias-cobol`. Motor 3.0.6 ([#97](https://github.com/Juferoga/l2m/pull/97)).
- `CALL` dinámico en modo proyecto, resuelto por literales o despachado por tabla, con el warning nuevo `COBOL-CALL-DYNAMIC`. Proyecto de equivalencia `despacho-cobol`. Motor 3.0.7 ([#98](https://github.com/Juferoga/l2m/pull/98)).
- Interfaces y clases genéricas de Delphi: interfaz nativa en Java, clase abstracta en Python y Node, y monomorfización de los genéricos del programa. Programa de equivalencia `INTERFACES.pas`. Motor 3.0.8 ([#102](https://github.com/Juferoga/l2m/pull/102)).
- Rate limit compartido entre réplicas del API en Valkey ([#87](https://github.com/Juferoga/l2m/pull/87)) y prueba de carga con dos réplicas ([#95](https://github.com/Juferoga/l2m/pull/95)).
- Retención configurable de jobs terminados ([#88](https://github.com/Juferoga/l2m/pull/88)).
- Despliegue continuo: la VM despliega por digest las imágenes firmadas del último release, las verifica con cosign y vuelve atrás si falla el health check ([#92](https://github.com/Juferoga/l2m/pull/92)).
- Imágenes construidas por arquitectura en runners nativos, firmadas con cosign keyless y con procedencia SLSA ([#86](https://github.com/Juferoga/l2m/pull/86)).
- Logs por OTLP desde el API y el worker, con `trace_id` y `span_id`, activables con `L2M_LOGS_OTLP` ([#104](https://github.com/Juferoga/l2m/pull/104)).
- Evaluaciones documentadas: traducir `EXEC CICS` y `EXEC DLI` ([#93](https://github.com/Juferoga/l2m/pull/93)) y aceptar URLs de repos públicos con protección contra SSRF ([#96](https://github.com/Juferoga/l2m/pull/96)). Ninguna se implementa; quedan la medición y el diseño.
- `SECURITY.md`, `CHANGELOG.md` y `.mailmap` ([#108](https://github.com/Juferoga/l2m/pull/108)).

### Cambiado

- Grafana 11.3.1 a 13.3.2 en local y en la VM ([#57](https://github.com/Juferoga/l2m/pull/57), [#71](https://github.com/Juferoga/l2m/pull/71)); Caddy, Jaeger y Prometheus del entorno local ([#67](https://github.com/Juferoga/l2m/pull/67)); Jaeger y Caddy 2.11 en la VM ([#69](https://github.com/Juferoga/l2m/pull/69)); plugins de Maven ([#70](https://github.com/Juferoga/l2m/pull/70)).
- Proveedor `hashicorp/aws` 5 a 6 en `infra/terraform` ([#107](https://github.com/Juferoga/l2m/pull/107)).
- Documentación: historial del proyecto en el README, pasos 10 a 12 en "Cómo se construyó", cifras de pruebas, despliegue en Google Cloud donde decía Oracle y límites del motor tomados del código; versión 1.1.0 del API y del front ([#108](https://github.com/Juferoga/l2m/pull/108)).
- La landing, `/ingresar` y `/privacidad` se sirven sin login; el resto del SPA y `/api` siguen detrás de oauth2-proxy. CI: acciones por SHA e imágenes por digest, quality gate de Sonar obligatorio, pruebas con MySQL y Valkey reales en el API, pruebas `#[ignore]` del motor en el job `equivalence`, Trivy fs bloqueante y sin cancelar los push a `develop` y `main`. `image_tag` obligatoria en `infra/terraform` y Prometheus 3.16 en la VM ([#110](https://github.com/Juferoga/l2m/pull/110)).

### Seguridad

- CSP estricta en el front, sin `unsafe-inline` en scripts y con nonce por petición para los estilos ([#99](https://github.com/Juferoga/l2m/pull/99), [#105](https://github.com/Juferoga/l2m/pull/105)).
- El API puede exigir el ID token firmado de Google que entrega oauth2-proxy en lugar de confiar en `Remote-User` por la IP (`L2M_ID_TOKEN`) ([#100](https://github.com/Juferoga/l2m/pull/100)).
- Trivy sobre las imágenes de cada PR, que falla ante `HIGH` o `CRITICAL` con versión corregida, y `cargo audit` en el job del worker ([#94](https://github.com/Juferoga/l2m/pull/94)).
- Borde AWS privado: ALB interno por VPC origin con HTTPS, salida de las tareas por VPC endpoints y front con nginx sin root ([#106](https://github.com/Juferoga/l2m/pull/106)).
- Cooldown de Dependabot para actualizaciones de versión y versiones LTS fijadas a mano; las actualizaciones de seguridad no esperan el cooldown ([#81](https://github.com/Juferoga/l2m/pull/81)).
- En GitHub: secret scanning con push protection, alertas y actualizaciones de seguridad de Dependabot, reporte privado de vulnerabilidades y protección de `main` y `develop` también para administradores.

### Corregido

- Prometheus local lee el API y el worker por la red de Compose; en Linux no alcanzaba los puertos publicados en `127.0.0.1` ([#85](https://github.com/Juferoga/l2m/pull/85)).
- El Compose de la VM no pasaba `AUDIT_HASH_KEY` al API, que usaba una clave aleatoria por proceso; y el emisor Rust dejaba `this` sin usar en interfaces sin implementación, lo que `generated_code_compiles` rechazaba ([#110](https://github.com/Juferoga/l2m/pull/110)).

## [1.0.0] - 2026-12-06

Primera versión pública. Motor 3.0.5. Pruebas: API 294, worker 126, front 183. Equivalencia 90/90 por archivo y 10/10 por proyecto.

### Añadido

- Motor en Rust con lexer, parser e IR común: COBOL y Delphi a Java Spring Boot, Node.js, Python, Go o Rust, con 24 reglas (14 COBOL, 10 Delphi) y 21 códigos de warning.
- Modo proyecto con `COPY`, `CALL` y `uses` resueltos, `EXEC SQL` a consultas parametrizadas y clases Delphi con despacho virtual.
- API Quarkus con outbox, lease, `Idempotency-Key`, roles admin, migrador y auditor, y correos por outbox.
- Front Angular con editor, reporte, proyectos zip, grafo de dependencias, historial y reglas.
- Despliegue en una VM con Caddy, TLS híbrido post-cuántico X25519MLKEM768 y login con Google; Terraform para Oracle Cloud, Google Cloud y AWS.
- Observabilidad con Alloy hacia Grafana Cloud, dashboards y alertas como código.
- Imágenes `ghcr.io/juferoga/l2m-api`, `l2m-worker` y `l2m-front` para `linux/amd64` y `linux/arm64`.

[1.2.0]: https://github.com/Juferoga/l2m/compare/v1.1.1...v1.2.0
[1.1.1]: https://github.com/Juferoga/l2m/compare/v1.1.0...v1.1.1
[1.1.0]: https://github.com/Juferoga/l2m/compare/v1.0.0...v1.1.0
[1.0.0]: https://github.com/Juferoga/l2m/releases/tag/v1.0.0
