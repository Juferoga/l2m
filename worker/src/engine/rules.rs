use std::collections::{BTreeMap, BTreeSet};

use crate::model::{RuleUsage, Severity, SourceLanguage, Warning};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum Rule {
    CobolIf,
    CobolDisplay,
    CobolMove,
    CobolArith,
    CobolPerform,
    CobolEvaluate,
    CobolData,
    CobolParagraph,
    CobolStop,
    DelphiProgram,
    DelphiVar,
    DelphiAssign,
    DelphiIf,
    DelphiLoop,
    DelphiWriteln,
    DelphiCase,
    DelphiRoutine,
    DelphiString,
    CobolCall,
    CobolCopybook,
    CobolFunction,
    CobolString,
    DelphiUnit,
    CobolSql,
    CobolFile,
}

pub struct RuleInfo {
    pub rule: Rule,
    pub id: &'static str,
    pub source: SourceLanguage,
    pub title: &'static str,
    pub description: &'static str,
    pub example: &'static str,
}

use SourceLanguage::{Cobol, Delphi};

pub const RULES: &[RuleInfo] = &[
    RuleInfo {
        rule: Rule::CobolIf,
        id: "COBOL-IF",
        source: Cobol,
        title: "IF / ELSE / END-IF a if/else",
        description: "Condicionales anidados con AND, OR, NOT, operadores simbólicos y relaciones en palabras (GREATER THAN, EQUAL TO, IS NOT), condiciones abreviadas y niveles 88.",
        example: "IF AMOUNT > 0\n   DISPLAY \"VALID\"\nELSE\n   DISPLAY \"INVALID\"\nEND-IF",
    },
    RuleInfo {
        rule: Rule::CobolDisplay,
        id: "COBOL-DISPLAY",
        source: Cobol,
        title: "DISPLAY a logger",
        description: "DISPLAY se traduce a una llamada al logger del destino, concatenando literales y variables con el formato idiomático (placeholders SLF4J, template literals, %s de logging, Printf). Es el valor por defecto (display=logger). Con la opción display=stdout (--display stdout en la CLI) DISPLAY escribe en la salida estándar tal como el original (System.out.println, print, console.log, fmt.Println, println!), sin fecha ni nivel, y WITH NO ADVANCING omite el salto de línea.",
        example: "DISPLAY \"CLIENTE: \" WS-NAME \" SALDO: \" WS-BALANCE",
    },
    RuleInfo {
        rule: Rule::CobolMove,
        id: "COBOL-MOVE",
        source: Cobol,
        title: "MOVE / SET / INITIALIZE a asignación",
        description: "MOVE x TO a b genera una asignación por destino con conversión de tipos; SET condición TO TRUE asigna el valor del nivel 88; INITIALIZE restablece valores por defecto.",
        example: "MOVE 0 TO WS-TOTAL WS-COUNT\nMOVE \"ACTIVO\" TO WS-STATUS",
    },
    RuleInfo {
        rule: Rule::CobolArith,
        id: "COBOL-ARITH",
        source: Cobol,
        title: "Aritmética COBOL a expresiones",
        description: "COMPUTE, ADD..TO/GIVING, SUBTRACT..FROM, MULTIPLY..BY y DIVIDE..INTO/BY GIVING/REMAINDER se traducen a expresiones con el redondeo (ROUNDED) o truncamiento del campo destino.",
        example: "ADD 1 TO WS-COUNT\nCOMPUTE WS-TOTAL = WS-PRICE * WS-QTY\nDIVIDE WS-TOTAL BY 2 GIVING WS-HALF",
    },
    RuleInfo {
        rule: Rule::CobolPerform,
        id: "COBOL-PERFORM",
        source: Cobol,
        title: "PERFORM a llamadas y ciclos",
        description: "PERFORM párrafo [THRU] se vuelve llamada a método; PERFORM UNTIL, VARYING (con AFTER), n TIMES y PERFORM en línea se vuelven while, for o do-while.",
        example: "PERFORM VARYING WS-I FROM 1 BY 1 UNTIL WS-I > 10\n    ADD WS-I TO WS-SUM\nEND-PERFORM\nPERFORM SHOW-SUM 3 TIMES\nSTOP RUN.\nSHOW-SUM.\n    DISPLAY WS-SUM.",
    },
    RuleInfo {
        rule: Rule::CobolEvaluate,
        id: "COBOL-EVALUATE",
        source: Cobol,
        title: "EVALUATE a switch / if-else",
        description: "EVALUATE sujeto con WHEN, THRU y WHEN OTHER se traduce a switch cuando los valores son literales; EVALUATE TRUE, ALSO y rangos se traducen a cadenas if/else.",
        example: "EVALUATE WS-CODE\n    WHEN 1\n        DISPLAY \"ALTA\"\n    WHEN 2 THRU 4\n        DISPLAY \"MEDIA\"\n    WHEN OTHER\n        DISPLAY \"BAJA\"\nEND-EVALUATE",
    },
    RuleInfo {
        rule: Rule::CobolData,
        id: "COBOL-DATA",
        source: Cobol,
        title: "WORKING-STORAGE a campos tipados",
        description: "Niveles 01/05/77 con PIC: 9(n) a int/long, V o S9 con decimales a BigDecimal/Decimal (float en Node y Go), X(n) a String, VALUE como inicializador, OCCURS simple como arreglo (un VALUE dentro del OCCURS se copia en cada elemento), 78 como constante y 88 como comparación (con subíndice si cuelga de un elemento de OCCURS).",
        example: "WORKING-STORAGE SECTION.\n01 WS-COUNT    PIC 9(4) VALUE 0.\n01 WS-RATE     PIC 9V999 VALUE 0.015.\n01 WS-NAME     PIC X(30) VALUE \"SIN NOMBRE\".\n01 WS-FLAG     PIC X VALUE \"N\".\n   88 WS-DONE  VALUE \"S\".",
    },
    RuleInfo {
        rule: Rule::CobolParagraph,
        id: "COBOL-PARAGRAPH",
        source: Cobol,
        title: "Párrafos y secciones a métodos",
        description: "Cada párrafo o sección se vuelve un método o función; el punto de entrada respeta la caída secuencial entre párrafos hasta STOP RUN. EXIT y CONTINUE se vuelven no-op o return.",
        example: "PROCEDURE DIVISION.\nMAIN-PARA.\n    PERFORM INIT-PARA\n    STOP RUN.\nINIT-PARA.\n    MOVE 0 TO WS-TOTAL.",
    },
    RuleInfo {
        rule: Rule::CobolStop,
        id: "COBOL-STOP",
        source: Cobol,
        title: "STOP RUN / GOBACK a return o salida",
        description: "STOP RUN, GOBACK y EXIT PROGRAM terminan el programa: return en el punto de entrada y salida explícita del proceso dentro de párrafos invocados.",
        example: "IF WS-ERROR > 0\n   DISPLAY \"ERROR\"\n   STOP RUN\nEND-IF\nDISPLAY \"OK\"\nGOBACK.",
    },
    RuleInfo {
        rule: Rule::DelphiProgram,
        id: "DELPHI-PROGRAM",
        source: Delphi,
        title: "program / unit a clase o módulo",
        description: "program se vuelve una clase con punto de entrada (CommandLineRunner, main, __main__); unit se vuelve un servicio o módulo con rutinas públicas según la sección interface.",
        example: "program Hello;\nbegin\n  WriteLn('Hola');\nend.",
    },
    RuleInfo {
        rule: Rule::DelphiVar,
        id: "DELPHI-VAR",
        source: Delphi,
        title: "var / const a declaraciones tipadas",
        description: "Integer, Int64, Double, Currency, String, Boolean y Char se mapean a tipos del destino; const se conserva como constante; arreglos estáticos y enumeraciones simples se traducen.",
        example: "const\n  MaxItems = 10;\nvar\n  Count: Integer;\n  Price: Currency;\n  Name: string;\n  Active: Boolean;",
    },
    RuleInfo {
        rule: Rule::DelphiAssign,
        id: "DELPHI-ASSIGN",
        source: Delphi,
        title: ":= / Inc / Dec a asignación",
        description: "Asignaciones con :=, Inc y Dec se traducen a asignaciones y operadores compuestos con conversión de tipos.",
        example: "Total := Price * Qty;\nInc(Count);",
    },
    RuleInfo {
        rule: Rule::DelphiIf,
        id: "DELPHI-IF",
        source: Delphi,
        title: "if / then / else a if/else",
        description: "if con begin..end, else if encadenados, and/or/not y operadores relacionales.",
        example: "if Total > 100 then\n  WriteLn('Alto')\nelse\nbegin\n  WriteLn('Bajo');\n  Total := 0;\nend;",
    },
    RuleInfo {
        rule: Rule::DelphiLoop,
        id: "DELPHI-LOOP",
        source: Delphi,
        title: "for / while / repeat a ciclos",
        description: "for..to/downto, while..do, repeat..until, Break y Continue se traducen a los ciclos idiomáticos del destino.",
        example: "for I := 1 to 10 do\n  Sum := Sum + I;\nwhile Sum > 0 do\n  Dec(Sum);\nrepeat\n  Inc(N);\nuntil N >= 5;",
    },
    RuleInfo {
        rule: Rule::DelphiWriteln,
        id: "DELPHI-WRITELN",
        source: Delphi,
        title: "WriteLn / Write / ShowMessage a logger",
        description: "WriteLn, Write y ShowMessage se traducen al logger del destino; los formatos de ancho y decimales (x:0:2) se respetan. Es el valor por defecto (display=logger). Con la opción display=stdout (--display stdout en la CLI) escriben en la salida estándar y Write no agrega el salto de línea.",
        example: "WriteLn('Total: ', Total);\nShowMessage('Listo');",
    },
    RuleInfo {
        rule: Rule::DelphiCase,
        id: "DELPHI-CASE",
        source: Delphi,
        title: "case..of..else a switch",
        description: "case con valores, listas y rangos se traduce a switch o if/else según el destino.",
        example: "case Code of\n  1: WriteLn('Uno');\n  2, 3: WriteLn('Dos o tres');\n  4..9: WriteLn('Varios');\nelse\n  WriteLn('Otro');\nend;",
    },
    RuleInfo {
        rule: Rule::DelphiRoutine,
        id: "DELPHI-ROUTINE",
        source: Delphi,
        title: "procedure / function a métodos",
        description: "Rutinas con parámetros, variables locales y Result se traducen a métodos o funciones con return; Exit y Halt se traducen a return o salida del proceso.",
        example: "function Square(X: Integer): Integer;\nbegin\n  Result := X * X;\nend;\n\nprocedure Show(Value: Integer);\nbegin\n  WriteLn(IntToStr(Value));\nend;",
    },
    RuleInfo {
        rule: Rule::DelphiString,
        id: "DELPHI-STRING",
        source: Delphi,
        title: "Cadenas y conversiones",
        description: "Concatenación con +, IntToStr, StrToInt, FloatToStr, FormatFloat, Format, Length, Copy, Pos, UpperCase, LowerCase y Trim.",
        example: "Msg := 'Total: ' + IntToStr(Total) + ' items';\nLine := Format('%s tiene %d años', [Name, Age]);",
    },
    RuleInfo {
        rule: Rule::CobolCall,
        id: "COBOL-CALL",
        source: Cobol,
        title: "CALL USING a llamadas entre módulos",
        description: "Modo proyecto: CALL \"PROGRAMA\" USING grupo se traduce a una llamada al módulo del programa llamado. BY REFERENCE (por defecto) comparte el mismo objeto, así los cambios del llamado vuelven al llamador; BY CONTENT y BY VALUE pasan una copia. PROCEDURE DIVISION USING recibe los grupos de LINKAGE SECTION. En modo archivo suelto se genera un stub con el nombre normalizado del programa, que recibe los campos pasados y falla al ejecutarse, más un warning COBOL-CALL-MISSING. CALL con el nombre en una variable: si la variable solo recibe literales del mismo programa (VALUE y MOVE de un literal), se despacha entre esos programas; si no, se despacha por tabla entre los programas del proyecto que aceptan los parámetros, con un warning COBOL-CALL-DYNAMIC. Un valor que no es un programa del proyecto falla al ejecutarse.",
        example: "IDENTIFICATION DIVISION.\nPROGRAM-ID. PRINCIPAL.\nDATA DIVISION.\nWORKING-STORAGE SECTION.\nCOPY CUENTA.\nPROCEDURE DIVISION.\n    MOVE 2500 TO SALDO\n    CALL \"ABONO\" USING CUENTA\n    DISPLAY \"SALDO: \" SALDO\n    STOP RUN.",
    },
    RuleInfo {
        rule: Rule::CobolCopybook,
        id: "COBOL-COPYBOOK",
        source: Cobol,
        title: "COPY a tipo compartido",
        description: "Modo proyecto: COPY incluye el copybook del proyecto y cada grupo de nivel 01 del copybook se vuelve un tipo compartido (clase en Java, dataclass en Python, clase en Node, struct en Go y Rust) que usan todos los programas que lo copian. COPY REPLACING aplica el reemplazo al expandir: pseudo-texto, palabras, literales, LEADING, TRAILING y etiquetas :TAG: dentro de nombres y de PIC.",
        example: "01  CUENTA.\n    05  TITULAR     PIC X(20).\n    05  SALDO       PIC 9(7)V99.",
    },
    RuleInfo {
        rule: Rule::CobolFunction,
        id: "COBOL-FUNCTION",
        source: Cobol,
        title: "Funciones intrínsecas a funciones del destino",
        description: "FUNCTION UPPER-CASE, LOWER-CASE, TRIM (con LEADING y TRAILING), LENGTH, REVERSE, NUMVAL, TEST-NUMVAL, MOD, REM, INTEGER, INTEGER-PART, MAX, MIN, ABS, SQRT, ORD, CHAR y CURRENT-DATE se traducen a funciones del destino con la semántica de GnuCOBOL. NUMVAL lee el texto directo a decimal exacto, sin pasar por coma flotante: espacios, signo + o - adelante o atrás y CR o DB al final. TEST-NUMVAL devuelve 0 si el texto es válido o la posición del primer carácter inválido. La modificación de referencia sobre el resultado o sobre un campo, X(inicio:largo), se traduce a una subcadena. RANDOM y las funciones desconocidas quedan como TODO.",
        example: "IDENTIFICATION DIVISION.\nPROGRAM-ID. FUNCIONES.\nDATA DIVISION.\nWORKING-STORAGE SECTION.\n01  WS-NOMBRE   PIC X(12) VALUE \"  ana ruiz\".\n01  WS-TEXTO    PIC X(12).\n01  WS-A        PIC S9(4) VALUE -17.\n01  WS-RESTO    PIC S9(4).\n01  WS-FECHA    PIC X(8).\nPROCEDURE DIVISION.\n    MOVE FUNCTION UPPER-CASE(FUNCTION TRIM(WS-NOMBRE)) TO WS-TEXTO\n    COMPUTE WS-RESTO = FUNCTION MOD(WS-A, 5)\n    MOVE FUNCTION CURRENT-DATE(1:8) TO WS-FECHA\n    DISPLAY WS-TEXTO \" \" WS-RESTO\n    STOP RUN.",
    },
    RuleInfo {
        rule: Rule::CobolString,
        id: "COBOL-STRING",
        source: Cobol,
        title: "STRING y UNSTRING a concatenación y separación",
        description: "STRING concatena cada origen hasta su delimitador (DELIMITED BY SIZE, un literal o un campo) y escribe en el destino desde WITH POINTER sin borrar el resto, con ON OVERFLOW y NOT ON OVERFLOW como en GnuCOBOL. UNSTRING con un delimitador reparte el origen en los campos INTO; los que no alcanzan datos quedan intactos.",
        example: "IDENTIFICATION DIVISION.\nPROGRAM-ID. CADENAS.\nDATA DIVISION.\nWORKING-STORAGE SECTION.\n01  WS-NOMBRE    PIC X(10) VALUE \"ANA\".\n01  WS-APELLIDO  PIC X(10) VALUE \"RUIZ\".\n01  WS-SALIDA    PIC X(20) VALUE SPACES.\n01  WS-CSV       PIC X(12) VALUE \"uno,dos\".\n01  WS-P1        PIC X(6).\n01  WS-P2        PIC X(6).\nPROCEDURE DIVISION.\n    STRING WS-NOMBRE DELIMITED BY \" \"\n           \"-\" DELIMITED BY SIZE\n           WS-APELLIDO DELIMITED BY \" \"\n           INTO WS-SALIDA\n        ON OVERFLOW DISPLAY \"DESBORDE\"\n    END-STRING\n    UNSTRING WS-CSV DELIMITED BY \",\" INTO WS-P1 WS-P2\n    DISPLAY WS-SALIDA \"|\" WS-P1 \"|\" WS-P2\n    STOP RUN.",
    },
    RuleInfo {
        rule: Rule::DelphiUnit,
        id: "DELPHI-UNIT",
        source: Delphi,
        title: "uses a importación de módulos",
        description: "Modo proyecto: cada unit del proyecto se vuelve un módulo o servicio con las rutinas de su sección interface; uses importa ese módulo y las llamadas a sus rutinas se califican con el módulo. Las constantes públicas de la unit se copian en quien las usa.",
        example: "program Ventas;\nuses Iva;\nvar Neto: Currency;\nbegin\n  Neto := 1000;\n  WriteLn('Total: ', ConIva(Neto):0:2);\nend.",
    },
    RuleInfo {
        rule: Rule::CobolSql,
        id: "COBOL-SQL",
        source: Cobol,
        title: "EXEC SQL a consultas parametrizadas",
        description: "SELECT INTO de una fila, INSERT, UPDATE, DELETE, COMMIT, ROLLBACK y cursores (DECLARE, OPEN, FETCH INTO, CLOSE) se traducen a consultas con parámetros posicionales (?), nunca concatenando texto: JdbcTemplate inyectado en Java, un objeto db con query(sql, params) en Node, DB-API en Python, database/sql en Go y un trait Db propio en Rust. Las variables host :X pasan como parámetros en orden y los valores leídos se asignan con el decimal exacto. SQLCODE (y SQLSTATE si el programa lo usa) es una variable del programa: 0 si hubo fila, 100 si no la hubo o si UPDATE o DELETE no tocaron filas, negativo ante un error. Un indicador :X:IND recibe -1 si la columna es NULL. WHENEVER, SQL dinámico e INCLUDE de miembros quedan como TODO con la sentencia completa; INCLUDE SQLCA se ignora con un warning.",
        example: "IDENTIFICATION DIVISION.\nPROGRAM-ID. CLIENTES.\nDATA DIVISION.\nWORKING-STORAGE SECTION.\n    EXEC SQL INCLUDE SQLCA END-EXEC.\n01  WS-ID       PIC 9(6) VALUE 1001.\n01  WS-NOMBRE   PIC X(20).\n01  WS-SALDO    PIC S9(7)V99.\nPROCEDURE DIVISION.\n    EXEC SQL\n        SELECT NOMBRE, SALDO\n          INTO :WS-NOMBRE, :WS-SALDO\n          FROM CLIENTES\n         WHERE ID = :WS-ID\n    END-EXEC\n    IF SQLCODE = 100\n        DISPLAY \"NO EXISTE\"\n    ELSE\n        ADD 10 TO WS-SALDO\n        EXEC SQL\n            UPDATE CLIENTES SET SALDO = :WS-SALDO\n             WHERE ID = :WS-ID\n        END-EXEC\n        EXEC SQL COMMIT END-EXEC\n    END-IF\n    STOP RUN.",
    },
    RuleInfo {
        rule: Rule::CobolFile,
        id: "COBOL-FILE",
        source: Cobol,
        title: "Archivos secuenciales de texto y de registros fijos",
        description: "SELECT ... ASSIGN TO (literal o campo) con ORGANIZATION IS LINE SEQUENTIAL o SEQUENTIAL (por defecto) y FILE STATUS, el FD con sus registros de nivel 01 (campos alfanuméricos, numéricos DISPLAY con signo incrustado y FILLER), OPEN INPUT, OUTPUT y EXTEND, READ [INTO] con AT END y NOT AT END, WRITE [FROM] con BEFORE o AFTER ADVANCING y CLOSE se traducen a funciones de E/S de la biblioteca estándar de cada destino, con la semántica de GnuCOBOL 3.2. En LINE SEQUENTIAL, al leer se quita el salto de línea (y un \\r final), el registro se rellena con espacios y una línea más larga que el registro se parte en varios registros con estado 06; al escribir se quitan los espacios finales y se agrega un salto de línea. En SEQUENTIAL se leen y escriben los registros por su ancho fijo en bytes, conservando espacios y saltos de línea como datos. FILE STATUS toma los códigos de GnuCOBOL: 00, 05 (OPTIONAL que no existe), 06, 10 (fin de archivo), 30, 35 (no existe), 37 (sin permiso), 41, 42, 46, 47 y 48. Sin FILE STATUS, un error termina el programa como lo hace GnuCOBOL. La ruta es la del ASSIGN, relativa al directorio de trabajo; si no tiene separadores de directorio, las variables de entorno DD_nombre o dd_nombre la reemplazan. INDEXED, RELATIVE, registros de longitud variable, ADVANCING en registros fijos, I-O, REWRITE, DELETE, START, acceso RANDOM o DYNAMIC, LINAGE, SORT y registros con OCCURS, REDEFINES o campos COMP quedan como TODO con el motivo.",
        example: "IDENTIFICATION DIVISION.\nPROGRAM-ID. COPIA.\nENVIRONMENT DIVISION.\nINPUT-OUTPUT SECTION.\nFILE-CONTROL.\n    SELECT ENTRADA ASSIGN TO \"entrada.txt\"\n        ORGANIZATION IS LINE SEQUENTIAL\n        FILE STATUS IS WS-ESTADO.\n    SELECT SALIDA ASSIGN TO \"salida.txt\"\n        ORGANIZATION IS LINE SEQUENTIAL.\nDATA DIVISION.\nFILE SECTION.\nFD  ENTRADA.\n01  REG-ENTRADA.\n    05  CODIGO      PIC X(4).\n    05  MONTO       PIC 9(5)V99.\nFD  SALIDA.\n01  REG-SALIDA      PIC X(40).\nWORKING-STORAGE SECTION.\n01  WS-ESTADO       PIC XX.\n01  WS-FIN          PIC X VALUE \"N\".\n01  WS-TOTAL        PIC 9(7)V99 VALUE 0.\nPROCEDURE DIVISION.\n    OPEN INPUT ENTRADA OUTPUT SALIDA\n    IF WS-ESTADO NOT = \"00\"\n        DISPLAY \"NO SE PUDO ABRIR: \" WS-ESTADO\n        STOP RUN\n    END-IF\n    PERFORM UNTIL WS-FIN = \"S\"\n        READ ENTRADA\n            AT END MOVE \"S\" TO WS-FIN\n            NOT AT END\n                ADD MONTO TO WS-TOTAL\n                WRITE REG-SALIDA FROM CODIGO\n        END-READ\n    END-PERFORM\n    CLOSE ENTRADA SALIDA\n    DISPLAY \"TOTAL: \" WS-TOTAL\n    STOP RUN.",
    },
];

