use std::io::{Read, Write};
use std::time::Instant;

use crate::engine::{self, Options, Request, TIMEOUT};
use crate::model::{DisplayMode, SourceLanguage, TargetLanguage};

const USAGE: &str = "uso:\n  migrador-worker translate --from <cobol|delphi> --to <java|node|python|go|rust> [--display <logger|stdout>] [--report] [--file-name <nombre>] < archivo\n  migrador-worker project --from <cobol|delphi> --to <java|node|python|go|rust> --dir <carpeta> --out <carpeta-salida> [--name <nombre>] [--display <logger|stdout>] [--report]\n  migrador-worker catalog\n  migrador-worker samples [--projects]\n  migrador-worker version\n  migrador-worker            (modo worker: consume la cola de Valkey)";

pub fn is_command(args: &[String]) -> bool {
    !args.is_empty()
}

pub fn run(args: &[String]) -> i32 {
    let mut stdout = std::io::stdout();
    let mut stderr = std::io::stderr();
    match args.first().map(String::as_str) {
        Some("translate") => {
            let mut input = String::new();
            if let Err(error) = std::io::stdin().read_to_string(&mut input) {
                let _ = writeln!(stderr, "no se pudo leer la entrada estándar: {error}");
                return 2;
            }
            let (code, out, err) = translate(&args[1..], &input);
            let _ = stdout.write_all(out.as_bytes());
            let _ = stderr.write_all(err.as_bytes());
            code
        }
        Some("project") => {
            let (code, out, err) = project(&args[1..]);
            let _ = stdout.write_all(out.as_bytes());
            let _ = stderr.write_all(err.as_bytes());
            code
        }
        Some("catalog") => {
            let _ = writeln!(stdout, "{}", crate::catalog::catalog_json());
            0
        }
        Some("samples") => match &args[1..] {
            [] => {
                let _ = writeln!(stdout, "{}", crate::samples::samples_json());
                0
            }
            [flag] if flag == "--projects" => {
                let _ = writeln!(stdout, "{}", crate::project_samples::projects_json());
                0
            }
            _ => {
                let _ = writeln!(stderr, "uso: migrador-worker samples [--projects]");
                2
            }
        },
        Some("version") => {
            let _ = writeln!(stdout, "{}", crate::model::ENGINE_VERSION);
            0
        }
        Some("help" | "--help" | "-h") => {
            let _ = writeln!(stdout, "{USAGE}");
            0
        }
        other => {
            let _ = writeln!(
                stderr,
                "subcomando desconocido: {}\n{USAGE}",
                other.unwrap_or_default()
            );
            2
        }
    }
}

fn usage_error(message: String) -> (i32, String, String) {
    (2, String::new(), format!("{message}\n{USAGE}\n"))
}

fn display_mode(value: &Option<String>) -> Result<DisplayMode, (i32, String, String)> {
    match value.as_deref() {
        None => Ok(DisplayMode::default()),
        Some(text) => DisplayMode::parse(text)
            .ok_or_else(|| usage_error("--display debe ser logger o stdout".into())),
    }
}

fn languages(
    from: &Option<String>,
    to: &Option<String>,
    invalid_to: &str,
) -> Result<(SourceLanguage, TargetLanguage), (i32, String, String)> {
    let Some(source) = from.as_deref().and_then(SourceLanguage::parse) else {
        return Err(usage_error("--from debe ser cobol o delphi".into()));
    };
    let Some(target) = to.as_deref().and_then(TargetLanguage::parse) else {
        return Err(usage_error(invalid_to.into()));
    };
    Ok((source, target))
}

