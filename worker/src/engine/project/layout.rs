use std::collections::{BTreeMap, BTreeSet, HashMap};

use super::{Built, Generated};
use crate::engine::emit;
use crate::engine::ir::{Dependency, EntryParam, Module as LinkModule, RecordDef, RoutineId};
use crate::engine::names::{camel, kebab, pascal, snake};
use crate::engine::{Budget, EngineError};
use crate::model::{ProjectFile, SourceLanguage, TargetLanguage};

pub(crate) struct Layout {
    target: TargetLanguage,
    name: String,
    gomod: String,
    source: SourceLanguage,
}

struct Naming {
    file: String,
    instance: String,
    class: String,
    import: String,
    package: String,
}

fn alnum(raw: &str) -> String {
    let out: String = raw
        .chars()
        .filter(|ch| ch.is_ascii_alphanumeric())
        .map(|ch| ch.to_ascii_lowercase())
        .collect();
    if out.is_empty() || out.starts_with(|ch: char| ch.is_ascii_digit()) {
        format!("m{out}")
    } else {
        out
    }
}

impl Layout {
    pub fn new(target: TargetLanguage, name: &str, source: SourceLanguage) -> Self {
        let name = &super::sanitize_name(name);
        let gomod: String = name
            .chars()
            .map(|ch| ch.to_ascii_lowercase())
            .filter(|ch| ch.is_ascii_alphanumeric() || *ch == '-')
            .collect();
        let gomod = gomod.trim_matches('-').to_string();
        Self {
            target,
            name: name.to_string(),
            gomod: if gomod.is_empty() {
                "migrado".into()
            } else {
                gomod
            },
            source,
        }
    }