impl Rule {
    pub fn project_only(self) -> bool {
        matches!(
            self,
            Rule::CobolCall | Rule::CobolCopybook | Rule::DelphiUnit
        )
    }

    pub fn info(self) -> &'static RuleInfo {
        RULES
            .iter()
            .find(|info| info.rule == self)
            .unwrap_or(&RULES[0])
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum Code {
    CobolGoto,
    CobolRedefines,
    CobolCopy,
    CobolExecSql,
    CobolFileIo,
    CobolOccurs,
    CobolLevel88,
    CobolUndeclared,
    CobolUnknown,
    DelphiPointer,
    DelphiWith,
    DelphiGoto,
    DelphiAsm,
    DelphiClass,
    DelphiVarParam,
    DelphiUnknown,
    CobolCall,
    CobolCallMissing,
    CobolCopyMissing,
    DelphiUnitMissing,
    CobolSqlPartial,
    CobolCallDynamic,
    CobolScreen,
}

pub struct CodeInfo {
    pub code: Code,
    pub id: &'static str,
    pub source: SourceLanguage,
    pub severity: Severity,
    pub message: &'static str,
}

pub const CODES: &[CodeInfo] = &[
    CodeInfo {
        code: Code::CobolGoto,
        id: "COBOL-GOTO",
        source: Cobol,
        severity: Severity::Blocking,
        message: "GO TO no tiene equivalente directo; se deja como TODO y el flujo sigue de largo, así que hay que revisar si corresponde un return o un break",
    },
    CodeInfo {
        code: Code::CobolRedefines,
        id: "COBOL-REDEFINES",
        source: Cobol,
        severity: Severity::Warning,
        message: "No se pudo representar el almacenamiento compartido por REDEFINES",
    },
    CodeInfo {
        code: Code::CobolCopy,
        id: "COBOL-COPY",
        source: Cobol,
        severity: Severity::Warning,
        message: "COPY incluye un copybook externo que no está disponible; no se tradujo",
    },
    CodeInfo {
        code: Code::CobolExecSql,
        id: "COBOL-EXEC-SQL",
        source: Cobol,
        severity: Severity::Warning,
        message: "EXEC SQL requiere una capa de acceso a datos; no se tradujo",
    },
    CodeInfo {
        code: Code::CobolFileIo,
        id: "COBOL-FILE-IO",
        source: Cobol,
        severity: Severity::Warning,
        message: "Archivo o sentencia de E/S fuera de lo soportado (se admite LINE SEQUENTIAL y SEQUENTIAL de registros fijos con OPEN, READ, WRITE y CLOSE); no se traduce",
    },
    CodeInfo {
        code: Code::CobolOccurs,
        id: "COBOL-OCCURS",
        source: Cobol,
        severity: Severity::Warning,
        message: "OCCURS en grupo, anidado o con DEPENDING ON requiere revisión",
    },
    CodeInfo {
        code: Code::CobolLevel88,
        id: "COBOL-LEVEL88",
        source: Cobol,
        severity: Severity::Info,
        message: "Nivel 88 expandido como comparación sobre el campo padre (con su subíndice si es un elemento de OCCURS)",
    },
    CodeInfo {
        code: Code::CobolUndeclared,
        id: "COBOL-UNDECLARED",
        source: Cobol,
        severity: Severity::Info,
        message: "Variable sin declaración en DATA DIVISION; se declaró con un tipo inferido",
    },
    CodeInfo {
        code: Code::CobolUnknown,
        id: "COBOL-UNKNOWN",
        source: Cobol,
        severity: Severity::Warning,
        message: "Sentencia COBOL no soportada; se dejó como comentario TODO",
    },
    CodeInfo {
        code: Code::CobolScreen,
        id: "COBOL-SCREEN",
        source: Cobol,
        severity: Severity::Blocking,
        message: "La interfaz de terminal de COBOL requiere migración manual",
    },
    CodeInfo {
        code: Code::DelphiPointer,
        id: "DELPHI-POINTER",
        source: Delphi,
        severity: Severity::Warning,
        message: "Punteros (^, @, New, Dispose) no tienen equivalente seguro; no se tradujo",
    },
    CodeInfo {
        code: Code::DelphiWith,
        id: "DELPHI-WITH",
        source: Delphi,
        severity: Severity::Warning,
        message: "with oculta el alcance de los nombres; no se tradujo",
    },
    CodeInfo {
        code: Code::DelphiGoto,
        id: "DELPHI-GOTO",
        source: Delphi,
        severity: Severity::Blocking,
        message: "goto y label no tienen equivalente directo; no se tradujo",
    },
    CodeInfo {
        code: Code::DelphiAsm,
        id: "DELPHI-ASM",
        source: Delphi,
        severity: Severity::Error,
        message: "Bloque asm de ensamblador en línea; no se puede traducir",
    },
    CodeInfo {
        code: Code::DelphiClass,
        id: "DELPHI-CLASS",
        source: Delphi,
        severity: Severity::Warning,
        message: "Las clases del programa (herencia entre ellas, campos, constructores, destructor, virtual/override, propiedades, métodos de clase y sobrecarga) se traducen a clases nativas en Java, Node y Python, a struct con embebido e interfaz en Go y a una struct por jerarquía con despacho por etiqueta en Rust; una interfaz por clase se vuelve interface en Java, abc.ABC en Python y raíz abstracta en los demás, las clases genéricas del programa se instancian por tipo y los records son tipos valor; TObject, TStrings/TStringList, TList<T>, TObjectList<T>, TDictionary<K,V> y TPair de la RTL se traducen a colecciones nativas con la semántica de Free Pascal; un tipo que no está en el programa se trata como opaco, y una clase que hereda de él o implementa varias interfaces se traduce sin esa herencia y lo que use de ahí queda como TODO; TList sin tipo, miembros de TStringList fuera de alcance (Objects, archivos, streams, eventos), métodos genéricos, class of, eventos, propiedades indexadas, variables de clase, records con partes variantes y métodos que usan variables globales no se traducen",
    },
    CodeInfo {
        code: Code::DelphiVarParam,
        id: "DELPHI-VAR-PARAM",
        source: Delphi,
        severity: Severity::Warning,
        message: "Parámetro var/out: el destino lo recibe por valor y los cambios no vuelven al llamador",
    },
    CodeInfo {
        code: Code::DelphiUnknown,
        id: "DELPHI-UNKNOWN",
        source: Delphi,
        severity: Severity::Warning,
        message: "Sentencia Delphi no soportada; se dejó como comentario TODO",
    },
    CodeInfo {
        code: Code::CobolCall,
        id: "COBOL-CALL",
        source: Cobol,
        severity: Severity::Warning,
        message: "CALL con una forma que el modo proyecto no traduce (dinámico, RETURNING, literales o campos elementales como parámetro); se dejó como TODO",
    },
    CodeInfo {
        code: Code::CobolCallMissing,
        id: "COBOL-CALL-MISSING",
        source: Cobol,
        severity: Severity::Warning,
        message: "CALL a un programa que no está en el proyecto; se dejó como TODO",
    },
    CodeInfo {
        code: Code::CobolCopyMissing,
        id: "COBOL-COPY-MISSING",
        source: Cobol,
        severity: Severity::Warning,
        message: "COPY de un copybook que no está en el proyecto; se dejó como TODO",
    },
    CodeInfo {
        code: Code::DelphiUnitMissing,
        id: "DELPHI-UNIT-MISSING",
        source: Delphi,
        severity: Severity::Warning,
        message: "uses de una unit que no está en el proyecto ni es de la biblioteca estándar; sus rutinas quedan como TODO",
    },
    CodeInfo {
        code: Code::CobolSqlPartial,
        id: "COBOL-SQL-PARTIAL",
        source: Cobol,
        severity: Severity::Warning,
        message: "EXEC SQL traducido con una parte que se ignora o cambia de semántica (INCLUDE SQLCA, cursores FOR UPDATE o WITH HOLD, SQLCODE declarado con otro tipo)",
    },
    CodeInfo {
        code: Code::CobolCallDynamic,
        id: "COBOL-CALL-DYNAMIC",
        source: Cobol,
        severity: Severity::Warning,
        message: "CALL con el nombre del programa en una variable que no recibe solo literales del mismo programa; se despacha por tabla entre los programas del proyecto que aceptan los parámetros",
    },
];

impl Code {
    pub fn info(self) -> &'static CodeInfo {
        CODES
            .iter()
            .find(|info| info.code == self)
            .unwrap_or(&CODES[0])
    }

