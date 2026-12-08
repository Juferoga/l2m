#[allow(dead_code)]
mod common;

use std::fs;
use std::path::Path;
use std::process::Command;

use migrador_worker::model::TargetLanguage;

use common::{JDBC_STUBS, cases, translate};

const EXPECTED: &str = include_str!("fixtures/case-cobol-sql-run/run-output.txt");

const JAVA_STUBS: &[(&str, &str)] = &[
    (
        "org/slf4j/Logger.java",
        "package org.slf4j;\npublic interface Logger {\n    void info(String format, Object... args);\n    void error(String format, Object... args);\n}\n",
    ),
    (
        "org/slf4j/LoggerFactory.java",
        "package org.slf4j;\npublic final class LoggerFactory {\n    public static Logger getLogger(Class<?> type) {\n        return new Logger() {\n            public void info(String format, Object... args) {\n                StringBuilder out = new StringBuilder();\n                int next = 0;\n                for (int at = 0; at < format.length(); at++) {\n                    if (format.startsWith(\"{}\", at) && next < args.length) {\n                        out.append(args[next++]);\n                        at++;\n                    } else {\n                        out.append(format.charAt(at));\n                    }\n                }\n                System.out.println(out);\n            }\n            public void error(String format, Object... args) {\n                info(\"ERROR \" + format, args);\n            }\n        };\n    }\n}\n",
    ),
    (
        "org/springframework/boot/CommandLineRunner.java",
        "package org.springframework.boot;\npublic interface CommandLineRunner {\n    void run(String... args) throws Exception;\n}\n",
    ),
    (
        "org/springframework/stereotype/Component.java",
        "package org.springframework.stereotype;\npublic @interface Component {\n}\n",
    ),
];

const NODE_HARNESS: &str = r#"const [, , file] = process.argv;
const program = await import(file);

function rows(sql, params) {
  if (sql === "SELECT NOMBRE, SALDO FROM CUENTAS WHERE ID = ?" && String(params[0]) === "1001") {
    return [["ANA", "1234.56"]];
  }
  if (sql === "SELECT NOTA FROM CUENTAS WHERE ID = ?") {
    return [[null]];
  }
  if (sql.startsWith("SELECT ID, SALDO FROM CUENTAS")) {
    return [[1002, "2000.00"], [1003, "5000.10"]];
  }
  return [];
}

program.useDb({
  async query(sql, params) {
    console.log(`SQL ${sql} [${params.map(String).join("|")}]`);
    return { rows: rows(sql, params), rowCount: sql.startsWith("DELETE") ? 0 : 1 };
  },
});
await program.main();
"#;

const PYTHON_HARNESS: &str = r#"import importlib.util
import logging
import sqlite3
import sys
from decimal import Decimal

logging.basicConfig(level=logging.INFO, format="%(message)s", stream=sys.stdout)
spec = importlib.util.spec_from_file_location("programa", sys.argv[1])
program = importlib.util.module_from_spec(spec)
spec.loader.exec_module(program)

sqlite3.register_adapter(Decimal, str)
real = sqlite3.connect(":memory:")
real.executescript(
    """
    CREATE TABLE CUENTAS (ID INTEGER PRIMARY KEY, NOMBRE TEXT, SALDO NUMERIC, NOTA TEXT);
    INSERT INTO CUENTAS VALUES (1001, 'ANA', 1234.56, NULL), (1002, 'LUIS', 2000.00, 'x'), (1003, 'EVA', 5000.10, 'y');
    CREATE TABLE MOVIMIENTOS (CUENTA INTEGER, MONTO NUMERIC, NOTA TEXT);
    CREATE TABLE PENDIENTES (CUENTA INTEGER);
    """
)


def show(sql, params):
    print(f"SQL {sql} [{'|'.join(str(param) for param in params)}]")


class Cursor:
    def __init__(self, inner):
        self.inner = inner

    def execute(self, sql, params):
        show(sql, params)
        return self.inner.execute(sql, params)

    def __getattr__(self, name):
        return getattr(self.inner, name)


class Connection:
    def cursor(self):
        return Cursor(real.cursor())

    def commit(self):
        show("COMMIT", [])
        real.commit()

    def rollback(self):
        show("ROLLBACK", [])
        real.rollback()


program.use_db(Connection())
program.main()
saldo, nota = real.execute("SELECT SALDO, NOTA FROM CUENTAS WHERE ID = 1001").fetchone()
assert Decimal(str(saldo)) == Decimal("1334.81"), saldo
assert nota == "it's */ ${x} \\u000a \"q\" ", repr(nota)
assert real.execute("SELECT CUENTA, MONTO, NOTA FROM MOVIMIENTOS").fetchall() == [(1001, 1334.81, "abono")]
"#;