    fn reserved(&self) -> &'static [&'static str] {
        match self.target {
            TargetLanguage::Java => emit::java::reserved(),
            TargetLanguage::Node => emit::node::reserved(),
            TargetLanguage::Python => emit::python::reserved(),
            TargetLanguage::Go => emit::go::reserved(),
            TargetLanguage::Rust => emit::rust::reserved(),
        }
    }

    fn safe(&self, name: String) -> String {
        if self.reserved().contains(&name.as_str()) {
            if matches!(self.target, TargetLanguage::Python | TargetLanguage::Rust) {
                format!("{name}_value")
            } else {
                format!("{name}Value")
            }
        } else {
            name
        }
    }

    fn field(&self, display: &str) -> String {
        let name = match self.target {
            TargetLanguage::Python | TargetLanguage::Rust => snake(display),
            TargetLanguage::Go => pascal(display),
            _ => camel(display),
        };
        self.safe(name)
    }

    fn variable(&self, display: &str) -> String {
        let name = match self.target {
            TargetLanguage::Python | TargetLanguage::Rust => snake(display),
            _ => camel(display),
        };
        self.safe(name)
    }

    fn routine(&self, display: &str) -> String {
        let name = match self.target {
            TargetLanguage::Python | TargetLanguage::Rust => snake(display),
            TargetLanguage::Go => pascal(display),
            _ => camel(display),
        };
        self.safe(name)
    }

    fn entry_name(&self) -> &'static str {
        match self.target {
            TargetLanguage::Go => "Call",
            _ => "call",
        }
    }

    fn param(&self, holder: &str) -> String {
        match self.target {
            TargetLanguage::Java => holder.to_string(),
            TargetLanguage::Python | TargetLanguage::Rust => format!("{holder}_ref"),
            _ => format!("{holder}Ref"),
        }
    }

    fn imported_packages(
        &self,
        link: &crate::engine::ir::Link,
        record_book: &HashMap<String, String>,
        book_naming: &BTreeMap<String, Naming>,
        by_key: &HashMap<String, usize>,
        namings: &[Naming],
    ) -> BTreeSet<String> {
        if self.target != TargetLanguage::Go {
            return BTreeSet::new();
        }
        let books = link
            .holders
            .iter()
            .filter_map(|holder| record_book.get(&holder.key))
            .filter_map(|book| book_naming.get(book))
            .map(|naming| naming.package.clone());
        let callees = link
            .externs
            .values()
            .filter_map(|call| by_key.get(&call.module))
            .map(|index| namings[*index].instance.clone());
        books.chain(callees).collect()
    }

    fn module_naming(&self, key: &str, entry: bool, used: &mut BTreeSet<String>) -> Naming {
        let base = self.safe(match self.target {
            TargetLanguage::Java => pascal(key),
            TargetLanguage::Node => kebab(key),
            TargetLanguage::Python => snake(key),
            TargetLanguage::Go => alnum(key),
            TargetLanguage::Rust => alnum(key),
        });
        let base = unique(base, used);
        match self.target {
            TargetLanguage::Java => Naming {
                file: format!("src/main/java/app/migrated/{base}.java"),
                instance: self.safe(camel(key)),
                class: base.clone(),
                import: String::new(),
                package: "app.migrated".into(),
            },
            TargetLanguage::Node => Naming {
                file: format!("src/{base}.js"),
                instance: self.safe(camel(key)),
                class: base.clone(),
                import: format!("{base}.js"),
                package: String::new(),
            },
            TargetLanguage::Python => Naming {
                file: format!("app/{base}.py"),
                instance: self.safe(base.clone()),
                class: base.clone(),
                import: "app".into(),
                package: "app".into(),
            },
            TargetLanguage::Rust => Naming {
                file: if entry {
                    "src/main.rs".into()
                } else {
                    format!("src/{base}.rs")
                },
                instance: base.clone(),
                class: pascal(key),
                import: format!("crate::{base}"),
                package: if entry { "main".into() } else { base.clone() },
            },
            TargetLanguage::Go => {
                if entry {
                    Naming {
                        file: "main.go".into(),
                        instance: base.clone(),
                        class: base.clone(),
                        import: String::new(),
                        package: "main".into(),
                    }
                } else {
                    Naming {
                        file: format!("{base}/{base}.go"),
                        instance: base.clone(),
                        class: base.clone(),
                        import: format!("{}/{base}", self.gomod),
                        package: base.clone(),
                    }
                }
            }
        }
    }

    pub fn emit(
        &self,
        built: &mut Built,
        budget: &Budget,
        workers: usize,
    ) -> Result<Generated, EngineError> {
        let mut used = BTreeSet::new();
        used.insert("main".to_string());
        used.insert("application".to_string());
        used.insert("Application".to_string());
        let mut namings = Vec::new();
        for module in &built.modules {
            namings.push(self.module_naming(&module.key, module.entry, &mut used));
        }
        let by_key: HashMap<String, usize> = built
            .modules
            .iter()
            .enumerate()
            .map(|(index, module)| (module.key.clone(), index))
            .collect();
        let mut books: BTreeMap<String, Vec<usize>> = BTreeMap::new();
        for (index, record) in built.records.iter().enumerate() {
            books.entry(record.book.clone()).or_default().push(index);
        }
        let mut book_naming: BTreeMap<String, Naming> = BTreeMap::new();
        let mut type_names: BTreeMap<String, String> = BTreeMap::new();
        for (book, members) in &books {
            let naming = match self.target {
                TargetLanguage::Java => Naming {
                    file: String::new(),
                    instance: String::new(),
                    class: String::new(),
                    import: String::new(),
                    package: "app.migrated".into(),
                },
                _ => {
                    let mut naming = self.module_naming(book, false, &mut used);
                    if self.target == TargetLanguage::Python {
                        naming.import = format!("app.{}", naming.class);
                    }
                    naming
                }
            };
            for member in members {
                let key = &built.records[*member].key;
                let mut type_name = pascal(key);
                if self.target == TargetLanguage::Java {
                    type_name = unique(type_name, &mut used);
                }
                type_names.insert(key.clone(), type_name);
            }
            book_naming.insert(book.clone(), naming);
        }
        let mut files: Vec<ProjectFile> = Vec::new();
        let mut spent = 0usize;
        let mut outputs: BTreeMap<String, Vec<String>> = BTreeMap::new();
        for (book, members) in &books {
            let naming = &book_naming[book];
            let owner = built.records[members[0]].owner;
            let mut defs = Vec::new();
            for member in members {
                let record = &built.records[*member];
                let program = &mut built.record_programs[record.owner];
                for id in &record.fields {
                    let display = program.var(*id).display.clone();
                    program.link.var_names.insert(*id, self.field(&display));
                }
                defs.push(RecordDef {
                    type_name: type_names[&record.key].clone(),
                    package: naming.package.clone(),
                    fields: record.fields.clone(),
                });
            }
            let program = &built.record_programs[owner];
            let source_path = built
                .sources
                .iter()
                .find(|state| state.book.as_deref() == Some(book.as_str()))
                .map(|state| state.path.clone())
                .or_else(|| {
                    built
                        .modules
                        .iter()
                        .find(|module| {
                            module
                                .program
                                .link
                                .holders
                                .iter()
                                .any(|holder| &holder.key == book)
                        })
                        .map(|module| module.path.clone())
                });
            budget.check()?;
            let mut generated = Vec::new();
            match self.target {
                TargetLanguage::Java => {
                    for def in &defs {
                        let path = format!("src/main/java/app/migrated/{}.java", def.type_name);
                        files.push(ProjectFile {
                            path: path.clone(),
                            content: emit::java::record(program, def),
                        });
                        generated.push(path);
                    }
                }
                TargetLanguage::Node => {
                    files.push(ProjectFile {
                        path: naming.file.clone(),
                        content: emit::node::records(program, &defs),
                    });
                    generated.push(naming.file.clone());
                }
                TargetLanguage::Python => {
                    files.push(ProjectFile {
                        path: naming.file.clone(),
                        content: emit::python::records(program, &defs),
                    });
                    generated.push(naming.file.clone());
                }
                TargetLanguage::Go => {
                    files.push(ProjectFile {
                        path: naming.file.clone(),
                        content: emit::go::records(program, &naming.package, &defs),
                    });
                    generated.push(naming.file.clone());
                }
                TargetLanguage::Rust => {
                    files.push(ProjectFile {
                        path: naming.file.clone(),
                        content: emit::rust::records(program, &defs),
                    });
                    generated.push(naming.file.clone());
                }
            }
            budget
                .spend_output(files.iter().map(|file| file.content.len()).sum::<usize>() - spent)?;
            spent = files.iter().map(|file| file.content.len()).sum();
            if let Some(path) = source_path {
                outputs.entry(path).or_default().extend(generated);
            }
        }
        let unit_routines: Vec<BTreeMap<String, String>> = built
            .modules
            .iter()
            .map(|module| {
                module
                    .program
                    .routines
                    .iter()
                    .enumerate()
                    .filter(|(position, routine)| {
                        routine.public && !module.program.link.is_extern(RoutineId(*position))
                    })
                    .map(|(_, routine)| {
                        (
                            routine.display.to_ascii_lowercase(),
                            self.routine(&routine.display),
                        )
                    })
                    .collect()
            })
            .collect();
        let record_book: HashMap<String, String> = built
            .records
            .iter()
            .map(|record| (record.key.clone(), record.book.clone()))
            .collect();
        for (index, module) in built.modules.iter_mut().enumerate() {
            let naming = &namings[index];
            let program = &mut module.program;
            program.name = if self.target == TargetLanguage::Java {
                naming.class.clone()
            } else {
                module.key.clone()
            };
            let link = &mut program.link;
            link.module = Some(LinkModule {
                called: module.called,
                package: naming.package.clone(),
                entry_name: self.entry_name().to_string(),
            });
            if self.source == SourceLanguage::Delphi
                && program.kind == crate::engine::ir::ProgramKind::Library
            {
                for (position, routine) in program.routines.iter().enumerate() {
                    if routine.public && !program.link.is_extern(RoutineId(position)) {
                        program
                            .link
                            .routine_names
                            .insert(RoutineId(position), self.routine(&routine.display));
                    }
                }
            }
            let packages = self.imported_packages(
                &program.link,
                &record_book,
                &book_naming,
                &by_key,
                &namings,
            );
            let mut taken: Vec<String> = packages.iter().cloned().collect();
            let mut var_names = BTreeMap::new();
            let mut holders = std::mem::take(&mut program.link.holders);
            for holder in &mut holders {
                let mut holder_name = self.variable(&holder.key);
                while packages.contains(&holder_name) {
                    holder_name = format!("{holder_name}Value");
                }
                var_names.insert(holder.var, holder_name.clone());
                for field in &holder.fields {
                    let display = program.vars[field.0].display.clone();
                    var_names.insert(*field, format!("{holder_name}.{}", self.field(&display)));
                }
                let type_name = type_names
                    .get(&holder.key)
                    .cloned()
                    .unwrap_or_else(|| pascal(&holder.key));
                let book = record_book.get(&holder.key).cloned().unwrap_or_default();
                let book_info = book_naming.get(&book);
                match self.target {
                    TargetLanguage::Rust => {
                        let import = book_info
                            .map(|info| info.import.clone())
                            .unwrap_or_default();
                        holder.type_name = format!("{import}::{type_name}");
                        holder.import = String::new();
                    }
                    TargetLanguage::Go => {
                        let package = book_info
                            .map(|info| info.package.clone())
                            .unwrap_or_default();
                        holder.type_name = format!("{package}.{type_name}");
                        holder.import = book_info
                            .map(|info| info.import.clone())
                            .unwrap_or_default();
                    }
                    _ => {
                        holder.type_name = type_name.clone();
                        holder.import = book_info
                            .map(|info| info.import.clone())
                            .unwrap_or_default();
                    }
                }
                taken.push(type_name);
            }
            program.link.holders = holders;
            let mut entry_params = std::mem::take(&mut program.link.entry_params);
            for param in &mut entry_params {
                let holder = var_names.get(&param.holder).cloned().unwrap_or_default();
                param.name = self.param(&holder);
                taken.push(param.name.clone());
            }
            program.link.entry_params = entry_params
                .into_iter()
                .map(|param| EntryParam {
                    holder: param.holder,
                    name: param.name,
                })
                .collect();
            let mut deps: BTreeMap<String, Dependency> = BTreeMap::new();
            let externs: Vec<(RoutineId, String)> = program
                .link
                .externs
                .iter()
                .map(|(id, call)| (*id, call.module.clone()))
                .collect();
            let mut routine_names = BTreeMap::new();
            for (id, target) in externs {
                let Some(callee) = by_key.get(&target).copied() else {
                    continue;
                };
                let callee_naming = &namings[callee];
                let method = match self.source {
                    SourceLanguage::Cobol => self.entry_name().to_string(),
                    SourceLanguage::Delphi => {
                        let display = program.routines[id.0].display.to_ascii_lowercase();
                        unit_routines[callee]
                            .get(&display)
                            .cloned()
                            .unwrap_or_else(|| self.routine(&display))
                    }
                };
                routine_names.insert(id, format!("{}.{method}", callee_naming.instance));
                deps.entry(target.clone()).or_insert_with(|| Dependency {
                    module: target.clone(),
                    instance: callee_naming.instance.clone(),
                    class: callee_naming.class.clone(),
                    import: callee_naming.import.clone(),
                });
            }
            for dep in deps.values() {
                taken.push(dep.instance.clone());
            }
            program.link.deps = deps.into_values().collect();
            program.link.routine_names.extend(routine_names);
            program.link.var_names.extend(var_names);
            program.link.taken = taken;
        }
        let mut entrypoint = String::new();
        let contents = super::parallel::map(&built.modules, workers, |module| {
            budget.check()?;
            Ok(emit::generate(&module.program, self.target, false))
        })?;
        for ((index, module), content) in built.modules.iter().enumerate().zip(contents) {
            let naming = &namings[index];
            budget.spend_output(content.len())?;
            files.push(ProjectFile {
                path: naming.file.clone(),
                content,
            });
            for source in built
                .sources
                .iter()
                .filter(|source| source.modules.contains(&index))
            {
                outputs
                    .entry(source.path.clone())
                    .or_default()
                    .push(naming.file.clone());
            }
            if module.entry {
                entrypoint = naming.file.clone();
            }
        }
        if self.target == TargetLanguage::Rust {
            entrypoint = self.rust_root(&mut files);
        }
        if entrypoint.is_empty()
            && let Some(first) = namings.first()
        {
            entrypoint = first.file.clone();
        }
        let entry_module = built
            .modules
            .iter()
            .enumerate()
            .find(|(_, module)| module.entry)
            .map(|(index, module)| (&namings[index], module));
        files.extend(self.skeleton(
            built,
            entry_module.map(|(naming, module)| {
                (
                    naming.class.clone(),
                    naming.file.clone(),
                    module.program.kind == crate::engine::ir::ProgramKind::Program,
                )
            }),
        ));
        files.sort_by(|a, b| a.path.cmp(&b.path));
        files.dedup_by(|a, b| a.path == b.path);
        Ok(Generated {
            files,
            entrypoint,
            outputs,
        })
    }

    fn skeleton(&self, built: &Built, entry: Option<(String, String, bool)>) -> Vec<ProjectFile> {
        let mut out = Vec::new();
        let artifact = self.gomod.clone();
        let runnable = entry.as_ref().is_some_and(|(_, _, program)| *program);
        let sql = uses_sql(built);
        let run = match self.target {
            TargetLanguage::Java => {
                out.push(ProjectFile {
                    path: "pom.xml".into(),
                    content: pom(&artifact, &self.name, sql),
                });
                out.push(ProjectFile {
                    path: "src/main/java/app/migrated/Application.java".into(),
                    content: "package app.migrated;\n\nimport org.springframework.boot.SpringApplication;\nimport org.springframework.boot.autoconfigure.SpringBootApplication;\n\n@SpringBootApplication\npublic class Application {\n\n    public static void main(String[] args) {\n        SpringApplication.run(Application.class, args);\n    }\n}\n".into(),
                });
                out.push(ProjectFile {
                    path: "src/main/resources/application.properties".into(),
                    content: format!(
                        "spring.main.banner-mode=off\nspring.main.log-startup-info=false\nlogging.pattern.console=%msg%n\nlogging.level.root=WARN\nlogging.level.app.migrated=INFO\n{}",
                        if sql {
                            "spring.datasource.url=${DB_URL}\nspring.datasource.username=${DB_USER:}\nspring.datasource.password=${DB_PASSWORD:}\n"
                        } else {
                            ""
                        }
                    ),
                });
                "mvn -q spring-boot:run".to_string()
            }
            TargetLanguage::Node => {
                let main = entry
                    .as_ref()
                    .map(|(_, file, _)| file.clone())
                    .unwrap_or_else(|| "src/index.js".into());
                out.push(ProjectFile {
                    path: "package.json".into(),
                    content: format!(
                        "{{\n  \"name\": \"{artifact}\",\n  \"version\": \"0.1.0\",\n  \"private\": true,\n  \"type\": \"module\",\n  \"main\": \"{main}\",\n  \"scripts\": {{\n    \"start\": \"node {main}\"\n  }},\n  \"engines\": {{\n    \"node\": \">=20\"\n  }}\n}}\n"
                    ),
                });
                format!("node {main}")
            }
            TargetLanguage::Python => {
                let module = snake(&artifact);
                out.push(ProjectFile {
                    path: "pyproject.toml".into(),
                    content: format!(
                        "[build-system]\nrequires = [\"setuptools>=69\"]\nbuild-backend = \"setuptools.build_meta\"\n\n[project]\nname = \"{module}\"\nversion = \"0.1.0\"\nrequires-python = \">=3.11\"\n\n[project.scripts]\n{module} = \"app.__main__:main\"\n\n[tool.setuptools]\npackages = [\"app\"]\n"
                    ),
                });
                out.push(ProjectFile {
                    path: "app/__init__.py".into(),
                    content: String::new(),
                });
                let body = match &entry {
                    Some((class, _, true)) => format!(
                        "import logging\n\nfrom app import {class}\n\n\ndef main():\n    logging.basicConfig(level=logging.INFO, format=\"%(message)s\")\n    {class}.main()\n\n\nif __name__ == \"__main__\":\n    main()\n"
                    ),
                    _ => "import logging\n\n\ndef main():\n    logging.basicConfig(level=logging.INFO, format=\"%(message)s\")\n\n\nif __name__ == \"__main__\":\n    main()\n".to_string(),
                };
                out.push(ProjectFile {
                    path: "app/__main__.py".into(),
                    content: body,
                });
                "python3 -m app".to_string()
            }
            TargetLanguage::Rust => {
                out.push(ProjectFile {
                    path: "Cargo.toml".into(),
                    content: format!(
                        "[package]\nname = \"{artifact}\"\nversion = \"0.1.0\"\nedition = \"2024\"\n\n[dependencies]\n"
                    ),
                });
                "cargo run --release".to_string()
            }
            TargetLanguage::Go => {
                out.push(ProjectFile {
                    path: "go.mod".into(),
                    content: format!("module {}\n\ngo 1.22\n", self.gomod),
                });
                "go run .".to_string()
            }
        };
        out.push(ProjectFile {
            path: "README.md".into(),
            content: self.readme(built, &run, runnable),
        });
        out
    }

    fn rust_root(&self, files: &mut Vec<ProjectFile>) -> String {
        let root = "src/main.rs";
        let modules: Vec<String> = files
            .iter()
            .filter_map(|file| file.path.strip_prefix("src/"))
            .filter_map(|path| path.strip_suffix(".rs"))
            .filter(|name| *name != "main")
            .map(|name| format!("mod {name};"))
            .collect();
        let declarations = modules.join("\n");
        match files.iter_mut().find(|file| file.path == root) {
            Some(file) => {
                let (head, body) = match file.content.strip_prefix("#![") {
                    Some(_) => match file.content.split_once("\n\n") {
                        Some((head, body)) => (format!("{head}\n\n"), body.to_string()),
                        None => (String::new(), file.content.clone()),
                    },
                    None => (String::new(), file.content.clone()),
                };
                if !declarations.is_empty() {
                    file.content = format!("{head}{declarations}\n\n{body}");
                }
            }
            None => files.push(ProjectFile {
                path: root.into(),
                content: format!("#![allow(dead_code)]\n\n{declarations}\n\nfn main() {{}}\n"),
            }),
        }
        root.to_string()
    }

    fn readme(&self, built: &Built, run: &str, runnable: bool) -> String {
        let mut text = format!(
            "# {}\n\nProyecto generado por Legacy2Modern desde {} hacia {}.\n\n",
            self.name,
            self.source.as_str(),
            self.target.as_str()
        );
        let requirement = match self.target {
            TargetLanguage::Java => "Java 21 y Maven 3.9",
            TargetLanguage::Node => "Node.js 20 o superior, sin dependencias",
            TargetLanguage::Python => "Python 3.11 o superior, solo biblioteca estándar",
            TargetLanguage::Go => "Go 1.22 o superior, solo biblioteca estándar",
            TargetLanguage::Rust => "Rust 1.85 o superior (edición 2024), sin dependencias",
        };
        text.push_str(&format!("## Requisitos\n\n{requirement}.\n\n"));
        if uses_sql(built) {
            let wiring = match self.target {
                TargetLanguage::Java => {
                    "El proyecto incluye `spring-boot-starter-jdbc` y lee la conexión de `DB_URL`, `DB_USER` y `DB_PASSWORD`; agregue al `pom.xml` el driver JDBC de su base. Spring inyecta el `JdbcTemplate` en el constructor de cada clase con SQL."
                }
                TargetLanguage::Node => {
                    "Antes de llamar `main`, pase a `useDb(conexion)` un objeto con `async query(sql, params)` que devuelva `{ rows, rowCount }`, con `rows` como arreglos y marcadores `?` (adapte el driver de su base)."
                }
                TargetLanguage::Python => {
                    "Antes de llamar `main`, pase a `use_db(conexion)` una conexión DB-API 2.0 con estilo de parámetros `qmark` (por ejemplo `sqlite3`) o un adaptador equivalente."
                }
                TargetLanguage::Go => {
                    "Antes de llamar `Main`, pase a `UseDB(conexion)` un `*sql.DB` abierto con el driver de su base; las sentencias usan marcadores `?`."
                }
                TargetLanguage::Rust => {
                    "Antes de `run`, pase a `use_db` una implementación del trait `Db` generado (por ejemplo sobre `sqlx` o `rusqlite`); las sentencias usan marcadores `?`."
                }
            };
            text.push_str(&format!(
                "## Base de datos\n\nEl código tiene SQL embebido traducido a consultas parametrizadas; las credenciales nunca quedan en el código. {wiring}\n\n"
            ));
        }
        text.push_str("## Ejecutar\n\n");
        if runnable {
            text.push_str(&format!("```bash\n{run}\n```\n\n"));
        } else {
            text.push_str("El proyecto no tiene un programa principal: sus módulos se importan desde otro código.\n\n");
        }
        text.push_str(
            "## Archivos de datos\n\nLos archivos de datos de texto que venían en el zip (`.csv`, `.txt`, `.dat` y `.json`, como los que un programa abre con `ASSIGN TO`) se copian con su ruta original desde la raíz de este proyecto: ejecútelo desde esa carpeta para que los encuentre. Los binarios, los que pasen de 256 KiB y lo que supere 1 MiB entre todos no se copian.\n\n",
        );
        text.push_str(
            "## Módulos de origen\n\nEsta tabla es el mapa del código de origen, no del generado. Los fuentes originales (programas, copybooks o units) vienen en `legacy/`, con las mismas rutas del zip subido, para compararlos con el código traducido.\n\n| Origen | Tipo | Llama o usa |\n| --- | --- | --- |\n",
        );
        for state in &built.sources {
            let kind = match state.kind {
                super::Kind::Program => "programa",
                super::Kind::Copybook => "copybook",
                super::Kind::Unit => "unit",
            };
            let targets: Vec<String> = built
                .edges
                .iter()
                .filter(|edge| edge.from == state.id)
                .map(|edge| format!("{} ({})", edge.to, edge.kind))
                .collect();
            let targets = if targets.is_empty() {
                "-".to_string()
            } else {
                targets.join(", ")
            };
            text.push_str(&format!(
                "| `{}` | {kind} | {} |\n",
                markdown_safe(&state.path),
                markdown_safe(&targets)
            ));
        }
        text.push_str("\nRevise las marcas `TODO(legacy2modern)` en el código: señalan lo que no se tradujo automáticamente.\n");
        text
    }
}

