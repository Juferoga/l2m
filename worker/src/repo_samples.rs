use std::collections::BTreeSet;
use std::path::{Path, PathBuf};
use std::sync::OnceLock;

use serde::{Deserialize, Serialize};
use serde_json::{Value, json};

use crate::model::{ProjectFile, SourceLanguage};

pub const DIR_ENV: &str = "MIGRADOR_CATALOGO_DIR";
pub const DEFAULT_DIR: &str = "/opt/migrador/catalogo";
pub const INDEX: &str = "catalogo.json";
pub const MAX_PROJECTS: usize = 12;
pub const MAX_FILES: usize = 100;
pub const MAX_BYTES: usize = crate::engine::MAX_BYTES;
pub const MAX_LINES: usize = crate::engine::MAX_LINES;
const MAX_INDEX_BYTES: u64 = 256 * 1024;
const MAX_TITLE: usize = 200;

#[derive(Deserialize)]
struct Index {
    proyectos: Vec<IndexEntry>,
}

#[derive(Deserialize)]
struct IndexEntry {
    id: String,
    titulo: String,
    lenguaje: String,
    dir: String,
    origen: IndexOrigin,
}

#[derive(Deserialize)]
struct IndexOrigin {
    repo: String,
    commit: String,
    licencia: String,
    #[serde(default = "root")]
    ruta: String,
}

fn root() -> String {
    ".".into()
}

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Origin {
    pub repo: String,
    pub commit: String,
    pub url: String,
    pub licencia: String,
    pub ruta: String,
}

#[derive(Debug, Clone)]
pub struct RepoSample {
    pub id: String,
    pub source_language: SourceLanguage,
    pub title: String,
    pub files: Vec<ProjectFile>,
    pub origin: Origin,
    pub lines: usize,
}

impl RepoSample {
    pub fn to_json(&self) -> Value {
        json!({
            "id": self.id,
            "sourceLanguage": self.source_language.as_str(),
            "title": self.title,
            "files": self.files,
            "origen": self.origin,
            "archivos": self.files.len(),
            "lineas": self.lines,
        })
    }
}

pub fn configured_dir() -> PathBuf {
    std::env::var_os(DIR_ENV)
        .filter(|value| !value.is_empty())
        .map(PathBuf::from)
        .unwrap_or_else(|| PathBuf::from(DEFAULT_DIR))
}

pub fn installed() -> &'static [RepoSample] {
    static INSTALLED: OnceLock<Vec<RepoSample>> = OnceLock::new();
    INSTALLED.get_or_init(|| load(&configured_dir()))
}

pub fn load(dir: &Path) -> Vec<RepoSample> {
    let index_path = dir.join(INDEX);
    let Ok(meta) = std::fs::symlink_metadata(&index_path) else {
        return Vec::new();
    };
    if !meta.is_file() || meta.len() > MAX_INDEX_BYTES {
        tracing::warn!(path = %index_path.display(), "índice del catálogo no válido");
        return Vec::new();
    }
    let index: Index = match std::fs::read_to_string(&index_path)
        .map_err(|error| error.to_string())
        .and_then(|text| serde_json::from_str(&text).map_err(|error| error.to_string()))
    {
        Ok(index) => index,
        Err(error) => {
            tracing::warn!(%error, "no se pudo leer el índice del catálogo");
            return Vec::new();
        }
    };
    let mut seen: BTreeSet<String> = crate::project_samples::PROJECT_SAMPLES
        .iter()
        .map(|sample| sample.id.to_string())
        .collect();
    let mut loaded = Vec::new();
    for entry in index.proyectos {
        if loaded.len() >= MAX_PROJECTS {
            tracing::warn!(
                max = MAX_PROJECTS,
                "el catálogo tiene más proyectos de los permitidos"
            );
            break;
        }
        let id = entry.id.clone();
        match load_entry(dir, entry) {
            Ok(sample) if seen.insert(sample.id.clone()) => loaded.push(sample),
            Ok(_) => tracing::warn!(%id, "id repetido en el catálogo"),
            Err(error) => tracing::warn!(%id, %error, "proyecto del catálogo descartado"),
        }
    }
    loaded
}

