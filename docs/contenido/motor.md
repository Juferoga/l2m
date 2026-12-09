# Motor y reglas

El motor (`worker/src/engine/`) es una función pura en Rust: recibe texto y devuelve código, reglas aplicadas, warnings y cobertura. No compila ni ejecuta la entrada. Por qué AST e IR y no expresiones regulares, los límites y el modo proyecto: [Arquitectura](arquitectura.md). Formato del resultado: [contrato](contrato.md).

[![Pipeline del motor: COBOL y Delphi pasan por lexer y parser, bajan a una IR común, se aplican las reglas y cinco emisores generan Java, Node.js, Python, Go y Rust](diagramas/motor-pipeline.svg)](diagramas/motor-pipeline.svg)

Fuente editable: [`motor-pipeline.drawio`](diagramas/motor-pipeline.drawio).

Dos orígenes bajan a una sola IR y cinco emisores la leen: siete piezas en lugar de diez traductores.

## Reglas

El catálogo vive en `rules.rs`, el worker lo publica en Valkey al arrancar y el front lo muestra en la página Reglas (`GET /api/rules`) con el ejemplo traducido a los cinco destinos.

| Origen | Reglas |
| --- | --- |
| COBOL | `COBOL-IF`, `COBOL-DISPLAY` (a logger por defecto o a la salida estándar con `display: "stdout"`; en el CLI, `--display stdout`), `COBOL-MOVE` (MOVE, SET, INITIALIZE), `COBOL-ARITH` (ADD, SUBTRACT, MULTIPLY, DIVIDE, COMPUTE), `COBOL-PERFORM`, `COBOL-EVALUATE`, `COBOL-DATA` (WORKING-STORAGE a campos tipados), `COBOL-PARAGRAPH`, `COBOL-STOP`, `COBOL-CALL`, `COBOL-COPYBOOK` (solo proyecto), `COBOL-FUNCTION` (intrínsecas y modificación de referencia), `COBOL-STRING` (STRING, UNSTRING), `COBOL-SQL` (EXEC SQL a consultas parametrizadas con SQLCODE), `COBOL-FILE` (archivos LINE SEQUENTIAL con OPEN, READ, WRITE, CLOSE y FILE STATUS) |
| Delphi | `DELPHI-PROGRAM`, `DELPHI-VAR`, `DELPHI-ASSIGN`, `DELPHI-IF`, `DELPHI-LOOP` (for, while, repeat), `DELPHI-WRITELN` (igual que `COBOL-DISPLAY`: logger por defecto o salida estándar), `DELPHI-CASE`, `DELPHI-ROUTINE`, `DELPHI-STRING`, `DELPHI-UNIT` (solo proyecto) |

`FUNCTION NUMVAL` lee el texto directo a decimal exacto (BigDecimal en Java, `Decimal` en Python y entero escalado en Node, Go y Rust), sin pasar por coma flotante. Sigue a GnuCOBOL 3.2: acepta espacios, signo `+` o `-` adelante o atrás y `CR` o `DB` al final; en un texto inválido toma los dígitos que encuentra (`1e3` da 13) y no usa notación científica. `FUNCTION TEST-NUMVAL` devuelve 0 si el texto es válido y, si no, la posición del primer carácter inválido, así que el `IF` de validación típico se traduce. Los helpers van una sola vez por archivo, junto a `fitPic` y `fmtPic`. `NUMVAL-C` y `DECIMAL-POINT IS COMMA` siguen sin soporte.

En un archivo suelto, `COBOL-CALL` genera un stub que falla al ejecutarse; en un proyecto enlaza el módulo. `CALL WS-PROG` (nombre en una variable) se resuelve en modo proyecto: si `WS-PROG` solo recibe literales del mismo programa (`VALUE` y `MOVE` de un literal, sin `REDEFINES`, `OCCURS` ni escrituras al grupo que la contiene), se despacha entre esos programas; si no, entre todos los programas del proyecto que aceptan los parámetros, con `COBOL-CALL-DYNAMIC`. El despacho compara el valor con cada nombre, como `IF WS-PROG = "SUMAR"`, y un valor desconocido falla al ejecutarse.

