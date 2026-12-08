use std::fs;
use std::path::{Path, PathBuf};

use migrador_worker::engine::{self, Options, Request, Translation};
use migrador_worker::model::{SourceLanguage, TargetLanguage};

pub fn fixtures_dir() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures")
}

pub struct Case {
    pub name: String,
    pub dir: PathBuf,
    pub source: SourceLanguage,
    pub code: String,
}

pub fn cases() -> Vec<Case> {
    let mut out = Vec::new();
    let mut entries: Vec<PathBuf> = fs::read_dir(fixtures_dir())
        .expect("fixtures")
        .filter_map(|entry| entry.ok().map(|entry| entry.path()))
        .filter(|path| path.is_dir())
        .collect();
    entries.sort();
    for dir in entries {
        let name = dir
            .file_name()
            .and_then(|name| name.to_str())
            .unwrap_or_default()
            .to_string();
        let (source, file) = if dir.join("input.cbl").exists() {
            (SourceLanguage::Cobol, dir.join("input.cbl"))
        } else if dir.join("input.pas").exists() {
            (SourceLanguage::Delphi, dir.join("input.pas"))
        } else {
            panic!("{name} no tiene input.cbl ni input.pas");
        };
        let code = fs::read_to_string(file).expect("input");
        out.push(Case {
            name,
            dir,
            source,
            code,
        });
    }
    out
}

pub fn extension(target: TargetLanguage) -> &'static str {
    match target {
        TargetLanguage::Java => "java",
        TargetLanguage::Node => "js",
        TargetLanguage::Python => "py",
        TargetLanguage::Go => "go",
        TargetLanguage::Rust => "rs",
    }
}

pub fn translate(case: &Case, target: TargetLanguage) -> Translation {
    engine::translate(
        &Request {
            source: case.source,
            target,
            code: &case.code,
            file_name: None,
        },
        &Options::default(),
    )
    .unwrap_or_else(|error| panic!("{} a {}: {error}", case.name, target.as_str()))
}

#[allow(dead_code)]
pub const JDBC_STUBS: &[(&str, &str)] = &[
    (
        "org/springframework/dao/DataAccessException.java",
        "package org.springframework.dao;\npublic class DataAccessException extends RuntimeException {\n    public DataAccessException(String message) {\n        super(message);\n    }\n    public Throwable getMostSpecificCause() {\n        return getCause() == null ? this : getCause();\n    }\n}\n",
    ),
    (
        "org/springframework/dao/IncorrectResultSizeDataAccessException.java",
        "package org.springframework.dao;\npublic class IncorrectResultSizeDataAccessException extends DataAccessException {\n    public IncorrectResultSizeDataAccessException(int expected, int actual) {\n        super(\"esperaba \" + expected + \" filas y hubo \" + actual);\n    }\n}\n",
    ),
    (
        "org/springframework/dao/EmptyResultDataAccessException.java",
        "package org.springframework.dao;\npublic class EmptyResultDataAccessException extends IncorrectResultSizeDataAccessException {\n    public EmptyResultDataAccessException(int expected) {\n        super(expected, 0);\n    }\n}\n",
    ),
    (
        "org/springframework/jdbc/core/RowMapper.java",
        "package org.springframework.jdbc.core;\npublic interface RowMapper<T> {\n    T mapRow(java.sql.ResultSet rs, int rowNum) throws java.sql.SQLException;\n}\n",
    ),
    (
        "org/springframework/jdbc/core/JdbcTemplate.java",
        r#"package org.springframework.jdbc.core;

import java.lang.reflect.Proxy;
import java.math.BigDecimal;
import java.sql.ResultSet;
import java.sql.ResultSetMetaData;
import java.util.ArrayList;
import java.util.List;
import org.springframework.dao.EmptyResultDataAccessException;
import org.springframework.dao.IncorrectResultSizeDataAccessException;

public class JdbcTemplate {
    private static void record(String sql, Object[] args) {
        StringBuilder out = new StringBuilder();
        for (Object arg : args) {
            if (out.length() > 0) {
                out.append('|');
            }
            out.append(arg instanceof BigDecimal number ? number.toPlainString() : String.valueOf(arg));
        }
        System.out.println("SQL " + sql + " [" + out + "]");
    }

    private static List<Object[]> rows(String sql, Object[] args) {
        List<Object[]> out = new ArrayList<>();
        if (sql.equals("SELECT NOMBRE, SALDO FROM CUENTAS WHERE ID = ?") && String.valueOf(args[0]).equals("1001")) {
            out.add(new Object[] {"ANA", new BigDecimal("1234.56")});
        } else if (sql.equals("SELECT NOTA FROM CUENTAS WHERE ID = ?")) {
            out.add(new Object[] {null});
        } else if (sql.startsWith("SELECT ID, SALDO FROM CUENTAS")) {
            out.add(new Object[] {1002, new BigDecimal("2000.00")});
            out.add(new Object[] {1003, new BigDecimal("5000.10")});
        }
        return out;
    }

    private static ResultSet resultSet(Object[] row) {
        ResultSetMetaData meta = (ResultSetMetaData) Proxy.newProxyInstance(
            JdbcTemplate.class.getClassLoader(),
            new Class<?>[] {ResultSetMetaData.class},
            (proxy, method, args) -> method.getName().equals("getColumnCount") ? row.length : null);
        return (ResultSet) Proxy.newProxyInstance(
            JdbcTemplate.class.getClassLoader(),
            new Class<?>[] {ResultSet.class},
            (proxy, method, args) -> switch (method.getName()) {
                case "getMetaData" -> meta;
                case "getObject" -> row[(Integer) args[0] - 1];
                default -> throw new UnsupportedOperationException(method.getName());
            });
    }

    public <T> T queryForObject(String sql, RowMapper<T> mapper, Object... args) {
        record(sql, args);
        List<Object[]> found = rows(sql, args);
        if (found.isEmpty()) {
            throw new EmptyResultDataAccessException(1);
        }
        if (found.size() > 1) {
            throw new IncorrectResultSizeDataAccessException(1, found.size());
        }
        try {
            return mapper.mapRow(resultSet(found.get(0)), 0);
        } catch (java.sql.SQLException error) {
            throw new IllegalStateException(error);
        }
    }

    public <T> List<T> query(String sql, RowMapper<T> mapper, Object... args) {
        record(sql, args);
        List<T> out = new ArrayList<>();
        int index = 0;
        for (Object[] row : rows(sql, args)) {
            try {
                out.add(mapper.mapRow(resultSet(row), index++));
            } catch (java.sql.SQLException error) {
                throw new IllegalStateException(error);
            }
        }
        return out;
    }

    public int update(String sql, Object... args) {
        record(sql, args);
        return sql.startsWith("DELETE") ? 0 : 1;
    }

    public void execute(String sql) {
        record(sql, new Object[0]);
    }
}
"#,
    ),
];

#[allow(dead_code)]
pub const JAVA_STUBS: &[(&str, &str)] = &[
    (
        "org/slf4j/Logger.java",
        "package org.slf4j;\npublic interface Logger {\n    void info(String format, Object... args);\n    void warn(String format, Object... args);\n    void error(String format, Object... args);\n}\n",
    ),
    (
        "org/slf4j/LoggerFactory.java",
        "package org.slf4j;\npublic final class LoggerFactory {\n    public static Logger getLogger(Class<?> type) {\n        return null;\n    }\n}\n",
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