const GO_HARNESS: &str = r#"package main

import (
	"database/sql"
	"database/sql/driver"
	"fmt"
	"io"
	"os"
	"strings"
)

type fakeDriver struct{}

type fakeConn struct{}

type fakeTx struct{}

type fakeStmt struct {
	query string
}

type fakeRows struct {
	rows [][]driver.Value
	next int
}

func (fakeDriver) Open(string) (driver.Conn, error) { return fakeConn{}, nil }

func (fakeConn) Prepare(query string) (driver.Stmt, error) { return &fakeStmt{query}, nil }

func (fakeConn) Close() error { return nil }

func (fakeConn) Begin() (driver.Tx, error) { return fakeTx{}, nil }

func (fakeTx) Commit() error { return nil }

func (fakeTx) Rollback() error { return nil }

func (stmt *fakeStmt) Close() error { return nil }

func (stmt *fakeStmt) NumInput() int { return -1 }

func record(query string, args []driver.Value) {
	parts := make([]string, len(args))
	for index, arg := range args {
		parts[index] = fmt.Sprint(arg)
	}
	fmt.Fprintf(os.Stderr, "SQL %s [%s]\n", query, strings.Join(parts, "|"))
}

func (stmt *fakeStmt) Exec(args []driver.Value) (driver.Result, error) {
	record(stmt.query, args)
	if strings.HasPrefix(stmt.query, "DELETE") {
		return driver.RowsAffected(0), nil
	}
	return driver.RowsAffected(1), nil
}

func (stmt *fakeStmt) Query(args []driver.Value) (driver.Rows, error) {
	record(stmt.query, args)
	switch {
	case stmt.query == "SELECT NOMBRE, SALDO FROM CUENTAS WHERE ID = ?" && fmt.Sprint(args[0]) == "1001":
		return &fakeRows{rows: [][]driver.Value{{"ANA", "1234.56"}}}, nil
	case stmt.query == "SELECT NOTA FROM CUENTAS WHERE ID = ?":
		return &fakeRows{rows: [][]driver.Value{{nil}}}, nil
	case strings.HasPrefix(stmt.query, "SELECT ID, SALDO FROM CUENTAS"):
		return &fakeRows{rows: [][]driver.Value{{int64(1002), "2000.00"}, {int64(1003), "5000.10"}}}, nil
	}
	return &fakeRows{}, nil
}

func (rows *fakeRows) Columns() []string {
	if len(rows.rows) == 0 {
		return nil
	}
	return make([]string, len(rows.rows[0]))
}

func (rows *fakeRows) Close() error { return nil }

func (rows *fakeRows) Next(dest []driver.Value) error {
	if rows.next >= len(rows.rows) {
		return io.EOF
	}
	copy(dest, rows.rows[rows.next])
	rows.next++
	return nil
}

func init() {
	sql.Register("fake", fakeDriver{})
	conn, err := sql.Open("fake", "")
	if err != nil {
		panic(err)
	}
	UseDB(conn)
}
"#;

const RUST_HARNESS: &str = r#"
use generated::{Db, SqlValue};

struct Fake;

fn text(value: &SqlValue) -> String {
    match value {
        SqlValue::Int(number) => number.to_string(),
        SqlValue::Decimal(text) | SqlValue::Text(text) => text.clone(),
    }
}

fn record(sql: &str, params: &[SqlValue]) {
    let parts: Vec<String> = params.iter().map(text).collect();
    println!("SQL {sql} [{}]", parts.join("|"));
}

fn cell(value: &str) -> Option<String> {
    Some(value.to_string())
}

impl Db for Fake {
    fn query(&mut self, sql: &str, params: &[SqlValue]) -> Result<Vec<Vec<Option<String>>>, String> {
        record(sql, params);
        if sql == "SELECT NOMBRE, SALDO FROM CUENTAS WHERE ID = ?" && text(&params[0]) == "1001" {
            return Ok(vec![vec![cell("ANA"), cell("1234.56")]]);
        }
        if sql == "SELECT NOTA FROM CUENTAS WHERE ID = ?" {
            return Ok(vec![vec![None]]);
        }
        if sql.starts_with("SELECT ID, SALDO FROM CUENTAS") {
            return Ok(vec![
                vec![cell("1002"), cell("2000.00")],
                vec![cell("1003"), cell("5000.10")],
            ]);
        }
        Ok(Vec::new())
    }

    fn execute(&mut self, sql: &str, params: &[SqlValue]) -> Result<u64, String> {
        record(sql, params);
        Ok(if sql.starts_with("DELETE") { 0 } else { 1 })
    }

