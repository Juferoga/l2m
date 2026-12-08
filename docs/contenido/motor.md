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

## Warnings

| Código | Severidad | Motivo |
| --- | --- | --- |
| `COBOL-GOTO`, `DELPHI-GOTO` | blocking | Sin equivalente estructurado; el flujo sigue de largo |
| `COBOL-REDEFINES` | warning | Memoria compartida entre campos |
| `COBOL-COPY` | warning | Copybook no disponible en un archivo suelto |
| `COBOL-CALL-MISSING`, `COBOL-COPY-MISSING`, `DELPHI-UNIT-MISSING` | warning | El programa, copybook o unit no está en el proyecto |
| `COBOL-CALL-DYNAMIC` | warning | `CALL` con el nombre en una variable que no recibe solo literales; se despacha por tabla entre los programas del proyecto |
| `COBOL-EXEC-SQL` | warning | WHENEVER, SQL dinámico, WHERE CURRENT OF o variables host no soportadas |
| `COBOL-SQL-PARTIAL` | warning | Se ignoró INCLUDE SQLCA, FOR UPDATE o WITH HOLD |
| `COBOL-FILE-IO` | warning | Archivo INDEXED, RELATIVE o SEQUENTIAL de registro fijo, acceso RANDOM o DYNAMIC, REWRITE, DELETE, START, SORT o un registro que no es DISPLAY |
| `COBOL-OCCURS` | warning | OCCURS en grupo, anidado o con DEPENDING ON; nivel 88 de un elemento de OCCURS usado sin subíndice |
| `COBOL-LEVEL88`, `COBOL-UNDECLARED` | info | Nivel 88 expandido (con subíndice si cuelga de un elemento de OCCURS); variable con tipo inferido |
| `DELPHI-POINTER`, `DELPHI-WITH`, `DELPHI-CLASS`, `DELPHI-VAR-PARAM` | warning | Sin equivalente seguro (en clases: lo heredado de una clase que no está en el programa, genéricos de la RTL, `class of`, eventos, `is`/`as`, sobrecarga) |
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

    private int amount;

    @Override
    public void run(String... args) {
        if (amount > 0) {
            logger.info("VALID");
        } else {
            logger.info("INVALID");
        }
    }
}
```

Reporte: 3 de 3 sentencias, `COBOL-IF` en la línea 1 y `COBOL-DISPLAY` en las líneas 2 y 4, cobertura 1.0. Las salidas de los cinco destinos están en `worker/tests/fixtures/sample-cobol-desafio/`.

## Organización del código

Cada archivo largo del motor es una fase completa del compilador (el parser de un origen, la bajada a IR de un origen o el emisor de un destino) y se mantiene en una sola pieza por cohesión: el `impl` de la fase comparte estado y helpers privados, y partirlo por tamaño obligaría a abrir visibilidad sin separar responsabilidades. Solo se sacan a submódulos los bloques que son otra responsabilidad: las cláusulas PICTURE y máscaras de edición (`cobol/lower/picture.rs`), las clases Delphi (`delphi/lower/classes.rs`), el runtime SQL y el de archivos que cada emisor inserta en el código generado (`emit/<destino>/sql.rs` y `emit/<destino>/archivos.rs`), la bajada de archivos (`cobol/lower/files.rs`) y el análisis de flujo de Rust (`emit/rust/flujo.rs`). Es la práctica habitual en compiladores de producción, donde una fase ocupa miles de líneas en un archivo:

| Archivo | Proyecto (versión medida) | Líneas |
| --- | --- | --- |
| [`compiler/rustc_parse/src/parser/expr.rs`](https://github.com/rust-lang/rust/blob/1.100.1/compiler/rustc_parse/src/parser/expr.rs) | rustc, tag `1.100.1` (`20ddd01`) | 4368 |
| [`gcc/cp/parser.cc`](https://github.com/gcc-mirror/gcc/blob/releases/gcc-16.2.0/gcc/cp/parser.cc) | GCC, tag `releases/gcc-16.2.0` (`78d4ac7`) | 57833 |
| [`cobc/typeck.c`](https://github.com/OCamlPro/gnucobol/blob/gnucobol-3.2/cobc/typeck.c) | GnuCOBOL, tag `gnucobol-3.2` (`895b37d`, espejo git) | 15301 |
| [`cobc/parser.y`](https://github.com/OCamlPro/gnucobol/blob/gnucobol-3.2/cobc/parser.y) | GnuCOBOL, tag `gnucobol-3.2` (`895b37d`, espejo git) | 20517 |
| [`compiler/pexpr.pas`](https://github.com/fpc/FPCSource/blob/release_3_2_4/compiler/pexpr.pas) | Free Pascal, tag `release_3_2_4` (`66940ee`) | 4666 |
| `engine/cobol/lower.rs` (+ `lower/picture.rs`) | Legacy2Modern | 3601 (+ 218) |
| `engine/emit/rust.rs` (+ `rust/flujo.rs`, `rust/sql.rs`) | Legacy2Modern | 2776 (+ 389, 144) |
| `engine/cobol/parser.rs` | Legacy2Modern | 2395 |
| `engine/delphi/lower.rs` (+ `lower/classes.rs`) | Legacy2Modern | 2273 (+ 973) |
| `engine/emit/go.rs` (+ `go/sql.rs`) | Legacy2Modern | 2169 (+ 154) |
| `engine/delphi/parser.rs` | Legacy2Modern | 1988 |
| `engine/emit/java.rs` (+ `java/sql.rs`) | Legacy2Modern | 1706 (+ 100) |
| `engine/emit/node.rs` (+ `node/sql.rs`) | Legacy2Modern | 1460 (+ 97) |
| `engine/emit/python.rs` (+ `python/sql.rs`) | Legacy2Modern | 1386 (+ 106) |

Las cifras externas se midieron con `wc -l` sobre el archivo crudo de cada tag el 2026-12-06.

## Límites

`CALL` dinámico se resuelve solo en modo proyecto. `COPY REPLACING` se aplica en modo proyecto; la sentencia `REPLACE` no. `EXEC CICS` y `EXEC DLI` quedan fuera de alcance; la medición y la decisión están en [Corpus](corpus.md#cics-e-imsdli-evaluación). En Delphi se traducen interfaces con una sola por clase y clases genéricas propias del programa ([Corpus](corpus.md#interfaces-y-genéricos)); una clase que hereda de una clase que no está en el programa (`TComponent`, `TThread`, otra unit) o que implementa varias interfaces se traduce sin esa herencia, y lo que use de ahí queda como `TODO`; quedan fuera los genéricos de la RTL, los métodos genéricos, los eventos y los métodos de clase. El desbordamiento al guardar y `ON SIZE ERROR` sí se modelan.

Cómo se verifica que las reglas funcionan: [Pruebas y calidad](pruebas/index.md).
