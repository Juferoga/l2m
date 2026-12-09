# Cambios

Los cambios de cada versión de Legacy2Modern. El formato sigue [Keep a Changelog](https://keepachangelog.com/es-ES/1.1.0/) y las versiones, [Semantic Versioning](https://semver.org/lang/es/). La versión del motor (`worker/Cargo.toml`) es aparte y va en cada entrada.

## [1.7.0] - 2026-12-09

Motor 3.5.0, sin cambios. Versión que deja correr la app en local sin cuenta de Google siguiendo solo el README, y que lo comprueba en cada PR con un workflow que levanta el compose y migra el ejemplo del reto. Equivalencia 120/120 por archivo y 40/40 por proyecto. Pruebas: API 416, worker 391 y 61 ignoradas, front 433.

### Añadido

- CI: workflow `Arranque local`, que levanta `docker compose --profile app` sin secretos como indica el README, comprueba que `/api/me` responde `loginRequired: false` y migra el ejemplo del reto hasta `done` ([#303](https://github.com/Juferoga/l2m/issues/303), [#304](https://github.com/Juferoga/l2m/pull/304)).

### Corregido

- Local: `docker compose --profile app up` sin cuenta de Google ya deja entrar. El README decía que en local no había login, pero el front esperaba una sesión y mandaba a `/oauth2/start`, que sin el perfil `auth` no existe. Ahora `/api/me` informa `loginRequired` y, cuando el API corre sin login, la app entra en «Modo local» con el rol anónimo configurado, sin botón de cerrar sesión y sin volver al login por un 401. Producción no cambia: exige identidad. Gracias a Oscar por el feedback de la evaluación, que encontró el problema al correrlo en su máquina ([#303](https://github.com/Juferoga/l2m/issues/303), [#304](https://github.com/Juferoga/l2m/pull/304)).

### Documentación

- README: «Cómo correrlo» paso a paso desde `git clone`, cuándo está lista la app, qué incluye el Modo local, problemas frecuentes y cómo activar el login real con Google en local ([#304](https://github.com/Juferoga/l2m/pull/304)).

## [1.6.0] - 2026-12-09

Motor 3.5.0. Versión que resuelve entre units de Delphi las clases, los records, las interfaces y las rutinas que antes llegaban como tipos opacos, y que pasa la cifra oficial de Delphi a la cobertura migrable en modo proyecto. Con el motor 3.5.0 la cobertura migrable de Delphi en modo proyecto sube de 35,47 % a 39,99 % sobre los mismos 1903 archivos del corpus (+4,52 puntos, 11 archivos recuperados y ninguno perdido) y los avisos de clases de otra unit bajan de 32585 a 13817. Equivalencia 120/120 por archivo y 40/40 por proyecto. Pruebas: API 416, worker 391 y 61 ignoradas, front 431. Corpus en archivo suelto sin cambios frente a la 1.5.0: cobertura global de sentencias COBOL 0,879, Delphi 0,353 en los repos difíciles y 0,264 en el tier de negocio; 0 pánicos y 0 timeouts en 25 repos.

### Añadido

- Delphi: clases, tipos y rutinas entre units del proyecto. Los archivos que comparten clases, records o interfaces se bajan juntos a un solo programa, con herencia y métodos redefinidos entre units, un orden de `initialization` como el de Free Pascal y la clase `Exception` creada una sola vez por grupo; las units que solo ofrecen rutinas, constantes o alias siguen siendo un módulo propio ([#290](https://github.com/Juferoga/l2m/issues/290), [#295](https://github.com/Juferoga/l2m/pull/295)). El ejemplo `cuentas-delphi` reparte ahora sus clases en cuatro units y entra `herencia-units-delphi` al arnés de equivalencia por proyecto.
- Corpus: el modo `units` de `tools/corpus` mide Delphi en modo proyecto, con la cobertura migrable como cifra oficial de Delphi (39,99 % con el motor 3.5.0), la total en proyecto y la de archivo suelto al lado. `make compare BEFORE=… AFTER=…` compara dos corridas sobre los archivos evaluados en ambas, con recuperados y regresiones. La serie `corpusProyecto` de `progreso.json` guarda estos puntos y la de archivo suelto (`corpus`) sigue igual ([#296](https://github.com/Juferoga/l2m/issues/296), [#298](https://github.com/Juferoga/l2m/pull/298)).
- Documentación: arquitectura de Google Cloud con servicios gestionados (balanceador con Cloud Armor, Cloud Run, Cloud SQL para MySQL, Memorystore for Valkey), con su diagrama, la comparación de costos frente a la VM y AWS (402,65 USD al mes de mínimo y 223,60 en pruebas) y el Terraform de `infra/gcp-gestionado/`, validado y sin aplicar ([#299](https://github.com/Juferoga/l2m/pull/299)). Producción no cambia.

### Cambiado

- Estimación de costos de AWS con los precios unitarios oficiales de us-east-1 y cada fuente: 313,35 USD al mes con la configuración por defecto (antes 260) y 237,57 en el ambiente de pruebas reducido, alineada con el Terraform real ([#297](https://github.com/Juferoga/l2m/pull/297)).
- `project-meta.json` del catálogo de ejemplos se regenera con las mediciones del motor 3.5.0: `dmvc-articles-crud` pasa de difícil a medio (0,37 a 0,66) y `cuentas-delphi` de básico a medio ([#296](https://github.com/Juferoga/l2m/issues/296), [#298](https://github.com/Juferoga/l2m/pull/298)).

### Corregido

- Rust: la llamada desde un método a una rutina de otra unit con variables globales, o a una rutina del programa que las usa, deja un `DELPHI-CLASS` en la línea de la llamada. Antes la unit se llamaba sobre una instancia nueva y el resultado cambiaba sin avisar ([#290](https://github.com/Juferoga/l2m/issues/290), [#295](https://github.com/Juferoga/l2m/pull/295)).

## [1.5.0] - 2026-12-08

Motor 3.4.0. Versión que cierra las brechas más grandes que midió el corpus en la 1.4.0: las colecciones y los tipos de la RTL de Delphi, las operaciones de bits y los `REDEFINES` con `PIC` editada, que eran 3818 de los 4022 avisos `COBOL-REDEFINES`. El servicio Java generado pasa a ser reentrante. Equivalencia 120/120 por archivo y 35/35 por proyecto. Pruebas: API 416, worker 378 y 57 ignoradas, front 431. Corpus con el motor 3.4.0: cobertura global de sentencias COBOL 0,879 (antes 0,839), Delphi 0,353 en los repos difíciles (antes 0,340) y 0,264 en el tier de negocio (antes 0,258); 0 pánicos y 0 timeouts en 25 repos.

### Añadido

- Motor Delphi y Free Pascal:
  - `TObject`, `TStrings` y `TStringList` de la RTL como clases conocidas ([#271](https://github.com/Juferoga/l2m/issues/271)), y `TList<T>`, `TObjectList<T>` y `TDictionary<K,V>` de `Generics.Collections` ([#272](https://github.com/Juferoga/l2m/issues/272)), con la colección nativa de cada destino y la semántica de Free Pascal 3.2.2 ([#285](https://github.com/Juferoga/l2m/pull/285)).
  - `TBytes`, `TDateTime`, `TDate`, `TTime` y `TGUID`, con `EncodeDate`, `DecodeDate`, `DaysBetween`, `IncDay`, `FormatDateTime` con formato literal, `CreateGUID` y `GUIDToString` ([#273](https://github.com/Juferoga/l2m/issues/273), [#282](https://github.com/Juferoga/l2m/pull/282)).
  - Operaciones de bits sobre enteros (`and`, `or`, `xor`, `not`, `shl`, `shr`) con la semántica de Free Pascal en los cinco destinos ([#289](https://github.com/Juferoga/l2m/issues/289), [#291](https://github.com/Juferoga/l2m/pull/291)).
- Motor COBOL: `REDEFINES` cuyo redefinidor tiene `PIC` editada numérica, el registro completo como grupo que comparte el búfer y `REDEFINES` en `LOCAL-STORAGE` ([#274](https://github.com/Juferoga/l2m/issues/274), [#283](https://github.com/Juferoga/l2m/pull/283)). Los avisos `COBOL-REDEFINES` del corpus bajan de 4022 a 175.
- Ejemplos de proyecto, fase 2: seis proyectos de la casa (entran `transferencias-cobol`, `despacho-cobol`, `calculo-cobol` y el nuevo `cuentas-delphi`) y doce del corpus, el máximo del catálogo ([#250](https://github.com/Juferoga/l2m/issues/250), [#286](https://github.com/Juferoga/l2m/pull/286)). `cuentas-delphi` y `contador-cobol` entran al arnés de equivalencia por proyecto.
- Copias públicas sin login de los cinco dashboards de Grafana (`l2m-publico-*`), sin variables y sin paneles que identifiquen usuarios: logs, trazas, redes /24, User-Agent y rutas crudas. `importar.sh --ocultar-publicos` las apaga y `--mostrar-publicos` las vuelve a activar ([#284](https://github.com/Juferoga/l2m/pull/284)).

### Cambiado

- Java: el bean de Spring queda sin estado mutable. La WORKING-STORAGE, los archivos abiertos y el estado SQL viven en una `Execution` por llamada, y en modo proyecto una unidad de ejecución (`runUnit`) conserva la WORKING-STORAGE del programa llamado entre `CALL` de la misma ejecución ([#255](https://github.com/Juferoga/l2m/issues/255), [#279](https://github.com/Juferoga/l2m/pull/279)).
- CI más rápido: caché de Go precompilada en `ignoradas`, `fmt`, `clippy` y `audit` en un job aparte y la capa de dependencias de las imágenes independiente de la versión del paquete. Un PR del motor baja de 4,6–5,2 min a unos 2,7–3 min ([#275](https://github.com/Juferoga/l2m/issues/275), [#277](https://github.com/Juferoga/l2m/pull/277)).

### Corregido

- Rust en modo proyecto: los `CALL` anidados (A→C y A→B→C) comparten la misma instancia del programa llamado y ven su WORKING-STORAGE, como en GnuCOBOL ([#280](https://github.com/Juferoga/l2m/issues/280), [#287](https://github.com/Juferoga/l2m/pull/287)).

## [1.4.1] - 2026-12-08

Motor 3.3.1. Versión de corrección: la documentación, los diagramas y la descripción de las reglas quedan al día con lo que hace la 1.4.0. El motor solo cambia el texto de una regla; la versión sube para que la caché no devuelva reportes con el texto viejo.

### Corregido

- La descripción de `DELPHI-CLASS` en la página Reglas ya no dice que los métodos de clase, la sobrecarga y los records se quedan sin traducir ([#270](https://github.com/Juferoga/l2m/pull/270)).
- Documentación al día con la 1.4.0: cifras del corpus con el motor 3.3.0, pruebas (API 416, worker 338 y 39 ignoradas, front 431), costos del despliegue en Google Cloud, migraciones V12 y V13, clave de caché con `|stdout`, paso 15 de «Cómo se construyó» y el corpus COBOL en 82,0 % de archivos ok ([#269](https://github.com/Juferoga/l2m/pull/269)).
- Diagramas de contexto, del motor y de componentes con el motor 3.3.1 y Flyway V1–V13 ([#270](https://github.com/Juferoga/l2m/pull/270)).

## [1.4.0] - 2026-12-08

Motor 3.3.0. Versión enfocada en Delphi de negocio: tipos que el motor no reconoce, herencia, RTL, records, arreglos dinámicos y excepciones. El corpus suma un tier de negocio (facturación, banca y ERP) además de los repos difíciles. Equivalencia 120/120 por archivo y 25/25 por proyecto. Pruebas: API 416, worker 338 y 39 ignoradas contra GnuCOBOL y Free Pascal reales, front 431.

### Añadido

- Motor Delphi y Free Pascal:
  - Tipos no reconocidos en la firma ([#229](https://github.com/Juferoga/l2m/pull/229)) y en campos, variables y propiedades ([#246](https://github.com/Juferoga/l2m/pull/246)) se tratan como opacos: solo queda como `TODO` la sentencia que los usa.
  - Herencia entre clases propias, métodos de clase y sobrecarga ([#249](https://github.com/Juferoga/l2m/pull/249)).
  - Rutinas comunes de la RTL (`Copy`, `Delete`, `Insert`, `StringReplace`, `SetLength`, `PosEx`, `StrToIntDef`, `StrToFloatDef`) y `div`/`mod` con la semántica de FPC ([#247](https://github.com/Juferoga/l2m/pull/247)).
  - Records como tipos valor, arreglos dinámicos y excepciones reales: `try..except`, `try..finally`, `on E: T do` y `raise` ([#261](https://github.com/Juferoga/l2m/pull/261)).
- Salida de `DISPLAY` y `WriteLn` elegible en la web, al logger o a la salida estándar, guardada por job ([#257](https://github.com/Juferoga/l2m/pull/257), [#256](https://github.com/Juferoga/l2m/pull/256)).
- Ejemplos de proyecto con nivel, cobertura y descarga ([#251](https://github.com/Juferoga/l2m/pull/251)).
- Encuesta CES tras una migración exitosa ([#230](https://github.com/Juferoga/l2m/pull/230)).
- Navegación inferior en celular ([#245](https://github.com/Juferoga/l2m/pull/245)).
- Tablero de tráfico en Grafana y paneles del recorrido y del motor ([#238](https://github.com/Juferoga/l2m/pull/238)).
- Tier de negocio en el corpus con repos Delphi de facturación, banca y ERP ([#248](https://github.com/Juferoga/l2m/pull/248)).

### Cambiado

- CI: Storybook se compila y se revisa su accesibilidad con axe ([#243](https://github.com/Juferoga/l2m/pull/243)); la verificación de compilación del código generado corre en paralelo ([#263](https://github.com/Juferoga/l2m/pull/263)).

### Corregido

- Motor COBOL: enteros de más de 15 dígitos exactos en Node ([#258](https://github.com/Juferoga/l2m/pull/258)) e `INITIALIZE` de grupos y tablas con `OCCURS` ([#260](https://github.com/Juferoga/l2m/pull/260)).
- Front: todo cabe desde 320 px ([#240](https://github.com/Juferoga/l2m/pull/240)) y sin sesión no se envía telemetría ([#242](https://github.com/Juferoga/l2m/pull/242)).

### Seguridad

- `sqlite-libs` 3.54.1 en la imagen del API por tres CVE altos publicados hoy ([#262](https://github.com/Juferoga/l2m/pull/262)).

## [1.3.0] - 2026-12-08

Motor 3.2.0. Versión que ataca las brechas que midió el corpus en la 1.2.0 y la primera experiencia de quien llega nuevo. Pruebas: API 374, worker 245, front 358. Equivalencia 120/120 por archivo y 25/25 por proyecto. Corpus con el motor 3.2.0: 0 pánicos y 0 timeouts en 21 repos; 86,0 % de archivos ok en los 7 repos de siempre (antes 85,6 %) y 85,7 % en los 14 del corpus ampliado (antes 68,7 %). Cobertura global de sentencias: COBOL 0,839 y Delphi 0,177.

### Añadido

- Motor COBOL:
  - Referencias a grupos completos ([#191](https://github.com/Juferoga/l2m/pull/191)).
  - `REDEFINES` con almacenamiento compartido ([#190](https://github.com/Juferoga/l2m/pull/190)).
  - `GO TO` dentro de una sección como máquina de estados ([#192](https://github.com/Juferoga/l2m/pull/192)).
  - `ACCEPT` desde la entrada estándar ([#186](https://github.com/Juferoga/l2m/pull/186)).
  - Archivos secuenciales de registro fijo ([#188](https://github.com/Juferoga/l2m/pull/188)).
  - `SCREEN SECTION` y `DISPLAY` de pantalla como pendiente bloqueante ([#187](https://github.com/Juferoga/l2m/pull/187)).
- Motor Delphi y Free Pascal:
  - Free Pascal en modo `objfpc`: genéricos con `specialize`, operadores, directivas y archivos `.pp` y `.lpr` ([#189](https://github.com/Juferoga/l2m/pull/189)).
  - Métodos de clases que heredan de algo que el motor no traduce (`TForm`, `TThread`): la clase se traduce sin esa herencia y solo queda como `TODO` la sentencia que usa lo heredado ([#202](https://github.com/Juferoga/l2m/pull/202)).
- `--display stdout`: `DISPLAY` y `WriteLn` a la salida estándar como opción; el logger sigue por defecto ([#195](https://github.com/Juferoga/l2m/pull/195)).
- Recorrido guiado para quien llega nuevo, que respeta «No medirme» ([#211](https://github.com/Juferoga/l2m/pull/211), [#220](https://github.com/Juferoga/l2m/pull/220)).
- Administración de usuarios con el correo ofuscado; revelarlo queda auditado y limitado al admin fijado ([#211](https://github.com/Juferoga/l2m/pull/211)).
- Estados vacíos útiles ([#212](https://github.com/Juferoga/l2m/pull/212)), borrador de la migración y atajo ⌘/Ctrl + Enter ([#213](https://github.com/Juferoga/l2m/pull/213)) y un cargador con el símbolo de la marca ([#220](https://github.com/Juferoga/l2m/pull/220)), a pantalla completa con «Seguir en segundo plano» en las esperas largas ([#225](https://github.com/Juferoga/l2m/pull/225)).
- Ayuda por pantalla desde el botón de ayuda ([#225](https://github.com/Juferoga/l2m/pull/225)).
- Registro de accesos de Caddy con la IP recortada y sin cookies ni query ([#200](https://github.com/Juferoga/l2m/pull/200)).
- Página de validación con usuarios reales ([#201](https://github.com/Juferoga/l2m/pull/201)) y sitio estático para la presentación ([#171](https://github.com/Juferoga/l2m/pull/171)).

### Cambiado

- La lógica común de los cinco emisores vive en un módulo: la duplicación del código nuevo baja de 9,3 % a 0,3 % sin cambiar un golden ([#196](https://github.com/Juferoga/l2m/pull/196)).
- El historial abre con 10 por página y la página de privacidad se centra ([#220](https://github.com/Juferoga/l2m/pull/220)); el negro de la marca es un token, `--mg-ink` ([#214](https://github.com/Juferoga/l2m/pull/214)).
- CI: las pruebas ignoradas corren contra GnuCOBOL y Free Pascal reales ([#193](https://github.com/Juferoga/l2m/pull/193)) y Maven resiste los 429 de Maven Central con un mirror, reintentos y caché ([#199](https://github.com/Juferoga/l2m/pull/199)).

### Corregido

- El recorrido guiado se cierra al navegar a otra página en vez de seguir abierto ([#225](https://github.com/Juferoga/l2m/pull/225)).

### Seguridad

- Los diagramas y la documentación de despliegue ya no muestran subredes ni IP internas ([#201](https://github.com/Juferoga/l2m/pull/201)).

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

[1.6.0]: https://github.com/Juferoga/l2m/compare/v1.5.0...v1.6.0
[1.5.0]: https://github.com/Juferoga/l2m/compare/v1.4.1...v1.5.0
[1.4.1]: https://github.com/Juferoga/l2m/compare/v1.4.0...v1.4.1
[1.4.0]: https://github.com/Juferoga/l2m/compare/v1.3.0...v1.4.0
[1.3.0]: https://github.com/Juferoga/l2m/compare/v1.2.0...v1.3.0
[1.2.0]: https://github.com/Juferoga/l2m/compare/v1.1.1...v1.2.0
[1.1.1]: https://github.com/Juferoga/l2m/compare/v1.1.0...v1.1.1
[1.1.0]: https://github.com/Juferoga/l2m/compare/v1.0.0...v1.1.0
[1.0.0]: https://github.com/Juferoga/l2m/releases/tag/v1.0.0