    fn commit(&mut self) -> Result<(), String> {
        record("COMMIT", &[]);
        Ok(())
    }

    fn rollback(&mut self) -> Result<(), String> {
        record("ROLLBACK", &[]);
        Ok(())
    }
}

fn main() {
    generated::harness(Box::new(Fake));
}
"#;

fn write(path: &Path, content: &str) {
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent).expect("dir");
    }
    fs::write(path, content).expect("write");
}

fn run(command: &mut Command, label: &str) -> String {
    let output = command
        .output()
        .unwrap_or_else(|error| panic!("{label}: {error}"));
    let text = format!(
        "{}{}",
        String::from_utf8_lossy(&output.stdout),
        String::from_utf8_lossy(&output.stderr)
    );
    assert!(output.status.success(), "{label}:\n{text}");
    text
}

fn execute(target: TargetLanguage, root: &Path) -> String {
    let case = cases()
        .into_iter()
        .find(|case| case.name == "case-cobol-sql-run")
        .expect("fixture");
    let translation = translate(&case, target);
    let code = translation.result.code;
    let dir = root.join(target.as_str());
    let file = dir.join(&translation.result.file_name);
    let label = target.as_str();
    match target {
        TargetLanguage::Java => {
            write(&file, &code);
            for (path, content) in JAVA_STUBS.iter().chain(JDBC_STUBS) {
                write(&dir.join("stubs").join(path), content);
            }
            let class = translation.result.file_name.trim_end_matches(".java");
            write(
                &dir.join("Main.java"),
                &format!(
                    "public class Main {{\n    public static void main(String[] args) throws Exception {{\n        new app.migrated.{class}(new org.springframework.jdbc.core.JdbcTemplate()).run();\n    }}\n}}\n"
                ),
            );
            run(
                Command::new("javac")
                    .arg("-d")
                    .arg(dir.join("classes"))
                    .arg("-sourcepath")
                    .arg(dir.join("stubs"))
                    .arg(dir.join("Main.java"))
                    .arg(&file),
                label,
            );
            run(
                Command::new("java")
                    .arg("-cp")
                    .arg(dir.join("classes"))
                    .arg("Main"),
                label,
            )
        }
        TargetLanguage::Node => {
            write(&file, &code);
            write(&dir.join("run.mjs"), NODE_HARNESS);
            run(
                Command::new("node").arg(dir.join("run.mjs")).arg(&file),
                label,
            )
        }
        TargetLanguage::Python => {
            write(&file, &code);
            write(&dir.join("run.py"), PYTHON_HARNESS);
            run(
                Command::new("python3").arg(dir.join("run.py")).arg(&file),
                label,
            )
        }
        TargetLanguage::Go => {
            write(&file, &code);
            write(&dir.join("harness.go"), GO_HARNESS);
            write(&dir.join("go.mod"), "module migrated\n\ngo 1.22\n");
            run(
                Command::new("go").args(["run", "."]).current_dir(&dir).env(
                    "GOCACHE",
                    std::env::var_os("GOCACHE").unwrap_or_else(|| root.join("gocache").into()),
                ),
                label,
            )
        }
        TargetLanguage::Rust => {
            let body = code.strip_prefix("#![allow(dead_code)]\n").unwrap_or(&code);
            let type_name = body
                .lines()
                .find_map(|line| line.strip_prefix("struct "))
                .and_then(|rest| rest.split_whitespace().next())
                .expect("struct del programa");
            let source = format!(
                "#![allow(dead_code)]\n\nmod generated {{\n{body}\npub fn harness(db: Box<dyn Db>) {{\n    let mut program = {type_name}::new();\n    program.use_db(db);\n    program.run();\n}}\n}}\n{RUST_HARNESS}"
            );
            let file = dir.join("harness.rs");
            write(&file, &source);
            let binary = dir.join("programa");
            run(
                Command::new("rustc")
                    .args(["--edition", "2024", "-o"])
                    .arg(&binary)
                    .arg(&file),
                label,
            );
            run(&mut Command::new(&binary), label)
        }
    }
}

#[test]
#[ignore]
fn sql_program_runs_parameterized_in_every_target() {
    let root = std::env::temp_dir().join(format!("migrador-sql-run-{}", std::process::id()));
    let _ = fs::remove_dir_all(&root);
    let mut failures = Vec::new();
    for target in TargetLanguage::ALL {
        let output = execute(target, &root);
        if output != EXPECTED {
            failures.push(format!("{}:\n{output}", target.as_str()));
        }
    }
    let _ = fs::remove_dir_all(&root);
    assert!(
        failures.is_empty(),
        "salidas distintas de run-output.txt:\n{}",
        failures.join("\n")
    );
}