    pub fn id(self) -> &'static str {
        self.info().id
    }
}

pub const MAX_WARNINGS: usize = 200;

#[derive(Debug, Default)]
pub struct Tracker {
    usage: BTreeMap<Rule, (u64, BTreeSet<u64>)>,
    warnings: Vec<Warning>,
    dropped: Option<(Code, u64)>,
    pub statements: u64,
    pub translated: u64,
}

pub struct Outcome {
    pub rules: Vec<RuleUsage>,
    pub warnings: Vec<Warning>,
    pub statements: u64,
    pub translated: u64,
}

impl Tracker {
    pub fn apply(&mut self, rule: Rule, line: usize) {
        let entry = self.usage.entry(rule).or_default();
        entry.0 += 1;
        entry.1.insert(line as u64);
    }

    pub fn translated(&mut self, rule: Rule, line: usize) {
        self.apply(rule, line);
        self.statements += 1;
        self.translated += 1;
    }

    pub fn untranslated(&mut self, code: Code, line: usize, message: String, count: u64) {
        self.statements += count.max(1);
        self.warn(code, line, message);
    }

    pub fn warn(&mut self, code: Code, line: usize, message: String) {
        let info = code.info();
        let warning = Warning {
            line: line as u64,
            code: info.id.to_string(),
            severity: info.severity,
            message,
        };
        if self.warnings.contains(&warning) {
            return;
        }
        if self.warnings.len() < MAX_WARNINGS {
            self.warnings.push(warning);
            return;
        }
        let dropped = self.dropped.get_or_insert((code, 0));
        dropped.1 += 1;
    }

