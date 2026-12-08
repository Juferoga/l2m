#[allow(dead_code)]
mod common;

use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

use migrador_worker::engine::project::{ProjectRequest, translate_project};
use migrador_worker::engine::{Options, Request, translate};
use migrador_worker::model::{ProjectFile, SourceLanguage, TargetLanguage};

use common::JAVA_STUBS;

const MAIN: &str = "       IDENTIFICATION DIVISION.
       PROGRAM-ID. PEDIDOS.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01  PEDIDO.
           05  PED-BASE            PIC 9(5).
           05  PED-TOTAL           PIC 9(11).
       PROCEDURE DIVISION.
       0000-PRINCIPAL.
           MOVE 3 TO PED-BASE
           CALL \"SERIE\" USING PEDIDO
           DISPLAY PED-TOTAL
           STOP RUN.
";

const SERIE: &str = "       IDENTIFICATION DIVISION.
       PROGRAM-ID. SERIE.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01  WS-I                    PIC 9(5) VALUE ZERO.
       01  WS-SUMA                 PIC 9(11) VALUE ZERO.
       LINKAGE SECTION.
       01  PEDIDO.
           05  PED-BASE            PIC 9(5).
           05  PED-TOTAL           PIC 9(11).
       PROCEDURE DIVISION USING PEDIDO.
       0000-SERIE.
           MOVE 0 TO WS-SUMA
           PERFORM VARYING WS-I FROM 1 BY 1 UNTIL WS-I > 20000
               ADD PED-BASE TO WS-SUMA
           END-PERFORM
           MOVE WS-SUMA TO PED-TOTAL
           GOBACK.
";

const HARNESS: &str = "package app.migrated;

import java.util.concurrent.CyclicBarrier;
import java.util.concurrent.atomic.AtomicReference;

public class Concurrencia {
    public static void main(String[] args) throws Exception {
        Serie serie = new Serie();
        CyclicBarrier start = new CyclicBarrier(2);
        AtomicReference<String> failure = new AtomicReference<>();
        Thread[] threads = new Thread[2];
        int[] bases = {1, 7};
        for (int t = 0; t < 2; t++) {
            int base = bases[t];
            threads[t] = new Thread(() -> {
                try {
                    start.await();
                    for (int round = 0; round < 300; round++) {
                        Pedido pedido = new Pedido();
                        pedido.pedBase = base;
                        serie.call(pedido);
                        long expected = 20000L * base;
                        if (pedido.pedTotal != expected) {
                            failure.compareAndSet(null, \"base \" + base + \": \" + pedido.pedTotal + \" != \" + expected);
                        }
                    }
                } catch (Exception error) {
                    failure.compareAndSet(null, error.toString());
                }
            });
            threads[t].start();
        }
        for (Thread thread : threads) {
            thread.join();
        }
        if (failure.get() != null) {
            System.out.println(failure.get());
            System.exit(1);
        }
        System.out.println(\"OK\");
    }
}
";

const UNIT: &str = "unit Cuentas;

interface

type
  TCuenta = class
  public
    Saldo: Integer;
  end;

function Nueva(S: Integer): TCuenta;
function SaldoDe(C: TCuenta): Integer;

implementation

var
  Creadas: Integer;

function Nueva(S: Integer): TCuenta;
begin
  Creadas := Creadas + 1;
  Result := TCuenta.Create;
  Result.Saldo := S;
end;

function SaldoDe(C: TCuenta): Integer;
begin
  Result := C.Saldo + Creadas;
end;

end.
";

const COLLIDING_MAIN: &str = "       IDENTIFICATION DIVISION.
       PROGRAM-ID. PRINCIPAL.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01  EXECUTION.
           05  EX-VALOR            PIC 9(3).
       PROCEDURE DIVISION.
       0000-PRINCIPAL.
           MOVE 5 TO EX-VALOR
           CALL \"DOBLE\" USING EXECUTION
           DISPLAY EX-VALOR
           STOP RUN.
";

const COLLIDING_CALLED: &str = "       IDENTIFICATION DIVISION.
       PROGRAM-ID. DOBLE.
       DATA DIVISION.
       LINKAGE SECTION.
       01  EXECUTION.
           05  EX-VALOR            PIC 9(3).
       PROCEDURE DIVISION USING EXECUTION.
       0000-DOBLE.
           COMPUTE EX-VALOR = EX-VALOR * 2
           GOBACK.
";

const NESTED_MAIN: &str = "       IDENTIFICATION DIVISION.
       PROGRAM-ID. CONTEO.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01  CONTADOR.
           05  CNT-VECES           PIC 9(3).
       PROCEDURE DIVISION.
       0000-PRINCIPAL.
           CALL \"ACUMULA\" USING CONTADOR
           CALL \"INFORME\" USING CONTADOR
           DISPLAY CNT-VECES
           STOP RUN.
";

const NESTED_COUNTER: &str = "       IDENTIFICATION DIVISION.
       PROGRAM-ID. ACUMULA.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01  WS-VECES                PIC 9(3) VALUE ZERO.
       LINKAGE SECTION.
       01  CONTADOR.
           05  CNT-VECES           PIC 9(3).
       PROCEDURE DIVISION USING CONTADOR.
       0000-ACUMULAR.
           ADD 1 TO WS-VECES
           MOVE WS-VECES TO CNT-VECES
           GOBACK.
";

const NESTED_CALLER: &str = "       IDENTIFICATION DIVISION.
       PROGRAM-ID. INFORME.
       DATA DIVISION.
       LINKAGE SECTION.
       01  CONTADOR.
           05  CNT-VECES           PIC 9(3).
       PROCEDURE DIVISION USING CONTADOR.
       0000-INFORMAR.
           CALL \"ACUMULA\" USING CONTADOR
           GOBACK.
";

const NESTED_HARNESS: &str = "package app.migrated;

public class Anidado {
    public static void main(String[] args) {
        Acumula acumula = new Acumula();
        Informe informe = new Informe(acumula);
        java.util.Map<Object, Object> unit = new java.util.HashMap<>();
        Contador contador = new Contador();
        acumula.call(unit, contador);
        informe.call(unit, contador);
        acumula.call(unit, contador);
        int shared = contador.cntVeces;
        acumula.call(new java.util.HashMap<>(), contador);
        int fresh = contador.cntVeces;
        acumula.call(contador);
        System.out.println(shared + \" \" + fresh + \" \" + contador.cntVeces);
    }
}
";

fn scratch(label: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!(
        "migrador-java-reentrante-{label}-{}",
        std::process::id()
    ));
    let _ = fs::remove_dir_all(&dir);
    fs::create_dir_all(&dir).expect("scratch");
    dir
}

fn write(path: &Path, content: &str) {
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent).expect("dir");
    }
    fs::write(path, content).expect("write");
}