fn load_entry(base: &Path, entry: IndexEntry) -> Result<RepoSample, String> {
    if !valid_id(&entry.id) {
        return Err("id no permitido".into());
    }
    let title = entry.titulo.trim().to_string();
    if title.is_empty() || title.chars().count() > MAX_TITLE {
        return Err("título vacío o demasiado largo".into());
    }
    let source = SourceLanguage::parse(&entry.lenguaje).ok_or("lenguaje no soportado")?;
    let parts: Vec<&str> = entry.dir.split('/').collect();
    if parts.len() != 2 || !parts.iter().all(|part| valid_segment(part)) {
        return Err("carpeta no permitida".into());
    }
    let origin = origin(entry.origen)?;
    let (files, _) = crate::cli::read_project_dir(&base.join(parts[0]).join(parts[1]), source)?;
    if files.is_empty() {
        return Err("sin archivos fuente".into());
    }
    if files.len() > MAX_FILES {
        return Err(format!(
            "{} archivos; el máximo es {MAX_FILES}",
            files.len()
        ));
    }
    let bytes: usize = files.iter().map(|file| file.content.len()).sum();
    if bytes > MAX_BYTES {
        return Err(format!("{bytes} bytes; el máximo es {MAX_BYTES}"));
    }
    let lines: usize = files.iter().map(|file| file.content.lines().count()).sum();
    if lines > MAX_LINES {
        return Err(format!("{lines} líneas; el máximo es {MAX_LINES}"));
    }
    if !files
        .iter()
        .all(|file| crate::engine::project::valid_path(&file.path))
    {
        return Err("ruta de archivo no permitida".into());
    }
    Ok(RepoSample {
        id: entry.id,
        source_language: source,
        title,
        files,
        origin,
        lines,
    })
}

fn origin(raw: IndexOrigin) -> Result<Origin, String> {
    let repo_ok = raw
        .repo
        .split_once('/')
        .is_some_and(|(owner, name)| valid_segment(owner) && valid_segment(name));
    if !repo_ok {
        return Err("repo no permitido".into());
    }
    if raw.commit.len() != 40
        || !raw
            .commit
            .bytes()
            .all(|byte| byte.is_ascii_digit() || (b'a'..=b'f').contains(&byte))
    {
        return Err("commit no válido".into());
    }
    if raw.licencia.is_empty()
        || raw.licencia.len() > 40
        || !raw
            .licencia
            .chars()
            .all(|ch| ch.is_ascii_alphanumeric() || matches!(ch, '.' | '-' | '+'))
    {
        return Err("licencia no válida".into());
    }
    let ruta = raw.ruta.trim_matches('/').to_string();
    let mut url = format!("https://github.com/{}/tree/{}", raw.repo, raw.commit);
    if ruta != "." && !ruta.is_empty() {
        if !crate::engine::project::valid_path(&ruta) {
            return Err("ruta de origen no permitida".into());
        }
        url.push('/');
        url.push_str(&encode_path(&ruta));
    }
    Ok(Origin {
        repo: raw.repo,
        commit: raw.commit,
        url,
        licencia: raw.licencia,
        ruta: if ruta.is_empty() { ".".into() } else { ruta },
    })
}

fn valid_id(id: &str) -> bool {
    !id.is_empty()
        && id.len() <= 60
        && id.bytes().all(|byte| {
            byte.is_ascii_lowercase() || byte.is_ascii_digit() || matches!(byte, b'-' | b'_' | b'.')
        })
}

fn valid_segment(part: &str) -> bool {
    !part.is_empty()
        && part.len() <= 100
        && part != "."
        && part != ".."
        && part
            .bytes()
            .all(|byte| byte.is_ascii_alphanumeric() || matches!(byte, b'-' | b'_' | b'.'))
}

