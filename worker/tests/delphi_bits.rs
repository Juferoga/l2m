use std::fs;
use std::path::Path;
use std::process::Command;

use migrador_worker::engine::{self, Options, Request};
use migrador_worker::model::{SourceLanguage, TargetLanguage};

const BITS_PROGRAM: &str = "{$mode delphi}
program Bits;

const
  Mascara = $FF;
  Bandera = 1 shl 4;
  Fija: Integer = 7;

type
  TCaja = class
    Valor: Byte;
  end;

var
  Caja: TCaja;
  Lista: array of Byte;
  I, J, N: Integer;
  L: Int64;
  B: Byte;
  W: Word;
  C: Cardinal;
  S: ShortInt;
  Datos: array[0..2] of Byte;

function Paridad(Valor: Cardinal): Integer;
begin
  Result := 0;
  while Valor <> 0 do
  begin
    Result := Result xor (Valor and 1);
    Valor := Valor shr 1;
  end;
end;

begin
  I := $7FFFFFFF;
  WriteLn(I shl 1);
  I := -1;
  WriteLn(I shr 28);
  L := -1;
  WriteLn(L shr 28);
  WriteLn(-1 shr 28);
  I := 0;
  L := 0;
  B := 0;
  C := 0;
  W := 3;
  WriteLn(not I, ' ', not 0, ' ', not L, ' ', not B, ' ', not C, ' ', not W);
  I := -5;
  L := -5;
  WriteLn(I and $FF, ' ', I and Mascara, ' ', L and $FF);
  I := -6;
  J := 3;
  WriteLn(I xor J, ' ', I or J, ' ', I and J);
  I := 1;
  N := 33;
  WriteLn(I shl N);
  N := 32;
  WriteLn(I shl N, ' ', I shr N);
  I := -16;
  N := 34;
  WriteLn(I shr N);
  L := 1;
  N := 65;
  WriteLn(L shl N);
  L := -1;
  N := 64;
  WriteLn(L shr N, ' ', L shl 40, ' ', L shr 12);
  L := $123456789;
  WriteLn(L shl 20, ' ', L shr 4, ' ', L and $FFFF, ' ', L xor $F0F0, ' ', L or 1);
  B := 200;
  WriteLn(B shl 1);
  B := 1;
  WriteLn(B shl 31, ' ', B shl 32);
  W := $FFFF;
  WriteLn(W shl 4);
  C := $40000000;
  WriteLn(C shl 1, ' ', C shr 30, ' ', C shl 2);
  C := 5;
  I := -1;
  WriteLn(C and I, ' ', C or I, ' ', C xor I);
  C := $7FFFFFFF;
  WriteLn((not C) and I, ' ', not C xor C);
  S := -1;
  WriteLn(S shr 4, ' ', not S, ' ', S and 255);
  Datos[0] := 1;
  Datos[1] := 128;
  Datos[2] := 255;
  WriteLn(not Datos[1], ' ', Datos[2] shl 24, ' ', Datos[0] or Datos[1]);
  WriteLn(Bandera, ' ', Fija shl 30, ' ', Fija shl 29);
  WriteLn(1 shl 31, ' ', $FF shl 28, ' ', not $FF, ' ', 1 shl 64);
  WriteLn(2 + 3 shl 2, ' ', 10 - 1 and 3, ' ', 5 xor 3);
  I := 5;
  WriteLn(not I and $FF, ' ', (I shl 2) or 1, ' ', I shr 1 xor 1);
  if (I and 1) = 1 then
    WriteLn('impar');
  WriteLn(Paridad(7), ' ', Paridad($F0F0));
  Caja := TCaja.Create;
  Caja.Valor := 3;
  SetLength(Lista, 2);
  Lista[1] := 7;
  WriteLn(not Caja.Valor, ' ', not Lista[1], ' ', Lista[1] shl 31);
  Caja.Free;
  J := I;
  J := J shl 3;
  J := J or $100;
  WriteLn(J);
end.
";

const MIXED_PROGRAM: &str = "program Mezcla;
var
  Texto: string;
  Valor: Double;
  I: Integer;
begin
  Texto := 'a';
  Valor := 1.5;
  I := 3;
  WriteLn(Texto and I);
  WriteLn(not Valor);
  WriteLn(I shl 2);
end.
";

fn translate(code: &str, target: TargetLanguage) -> engine::Translation {
    engine::translate(
        &Request {
            source: SourceLanguage::Delphi,
            target,
            code,
            file_name: None,
        },
        &Options::default(),
    )
    .unwrap_or_else(|error| panic!("{}: {error}", target.as_str()))
}

