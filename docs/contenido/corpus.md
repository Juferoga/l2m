# Corpus real

El motor se mide contra COBOL y Delphi públicos de GitHub con licencia abierta. Solo se traduce y se mide: no se ejecuta ni el código de terceros ni lo que el motor genera a partir de él. Herramientas en `tools/corpus/`. La equivalencia de comportamiento se mide aparte, sobre `samples/` ([Pruebas y calidad](pruebas/index.md#equivalencia)).

## Qué se mide

Por archivo o proyecto, y por destino (`java`, `node`, `python`, `go`, `rust`):

| Campo | Qué es |
| --- | --- |
| `status` | `ok`, `parse_error`, `limit_exceeded` (64 KiB, 5000 líneas, 200 archivos por proyecto), `timeout` (motor o 20 s del arnés), `panic` (pánico, aborto o salida no JSON) |
| `coverage`, `statements` | Del reporte del motor: sentencias traducidas sobre reconocidas |
| `warnings`, `rules` | Conteo por código y por regla |
| `construct` | Construcción a la que se atribuye cada `parse_error` |

Tres modos:

- archivo suelto (`translate`), solo programas; copybooks e `.inc` no se traducen solos;
- proyecto (`project`), carpetas definidas en el manifiesto, con copybooks e includes;
- recortado: lo que dio `limit_exceeded` se corta por líneas hasta caber y se traduce otra vez, para ver qué hay detrás del límite y buscar pánicos en archivos grandes.

La atribución de errores es heurística. El arnés limpia el fuente, toma la línea del error (o las 3 anteriores) y busca la primera coincidencia en un catálogo de expresiones regulares (64 de COBOL, 45 de Delphi, en `run.py`). Sirve para ordenar prioridades, no para afirmar la causa exacta.

`ok` significa reconocido y traducido sin error; lo no soportado queda como `TODO` y baja la cobertura. Cobertura no es equivalencia.

## Aislamiento del código de terceros

[![Aislamiento del corpus: manifiesto, clonación en contenedor endurecido, saneamiento, motor sin red y reportes](diagramas/corpus-aislamiento.svg)](diagramas/corpus-aislamiento.svg)

Fuente editable: [`corpus-aislamiento.drawio`](diagramas/corpus-aislamiento.drawio).

- La clonación ocurre dentro de un contenedor desechable (`fetch.Dockerfile`), con uid 10001, `--read-only`, `--cap-drop ALL`, `no-new-privileges`, 1 GB y 128 procesos. Solo se monta la carpeta de repos.
- `fetch.sh` endurece git: sin hooks, sin symlinks, sin protocolos `file`/`ext`, sin submódulos, sin LFS, `--depth 1`. Acepta solo URLs `https://github.com/...` y SHA de 40 hex. Si `HEAD` no coincide con el SHA del manifiesto, falla.
- Al terminar se borran `.git`, los enlaces simbólicos, las carpetas `prune`, todo lo que no sea fuente COBOL o Delphi y todo archivo de más de 1 MiB. Se quitan los permisos de ejecución.
- El motor corre con `--network none --read-only --memory 2g --cpus 2 --pids-limit 256 --cap-drop ALL`. Docker no admite `noexec` en un bind mount; se compensa con el saneamiento y con que el arnés solo pasa bytes por la entrada estándar.
- Nada de terceros entra al repo. Se versionan el manifiesto y los scripts; los reportes van a `out/`, con identificadores y literales anonimizados.

## Repositorios

Licencias verificadas con `gh api repos/<r> --jq .license.spdx_id`. SHA completos en `tools/corpus/manifest.json`.

| Nombre | Repositorio | Licencia | Qué se usa | Proyectos |
| --- | --- | --- | --- | --- |
| carddemo | aws-samples/aws-mainframe-modernization-carddemo | Apache-2.0 | `app/`, incluidas las sub-apps DB2, IMS y MQ | 4 |
| cobol-programming-course | openmainframeproject/cobol-programming-course | CC-BY-4.0 | Labs de los cursos 2, 3 y 4 | 3 |
| zopeneditor-sample | IBM/zopeneditor-sample | Apache-2.0 | `COBOL/`, `COPYBOOK/`, `COPYLIB/`, `multiroot/` | 2 |
| cobolcraft | meyfa/CobolCraft | MIT | `src/`, `tests/`, `codegen/` sin plantillas | 3 |
| proleap-tests | uwol/proleap-cobol-parser | MIT | Corpus de pruebas del parser y la suite NIST | 4 |
| horse | HashLoad/horse | MIT | Todo el `.pas/.dpr/.inc` | 3 |
| delphimvcframework | danieleteti/delphimvcframework | Apache-2.0 | `sources/` y los primeros 200 archivos de `samples/` | 33 |

proleap-tests aporta 759 de los 1016 archivos COBOL, y es material de pruebas de un parser, no código de negocio. Por eso conviene leer los resultados por repositorio.

### Corpus ampliado por nivel

Código que el motor nunca vio, agrupado por dificultad (campo `nivel` del manifiesto). Se miden aparte de los siete repos de arriba para que la serie histórica siga siendo comparable: en `progreso.json` van en `reposAmpliados`. Varios son GPL o AGPL: solo se descargan y se miden en el servidor de pruebas, no se redistribuyen y no pueden entrar al catálogo de la app.

| Nivel | Nombre | Repositorio | Licencia | Lenguaje | Qué se usa | Proyectos |
| --- | --- | --- | --- | --- | --- | --- |
| normal | bank-of-z | IBM/Bank-of-Z | Apache-2.0 | COBOL | `src/` (CICS, IMS, batch y API) | 4 |
| normal | cash-account-cobol | IBMStockTrader/cash-account-cobol | Apache-2.0 | COBOL | `COBOL/` (CICS) | 1 |
| normal | core-banking-system | fzn0x/core-banking-system | MIT | COBOL | Todo | 1 |
| normal | cob-simpleinventory | arctic-stoat/cob-simpleinventory | MIT | COBOL | Todo | 1 |
| normal | heidisql | HeidiSQL/HeidiSQL | GPL-2.0 | Delphi | `source/` y `components/` | 3 |
| raro | cobol-on-wheelchair | azac/cobol-on-wheelchair | MIT | COBOL | Todo (framework web en COBOL) | 1 |
| raro | tictactobol | ShaunLawrie/TicTacTOBOL | MIT | COBOL | Todo | 0 |
| raro | transgui | transmission-remote-gui/transgui | GPL-2.0 | Free Pascal (Lazarus) | Todo | 1 |
| loco | cisp | lauryndbrown/Cisp | MIT | COBOL | Intérprete de Lisp | 1 |
| loco | cbi | shamrice/cbi | GPL-3.0 | COBOL | Intérprete de BASIC, `source/` | 1 |
| loco | cobol-brainfuck | mikebharris/COBOL-brainfuck | GPL-3.0 | COBOL | Intérprete de Brainfuck | 0 |
| loco | cobol-roguelike | shamrice/COBOL-Roguelike | GPL-3.0 | COBOL | `src/` (motor, editor y creador de ítems) | 3 |
| loco | kam-remake | Kromster80/kam_remake | AGPL-3.0 | Delphi | `src/` | 2 |
| loco | fpps4 | red-prig/fpPS4 | LGPL-2.1 | Free Pascal | Todo | 2 |

En los repos de Lazarus y Free Pascal solo se toman `.pas`, `.dpr` e `.inc`, igual que en Delphi; los `.lpr` y `.pp` quedan fuera.

## Resultados por repositorio

Fuente: `docs/contenido/progreso/progreso.json`, clave `corpus`, último registro. Archivo suelto, destino `java`; los estados son iguales en los cinco destinos porque lo que falla, falla en el lexer o el parser.

| Repo | Archivos | ok | Cobertura media de los ok |
| --- | --- | --- | --- |
| carddemo | 44 | 81,8 % | 0,67 |
| cobol-programming-course | 32 | 93,8 % | 0,80 |
| zopeneditor-sample | 5 | 100 % | 0,87 |
| cobolcraft | 176 | 93,8 % | 0,64 |
| proleap-tests | 759 | 73,8 % | 0,68 |
| horse | 193 | 90,7 % | 0,15 |
| delphimvcframework | 359 | 93,0 % | 0,10 |

En Delphi casi todo se reconoce, pero la cobertura es baja: el código real usa genéricos de la RTL, interfaces múltiples, eventos y RTTI, que quedan como `TODO`. Los proyectos que no terminan superan el límite de 200 archivos (por ejemplo, CobolCraft `src/` con 209 y NIST con 510). La mediana por invocación es 1 ms.

## Qué encontró

La primera corrida reconoció el 44,5 % de los archivos, sin pánicos ni timeouts. Lo que bloqueaba el parseo, y cómo se resolvió:

| Construcción | Archivos bloqueados | Solución |
| --- | --- | --- |
| Nombres de usuario con prefijo `END-` (`END-ROUTINE.`, `END-OF-FILE`) | 284 COBOL | Solo la lista cerrada de terminadores (`END-IF`, `END-PERFORM`…) cierra alcance |
| Atributos, métodos anónimos, `reference to`, genéricos en expresiones | 250 Delphi | El parser los reconoce y los salta con un warning por archivo y categoría |
| `SET … TO ENTRY`, literales `X"…"`/`Z"…"`/`N"…"`, `PERFORM UNTIL EXIT` | 65 COBOL | Lexer y parser |
| `{$IFDEF}`/`{$IF}`/`{$ELSE}` | 35 Delphi | Se evalúan con un conjunto de símbolos fijo antes de parsear |
| `inherited` en expresiones, `class constructor`, `var` en línea, `deprecated 'msg'`, `exports` | 27 Delphi | Parser; reproductores en `worker/tests/delphi_modern.rs` |

Dos fallos no daban error. Con letras en las columnas 1 a 6 (marcas de cambio de mainframe), el motor dejaba de tratar el archivo como formato fijo y la cobertura caía sin aviso; ahora el área de secuencia admite cualquier carácter. Y en modo proyecto, un archivo de más de 64 KiB abortaba el proyecto entero; ahora se omite con un warning, igual que un archivo con error de sintaxis.

Los reproductores se escribieron desde cero (de 6 a 25 líneas, sin código de terceros). `make reduce` recorta automáticamente una entrada que cause pánico o timeout.

## COBOL: CALL, funciones intrínsecas y cadenas

- `CALL "PROG" USING …` en archivo suelto genera un stub con el nombre del programa llamado, que recibe los campos y falla al ejecutarse, con `COBOL-CALL-MISSING`. En modo proyecto enlaza el módulo real. `CALL` con el nombre en una variable se despacha entre los programas posibles en modo proyecto ([Motor](motor.md#reglas)). En los proyectos del corpus hay 2 y los dos llaman a programas que no están en el proyecto, así que las cifras no cambian.
- `COBOL-FUNCTION`: CURRENT-DATE, UPPER-CASE, LOWER-CASE, LENGTH, TRIM, NUMVAL, MOD, REM, INTEGER, INTEGER-PART, MAX, MIN, ABS, REVERSE, ORD, CHAR y SQRT. RANDOM y las desconocidas quedan como `TODO`.
- `COBOL-STRING`: `STRING` con `DELIMITED BY`, `WITH POINTER` y `ON OVERFLOW`; `UNSTRING` con un delimitador.
- La modificación de referencia `X(inicio:largo)` se traduce en lectura, también sobre el resultado de una función.

## COBOL: COPY REPLACING

En modo proyecto, `COPY … REPLACING` se aplica al expandir el copybook ([Arquitectura](arquitectura.md#modo-proyecto)). Con el motor 3.0.5 quedaban 403 avisos de reemplazo sin aplicar en los proyectos del corpus; con 3.0.6 quedan 0. Las sentencias traducidas en los proyectos que terminan pasaron de 13 231 a 13 464, y el proyecto `tests` de CobolCraft subió de 0,680 a 0,756 de cobertura. En zopeneditor la cobertura bajó un poco (0,758 a 0,746 en `sam`) porque ahora se reconocen más sentencias de los copybooks reemplazados, no porque se traduzcan menos. Ningún estado cambió: los proyectos de NIST y de `src/` de CobolCraft, que son los que más usan `REPLACING`, siguen fuera por el límite de archivos.

## Clases Delphi

Se traducen clases simples: herencia simple, secciones de visibilidad, campos, `constructor Create` con `inherited`, `destructor Destroy; override;`, `Free`/`FreeAndNil`, `Self`, `virtual`/`override`/`abstract` con despacho dinámico, propiedades con `read`/`write`, `nil`, `Assigned` e igualdad de referencias.

| Destino | Clase | Despacho virtual | Constructor |
| --- | --- | --- | --- |
| Java | Clase interna con `extends`; no virtuales `final`, `@Override` | Nativo | `new Foo().create(args)`, que devuelve `this` |
| Node | `class X extends Base` | Nativo | `create` que devuelve `this` |
| Python | `class X(Base)`; `__init__` fija los valores por defecto | Nativo | `create` que devuelve `self` |
| Go | `struct` con la base embebida; `asBase()` para convertir | Interfaz `XVirtual` y un campo `vtX` por nivel, enlazado por la fábrica | `newXCreate(args)` |
| Rust | Una `struct` plana por jerarquía con etiqueta de clase, en `Option<Rc<RefCell<…>>>` | `match` sobre la etiqueta | `Raiz::new_x_create(args)` |

`inherited` es siempre una llamada estática. El constructor corre sobre un objeto con todos los campos ya inicializados, así que un virtual llamado desde el constructor despacha a la clase real, como en Delphi.

### Interfaces y genéricos

Una interfaz (`IFoo = interface … end`, con o sin GUID) se traduce como la raíz abstracta de las clases que la implementan. Una clase la implementa con `class(TInterfacedObject, IFoo)` o `class(IFoo)`; sus métodos que coinciden por nombre pasan a ser `override` públicos. `IInterface`, `IUnknown` e `IInvokable` se ignoran, y `TInterfacedObject` cuenta como `TObject`.

| Destino | Interfaz |
| --- | --- |
| Java | `interface IFoo` y `class Foo implements IFoo` |
| Python | `class IFoo(abc.ABC)` con `@abc.abstractmethod` |
| Node | Clase base con métodos que lanzan error; JavaScript no tiene interfaces |
| Go | `struct` raíz más la interfaz nativa `IFooVirtual` que usa el despacho |
| Rust | La misma `struct` por jerarquía con despacho por etiqueta; no se genera un `trait` |

Una clase genérica (`TCaja<T> = class`) se instancia por cada uso concreto del programa (`TCaja<Integer>` da `CajaInteger`, `TPar<string>` da `ParString`). Se copia la clase y sus métodos con el tipo sustituido; es la monomorfización que hace un compilador. Hay un tope de 64 instancias por archivo. Los genéricos de la RTL (`TList<T>`, `TDictionary<K,V>`), los métodos genéricos (`function Foo<T>`), las restricciones que dependen del tipo y una clase genérica sin usos concretos siguen como `TODO`.

Con el motor 3.0.8 la cobertura de horse pasó de 0,145 a 0,161 y la de DMVCFramework de 0,096 a 0,110; en los proyectos de horse se traducen entre 26 y 38 sentencias más. Los avisos `DELPHI-CLASS` por interfaces bajaron de 285 a 127 (en Java); los que quedan son clases con varias interfaces, que es lo común en esos repos. Ningún estado cambió y no hay pánicos.

Quedan como `TODO` con `DELPHI-CLASS`: una clase que implementa varias interfaces o que hereda de una clase e implementa interfaces, `class of`, métodos de clase, eventos, `is`/`as`, propiedades indexadas, sobrecarga, records con métodos y métodos que escriben variables globales. Una rutina pública que recibe o devuelve objetos no se exporta a otras unidades.

## SQL embebido

`COBOL-SQL` traduce `EXEC SQL` a consultas parametrizadas: `SELECT … INTO` de una fila, `INSERT`, `UPDATE`, `DELETE`, `COMMIT`/`ROLLBACK` y cursores (`DECLARE`, `OPEN`, `FETCH INTO`, `CLOSE`). Cada variable host `:WS-X` es un parámetro posicional `?`; nunca se concatena. Los indicadores (`:WS-X:IND-X`) quedan en -1 si la columna es NULL. `SQLCODE` es una variable del programa: 0, 100 sin fila, -811 si un `SELECT INTO` trae varias filas, -501 con un cursor cerrado y negativo ante cualquier error.

| Destino | Conexión (inyectada, sin credenciales en el código) | Consulta |
| --- | --- | --- |
| Java | `JdbcTemplate` en el constructor; URL en `DB_URL` | `queryForObject`, `update`, `query` |
| Node | `useDb(conexion)` con `async query(sql, params)` | Las rutinas con SQL pasan a `async` |
| Python | `use_db(conexion)` DB-API 2.0, estilo `qmark` | `execute`, `fetchmany(2)`, `rowcount` |
| Go | `UseDB(*sql.DB)` | `QueryRow().Scan`, `Exec`, `Query` |
| Rust | `use_db(Box<dyn Db>)`, trait generado sin dependencias | Métodos del trait |

Queda como `TODO` con `COBOL-EXEC-SQL`: `WHENEVER`, SQL dinámico, `WHERE CURRENT OF`, `INCLUDE` distinto de `SQLCA`, `OPEN … USING` y variables host que son grupos o de tipo no soportado. `INCLUDE SQLCA`, `FOR UPDATE` y `WITH HOLD` se ignoran con `COBOL-SQL-PARTIAL`.

GnuCOBOL no trae precompilador, así que no hay SQL en `samples/`. La prueba ignorada `worker/tests/sql_run.rs` ejecuta `case-cobol-sql-run` en los cinco destinos (Python contra SQLite en memoria; los demás contra un doble que registra SQL y parámetros) y compara con `run-output.txt`. En el corpus, los `EXEC SQL` sin traducir bajaron de 9 a 3 en carddemo, de 31 a 10 en el curso y de 57 a 35 en proleap. Lo que más queda: variables host de grupo e `INCLUDE` de miembros DCLGEN.

Límites: un NULL sin indicador deja cero o espacios (DB2 daría -305); Go no detecta -811 porque `QueryRow` toma la primera fila; un driver con marcadores `$1` necesita adaptador; en modo proyecto de Node, una rutina de otro módulo que llama a SQL no se vuelve `async`.

## Marcas TODO

Lo no traducido queda como `TODO(legacy2modern): CODIGO (linea N)` con la sentencia original completa en un comentario de varias líneas, hasta 40 líneas o 4 KiB. Cada línea pasa por `comment_safe`: ni `*/`, ni `\u000a` de Java, ni saltos Unicode pueden cerrar el comentario (`worker/tests/hostile.rs`). En Delphi la marca todavía no lleva número de línea.

## Fuera de alcance

CICS, IMS/DLI, MQ, BMS y JCL en COBOL; VCL/FMX, COM y RTTI en Delphi. Aparecen en el corpus y bajan los números.

## CICS e IMS/DLI: evaluación

Hoy cada bloque `EXEC CICS` o `EXEC DLI` queda como `TODO` con `COBOL-UNKNOWN` ("Bloque EXEC no SQL"). Antes de escribir una capa de traducción se midió cuánto pesan en el corpus y cuánto subiría la cobertura.

### Cuántos hay

Sentencias completas `EXEC … END-EXEC` fuera de comentarios, en todos los `.cbl`, `.cob` y `.cpy` descargados (`make exec`, 2026-12-06):

| Repo | Archivos COBOL | Con CICS | `EXEC CICS` | Con DLI | `EXEC DLI` |
| --- | --- | --- | --- | --- | --- |
| carddemo | 106 | 25 | 240 | 4 | 26 |
| proleap-tests | 829 | 6 | 16 | 0 | 0 |
| cobol-programming-course | 32 | 0 | 0 | 0 | 0 |
| zopeneditor-sample | 13 | 0 | 0 | 0 | 0 |
| cobolcraft | 268 | 0 | 0 | 0 | 0 |

Verbos en carddemo: `RETURN` 38, `XCTL` 32, `READ` 27, `SEND MAP` 26, `RECEIVE MAP` 21, `SYNCPOINT` 16, `HANDLE ABEND` 10, `SEND TEXT` 9, `STARTBR`/`READPREV`/`ENDBR` 6 cada uno, `ASKTIME`/`FORMATTIME`/`SEND FROM`/`ABEND`/`REWRITE` 5 cada uno, `READNEXT` 4, `RETRIEVE` y `WRITE` 3, y 8 más con 1 o 2. De DLI: `SCHD` 6, `GNP` 5, `TERM` 4, `GU` 3, `DLET`/`REPL`/`ISRT` 2, `GN` y `CHKP` 1. En proleap son 6 programas de prueba del parser con `RETURN`, `RECEIVE INTO` y `SEND FROM`. Solo 8 de los 38 `RETURN` de carddemo van sin opciones; el resto lleva `TRANSID` y `COMMAREA`.

### Cuánto pesan

Archivo suelto, destino `java`, carddemo:

- los 8 archivos de carddemo que no terminan son programas CICS, pero fallan por el límite de 64 KiB o 5000 líneas, no por CICS;
- de los 36 que terminan, 17 usan CICS; su cobertura media es 0,586 contra 0,666 del repo;
- los bloques EXEC no SQL son 136 de 7404 sentencias (1,8 %). Si se tradujeran todos, la cobertura media de carddemo pasaría de 0,666 a 0,685. Es el techo: ninguna otra cifra del corpus cambia.

Lo que más baja la cobertura de esos programas es otra cosa: los copybooks BMS (`cpy-bms/`) y `DFHCOMMAREA`, que en archivo suelto dan `COBOL-UNDECLARED`, y el acceso a archivos (`COBOL-FILE-IO`).

### Subconjunto y equivalente en cada destino

Si se implementa, este es el orden propuesto. Cada fila necesita algo que hoy el motor no tiene: un runtime inyectado, como el de SQL.

| CICS | Java | Node | Python | Go | Rust |
| --- | --- | --- | --- | --- | --- |
| `RETURN` sin opciones | `return` de `run()` (como `GOBACK`) | `return` | `return` | `return` | `return` |
| `RETURN TRANSID COMMAREA` | `Transacciones.siguiente(transid, commarea)` inyectado | `useTransacciones(t)` | `use_transacciones(t)` | interfaz `Transacciones` | trait `Transacciones` |
| `LINK PROGRAM COMMAREA` | Llamada al módulo, como `CALL USING` | Igual | Igual | Igual | Igual |
| `XCTL PROGRAM COMMAREA` | Llamada al módulo seguida de `return` | Igual | Igual | Igual | Igual |
| `READ`/`WRITE`/`REWRITE`/`DELETE` `FILE RIDFLD` | Repositorio por archivo inyectado (`Optional<T> read(key)`) | `async read(key)` | `read(key) -> T \| None` | `Read(key) (T, bool, error)` | `fn read(&self, key) -> Result<Option<T>>` |
| `STARTBR`/`READNEXT`/`READPREV`/`ENDBR` | Iterador del repositorio | Iterador asíncrono | Generador | Cursor | `Iterator` |
| `SYNCPOINT` | `commit()` de la conexión inyectada de SQL | Igual | Igual | Igual | Igual |
| `ASKTIME`/`FORMATTIME` | `java.time` | `Date` | `datetime` | `time` | `std::time` y formateo propio |
| `ABEND`, `HANDLE ABEND` | Excepción y `try` | `throw` | `raise` | `panic` y `recover` | `panic!` |
| `RESP`/`DFHRESP` | Código devuelto por el runtime | Igual | Igual | Igual | Igual |
| `SEND`/`RECEIVE MAP`, `SEND TEXT` | Sin equivalente: es la pantalla 3270 (BMS) | | | | |

`EXEC DLI` (`GU`, `GN`, `GNP`, `ISRT`, `REPL`, `DLET`) recorre una base jerárquica IMS. Su equivalente sería un repositorio por segmento con la posición del recorrido, más `SCHD`/`TERM` como apertura y cierre de la sesión. Aparece en 4 archivos de un solo repo.

### Decisión

No se implementa por ahora; queda documentado. Razones:

- el techo medido es +0,019 de cobertura media en un solo repo, y no cambia ningún estado `ok`;
- GnuCOBOL no trae traductor CICS ni IMS, así que la prueba de equivalencia no puede ejecutar el original: lo traducido no se podría verificar byte a byte, que es el criterio de todo lo demás del motor;
- el único subconjunto sin runtime (`RETURN` sin opciones) son 8 sentencias.

Se retoma si entra al corpus código CICS con más peso, o si se agrega un runtime de transacciones y archivos con dobles de prueba, como el de SQL. Las cifras se recalculan con `make exec` y `make run ONLY=carddemo TARGETS=java`.

## Cómo repetirlo

En un servidor Linux con Docker:

```bash
cd tools/corpus
make corpus
make clean-repos
```

| Comando | Qué hace |
| --- | --- |
| `make image` | Construye `legacy2modern/runner:corpus` desde el `worker/` actual |
| `make fetch` | Descarga y sanea los repos en `CORPUS_DIR` (por defecto `$HOME/l2m-corpus/repos`); no repite si el SHA ya está |
| `make run` | Traduce todo y deja `out/corpus-report.md` y `out/corpus.json` |
| `make run ONLY=horse TARGETS=java,python` | Un repo o algunos destinos |
| `make exec` | Cuenta `EXEC CICS` y `EXEC DLI` por repo y por verbo, fuera de comentarios |
| `make reduce FILE=… SOURCE=cobol TARGET=java KIND=panic SIGNATURE=…` | Reduce por líneas una entrada que cause pánico o timeout |
| `make clean-repos` | Borra los repos desde un contenedor (son del uid 10001) |

`make equivalence` vacía `out/`: corre el corpus después o copia sus reportes.

Para agregar un repo: licencia OSI o CC, SHA fijo (`gh api repos/<r>/commits/<rama> --jq .sha`) y una entrada en `manifest.json` con `single.include`, `projects` y `prune`.

## Catálogo de repos públicos

Además de los dos proyectos propios (`cooperativa-cobol` y `facturacion-delphi`), la app ofrece seis proyectos reales del corpus para migrarlos con un clic. La lista es fija: el usuario elige de ella y nunca escribe una URL.

| id | Repositorio, carpeta | Licencia | Archivos | Líneas | Bytes | Cobertura en el corpus |
| --- | --- | --- | --- | --- | --- | --- |
| `ibm-zopeneditor-sam` | IBM/zopeneditor-sample, `COBOL/`, `COPYBOOK/`, `COPYLIB/` | Apache-2.0 | 6 | 1262 | 48004 | 0,76 |
| `ompf-cobol-curso3` | openmainframeproject/cobol-programming-course, curso #3 | CC-BY-4.0 | 5 | 932 | 49053 | 0,74 |
| `ompf-cobol-curso4` | openmainframeproject/cobol-programming-course, curso #4 `Labs/` | CC-BY-4.0 | 2 | 91 | 3420 | 1,00 |
| `dmvc-bloom-filter` | danieleteti/delphimvcframework, `samples/bloom_filter` | Apache-2.0 | 1 | 478 | 15146 | 0,48 |
| `dmvc-console-colors` | danieleteti/delphimvcframework, `samples/console_colors` | Apache-2.0 | 1 | 143 | 5737 | 0,32 |
| `dmvc-articles-crud` | danieleteti/delphimvcframework, `samples/articles_crud_server` | Apache-2.0 | 10 | 890 | 23242 | 0,14 |

Criterios: `status` `ok` en `out/corpus.json`, a lo sumo 64 KiB y 5000 líneas en total (el límite de una entrada), mezcla de COBOL y Delphi y de tamaños. En Delphi la cobertura es baja en todo el corpus; `dmvc-articles-crud` se incluye a propósito porque es el único servidor real de varias units que cabe, y muestra dónde quedan los `TODO`.

Cómo llega a la imagen:

- La selección vive en `tools/corpus/manifest.json`, clave `catalogo` (repo, proyecto, id y título). `run.py` la ignora.
- `make -C tools/corpus catalogo` resuelve la selección contra los `projects` del manifiesto, descarga cada repo y escribe `worker/catalogo/catalogo.lock.json` con el SHA-256 del tar.
- El `worker/Dockerfile` tiene una etapa `catalogo` que, al construir la imagen, descarga `https://codeload.github.com/<repo>/tar.gz/<commit>`, comprueba el SHA-256 del lock y que el tar declare ese commit, y extrae solo las carpetas elegidas con las extensiones del manifiesto (archivos regulares de hasta 1 MiB, sin enlaces ni rutas con `..`). Copia también el `LICENSE` (o `License.txt`, `NOTICE`) de cada repo.
- La imagen final trae `/opt/migrador/catalogo/<repo>/<proyecto>/`, el `LICENSE` de cada repo y un índice `catalogo.json`. El código de terceros no entra al repositorio git.
- Al arrancar, el worker lee esa carpeta (o la de `MIGRADOR_CATALOGO_DIR`), valida cada proyecto otra vez (id, repo, commit de 40 hex, extensiones, hasta 100 archivos, 64 KiB y 5000 líneas) y descarta el que no cumpla. Los agrega al final de `migrador:samples:projects`, que la API sirve en `GET /api/samples/projects`. Si la carpeta no existe (`cargo test`, desarrollo fuera de Docker) todo queda como antes.
- `migrador-worker samples --projects` imprime ese mismo JSON.

Cada entrada del catálogo trae, además de `id`, `sourceLanguage`, `title` y `files`, los campos `origen` (`repo`, `commit`, `url` al árbol en ese commit, `licencia`, `ruta`), `archivos` y `lineas`. La interfaz muestra el origen, el commit y la licencia; eso, junto con el `LICENSE` copiado en la imagen, cumple el aviso que piden Apache-2.0, MIT y CC-BY-4.0.

Por qué el commit fijo: el código que se muestra y se traduce es exactamente el que se midió en el corpus, el SHA-256 impide que cambie sin que nadie lo note y el resultado es reproducible.

Por qué no se aceptan URLs arbitrarias: descargar lo que pide el usuario convertiría al worker en un cliente HTTP controlado desde afuera (SSRF hacia la red interna o los metadatos de la nube), permitiría tars enormes o bombas de compresión y traería contenido sin licencia revisada. Con la lista fija nada se descarga en tiempo de ejecución. El modelo de amenazas, el diseño que haría falta (solo `codeload.github.com`, IP fijada y filtrada, sin redirecciones, topes y licencia) y la decisión de no hacerlo por ahora están en [Seguridad, R14](seguridad.md#r14-urls-de-repos-públicos).

Para cambiar la selección: editar `catalogo` en el manifiesto (solo proyectos que ya den `ok` en el corpus), correr `make -C tools/corpus catalogo` y reconstruir el worker (`docker compose build worker`). Si GitHub cambia el tar de un commit, la construcción falla por el SHA-256; `make catalogo` lo vuelve a fijar después de revisar el cambio.