En `COBOL-DATA`, un `VALUE` dentro de una tabla `OCCURS` de una dimensión (`10 WS-ESTADO PIC X VALUE "P".` bajo `05 WS-VENTA OCCURS 7 TIMES`, o `PIC 9 OCCURS 5 VALUE 1`) se copia en cada elemento del arreglo; los campos sin `VALUE` quedan con el valor por defecto del destino.

`INITIALIZE` de un grupo o una tabla con `OCCURS` pone espacios o ceros según el tipo en cada campo: sin subíndice recorre los arreglos completos y con subíndice (`INITIALIZE TABLA(I)`) inicializa solo ese elemento; `FILLER` no se toca. Quedan como `TODO` `OCCURS DEPENDING ON`, un `OCCURS` dentro de otro e `INITIALIZE` con modificación de referencia ([#260](https://github.com/Juferoga/l2m/pull/260)).

Un entero con `PIC` de más de 15 dígitos (`PIC 9(18)`, `S9(18)`, `COMP`, `COMP-3`) es `BigInt` en Node, porque un `Number` solo representa 53 bits exactos; en todos los destinos el truncamiento al guardar se calcula en `i128` ([#258](https://github.com/Juferoga/l2m/pull/258)).

`REDEFINES` comparte un búfer de bytes con la semántica de GnuCOBOL ([#190](https://github.com/Juferoga/l2m/pull/190)). Desde el motor 3.4.0 el redefinidor puede tener `PIC` editada numérica (`-9(9).9(9)`, `Z(13).99`, `-.9(18)`): es una vista de texto del ancho de la `PIC`, y `MOVE`, `COMPUTE`, `ADD … GIVING`, `ACCEPT` e `INITIALIZE` de un valor numérico escriben los bytes editados. Un registro que contiene un `REDEFINES` anidado y que el procedimiento nombra como grupo comparte el búfer completo, así que `DISPLAY` y `MOVE` del grupo copian los bytes reales. `REDEFINES` en `LOCAL-STORAGE` se admite igual que en `WORKING-STORAGE`. Quedan con `COBOL-REDEFINES` `ROUNDED` sobre un campo editado compartido, `MOVE` de un alfanumérico a un campo editado compartido y un grupo compartido usado como variable host de SQL ([#283](https://github.com/Juferoga/l2m/pull/283)).

## Delphi

Además de las reglas de la tabla, el motor 3.4.0 traduce en Delphi y Free Pascal:

- **Tipos no reconocidos como opacos.** Un tipo que el motor no conoce (`TObject`, `TStrings`, un tipo de otra unit o de la RTL) en una firma, un campo, una variable, una propiedad o un alias se trata como opaco: `Object` en Java, `object` en Python, `any` en Go, `Option<Rc<dyn Any>>` en Rust y sin tipo en Node. Asignarlo, pasarlo, devolverlo, `Assigned(x)` y comparar con `nil` se traducen; usar sus miembros, hacer aritmética o convertirlo queda como `TODO` solo en esa sentencia ([#229](https://github.com/Juferoga/l2m/pull/229), [#246](https://github.com/Juferoga/l2m/pull/246)).
- **Herencia entre clases propias, métodos de clase y sobrecarga.** Los métodos de clase salen como rutinas libres (`<Clase>_<Nombre>`), las sobrecargas se resuelven por aridad y por tipo (un empate queda como `TODO`), se respeta la ocultación de Delphi, se traducen las constantes de clase e `inherited` con y sin nombre, también en expresiones y sobre propiedades. Los constructores sobrecargados reciben nombres distintos (`create`, `create2`) ([#249](https://github.com/Juferoga/l2m/pull/249)).
- **Clases, tipos y rutinas entre units del proyecto.** En modo proyecto, cuando un archivo usa una clase, un record o una interfaz declarados en la sección `interface` de otra unit (o una rutina o variable pública que los lleva en su firma), los dos archivos se bajan juntos a un solo programa y los miembros, la herencia y los métodos redefinidos se resuelven entre units. La unidad de agrupación es el programa: cada `program` toma la clausura transitiva de su `uses`, y una unit compartida por dos programas se emite en el grupo de cada uno. Solo se une lo que comparte objetos: las units que solo ofrecen rutinas, constantes o alias (`TPublico = Integer`) siguen siendo un módulo propio y se importan por sus rutinas. Un archivo que usa una unit ya agrupada, o que forma un ciclo `uses` con ella, entra al mismo grupo, porque una unit agrupada no se puede importar desde fuera. Dentro del grupo, las units se bajan en tres pasadas: primero la sección `interface` de todas, en el orden de `uses` de interfaz; después la sección `implementation`, con su propio `uses`, que ya ve todo lo exportado; por último los cuerpos. Por eso un ciclo entre la `interface` de una unit y la `implementation` de otra se resuelve sin perder rutinas ni dar un `DELPHI-UNIT-MISSING` falso. `Exception` y las demás clases estándar se crean una sola vez por grupo, y las `initialization` se ejecutan en el recorrido en profundidad del `uses` del programa, como Free Pascal (con `uses UM, UA, UZ` y `UA` que usa `UZ`, el orden es `UM`, `UZ`, `UA`). En Rust, un método de una clase que llama a una rutina de otra unit del proyecto crea una instancia nueva de ese módulo para la llamada, así que no comparte con el resto del programa las variables globales de esa unit; tampoco puede llamar a una rutina del propio programa que use variables globales, porque el método no recibe el programa. No se comparte la instancia como en COBOL (`RunUnit`) porque el método tampoco la recibe y el llamador la tiene prestada con `borrow_mut` mientras corre, de modo que reentrar fallaría. En cambio el motor lo avisa con un `DELPHI-CLASS` en la línea de la llamada cuando la unit llamada tiene variables globales o la rutina las usa; los otros cuatro destinos sí comparten ese estado y dan el mismo resultado que Free Pascal. Quedan fuera los genéricos entre units, los nombres calificados con la unit y las variables globales dentro de métodos. En el informe, cada archivo del grupo apunta al mismo archivo generado.
- **Rutinas de la RTL.** Unas 35 rutinas comunes de cadenas, conversión y matemática (`Copy`, `Delete`, `Insert`, `StringReplace`, `PosEx`, `StrToIntDef`, `StrToFloatDef`, `Max`, `Floor`, `SetLength` de cadenas, entre otras) con la semántica de Free Pascal; los helpers se emiten solo si se usan y una rutina del programa con el mismo nombre tiene prioridad. `div` y `mod` truncan como en FPC en los cinco destinos (`-7 div 2` da -3) ([#247](https://github.com/Juferoga/l2m/pull/247)).
- **Records como tipos valor.** Se copian al asignar y al pasarlos por valor, y se comparten con `var`; pueden tener métodos y propiedades.
- **Arreglos dinámicos.** `array of`, `SetLength`, `Length`, `High`, `Inc`/`Dec` sobre elementos y literales de arreglo.
- **Excepciones reales.** `try..except`, `try..finally`, `on E: T do`, `raise` y `E.Message`, con las clases estándar de excepción (`EConvertError`, `EDivByZero` y otras) y las del programa. Java y Node usan `try`/`catch`/`finally`, Python `try`/`except`/`finally`, Go `panic` y `recover`, y Rust `catch_unwind` ([#261](https://github.com/Juferoga/l2m/pull/261)).
- **Colecciones de la RTL.** `TObject`, `TStrings`/`TStringList`, `TList<T>`, `TObjectList<T>` y `TDictionary<K,V>` (también con `specialize`) son clases conocidas: cada destino usa su colección nativa con la semántica de Free Pascal 3.2.2, y `TObjectList` libera sus elementos después de vaciarse. Los errores de las colecciones (índice fuera de rango, `Insert` en una lista ordenada, clave inexistente o duplicada) lanzan la misma excepción que `raise` y se capturan con `try..except` ([#271](https://github.com/Juferoga/l2m/issues/271), [#272](https://github.com/Juferoga/l2m/issues/272)). Limitación conocida: el `Sort` de Free Pascal es un quicksort que no es estable, así que dos cadenas que solo difieren en mayúsculas pueden quedar en otro orden que en los destinos, que ordenan de forma estable.
- **Fechas, bytes y GUID de la RTL.** `TBytes` es un arreglo dinámico de enteros, `TDateTime`, `TDate` y `TTime` son `Double` y `TGUID` es texto con la forma canónica `{XXXXXXXX-…}`. `EncodeDate`, `DecodeDate`, `DaysBetween`, `IncDay`, `Date`, `Time`, `Now`, `CreateGUID`, `GUIDToString` y `TGUID.NewGuid` se traducen con la semántica de Free Pascal 3.2.2, y `FormatDateTime` con un formato literal (`yyyy`, `mm`, `dd`, `hh`, `nn`, `ss` y sus formas cortas). Las rutinas de fecha están escritas en Pascal dentro del motor y se bajan al IR solo si se usan, así que los cinco destinos comparten la misma semántica; un tipo o una rutina del programa con el mismo nombre tiene prioridad ([#282](https://github.com/Juferoga/l2m/pull/282)).
- **Operaciones de bits sobre enteros.** `and`, `or`, `xor`, `not`, `shl` y `shr` con la semántica de Free Pascal 3.2.2 en x86_64: `Integer` envuelve en 32 bits e `Int64` en 64, `shr` es un desplazamiento lógico (`-1 shr 28` da 15 con `Integer` y 68719476735 con `Int64`), la cuenta se enmascara al ancho (si `I` es un `Integer` que vale 1, `I shl 33` da 2), `Byte`, `Word` y `Cardinal` se tratan sin signo (`not` de un `Byte` 0 da 255) y las expresiones con solo constantes se pliegan en 64 bits como hace el compilador (`1 shl 31` da 2147483648). Java usa `&`, `|`, `^`, `~`, `<<` y `>>>`; Node opera en 32 bits nativos y pasa por `BigInt` para `Int64`; Python enmascara con `_rtl_shl` y `_rtl_shr` de su runtime; Go usa `rtlShl32`, `rtlShr32`, `rtlShl64` y `rtlShr64`, y Rust `wrapping_shl` y `wrapping_shr` ([#289](https://github.com/Juferoga/l2m/issues/289)). Como el motor guarda `Byte`, `Word` y `Cardinal` en un entero con signo, asignar a una de esas variables un valor fuera de su rango no lo recorta como Free Pascal; en Node un `Int64` sigue siendo `Number`, exacto solo hasta 2^53.

Cada una tiene su prueba de equivalencia contra Free Pascal en los cinco destinos (`worker/tests/delphi_*.rs`; las de units entre archivos, en `worker/tests/delphi_units.rs`).

## Warnings

| Código | Severidad | Motivo |
| --- | --- | --- |
| `COBOL-GOTO`, `DELPHI-GOTO` | blocking | Sin equivalente estructurado; el flujo sigue de largo |
| `COBOL-REDEFINES` | warning | Un `REDEFINES` cuyo almacenamiento compartido no se pudo representar |
| `COBOL-COPY` | warning | Copybook no disponible en un archivo suelto |
| `COBOL-CALL-MISSING`, `COBOL-COPY-MISSING`, `DELPHI-UNIT-MISSING` | warning | El programa, copybook o unit no está en el proyecto |
| `COBOL-CALL-DYNAMIC` | warning | `CALL` con el nombre en una variable que no recibe solo literales; se despacha por tabla entre los programas del proyecto |
| `COBOL-EXEC-SQL` | warning | WHENEVER, SQL dinámico, WHERE CURRENT OF o variables host no soportadas |
| `COBOL-SQL-PARTIAL` | warning | Se ignoró INCLUDE SQLCA, FOR UPDATE o WITH HOLD |
| `COBOL-CALL` | warning | `CALL` con una forma que el modo proyecto no traduce (`RETURNING`, literales o campos elementales como parámetro) |
| `COBOL-FILE-IO` | warning | Archivo INDEXED o RELATIVE, acceso RANDOM o DYNAMIC, REWRITE, DELETE, START, SORT o un registro que no es DISPLAY |
| `COBOL-SCREEN` | blocking | `SCREEN SECTION` y `DISPLAY`/`ACCEPT` de pantalla: la interfaz de terminal requiere migración manual |
| `COBOL-OCCURS` | warning | OCCURS en grupo, anidado o con DEPENDING ON; nivel 88 de un elemento de OCCURS usado sin subíndice |
| `COBOL-LEVEL88`, `COBOL-UNDECLARED` | info | Nivel 88 expandido (con subíndice si cuelga de un elemento de OCCURS); variable con tipo inferido |
| `DELPHI-POINTER`, `DELPHI-WITH`, `DELPHI-CLASS`, `DELPHI-VAR-PARAM` | warning | Sin equivalente seguro (en clases: lo heredado de una clase que no está en el programa, miembros de `TStringList` fuera de alcance (`Objects`, archivos, streams, eventos), `TList` sin tipo, `class of`, eventos, `is`/`as`, `class var`, `class property`, tipos anidados, constructores de clase, propiedades indexadas, una sobrecarga ambigua, métodos que usan variables globales; en Rust, también la llamada desde un método a una rutina que usa variables globales o a una unit que las tiene, que no comparte ese estado) |
| `DELPHI-ASM` | error | Ensamblador en línea |
| `COBOL-UNKNOWN`, `DELPHI-UNKNOWN` | warning | Sentencia no soportada |

## Archivos secuenciales

`COBOL-FILE` traduce los archivos `ORGANIZATION IS LINE SEQUENTIAL` con acceso secuencial: `SELECT … ASSIGN TO` un literal o una variable, `OPTIONAL`, `FILE STATUS IS`, el `FD` con sus registros de nivel 01, `OPEN INPUT|OUTPUT|EXTEND`, `READ [INTO] AT END / NOT AT END`, `WRITE [FROM] [BEFORE|AFTER ADVANCING n LINES|PAGE]` y `CLOSE`. Cada emisor agrega a su runtime unas funciones de la biblioteca estándar, sin dependencias.

La semántica es la de GnuCOBOL 3.2, comprobada contra `cobc`:

- Lectura: se quita el salto de línea (y un `\r` final) y el texto se rellena con espacios o se corta al largo del registro. Una línea más larga que el registro se parte en varios registros: los primeros con estado `06` y el último con `00`.
- Escritura: se quitan los espacios al final y se agrega `\n`. `ADVANCING` escribe los saltos antes o después del registro como `cobc`.
- `FILE STATUS`: `00`, `05` (OPTIONAL que no existe), `06`, `10` (fin), `30`, `35` (no existe), `37`, `41` (ya abierto), `42` (no abierto), `46` (lectura tras el fin), `47` y `48` (modo equivocado).
- Sin `FILE STATUS`, un error termina el programa con código 1 y el mensaje de `libcob` en la salida de error (sin el detalle de la ruta que agrega `libcob` al final).
- Los numéricos del registro van en DISPLAY; el signo negativo usa el sobrepunzonado final de GnuCOBOL (`-12.50` en `S9(4)V99` se escribe `00125p`).
- La ruta sale del `ASSIGN`. Si existe la variable de entorno `DD_<nombre>` o `dd_<nombre>` (con lo que no es letra ni dígito cambiado por `_`), se usa su valor, como en GnuCOBOL. No se mira la variable sin prefijo para que una variable común del sistema no cambie la ruta sin querer.
- Las posiciones del registro son caracteres, no bytes: un archivo con texto UTF-8 se lee igual en los cinco destinos, pero puede diferir de GnuCOBOL si hay caracteres de más de un byte.

Un grupo no es memoria en la IR, así que el registro se arma y se reparte campo por campo según su posición. Por eso un registro con `REDEFINES`, `OCCURS`, `USAGE` distinto de DISPLAY o `SIGN SEPARATE` queda como `TODO` con `COBOL-FILE-IO`, igual que lo listado en la tabla de warnings. El programa `samples/cooperativa-cobol/standalone/ARCHIVOS.cbl` lee los datos de `ARCHIVOS.datos/`, que el arnés de equivalencia copia junto al ejecutable, y la prueba ignorada `worker/tests/archivos_run.rs` ejecuta `case-cobol-archivos-run` en los cinco destinos y compara la salida y el archivo escrito con los de `cobc`.

Lo que no se traduce no se pierde: queda como `TODO(legacy2modern): <código> (linea N)` con la sentencia original en un comentario (hasta 40 líneas o 4 KiB) y como warning en el reporte.

### Pendientes bloqueantes

Un pendiente es **bloqueante** (`blocking`) cuando cambia el flujo de control: el código generado no se comporta igual al original hasta resolverlo. El resto son informativos: falta una sentencia, pero el programa sigue el mismo camino. En COBOL el motor sube a `blocking`, con el motivo al final del mensaje ("Bloqueante: …"):

- un `GO TO` sin traducir (`COBOL-GOTO`, siempre bloqueante; igual `DELPHI-GOTO`);
- un IF, EVALUATE, PERFORM en línea u otro bloque que quedó como TODO y contiene `GO TO`, `EXIT PARAGRAPH`, `EXIT SECTION`, `EXIT PERFORM` (fuera de un PERFORM que también quedó en el TODO), `EXIT PROGRAM`, `STOP RUN` o `GOBACK`. Ejemplo: un IF de guarda con una condición no soportada (como `FUNCTION NUMVAL-C` o `FUNCTION RANDOM`) y `EXIT PARAGRAPH` que no se traduce deja pasar el registro inválido;
- el TODO que era el único avance de un `PERFORM UNTIL` (en línea o de un párrafo): ni el ciclo ni los párrafos que invoca cambian, ya traducidos, las variables de la condición (o su nivel 88) ni salen de él. Si un TODO del ciclo nombra esas variables, se marca ese; si no, todos los del ciclo. Ejemplo: `PERFORM LEER UNTIL FIN-ARCHIVO` con el `READ … AT END SET FIN-ARCHIVO TO TRUE` como TODO;
- una división, declaración de datos o `DECLARATIVES` que no se reconoció.

`metrics.blocking` cuenta los bloqueantes y el resumen termina en "(N bloqueantes)". La interfaz los muestra primero y con el aviso "La migración tiene N pendientes bloqueantes: el código generado no se comporta igual al original".

## Ejemplo del reto

```cobol
IF AMOUNT > 0
   DISPLAY "VALID"
ELSE
   DISPLAY "INVALID"
END-IF
```

```java
@Component
public class LegacyProgram implements CommandLineRunner {

    private static final Logger logger = LoggerFactory.getLogger(LegacyProgram.class);

    @Override
    public void run(String... args) {
        new Execution().run(args);
    }

    private final class Execution {

        private int amount;

        void run(String... args) {
            if (amount > 0) {
                logger.info("VALID");
            } else {
                logger.info("INVALID");
            }
        }
    }
}
```

Reporte: 3 de 3 sentencias, `COBOL-IF` en la línea 1 y `COBOL-DISPLAY` en las líneas 2 y 4, cobertura 1.0. Las salidas de los cinco destinos están en `worker/tests/fixtures/sample-cobol-desafio/`.

## Servicio Java reentrante

El bean de Spring (`@Component` o `@Service`) es un singleton sin estado mutable: solo guarda el logger y lo que se inyecta (`JdbcTemplate` y los programas llamados). La WORKING-STORAGE, los records de archivos, las variables globales de una unit Delphi, las áreas de memoria, el estado SQL y la tabla de archivos abiertos viven en la clase interna `Execution`, con los párrafos, las rutinas y los helpers. Cada llamada al bean (`run`, `call` o una rutina pública de la unit) crea su propia `Execution`, así que dos peticiones concurrentes no comparten datos. Los helpers no reciben el estado como parámetro: lo ven porque se emiten dentro de `Execution`.

En modo proyecto cada ejecución lleva una unidad de ejecución (`Map<Object, Object> runUnit`) que pasa en cada `CALL` (`sumar.call(runUnit, calculo)`). El programa llamado busca ahí su propia `Execution` y la crea la primera vez, así que su WORKING-STORAGE se conserva entre `CALL` de la misma ejecución, como en COBOL, y no se comparte con otras ejecuciones. `LINKAGE` se sigue pasando por referencia. Cada punto de entrada público tiene además una variante sin `runUnit`, que empieza una ejecución nueva; es la que usa el código que llama al servicio desde fuera del proyecto. Por eso una variable global de una unit Delphi ya no se conserva entre dos llamadas externas al servicio: cada una es una ejecución propia, como dos corridas del programa. Quien necesite que varias llamadas compartan ese estado usa la variante con `runUnit` y pasa el mismo mapa en todas. El ejemplo `samples/contador-cobol` lo valida contra cobc, y `worker/tests/java_reentrante.rs` llama a un programa desde dos hilos a la vez.

Node, Python y Go guardan el estado en variables del módulo o del paquete, así que no lo separan entre llamadas concurrentes del mismo proceso. En Node el código sincrónico no se intercala, pero un programa con SQL es `async` y dos ejecuciones superpuestas se pisan en cada `await`. En Python dos hilos comparten los globales del módulo, y en Go dos goroutines comparten las variables del paquete y los mapas `cobFiles` y `sqlCursors`. Rust no tiene el problema: el estado vive en el `struct` del programa, cada `new()` crea uno propio, y la tabla de archivos es `thread_local`.

En modo proyecto, Rust usa su propia unidad de ejecución (`RunUnit`, un mapa de `TypeId` a `Rc<dyn Any>`). Cada programa llamado se guarda como `Rc<RefCell<…>>` y se construye con `with_run_unit(run_unit)`: `shared_program` lo busca en la unidad y lo crea la primera vez, así que si A llama a C y también B llama a C, las dos rutas usan la misma instancia y ven la misma WORKING-STORAGE de C, como en COBOL. `new()` abre una unidad nueva, de modo que dos ejecuciones no comparten nada. El llamado se toma con `borrow_mut()` solo durante la llamada: en una expresión va dentro de un bloque propio y, si un argumento llama a otro programa del proyecto, ese argumento se evalúa antes. En Node, Python y Go el estado del programa vive en el módulo o el paquete, que es único en el proceso, así que A→C y A→B→C ya comparten la WORKING-STORAGE de C. `samples/contador-cobol` lo valida en los 5 destinos (INFORME llama a ACUMULA) y `worker/tests/rust_unidad.rs` compila el caso con rustc.

## Organización del código

Cada archivo largo del motor es una fase completa del compilador (el parser de un origen, la bajada a IR de un origen o el emisor de un destino) y se mantiene en una sola pieza por cohesión: el `impl` de la fase comparte estado y helpers privados, y partirlo por tamaño obligaría a abrir visibilidad sin separar responsabilidades. Solo se sacan a submódulos los bloques que son otra responsabilidad: las cláusulas PICTURE y máscaras de edición (`cobol/lower/picture.rs`), las clases Delphi (`delphi/lower/classes.rs`), el runtime SQL y el de archivos que cada emisor inserta en el código generado (`emit/<destino>/sql.rs` y `emit/<destino>/archivos.rs`), la bajada de archivos (`cobol/lower/files.rs`), el análisis de flujo de Rust (`emit/rust/flujo.rs`) y, desde el motor 3.3.0, lo nuevo de Delphi: tipos opacos, herencia, records, arreglos dinámicos y excepciones (`delphi/lower/opaque.rs`, `herencia.rs`, `records.rs`, `dynamic.rs` y `exceptions.rs`), la RTL (`delphi/rtl.rs` y `emit/<destino>/rtl.rs`) y las excepciones de cada emisor (`emit/<destino>/excepciones.rs`). Es la práctica habitual en compiladores de producción, donde una fase ocupa miles de líneas en un archivo:

| Archivo | Proyecto (versión medida) | Líneas |
| --- | --- | --- |
| [`compiler/rustc_parse/src/parser/expr.rs`](https://github.com/rust-lang/rust/blob/1.100.1/compiler/rustc_parse/src/parser/expr.rs) | rustc, tag `1.100.1` (`20ddd01`) | 4368 |
| [`gcc/cp/parser.cc`](https://github.com/gcc-mirror/gcc/blob/releases/gcc-16.2.0/gcc/cp/parser.cc) | GCC, tag `releases/gcc-16.2.0` (`78d4ac7`) | 57833 |
| [`cobc/typeck.c`](https://github.com/OCamlPro/gnucobol/blob/gnucobol-3.2/cobc/typeck.c) | GnuCOBOL, tag `gnucobol-3.2` (`895b37d`, espejo git) | 15301 |
| [`cobc/parser.y`](https://github.com/OCamlPro/gnucobol/blob/gnucobol-3.2/cobc/parser.y) | GnuCOBOL, tag `gnucobol-3.2` (`895b37d`, espejo git) | 20517 |
| [`compiler/pexpr.pas`](https://github.com/fpc/FPCSource/blob/release_3_2_4/compiler/pexpr.pas) | Free Pascal, tag `release_3_2_4` (`66940ee`) | 4666 |
| `engine/cobol/lower.rs` (+ `lower/picture.rs`) | Legacy2Modern | 4062 (+ 218) |
| `engine/emit/rust.rs` (+ `rust/flujo.rs`, `rust/sql.rs`) | Legacy2Modern | 3300 (+ 450, 144) |
| `engine/cobol/parser.rs` | Legacy2Modern | 3169 |
| `engine/delphi/lower.rs` (+ `lower/classes.rs`) | Legacy2Modern | 2672 (+ 1499) |
| `engine/emit/go.rs` (+ `go/sql.rs`) | Legacy2Modern | 2568 (+ 154) |
| `engine/delphi/parser.rs` | Legacy2Modern | 2858 |
| `engine/emit/java.rs` (+ `java/sql.rs`) | Legacy2Modern | 2013 (+ 100) |
| `engine/emit/node.rs` (+ `node/sql.rs`) | Legacy2Modern | 1770 (+ 97) |
| `engine/emit/python.rs` (+ `python/sql.rs`) | Legacy2Modern | 1691 (+ 106) |

Las cifras externas se midieron con `wc -l` sobre el archivo crudo de cada tag el 2026-12-06; las de Legacy2Modern, con el motor 3.3.0.

## Límites

`CALL` dinámico se resuelve solo en modo proyecto. `COPY REPLACING` se aplica en modo proyecto; la sentencia `REPLACE` no. `EXEC CICS` y `EXEC DLI` quedan fuera de alcance; la medición y la decisión están en [Corpus](corpus.md#cics-e-imsdli-evaluación). En Delphi se traducen interfaces con una sola por clase, clases genéricas propias del programa ([Corpus](corpus.md#interfaces-y-genéricos)), herencia entre clases propias (también entre units del proyecto), métodos de clase, sobrecarga, records, arreglos dinámicos, excepciones y las colecciones de la RTL ([Delphi](#delphi)); una clase que hereda de una clase que no está en el programa (`TComponent`, `TThread`, otra unit) o que implementa varias interfaces se traduce sin esa herencia, y lo que use de ahí queda como `TODO`. Quedan fuera `TList` sin tipo, los métodos genéricos (también entre units), los eventos, los nombres calificados con la unit, `class var`, `class property`, los tipos anidados en una clase, los constructores de clase, el `object` de FPC, los records con partes variantes o con `class operator`, los arreglos de arreglos y los arreglos de varias dimensiones, `raise` sin expresión, `Abort` y `E.ClassName`. La interfaz VCL/FMX no se traduce. El desbordamiento al guardar y `ON SIZE ERROR` sí se modelan.

Cómo se verifica que las reglas funcionan: [Pruebas y calidad](pruebas/index.md).