fn messages(translation: &engine::Translation) -> Vec<String> {
    translation
        .result
        .report
        .warnings
        .iter()
        .map(|warning| format!("{} {}", warning.code, warning.message))
        .collect()
}

#[test]
fn integer_bit_operations_translate_without_gaps_in_every_target() {
    for target in TargetLanguage::ALL {
        let translation = translate(BITS_PROGRAM, target);
        let label = target.as_str();
        let warnings = messages(&translation);
        assert!(warnings.is_empty(), "{label}: {warnings:?}");
        let code = &translation.result.code;
        assert!(!code.contains("TODO(legacy2modern)"), "{label}: {code}");
    }
}

#[test]
fn each_target_uses_its_own_shift_and_mask_idioms() {
    let expected: [(TargetLanguage, &[&str]); 5] = [
        (
            TargetLanguage::Java,
            &[">>>", "<<", "~", "4294967295L", " ^ "],
        ),
        (
            TargetLanguage::Node,
            &[">>> ", "| 0", "BigInt.asIntN(64", "BigInt.asUintN(64", "~"],
        ),
        (
            TargetLanguage::Python,
            &["def _rtl_shl(", "def _rtl_shr(", ", 32)", ", 64)", "~"],
        ),
        (
            TargetLanguage::Go,
            &[
                "func rtlShl32(",
                "func rtlShr32(",
                "func rtlShl64(",
                "func rtlShr64(",
                "^",
            ],
        ),
        (
            TargetLanguage::Rust,
            &[
                "wrapping_shl(",
                "wrapping_shr(",
                "as i32 as u32",
                "as u64",
                "!",
            ],
        ),
    ];
    for (target, needles) in expected {
        let code = translate(BITS_PROGRAM, target).result.code;
        for needle in needles {
            assert!(
                code.contains(needle),
                "{}: {needle}\n{code}",
                target.as_str()
            );
        }
    }
}

#[test]
fn constant_bit_expressions_fold_with_int64_semantics() {
    let code = translate(BITS_PROGRAM, TargetLanguage::Java).result.code;
    for folded in [
        "\"68719476735\"",
        "\"2147483648 68451041280 -256 1\"",
        "\"14 9 6\"",
        "BANDERA = 16;",
    ] {
        assert!(code.contains(folded), "{folded}\n{code}");
    }
}

#[test]
fn shifts_are_only_emitted_when_used() {
    let plain = "program Plano;
var
  I: Integer;
begin
  I := 6;
  WriteLn(I and 3, ' ', I or 1, ' ', not I);
end.
";
    let python = translate(plain, TargetLanguage::Python).result.code;
    assert!(!python.contains("_rtl_shl"), "{python}");
    let go = translate(plain, TargetLanguage::Go).result.code;
    assert!(!go.contains("rtlShl32"), "{go}");
}

#[test]
fn bit_operators_on_other_types_stay_as_todos() {
    let translation = translate(MIXED_PROGRAM, TargetLanguage::Java);
    let warnings = messages(&translation);
    assert!(
        warnings
            .iter()
            .any(|warning| warning.contains("solo se traducen sobre booleanos o enteros")),
        "{warnings:?}"
    );
    assert!(
        warnings
            .iter()
            .any(|warning| warning.contains("not solo se traduce sobre booleanos o enteros")),
        "{warnings:?}"
    );
    assert!(translation.result.code.contains("<< 2"));
}

const JAVA_STUBS: &[(&str, &str)] = &[
    (
        "org/slf4j/Logger.java",
        "package org.slf4j;\npublic interface Logger {\n    void info(String format, Object... args);\n    void warn(String format, Object... args);\n    void error(String format, Object... args);\n}\n",
    ),
    (
        "org/slf4j/LoggerFactory.java",
        "package org.slf4j;\npublic final class LoggerFactory {\n    public static Logger getLogger(Class<?> type) {\n        return new Logger() {\n            public void info(String format, Object... args) {\n                StringBuilder out = new StringBuilder();\n                int next = 0;\n                for (int at = 0; at < format.length(); at++) {\n                    if (format.startsWith(\"{}\", at) && next < args.length) {\n                        out.append(args[next++]);\n                        at++;\n                    } else {\n                        out.append(format.charAt(at));\n                    }\n                }\n                System.out.println(out);\n            }\n            public void warn(String format, Object... args) {\n                info(format, args);\n            }\n            public void error(String format, Object... args) {\n                info(format, args);\n            }\n        };\n    }\n}\n",
    ),
    (
        "org/springframework/boot/CommandLineRunner.java",
        "package org.springframework.boot;\npublic interface CommandLineRunner {\n    void run(String... args) throws Exception;\n}\n",
    ),
    (
        "org/springframework/stereotype/Component.java",
        "package org.springframework.stereotype;\npublic @interface Component {\n}\n",
    ),
    (
        "org/springframework/stereotype/Service.java",
        "package org.springframework.stereotype;\npublic @interface Service {\n}\n",
    ),
];