fn markdown_safe(text: &str) -> String {
    emit::comment_safe(text).replace(['`', '|', '<', '>'], "_")
}

fn unique(base: String, used: &mut BTreeSet<String>) -> String {
    let mut candidate = base.clone();
    let mut counter = 2;
    while used.contains(&candidate.to_ascii_lowercase()) {
        candidate = format!("{base}{counter}");
        counter += 1;
    }
    used.insert(candidate.to_ascii_lowercase());
    candidate
}

fn uses_sql(built: &Built) -> bool {
    built
        .modules
        .iter()
        .any(|module| crate::engine::ir::has_sql(&module.program))
}

fn pom(artifact: &str, name: &str, sql: bool) -> String {
    let jdbc = if sql {
        "\n        <dependency>\n            <groupId>org.springframework.boot</groupId>\n            <artifactId>spring-boot-starter-jdbc</artifactId>\n        </dependency>"
    } else {
        ""
    };
    format!(
        "<?xml version=\"1.0\" encoding=\"UTF-8\"?>\n<project xmlns=\"http://maven.apache.org/POM/4.0.0\" xmlns:xsi=\"http://www.w3.org/2001/XMLSchema-instance\" xsi:schemaLocation=\"http://maven.apache.org/POM/4.0.0 https://maven.apache.org/xsd/maven-4.0.0.xsd\">\n    <modelVersion>4.0.0</modelVersion>\n\n    <parent>\n        <groupId>org.springframework.boot</groupId>\n        <artifactId>spring-boot-starter-parent</artifactId>\n        <version>3.5.0</version>\n        <relativePath/>\n    </parent>\n\n    <groupId>app.migrated</groupId>\n    <artifactId>{artifact}</artifactId>\n    <version>0.1.0</version>\n    <name>{name}</name>\n\n    <properties>\n        <java.version>21</java.version>\n    </properties>\n\n    <dependencies>\n        <dependency>\n            <groupId>org.springframework.boot</groupId>\n            <artifactId>spring-boot-starter</artifactId>\n        </dependency>{jdbc}\n    </dependencies>\n\n    <build>\n        <plugins>\n            <plugin>\n                <groupId>org.springframework.boot</groupId>\n                <artifactId>spring-boot-maven-plugin</artifactId>\n            </plugin>\n        </plugins>\n    </build>\n</project>\n"
    )
}