fn tool(name: &str) -> Option<String> {
    let candidate = std::env::var(name.to_ascii_uppercase()).unwrap_or_else(|_| name.to_string());
    Command::new(&candidate)
        .arg("-version")
        .output()
        .is_ok_and(|output| output.status.success())
        .then_some(candidate)
}

fn project() -> Vec<ProjectFile> {
    cobol_project(&[("PEDIDOS.cbl", MAIN), ("SERIE.cbl", SERIE)])
}

fn cobol_project(sources: &[(&str, &str)]) -> Vec<ProjectFile> {
    let request = ProjectRequest {
        source: SourceLanguage::Cobol,
        target: TargetLanguage::Java,
        name: "pedidos".into(),
        files: sources
            .iter()
            .map(|(path, content)| ProjectFile {
                path: (*path).into(),
                content: (*content).into(),
            })
            .collect(),
        ignored: Vec::new(),
    };
    translate_project(&request, None)
        .expect("proyecto")
        .result
        .files
}

#[test]
fn called_program_keeps_working_storage_per_execution() {
    let files = project();
    let serie = files
        .iter()
        .find(|file| file.path.ends_with("/Serie.java"))
        .expect("Serie.java");
    assert!(
        serie.content.contains("private final class Execution {"),
        "{}",
        serie.content
    );
    assert!(
        !serie.content.contains("private static int wsI")
            && !serie
                .content
                .lines()
                .take_while(|line| !line.contains("class Execution"))
                .any(|line| line.contains("wsI") || line.contains("wsSuma")),
        "{}",
        serie.content
    );
    let main = files
        .iter()
        .find(|file| file.path.ends_with("/Pedidos.java"))
        .expect("Pedidos.java");
    assert!(
        main.content.contains("serie.call(runUnit, pedido)"),
        "{}",
        main.content
    );
}

fn unit_java() -> String {
    translate(
        &Request {
            source: SourceLanguage::Delphi,
            target: TargetLanguage::Java,
            code: UNIT,
            file_name: None,
        },
        &Options::default(),
    )
    .expect("unit")
    .result
    .code
}

fn sources_of(files: Vec<ProjectFile>, sources: &Path) -> Vec<PathBuf> {
    let mut paths = Vec::new();
    for file in files {
        if let Some(relative) = file.path.strip_prefix("src/main/java/")
            && relative.ends_with(".java")
            && !relative.ends_with("/Application.java")
        {
            let path = sources.join(relative);
            write(&path, &file.content);
            paths.push(path);
        }
    }
    paths
}