fn write(path: &Path, content: &str) {
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent).expect("dir");
    }
    fs::write(path, content).expect("write");
}

fn run_checked(command: &mut Command, label: &str) -> String {
    let output = command
        .output()
        .unwrap_or_else(|error| panic!("{label}: {error}"));
    assert!(
        output.status.success(),
        "{label}:\n{}{}",
        String::from_utf8_lossy(&output.stdout),
        String::from_utf8_lossy(&output.stderr)
    );
    format!(
        "{}{}",
        String::from_utf8_lossy(&output.stdout),
        String::from_utf8_lossy(&output.stderr)
    )
}

fn run_fpc(code: &str, root: &Path) -> String {
    let dir = root.join("fpc");
    write(&dir.join("Bits.pas"), code);
    run_checked(
        Command::new("fpc")
            .args(["-Mdelphi", "-v0", "Bits.pas"])
            .current_dir(&dir),
        "fpc",
    );
    run_checked(&mut Command::new(dir.join("Bits")), "fpc-run")
}

fn run_target(code: &str, target: TargetLanguage, root: &Path) -> String {
    let translation = translate(code, target);
    let label = target.as_str();
    let dir = root.join(label);
    let file = dir.join(&translation.result.file_name);
    write(&file, &translation.result.code);
    match target {
        TargetLanguage::Java => {
            for (path, content) in JAVA_STUBS {
                write(&dir.join("stubs").join(path), content);
            }
            let class = translation.result.file_name.trim_end_matches(".java");
            write(
                &dir.join("Main.java"),
                &format!(
                    "public class Main {{\n    public static void main(String[] args) throws Exception {{\n        new app.migrated.{class}().run();\n    }}\n}}\n"
                ),
            );
            run_checked(
                Command::new("javac")
                    .arg("-d")
                    .arg(dir.join("classes"))
                    .arg("-sourcepath")
                    .arg(dir.join("stubs"))
                    .arg(dir.join("Main.java"))
                    .arg(&file),
                "javac",
            );
            run_checked(
                Command::new("java")
                    .arg("-cp")
                    .arg(dir.join("classes"))
                    .arg("Main"),
                "java",
            )
        }
        TargetLanguage::Node => run_checked(Command::new("node").arg(&file), label),
        TargetLanguage::Python => run_checked(Command::new("python3").arg("-I").arg(&file), label),
        TargetLanguage::Go => {
            write(&dir.join("go.mod"), "module migrated\n\ngo 1.22\n");
            let binary = dir.join("programa");
            run_checked(
                Command::new("go")
                    .args(["build", "-o"])
                    .arg(&binary)
                    .arg(".")
                    .current_dir(&dir)
                    .env("GOCACHE", root.join("gocache")),
                "go-build",
            );
            run_checked(&mut Command::new(binary), label)
        }
        TargetLanguage::Rust => {
            let binary = dir.join("programa");
            run_checked(
                Command::new("rustc")
                    .args(["--edition", "2024", "-D", "warnings", "-o"])
                    .arg(&binary)
                    .arg(&file),
                "rustc",
            );
            run_checked(&mut Command::new(binary), label)
        }
    }
}

#[test]
#[ignore]
fn integer_bit_operations_match_fpc_in_every_target() {
    let root = std::env::temp_dir().join(format!("migrador-bits-{}", std::process::id()));
    let _ = fs::remove_dir_all(&root);
    let expected = run_fpc(BITS_PROGRAM, &root);
    let mut failures = Vec::new();
    for target in TargetLanguage::ALL {
        let actual = run_target(BITS_PROGRAM, target, &root);
        if actual != expected {
            failures.push(format!(
                "{}:\nesperado:\n{expected}\nobtenido:\n{actual}",
                target.as_str()
            ));
        }
    }
    let _ = fs::remove_dir_all(&root);
    assert!(
        failures.is_empty(),
        "difiere de fpc:\n{}",
        failures.join("\n")
    );
}