    pub fn escalate(&mut self, code: &str, line: usize, reason: &str) {
        for warning in &mut self.warnings {
            if warning.line == line as u64
                && warning.code == code
                && !warning.severity.is_blocking()
            {
                warning.severity = Severity::Blocking;
                warning.message = format!(
                    "{}. Bloqueante: {reason}",
                    warning.message.trim_end_matches('.')
                );
            }
        }
    }

    pub fn forgive(&mut self, code: Code) {
        let id = code.id();
        self.warnings.retain(|warning| warning.code != id);
    }

    pub fn has_usage(&self) -> bool {
        !self.usage.is_empty()
    }

    pub fn finish(mut self) -> Outcome {
        self.warnings
            .sort_by(|a, b| a.line.cmp(&b.line).then_with(|| a.code.cmp(&b.code)));
        if let Some((code, count)) = self.dropped {
            let info = code.info();
            let line = self
                .warnings
                .last()
                .map(|warning| warning.line)
                .unwrap_or(1);
            self.warnings.push(Warning {
                line,
                code: info.id.to_string(),
                severity: info.severity,
                message: format!("{count} avisos más no se muestran"),
            });
        }
        let rules = self
            .usage
            .into_iter()
            .map(|(rule, (count, lines))| {
                let info = rule.info();
                RuleUsage {
                    id: info.id.to_string(),
                    title: info.title.to_string(),
                    count,
                    lines: lines.into_iter().collect(),
                }
            })
            .collect();
        Outcome {
            rules,
            warnings: self.warnings,
            statements: self.statements,
            translated: self.translated,
        }
    }
}
