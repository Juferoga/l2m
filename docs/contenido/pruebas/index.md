# Pruebas y calidad

## Cifras

Esta es la única página con cifras. El resto de la documentación enlaza aquí. Las mediciones vienen de [`progreso.json`](../progreso/progreso.json) y el resto, del código citado.

| Cifra | Valor | Fuente |
| --- | --- | --- |
| Versión del motor | 3.5.0 | `worker/Cargo.toml` |
| Reglas de migración | 25 (15 COBOL, 10 Delphi) | `RULES` en `worker/src/engine/rules.rs` |
| Códigos de warning | 23 | `CODES` en el mismo archivo |
| Destinos | Java, Node, Python, Go y Rust | `worker/src/engine/emit/` |
| Pruebas | API 416, worker 391 (más 61 ignoradas que corren en el job `ignoradas`), front 431 | `progreso.json`, clave `pruebas` |
| Casos golden | 54 casos por 5 destinos, más 5 proyectos por 5 destinos | `worker/tests/fixtures/`, `worker/tests/proyectos/` |
| Equivalencia por archivo | 120/120 (24 programas por 5 destinos) | clave `equivalenciaArchivos` |
| Equivalencia por proyecto | 40/40 (8 proyectos por 5 destinos) | clave `equivalenciaProyectos` |
| Corpus, Delphi en modo proyecto (cifra oficial de Delphi desde la 1.6.0) | Con el motor 3.5.0, cobertura migrable a Java 39,99 % (98464 de 246246 sentencias): 2127 archivos, 140 excluidos por tamaño, 73 fallidos y 1914 evaluados. Total en proyecto 40,15 % y archivo suelto sobre los mismos archivos 33,19 %. Con el motor 3.4.0 (antes de #290) eran 35,47 % migrable sobre 1903 evaluados y 84 fallidos; sobre los 1903 comparables #290 suma 4,52 puntos, recupera 11 archivos y no pierde ninguno. Tier difícil 41,47 % y tier de negocio 35,19 % | clave `corpusProyecto` |
| Corpus, archivo suelto (serie aparte, otra métrica) | 86,0 % de archivos ok en los 7 repos de siempre; cobertura global de sentencias COBOL 0,879 (0,839 con el motor 3.3.0) y Delphi 0,353 (0,340 con el 3.3.0); 0 pánicos y 0 timeouts | clave `corpus` |
| Corpus ampliado (14 repos nuevos) | 86,1 % de archivos ok (877 de 1018), igual que con el motor 3.3.0 | clave `corpus`, campo `reposAmpliados` |
| Corpus, tier de negocio (4 repos Delphi) | 92,5 % de archivos ok (626 de 677); cobertura global 0,264 (0,258 con el motor 3.3.0) | clave `corpus` |
| Corpus, proyectos | 68 de 80 proyectos ok en los 25 repos (47/52 en los 7 de siempre) | clave `corpus` |
| Caos | 200 jobs, 0 perdidos, 0 procesados dos veces | clave `robustez` |
| Carga con caché fría | 278 trabajos/s con 96 usuarios virtuales y concurrencia 16, 0 % de 5xx | clave `carga` |

Las pruebas se cuentan como casos ejecutados, no como anotaciones: un `@ParameterizedTest` suma uno por caso.

## Qué prueba cada capa

| Prueba | Dónde | Qué demuestra |
| --- | --- | --- |
| Unitarias del lexer, parser, nombres y emisores | `worker/src/engine/**` | Cada pieza por separado |
| Golden | `worker/tests/golden.rs`, `worker/tests/fixtures/`; proyectos en `project_golden.rs` y `worker/tests/proyectos/` | La salida exacta no cambia sin querer; cada regla tiene su caso |
| Entradas hostiles y tipo fuzz | `worker/tests/robustness.rs`, `hostile.rs` | 3000 entradas basura y samples mutados sin pánico; un `TODO` no puede inyectar código. Las de `hostile.rs` que ejecutan en los cinco destinos son `#[ignore]` y corren en el job `ignoradas` de CI |
| Compilación de lo generado | `worker/tests/compile_check.rs` | Lo generado de los 54 casos compila en los cinco destinos. Reparte los casos entre los núcleos disponibles ([#263](https://github.com/Juferoga/l2m/pull/263)). Es `#[ignore]`: corre en el job `ignoradas` de CI con `cargo test -- --ignored` |
| Equivalencia por construcción | `worker/tests/delphi_*.rs`, `cobol_*.rs`, `archivos_run.rs`, `accept_run.rs`, `display_stdout.rs`, `java_reentrante.rs`, `rust_unidad.rs`, `delphi_units.rs` | Cada construcción nueva del motor (records, arreglos dinámicos, excepciones, herencia, RTL, colecciones de la RTL, fechas y `TGUID`, tipos opacos, enteros de más de 15 dígitos, `INITIALIZE` con `OCCURS`, `REDEFINES` con `PIC` editada, `CALL` concurrentes y anidados, clases y herencia entre units…) se compila con Free Pascal o GnuCOBOL y se compara con los cinco destinos. Son `#[ignore]` y corren en el job `ignoradas` |
| Idempotencia y lease | `worker/tests/idempotency.rs`, con MySQL y Valkey reales | Un mensaje duplicado se ejecuta una vez |
| API | `api/src/test/` | Validación, límites, roles, outbox, idempotencia, correos, zip hostiles |
| Front | `front/` (`npm test`) | Interceptores, guardas, errores HTTP, sondeo y páginas |
| [Accesibilidad del front](#front-en-ci) | `front/src/app/a11y.spec.ts` (`npm run test:a11y`) | axe no encuentra violaciones serias ni críticas en las páginas y componentes principales |
| [Storybook](#front-en-ci) | `front/src/**/*.stories.ts` (`npm run build-storybook`) | Todas las historias compilan y tipan |
| Equivalencia | `make equivalence`, `make equivalence-projects` | El original y la traducción imprimen lo mismo |
| [Corpus](../corpus.md) | `tools/corpus/` | Cuánto reconoce el motor de código público |
| [Caos](../robustez.md) y [carga](../carga.md) | `tools/chaos/`, `tools/load/` | Nada se pierde al matar piezas; capacidad medida con k6 |

```bash
cd worker && cargo fmt --check && cargo clippy --all-targets -- -D warnings && cargo test
cd api && ./mvnw test
cd front && npm test && npm run typecheck:storybook && npm run build-storybook
make equivalence && make equivalence-projects
```

## Front en CI

Si cambia algo en `front/` (incluido `front/.storybook/`) o en `.github/`, el CI corre dos jobs del front en paralelo. Los dos instalan con `npm ci` y la caché de npm de `actions/setup-node`.

| Job | Qué corre | Falla si |
| --- | --- | --- |
| `front` | `npm run test:ci` (Vitest en jsdom con cobertura, incluye `a11y.spec.ts`), `npm run build` y SonarCloud | Falla una prueba, axe encuentra una violación seria o crítica, o no compila la app |
| `storybook` | `npm run typecheck:storybook` (`tsc` con `.storybook/tsconfig.json`) y `npm run build-storybook` | Una historia tiene un error de tipos o no compila. El aviso de chunks de más de 500 kB es solo informativo |

`ci-ok` agrega los dos. El job `storybook` tarda unos dos minutos, casi todo instalar dependencias, y como va en paralelo con `front` no alarga el CI. La revisión de accesibilidad suma un par de segundos a las pruebas del job `front`.

### Accesibilidad con axe

`front/src/app/a11y.spec.ts` monta con `TestBed` el shell, el diálogo de estado, la portada, el ingreso, privacidad, migrar, migrar proyecto, los dos historiales, el detalle de migración y de proyecto, reglas, métricas, usuarios, el recorrido guiado, la encuesta (normal y con error), la pantalla de carga, el cargador y el diálogo para nombrar el proyecto. Las respuestas de la API son datos de prueba servidos con `HttpTestingController`. Después corre [axe-core](https://github.com/dequelabs/axe-core) sobre lo renderizado y falla con cualquier violación de impacto `serious` o `critical`, con la regla y el selector de cada nodo en el mensaje. Una prueba de control comprueba que axe sí detecta un botón sin nombre y una imagen sin `alt`.

Se eligió axe dentro de Vitest y no el test-runner de Storybook porque ese necesita Playwright y un navegador en CI, mientras que las pruebas ya corren en jsdom con los mismos datos de prueba que el resto de specs. El costo es que jsdom no calcula diseño ni pinta. Por eso el spec apaga cinco reglas que necesitan un navegador real:

| Regla | Por qué se apaga en jsdom |
| --- | --- |
| `color-contrast`, `color-contrast-enhanced` | Necesitan colores calculados y el apilamiento real de los elementos |
| `link-in-text-block` | Compara el color del enlace con el del texto que lo rodea |
| `target-size` | Mide el tamaño del área clicable |
| `label-content-name-mismatch` | Usa `canvas` para reconocer íconos de fuente, que jsdom no implementa |

El contraste se revisa a mano con el panel de accesibilidad de Storybook (`@storybook/addon-a11y`), que corre axe completo en el navegador sobre cada historia.

```bash
cd front
npm run test:a11y
npm run typecheck:storybook && npm run build-storybook
npm run storybook
```

## CI

`.github/workflows/ci.yml` corre en cada push a `main` y `develop`, en cada PR hacia `main`, `develop` o `release/**` y a mano (`workflow_dispatch`). Desde la 1.4.0 un push a `release/**` ya no lo dispara: la regla de esa rama se cumple con el `ci-ok` del mismo commit en `develop` ([#266](https://github.com/Juferoga/l2m/pull/266)).

| Job | Qué corre |
| --- | --- |
| `cambios` | Decide qué componentes cambiaron (en un PR, por rutas) y si el árbol ya se verificó |
| `security` | Gitleaks sobre todo el historial y Trivy. Corre siempre |
| `worker` | Las pruebas con cobertura y la cobertura de las plantillas de colecciones de la RTL en Java, Node y Python (`worker/tests/rtl_coverage/`, [#285](https://github.com/Juferoga/l2m/pull/285)) |
| `clippy` | `cargo fmt --check`, `clippy -D warnings` y `cargo audit`, en un job aparte desde la 1.5.0 ([#277](https://github.com/Juferoga/l2m/pull/277)) |
| `ignoradas` | Las pruebas `#[ignore]` del worker contra GnuCOBOL, Free Pascal y los cinco toolchains reales |
| `equivalence` | `make equivalence` y `make equivalence-projects` |
| `api` | `./mvnw verify` y SonarCloud |
| `front` y `storybook` | Ver [Front en CI](#front-en-ci) |
| `imagen`, `compose`, `infra` | Imagen de cada componente escaneada con Trivy, el Compose y el Terraform |
| `ci-ok` | Agrega todos los anteriores; es el check que exigen las ramas |

**Árbol ya verificado.** `cambios` calcula el árbol de git del commit (`HEAD^{tree}`). Si una corrida anterior de este repositorio ya subió el artefacto `arbol-<árbol>`, los jobs de componentes se saltan y `ci-ok` pasa; `security` corre igual. `ci-ok` sube ese artefacto solo cuando todo pasó y la corrida fue completa: un push, un PR que toca `.github/` o un PR que toca todos los componentes. Un PR filtrado por rutas no marca su árbol, se ignoran los artefactos de forks y `workflow_dispatch` corre todo. Así un release pasa de unas 7 corridas completas sobre el mismo código a unas 2.

## Equivalencia

El motor trata el código como texto. Para saber si la traducción se comporta igual hay que compilar y ejecutar el original y cada traducción, y comparar lo que imprimen. Es una prueba diferencial.

[![Prueba de equivalencia: original compilado contra traducciones a Java, Node, Python, Go y Rust, con salidas normalizadas y comparadas](../diagramas/pruebas-equivalencia.svg)](../diagramas/pruebas-equivalencia.svg)

Fuente editable: [`pruebas-equivalencia.drawio`](../diagramas/pruebas-equivalencia.drawio).

### El runner

`tools/legacy-runner/Dockerfile` construye `legacy2modern/runner:local`. Una etapa compila el motor con `rust:1.100.1-trixie`; la final parte de `debian:trixie-slim` e instala GnuCOBOL 3.2, Free Pascal 3.2, JDK 21, Node, Python, Go y `rustc` desde los paquetes firmados de Debian. Se usa una imagen propia y no imágenes de terceros por tres razones: se confía solo en `debian` y `rust` oficiales, todas las compilaciones comparten locale (`C.UTF-8`) y zona (`UTC`), y las versiones quedan fijadas. La imagen no se publica.

La primera etapa compila las dependencias con un proyecto vacío para cachearlas. Después de copiar el código real hace `touch` de los fuentes: `COPY` conserva la fecha del host, Cargo creía que nada había cambiado y dejaba el binario vacío. Una prueba de humo (`migrador-worker version` no vacío) corta la build si pasa de nuevo.

En CI el job `equivalence` construye la imagen con la caché de capas de GitHub Actions (`type=gha`, scope `legacy-runner`) y el job `ignoradas` hace lo mismo con el stage `herramientas` (scope `legacy-runner-ignoradas`). Ahí casi todo el tiempo es bajar capas y compilar el motor: comparar todos los programas en los cinco destinos tarda unos 30 s y el modo proyecto unos 10 s. Por eso los toolchains de la imagen final van en una capa por paquete grande (JDK, `rustc`, Go y el resto), que BuildKit descarga en paralelo, y `ignoradas` solo exporta a la caché el stage `herramientas`, no la capa de `cargo test` que cambia en cada commit. Partir `equivalence` en una matriz por destino no acorta nada: cada pata tendría que bajar la misma imagen.

### El sandbox

El mecanismo serviría para código de usuarios, así que el contenedor corre como si el código fuera hostil:

| Bandera | Para qué |
| --- | --- |
| `--network none` | Sin exfiltración ni descargas; la prueba no depende de internet |
| `--read-only` | Nadie modifica binarios del sistema ni el motor |
| `--tmpfs /tmp:exec,size=512m` | Lugar efímero para compilar. Docker monta tmpfs con `noexec` por defecto y los ejecutables no corrían |
| `--tmpfs /work/out:noexec,uid=10001` | Resultados, propiedad del usuario `runner` |
| `-v samples:ro` | Fuentes y arnés en solo lectura |
| `--memory 1g --cpus 2 --pids-limit 256` | Contra bucles, reservas sin fin y fork bombs |
| `--cap-drop ALL`, `no-new-privileges` | Sin escalada aunque algo llegue a root |

Timeouts de 180 s por compilación y 30 s por ejecución. Como `/work/out` desaparece con el contenedor, el arnés (`--tar`) escribe un tar por stdout y el log por stderr; el Makefile lo desempaca con `pipefail`.

### El arnés

`tools/equivalence/equivalence.py` usa solo la librería estándar. Por cada programa de `samples/*/standalone/` compila el original (`cobc -x`, o `fpc -Mdelphi` con `uses SysUtils`), lo ejecuta y traduce a los cinco destinos con `migrador-worker translate --report`.

- Java no tiene Spring ni SLF4J en la imagen. El arnés escribe dobles mínimos cuyo `Logger` reemplaza `{}` e imprime solo el mensaje, y un `main` que llama a `run()`. Corre con locale `es_CO` para detectar formateos que dependan del sistema.
- Del original se compara solo stdout; el stderr trae un aviso de libxml del empaquetado de Debian. De la traducción se comparan stdout y stderr mezclados, porque Python y Go registran en stderr.
- La normalización es mínima: CRLF a LF, espacios al final de línea y líneas vacías al final. Los ceros a la izquierda, `TRUE` contra `true` o las marcas de tiempo cuentan como diferencias.
- Estados por celda: `equivalent`, `differs`, `translate_error`, `compile_error`, `run_error`, `timeout` y `original_error`. Sale con código 1 si alguna celda no es `equivalent`.

`make equivalence-projects` (`projects.py`) hace lo mismo con los proyectos completos: migra la carpeta con `migrador-worker project`, compila y ejecuta lo generado y lo compara con `expected-output.txt`, que es la salida real del original. En Java, un `main` pequeño crea los beans por constructor e inyecta las dependencias por tipo, como haría Spring.

```bash
make equivalence                 # 24 programas por 5 destinos
make equivalence ONLY=DESAFIO    # un programa
make equivalence-projects        # cooperativa-cobol, facturacion-delphi, cuentas-delphi, herencia-units-delphi, transferencias-cobol, despacho-cobol, calculo-cobol y contador-cobol
make -C tools/equivalence shell  # bash dentro del sandbox
```

El reporte queda en `out/`, que no se versiona.

### Qué encontró

La primera corrida dio 15 de 44 celdas. Ninguna traducción dejó de compilar; las diferencias eran de comportamiento:

| Hallazgo | Corrección |
| --- | --- |
| Go anteponía fecha y hora a cada línea del log | `log.SetFlags(0)` |
| `Round` de Pascal redondea al par; Java, Node y Go no | Redondeo al par en los cinco destinos |
| `FloatToStr(0.1 + 0.2)` daba `0.30000000000000004` | 15 dígitos significativos, como FPC |
| Node y Go no truncaban `COMPUTE` a la escala del `PIC` | Enteros escalados exactos, truncado sin `ROUNDED` |
| `DISPLAY` de un `PIC 9(5)` imprimía `42` y no `00042` | Formateo por `PIC`, con signo y punto en `V` |
| `MOVE` a `PIC X(n)` no truncaba | Truncado y relleno al asignar |
| Pánico del motor en units Delphi que se llaman entre sí | Corregido, con prueba de regresión |
| Subíndices sobre campos de un copybook ausente daban error de sintaxis | `COBOL-UNDECLARED` más `TODO` |
| La imagen del worker llevaba el binario vacío | `touch` y prueba de humo |

Después vinieron Rust como destino, `GRANDES.cbl` (montos de 17 dígitos), `TRUNCA.cbl` (desbordamiento y `ON SIZE ERROR`), `ESTRES.cbl` (300 operaciones generadas con semilla fija por `estres.py`), funciones intrínsecas, cadenas y clases Delphi con despacho virtual.

| Motor | Archivos | Proyectos | Qué cambió |
| --- | --- | --- | --- |
| 2.0.0 | 15/44 | | Primera corrida |
| 2.1.0 | 44/44 | | Las correcciones de la tabla anterior |
| 2.1.0 con Rust | 59/60 | 8/10 | Go desbordaba `int64` en silencio con `GRANDES.cbl` |
| 3.0.0 | 70/70 | 10/10 | Decimales exactos en todos los destinos |
| 3.0.3 | 80/80 | 10/10 | Funciones intrínsecas y cadenas |
| 3.0.4 | 90/90 | 10/10 | Clases y polimorfismo en Delphi |
| 3.0.6 | 90/90 | 15/15 | `COPY REPLACING` en modo proyecto (`transferencias-cobol`) |
| 3.0.7 | 90/90 | 20/20 | `CALL` dinámico en modo proyecto (`despacho-cobol`) |
| 3.0.8 | 95/95 | 20/20 | Interfaces y clases genéricas en Delphi (`INTERFACES.pas`) |
| 3.1.0 | 115/115 | 25/25 | Archivos `LINE SEQUENTIAL`, `NUMVAL`/`TEST-NUMVAL`, nivel 88 con subíndice, `VALUE` en `OCCURS` y choque de nombres en Go (`calculo-cobol`) |
| 3.2.0 | 120/120 | 25/25 | Grupos completos, `REDEFINES`, `GO TO` en sección, `ACCEPT`, registro fijo y `objfpc` (`GRUPOS.cbl`) |
| 3.3.0 | 120/120 | 25/25 | Delphi: tipos opacos, herencia, métodos de clase, sobrecarga, RTL, records, arreglos dinámicos y excepciones; COBOL: enteros de más de 15 dígitos en Node e `INITIALIZE` con `OCCURS`. Sin programas nuevos en el arnés: cada construcción tiene su prueba de equivalencia en `worker/tests/` |
| 3.3.1 | 120/120 | 35/35 | Proyecto Delphi con clase base, dos subclases y métodos virtuales (`cuentas-delphi`) |
| 3.4.0 | 120/120 | 35/35 | Delphi: colecciones de la RTL, `TBytes`, `TDateTime`, `TGUID` y operaciones de bits; COBOL: `REDEFINES` con `PIC` editada y en `LOCAL-STORAGE`; servicio Java reentrante y `CALL` anidados en Rust (`contador-cobol`). Las construcciones nuevas tienen su prueba de equivalencia en `worker/tests/` |
| 3.5.0 | 120/120 | 40/40 | Delphi: clases, records, interfaces y rutinas entre units del proyecto, con herencia y métodos redefinidos entre archivos (`herencia-units-delphi`; `cuentas-delphi` reparte sus clases en cuatro units). Las pruebas de equivalencia contra Free Pascal están en `worker/tests/delphi_units.rs` |

### Decimales

Ningún destino usa punto flotante para un `PIC` con decimales. Java usa `BigDecimal` con `RoundingMode.DOWN`; Python, `Decimal` dentro de un `localcontext` con precisión suficiente; Node, `BigInt` escalado; Go, `int64` en los campos y `math/big` en los intermedios; Rust, `i64` en los campos e `i128` con `checked_*` en los intermedios, con pánico si desborda. Los literales se escalan desde el texto. La división trunca a la escala del dividendo más 38 menos la del divisor, como `cob_decimal_div` de GnuCOBOL.

Al guardar, COBOL trunca los dígitos altos (`PIC 9(3)` con 1000 queda en 000). El emisor estima el intervalo de cada resultado con los `PIC` de los operandos y solo envuelve la asignación en `fitPic` si puede no caber. `ON SIZE ERROR` se traduce a un `if` contra el límite del `PIC`.

### Código generado hostil

Las marcas `TODO(legacy2modern)` copian texto del original a un comentario. `javac` interpreta `\u000a` incluso en comentarios, así que ese texto se limita a ASCII imprimible y se neutralizan `\` y `*/`. Los literales escapan controles y caracteres bidi. `-(-x)` nunca sale como `--x`. Los nombres que generan los emisores (`fitPic`, `roundDiv`, `big`, `logging`...) están reservados. El modo proyecto tiene presupuesto de tokens expandidos y de tamaño de salida. `worker/tests/hostile.rs` ejecuta fixtures adversarios en los cinco destinos y verifica que no aparezca `PWNED` y que las cinco salidas coincidan. Esas pruebas son `#[ignore]` porque necesitan los cinco toolchains; el job `ignoradas` de CI, en paralelo con `equivalence`, las corre con `cargo test -- --ignored` en el stage `ignoradas` de `tools/legacy-runner/Dockerfile`, con los mismos paquetes de Debian que la imagen del runner.

### Agregar un sample

Un programa nuevo va en `samples/<proyecto>/standalone/`, con formato fijo de COBOL o `uses SysUtils` en Pascal, salida determinista y código de salida 0. Se prueba con `make equivalence ONLY=NOMBRE`. Un proyecto nuevo necesita un `Makefile` con `build` y `run`; `make -C tools/equivalence expected` copia su salida como referencia.

GnuCOBOL y Free Pascal son GPL; aquí solo son herramientas dentro de una imagen que no se distribuye.