fn compile(javac: &str, root: &Path, files: &[PathBuf]) -> PathBuf {
    let classes = root.join("classes");
    let compiled = Command::new(javac)
        .arg("-d")
        .arg(&classes)
        .arg("-sourcepath")
        .arg(root.join("src"))
        .args(files)
        .output()
        .expect("javac");
    assert!(
        compiled.status.success(),
        "{}{}",
        String::from_utf8_lossy(&compiled.stdout),
        String::from_utf8_lossy(&compiled.stderr)
    );
    classes
}

fn stubbed(label: &str) -> (PathBuf, PathBuf) {
    let root = scratch(label);
    let sources = root.join("src");
    for (path, content) in JAVA_STUBS {
        write(&sources.join(path), content);
    }
    (root, sources)
}

#[test]
fn unit_facades_qualify_types_declared_in_the_execution() {
    let code = unit_java();
    assert!(
        code.contains("public Execution.Cuenta nueva(int s) {")
            && code.contains("public int saldoDe(Execution.Cuenta c) {"),
        "{code}"
    );
}

#[test]
fn execution_class_avoids_a_record_with_the_same_name() {
    let files = cobol_project(&[
        ("PRINCIPAL.cbl", COLLIDING_MAIN),
        ("DOBLE.cbl", COLLIDING_CALLED),
    ]);
    let doble = files
        .iter()
        .find(|file| file.path.ends_with("/Doble.java"))
        .expect("Doble.java");
    assert!(
        doble
            .content
            .contains("private final class ExecutionState {"),
        "{}",
        doble.content
    );
}

#[test]
#[ignore]
fn generated_shapes_compile() {
    let Some(javac) = tool("javac") else {
        eprintln!("sin javac: se omite");
        return;
    };
    let (root, sources) = stubbed("compila");
    let unit = sources.join("app/migrated/Cuentas.java");
    write(
        &unit,
        &unit_java().replace("public class LegacyProgram", "public class Cuentas"),
    );
    let mut files = vec![unit];
    files.extend(sources_of(
        cobol_project(&[
            ("PRINCIPAL.cbl", COLLIDING_MAIN),
            ("DOBLE.cbl", COLLIDING_CALLED),
        ]),
        &sources,
    ));
    compile(&javac, &root, &files);
    let _ = fs::remove_dir_all(&root);
}

#[test]
#[ignore]
fn concurrent_calls_do_not_share_working_storage() {
    let (Some(javac), Some(java)) = (tool("javac"), tool("java")) else {
        eprintln!("sin javac/java: se omite");
        return;
    };
    let (root, sources) = stubbed("hilos");
    let mut java_files = sources_of(project(), &sources);
    let harness = sources.join("app/migrated/Concurrencia.java");
    write(&harness, HARNESS);
    java_files.push(harness);
    let classes = compile(&javac, &root, &java_files);
    let run = Command::new(&java)
        .arg("-cp")
        .arg(&classes)
        .arg("app.migrated.Concurrencia")
        .output()
        .expect("java");
    let _ = fs::remove_dir_all(&root);
    let stdout = String::from_utf8_lossy(&run.stdout);
    assert!(
        run.status.success() && stdout.trim() == "OK",
        "{stdout}{}",
        String::from_utf8_lossy(&run.stderr)
    );
}

#[test]
#[ignore]
fn run_unit_is_shared_by_nested_calls_and_not_between_executions() {
    let (Some(javac), Some(java)) = (tool("javac"), tool("java")) else {
        eprintln!("sin javac/java: se omite");
        return;
    };
    let (root, sources) = stubbed("anidado");
    let mut files = sources_of(
        cobol_project(&[
            ("CONTEO.cbl", NESTED_MAIN),
            ("ACUMULA.cbl", NESTED_COUNTER),
            ("INFORME.cbl", NESTED_CALLER),
        ]),
        &sources,
    );
    let harness = sources.join("app/migrated/Anidado.java");
    write(&harness, NESTED_HARNESS);
    files.push(harness);
    let classes = compile(&javac, &root, &files);
    let run = Command::new(&java)
        .arg("-cp")
        .arg(&classes)
        .arg("app.migrated.Anidado")
        .output()
        .expect("java");
    let _ = fs::remove_dir_all(&root);
    assert_eq!(
        String::from_utf8_lossy(&run.stdout).trim(),
        "3 1 1",
        "{}",
        String::from_utf8_lossy(&run.stderr)
    );
}