pub fn translate(args: &[String], input: &str) -> (i32, String, String) {
    let mut from = None;
    let mut to = None;
    let mut report = false;
    let mut file_name = None;
    let mut display = None;
    let mut iter = args.iter();
    while let Some(arg) = iter.next() {
        match arg.as_str() {
            "--from" => from = iter.next().cloned(),
            "--to" => to = iter.next().cloned(),
            "--report" => report = true,
            "--file-name" => file_name = iter.next().cloned(),
            "--display" => display = iter.next().cloned(),
            other => return usage_error(format!("argumento desconocido: {other}")),
        }
    }
    let (source, target) =
        match languages(&from, &to, "--to debe ser java, node, python, go o rust") {
            Ok(pair) => pair,
            Err(failure) => return failure,
        };
    let display = match display_mode(&display) {
        Ok(mode) => mode,
        Err(failure) => return failure,
    };
    let request = Request {
        source,
        target,
        code: input,
        file_name: file_name.as_deref(),
    };
    let options = Options {
        fragment: false,
        deadline: Some(Instant::now() + TIMEOUT),
        display,
    };
    match engine::translate_isolated(request, options) {
        Ok(translation) => {
            if report {
                let value = serde_json::json!({
                    "result": translation.result,
                    "metrics": translation.metrics,
                });
                let text = serde_json::to_string_pretty(&value).unwrap_or_default();
                (0, format!("{text}\n"), String::new())
            } else {
                let summary = format!(
                    "{} ({})\n",
                    translation.result.report.summary, translation.result.file_name
                );
                (0, translation.result.code, summary)
            }
        }
        Err(error) => (1, String::new(), format!("error: {error}\n")),
    }
}

fn decode(bytes: Vec<u8>) -> String {
    match String::from_utf8(bytes) {
        Ok(text) => text.trim_start_matches('\u{feff}').to_string(),
        Err(error) => error
            .into_bytes()
            .iter()
            .map(|byte| *byte as char)
            .collect(),
    }
}

fn hidden(name: &str) -> bool {
    name.starts_with('.') || name == "__MACOSX"
}

pub fn read_project_dir(
    dir: &std::path::Path,
    source: crate::model::SourceLanguage,
) -> Result<(Vec<crate::model::ProjectFile>, Vec<String>), String> {
    use crate::engine::project::{MAX_FILES, MAX_PATH_DEPTH, MAX_TOTAL_BYTES, accepts};
    let meta = std::fs::symlink_metadata(dir)
        .map_err(|error| format!("no se pudo leer --dir: {error}"))?;
    if !meta.is_dir() {
        return Err("--dir debe ser una carpeta".into());
    }
    let mut files = Vec::new();
    let mut ignored = Vec::new();
    let mut total = 0usize;
    let mut pending = vec![(dir.to_path_buf(), String::new(), 0usize)];
    while let Some((path, prefix, depth)) = pending.pop() {
        let mut entries: Vec<_> = std::fs::read_dir(&path)
            .map_err(|error| format!("no se pudo leer {}: {error}", path.display()))?
            .filter_map(Result::ok)
            .collect();
        entries.sort_by_key(|entry| entry.file_name());
        for entry in entries {
            let name = entry.file_name().to_string_lossy().to_string();
            if hidden(&name) {
                continue;
            }
            let relative = if prefix.is_empty() {
                name.clone()
            } else {
                format!("{prefix}/{name}")
            };
            let meta = std::fs::symlink_metadata(entry.path())
                .map_err(|error| format!("no se pudo leer {relative}: {error}"))?;
            if meta.file_type().is_symlink() {
                return Err(format!("{relative} es un enlace simbólico; no se sigue"));
            }
            if meta.is_dir() {
                if depth + 1 >= MAX_PATH_DEPTH {
                    return Err(format!(
                        "{relative} supera {MAX_PATH_DEPTH} niveles de carpetas"
                    ));
                }
                pending.push((entry.path(), relative, depth + 1));
                continue;
            }
            if !meta.is_file() {
                continue;
            }
            if files.len() + ignored.len() >= MAX_FILES {
                return Err(format!("el proyecto tiene más de {MAX_FILES} archivos"));
            }
            if !accepts(source, &relative) {
                ignored.push(relative);
                continue;
            }
            if meta.len() as usize > crate::engine::MAX_BYTES * 4 {
                return Err(format!("{relative} supera el tamaño máximo por archivo"));
            }
            let bytes = std::fs::read(entry.path())
                .map_err(|error| format!("no se pudo leer {relative}: {error}"))?;
            total += bytes.len();
            if total > MAX_TOTAL_BYTES {
                return Err("el proyecto supera 20 MiB".into());
            }
            files.push(crate::model::ProjectFile {
                path: relative,
                content: decode(bytes),
            });
        }
    }
    files.sort_by(|a, b| a.path.cmp(&b.path));
    ignored.sort();
    Ok((files, ignored))
}