fn encode_path(path: &str) -> String {
    let mut out = String::with_capacity(path.len());
    for byte in path.bytes() {
        if byte.is_ascii_alphanumeric() || matches!(byte, b'-' | b'_' | b'.' | b'~' | b'/') {
            out.push(byte as char);
        } else {
            out.push_str(&format!("%{byte:02X}"));
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    const COMMIT: &str = "8f9835308de6159eb54f226041d5f81a780cb8eb";

    struct Fixture(PathBuf);

    impl Fixture {
        fn new(name: &str) -> Self {
            let path =
                std::env::temp_dir().join(format!("l2m-catalogo-{}-{name}", std::process::id()));
            let _ = std::fs::remove_dir_all(&path);
            std::fs::create_dir_all(&path).expect("fixture");
            Self(path)
        }

        fn file(&self, relative: &str, content: &str) {
            let path = self.0.join(relative);
            std::fs::create_dir_all(path.parent().expect("parent")).expect("dir");
            std::fs::write(path, content).expect("write");
        }

        fn index(&self, entries: &[Value]) {
            self.file(
                INDEX,
                &json!({ "version": 1, "proyectos": entries }).to_string(),
            );
        }
    }

    impl Drop for Fixture {
        fn drop(&mut self) {
            let _ = std::fs::remove_dir_all(&self.0);
        }
    }

    fn entry(id: &str, lenguaje: &str, dir: &str, ruta: &str) -> Value {
        json!({
            "id": id,
            "titulo": format!("Proyecto {id}"),
            "lenguaje": lenguaje,
            "dir": dir,
            "origen": {
                "repo": "IBM/zopeneditor-sample",
                "commit": COMMIT,
                "licencia": "Apache-2.0",
                "ruta": ruta,
            },
        })
    }

    const PROGRAM: &str = "       IDENTIFICATION DIVISION.\n       PROGRAM-ID. HOLA.\n       PROCEDURE DIVISION.\n           DISPLAY \"HOLA\".\n           STOP RUN.\n";

    #[test]
    fn loads_a_valid_catalog_with_origin() {
        let fixture = Fixture::new("valido");
        fixture.file("repo/sam/COBOL/HOLA.cbl", PROGRAM);
        fixture.file("repo/sam/COPYBOOK/REG.cpy", "       01  REG PIC X(10).\n");
        fixture.file("repo/LICENSE", "Apache License 2.0\n");
        fixture.file(
            "repo/delphi/main.dpr",
            "program Main;\nbegin\n  WriteLn('hola');\nend.\n",
        );
        fixture.index(&[
            entry("ibm-sam", "cobol", "repo/sam", "COBOL Programming #3"),
            entry("delphi-main", "delphi", "repo/delphi", "."),
        ]);
        let loaded = load(&fixture.0);
        assert_eq!(loaded.len(), 2);
        let sam = &loaded[0];
        assert_eq!(sam.source_language, SourceLanguage::Cobol);
        let paths: Vec<&str> = sam.files.iter().map(|file| file.path.as_str()).collect();
        assert_eq!(paths, ["COBOL/HOLA.cbl", "COPYBOOK/REG.cpy"]);
        assert_eq!(sam.lines, 6);
        assert_eq!(
            sam.origin.url,
            format!(
                "https://github.com/IBM/zopeneditor-sample/tree/{COMMIT}/COBOL%20Programming%20%233"
            )
        );
        let value = sam.to_json();
        assert_eq!(value["sourceLanguage"], "cobol");
        assert_eq!(value["archivos"], 2);
        assert_eq!(value["lineas"], 6);
        assert_eq!(value["origen"]["licencia"], "Apache-2.0");
        assert_eq!(value["files"][0]["content"], PROGRAM);
        assert_eq!(
            loaded[1].origin.url,
            format!("https://github.com/IBM/zopeneditor-sample/tree/{COMMIT}")
        );
    }

    #[test]
    fn missing_directory_yields_nothing() {
        let fixture = Fixture::new("ausente");
        assert!(load(&fixture.0.join("no-existe")).is_empty());
        assert!(load(&fixture.0).is_empty());
    }

    #[test]
    fn over_limit_project_is_skipped() {
        let fixture = Fixture::new("limite");
        fixture.file("repo/ok/HOLA.cbl", PROGRAM);
        let big = "      * relleno\n".repeat(MAX_BYTES / 16 + 1);
        fixture.file("repo/grande/GRANDE.cbl", &big);
        for index in 0..=MAX_FILES {
            fixture.file(
                &format!("repo/muchos/P{index}.cpy"),
                "       01  X PIC 9.\n",
            );
        }
        fixture.index(&[
            entry("grande", "cobol", "repo/grande", "."),
            entry("muchos", "cobol", "repo/muchos", "."),
            entry("ok", "cobol", "repo/ok", "."),
        ]);
        let ids: Vec<String> = load(&fixture.0)
            .into_iter()
            .map(|sample| sample.id)
            .collect();
        assert_eq!(ids, ["ok"]);
    }

    #[test]
    fn disallowed_extensions_are_ignored() {
        let fixture = Fixture::new("extensiones");
        fixture.file("repo/mixto/HOLA.cbl", PROGRAM);
        fixture.file("repo/mixto/run.sh", "echo hola\n");
        fixture.file("repo/mixto/job.jcl", "//JOB\n");
        fixture.file("repo/mixto/README.md", "# hola\n");
        fixture.file("repo/solo-otros/run.sh", "echo hola\n");
        fixture.index(&[
            entry("mixto", "cobol", "repo/mixto", "."),
            entry("solo-otros", "cobol", "repo/solo-otros", "."),
        ]);
        let loaded = load(&fixture.0);
        assert_eq!(loaded.len(), 1);
        let paths: Vec<&str> = loaded[0]
            .files
            .iter()
            .map(|file| file.path.as_str())
            .collect();
        assert_eq!(paths, ["HOLA.cbl"]);
        assert_eq!(loaded[0].to_json()["archivos"], 1);
    }

    #[test]
    fn project_samples_json_keeps_builtin_entries_first() {
        let fixture = Fixture::new("json");
        fixture.file("repo/ok/HOLA.cbl", PROGRAM);
        fixture.index(&[entry("ok", "cobol", "repo/ok", ".")]);
        let loaded = load(&fixture.0);
        let value: Value =
            serde_json::from_str(&crate::project_samples::projects_json_with(&loaded))
                .expect("json");
        let list = value.as_array().expect("array");
        let builtin = crate::project_samples::PROJECT_SAMPLES.len();
        assert_eq!(list.len(), builtin + 1);
        for item in &list[..builtin] {
            assert!(item.get("origen").is_none());
            for key in ["id", "sourceLanguage", "title"] {
                assert!(item[key].is_string());
            }
        }
        assert_eq!(list[builtin]["id"], "ok");
        assert_eq!(list[builtin]["origen"]["commit"], COMMIT);
    }

    #[test]
    fn lock_matches_the_corpus_manifest() {
        let base = PathBuf::from(env!("CARGO_MANIFEST_DIR"));
        let read = |path: PathBuf| -> Value {
            serde_json::from_str(&std::fs::read_to_string(path).expect("leer")).expect("json")
        };
        let manifest_path = base.join("../tools/corpus/manifest.json");
        if !manifest_path.exists() {
            return;
        }
        let manifest = read(manifest_path);
        let lock = read(base.join("catalogo/catalogo.lock.json"));
        let selected = manifest["catalogo"].as_array().expect("catalogo");
        let locked = lock["proyectos"].as_array().expect("proyectos");
        assert_eq!(selected.len(), locked.len());
        assert!(locked.len() <= MAX_PROJECTS);
        for (chosen, entry) in selected.iter().zip(locked) {
            assert_eq!(chosen["id"], entry["id"]);
            assert_eq!(chosen["repo"], entry["repo"]);
            assert_eq!(chosen["project"], entry["proyecto"]);
            assert_eq!(chosen["titulo"], entry["titulo"]);
            assert!(valid_id(entry["id"].as_str().expect("id")));
        }
        for repo in lock["repos"].as_array().expect("repos") {
            let source = manifest["repos"]
                .as_array()
                .expect("repos")
                .iter()
                .find(|item| item["name"] == repo["nombre"])
                .expect("repo en el manifiesto");
            assert_eq!(source["commit"], repo["commit"]);
            assert_eq!(source["repo"], repo["repo"]);
            assert_eq!(source["license"], repo["licencia"]);
            assert_eq!(repo["sha256"].as_str().expect("sha256").len(), 64);
        }
    }

    #[test]
    fn unsafe_entries_are_rejected() {
        let fixture = Fixture::new("hostil");
        fixture.file("repo/ok/HOLA.cbl", PROGRAM);
        let mut bad_commit = entry("commit", "cobol", "repo/ok", ".");
        bad_commit["origen"]["commit"] = json!("main");
        let mut bad_repo = entry("repo", "cobol", "repo/ok", ".");
        bad_repo["origen"]["repo"] = json!("https://evil.example/x");
        fixture.index(&[
            entry("escape", "cobol", "../repo", "."),
            entry("absoluta", "cobol", "/etc/x", "."),
            entry("cooperativa-cobol", "cobol", "repo/ok", "."),
            entry("Mayus", "cobol", "repo/ok", "."),
            bad_commit,
            bad_repo,
            entry("ok", "cobol", "repo/ok", "."),
        ]);
        let ids: Vec<String> = load(&fixture.0)
            .into_iter()
            .map(|sample| sample.id)
            .collect();
        assert_eq!(ids, ["ok"]);
    }
}