pub fn write_project(
    out: &std::path::Path,
    files: &[crate::model::ProjectFile],
) -> Result<(), String> {
    match std::fs::symlink_metadata(out) {
        Ok(meta) => {
            if !meta.is_dir() {
                return Err("--out existe y no es una carpeta".into());
            }
            let mut entries = std::fs::read_dir(out).map_err(|error| error.to_string())?;
            if entries.next().is_some() {
                return Err("--out debe no existir o estar vacía".into());
            }
        }
        Err(_) => std::fs::create_dir_all(out)
            .map_err(|error| format!("no se pudo crear --out: {error}"))?,
    }
    let root = std::fs::canonicalize(out).map_err(|error| error.to_string())?;
    for file in files {
        if !crate::engine::project::valid_path(&file.path) {
            return Err(format!("ruta generada no permitida: {}", file.path));
        }
        let mut target = root.clone();
        let parts: Vec<&str> = file.path.split('/').collect();
        for part in &parts[..parts.len() - 1] {
            target.push(part);
            match std::fs::symlink_metadata(&target) {
                Ok(meta) if meta.is_dir() => {}
                Ok(_) => return Err(format!("ruta fuera de --out: {}", file.path)),
                Err(_) => std::fs::create_dir(&target).map_err(|error| error.to_string())?,
            }
        }
        target.push(parts[parts.len() - 1]);
        let mut handle = std::fs::OpenOptions::new()
            .write(true)
            .create_new(true)
            .open(&target)
            .map_err(|error| format!("no se pudo crear {}: {error}", file.path))?;
        std::io::Write::write_all(&mut handle, file.content.as_bytes())
            .map_err(|error| error.to_string())?;
    }
    Ok(())
}

pub fn project(args: &[String]) -> (i32, String, String) {
    let mut from = None;
    let mut to = None;
    let mut dir = None;
    let mut out = None;
    let mut name = None;
    let mut display = None;
    let mut report = false;
    let mut iter = args.iter();
    while let Some(arg) = iter.next() {
        match arg.as_str() {
            "--from" => from = iter.next().cloned(),
            "--to" => to = iter.next().cloned(),
            "--dir" => dir = iter.next().cloned(),
            "--out" => out = iter.next().cloned(),
            "--name" => name = iter.next().cloned(),
            "--display" => display = iter.next().cloned(),
            "--report" => report = true,
            other => return usage_error(format!("argumento desconocido: {other}")),
        }
    }
    let (source, target) = match languages(&from, &to, "--to no es un destino válido") {
        Ok(pair) => pair,
        Err(failure) => return failure,
    };
    let (Some(dir), Some(out)) = (dir, out) else {
        return usage_error("faltan --dir y --out".into());
    };
    let display = match display_mode(&display) {
        Ok(mode) => mode,
        Err(failure) => return failure,
    };
    let dir = std::path::PathBuf::from(dir);
    let out = std::path::PathBuf::from(out);
    let (files, ignored) = match read_project_dir(&dir, source) {
        Ok(found) => found,
        Err(error) => return (1, String::new(), format!("error: {error}\n")),
    };
    let name = crate::engine::project::sanitize_name(&name.unwrap_or_else(|| {
        std::fs::canonicalize(&dir)
            .ok()
            .and_then(|path| {
                path.file_name()
                    .map(|name| name.to_string_lossy().to_string())
            })
            .unwrap_or_default()
    }));
    let request = crate::engine::project::ProjectRequest {
        source,
        target,
        name,
        files,
        ignored,
    };
    let deadline = Some(Instant::now() + crate::engine::project::TIMEOUT);
    let translation = match crate::engine::project::translate_project_isolated(
        request,
        deadline,
        crate::engine::project::ProjectOptions { display },
    ) {
        Ok(translation) => translation,
        Err(error) => return (1, String::new(), format!("error: {error}\n")),
    };
    if let Err(error) = write_project(&out, &translation.result.files) {
        return (1, String::new(), format!("error: {error}\n"));
    }
    let summary = format!(
        "{} ({} archivos generados, entrada {})\n",
        translation.result.report.summary,
        translation.result.files.len(),
        translation.result.entrypoint
    );
    if report {
        let paths: Vec<&str> = translation
            .result
            .files
            .iter()
            .map(|file| file.path.as_str())
            .collect();
        let value = serde_json::json!({
            "result": {
                "engineVersion": translation.result.engine_version,
                "files": paths,
                "entrypoint": translation.result.entrypoint,
                "report": translation.result.report,
            },
            "metrics": translation.metrics,
        });
        let text = serde_json::to_string_pretty(&value).unwrap_or_default();
        (0, format!("{text}\n"), summary)
    } else {
        (0, String::new(), summary)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn args(list: &[&str]) -> Vec<String> {
        list.iter().map(|arg| arg.to_string()).collect()
    }

    #[test]
    fn translate_rejects_bad_arguments_with_usage() {
        assert_eq!(
            translate(&args(&["--nada"]), ""),
            (
                2,
                String::new(),
                format!("argumento desconocido: --nada\n{USAGE}\n")
            )
        );
        assert_eq!(
            translate(&args(&["--from", "fortran"]), ""),
            (
                2,
                String::new(),
                format!("--from debe ser cobol o delphi\n{USAGE}\n")
            )
        );
        assert_eq!(
            translate(&args(&["--from", "cobol", "--to", "c"]), ""),
            (
                2,
                String::new(),
                format!("--to debe ser java, node, python, go o rust\n{USAGE}\n")
            )
        );
    }

    #[test]
    fn project_rejects_bad_arguments_with_usage() {
        assert_eq!(
            project(&args(&["--nada"])),
            (
                2,
                String::new(),
                format!("argumento desconocido: --nada\n{USAGE}\n")
            )
        );
        assert_eq!(
            project(&args(&["--from", "cobol", "--to", "c"])),
            (
                2,
                String::new(),
                format!("--to no es un destino válido\n{USAGE}\n")
            )
        );
        assert_eq!(
            project(&args(&["--from", "cobol", "--to", "java"])),
            (2, String::new(), format!("faltan --dir y --out\n{USAGE}\n"))
        );
    }

    #[test]
    fn display_flag_selects_stdout_or_logger_in_translate() {
        let source = "DISPLAY \"VALID\"";
        let base = ["--from", "cobol", "--to", "java"];
        let with = |extra: &[&str]| {
            let mut list = base.to_vec();
            list.extend_from_slice(extra);
            translate(&args(&list), source)
        };
        let (status, default, _) = with(&[]);
        assert_eq!(status, 0);
        assert!(default.contains("logger.info(\"VALID\")"));
        assert!(!default.contains("System.out"));
        assert_eq!(with(&["--display", "logger"]), with(&[]));
        let (status, stdout, _) = with(&["--display", "stdout"]);
        assert_eq!(status, 0);
        assert!(stdout.contains("System.out.println(\"VALID\");"));
        assert!(!stdout.contains("logger.info("));
    }

    #[test]
    fn display_flag_rejects_unknown_values() {
        let expected = (
            2,
            String::new(),
            format!("--display debe ser logger o stdout\n{USAGE}\n"),
        );
        assert_eq!(
            translate(
                &args(&["--from", "cobol", "--to", "java", "--display", "consola"]),
                "DISPLAY \"X\""
            ),
            expected
        );
        assert_eq!(
            project(&args(&[
                "--from",
                "cobol",
                "--to",
                "java",
                "--dir",
                "a",
                "--out",
                "b",
                "--display",
                "consola"
            ])),
            expected
        );
    }

    #[test]
    fn usage_documents_the_display_flag() {
        assert_eq!(USAGE.matches("--display <logger|stdout>").count(), 2);
    }
}
