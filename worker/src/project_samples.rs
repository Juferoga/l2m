use serde_json::json;

pub struct ProjectSample {
    pub id: &'static str,
    pub source_language: &'static str,
    pub title: &'static str,
    pub files: &'static [(&'static str, &'static str)],
}

pub const PROJECT_SAMPLES: &[ProjectSample] = &[
    ProjectSample {
        id: "cooperativa-cobol",
        source_language: "cobol",
        title: "Cooperativa ficticia: 4 programas COBOL con CALL USING y 2 copybooks",
        files: &[
            (
                "ALTASOC.cbl",
                include_str!("project_samples/cooperativa-cobol/ALTASOC.cbl"),
            ),
            (
                "CALCINT.cbl",
                include_str!("project_samples/cooperativa-cobol/CALCINT.cbl"),
            ),
            (
                "CIERRE.cbl",
                include_str!("project_samples/cooperativa-cobol/CIERRE.cbl"),
            ),
            (
                "COOPMAIN.cbl",
                include_str!("project_samples/cooperativa-cobol/COOPMAIN.cbl"),
            ),
            (
                "copy/PARAMS.cpy",
                include_str!("project_samples/cooperativa-cobol/copy/PARAMS.cpy"),
            ),
            (
                "copy/SOCIO.cpy",
                include_str!("project_samples/cooperativa-cobol/copy/SOCIO.cpy"),
            ),
        ],
    },
    ProjectSample {
        id: "facturacion-delphi",
        source_language: "delphi",
        title: "Facturación ficticia: programa Delphi con dos units (uses)",
        files: &[
            (
                "descuentos.pas",
                include_str!("project_samples/facturacion-delphi/descuentos.pas"),
            ),
            (
                "facturacion.pas",
                include_str!("project_samples/facturacion-delphi/facturacion.pas"),
            ),
            (
                "impuestos.pas",
                include_str!("project_samples/facturacion-delphi/impuestos.pas"),
            ),
        ],
    },
];

pub fn projects_json() -> String {
    projects_json_with(crate::repo_samples::installed())
}

pub fn projects_json_with(extra: &[crate::repo_samples::RepoSample]) -> String {
    let value: Vec<_> = PROJECT_SAMPLES
        .iter()
        .map(|sample| {
            json!({
                "id": sample.id,
                "sourceLanguage": sample.source_language,
                "title": sample.title,
                "files": sample
                    .files
                    .iter()
                    .map(|(path, content)| json!({ "path": path, "content": content }))
                    .collect::<Vec<_>>(),
            })
        })
        .chain(extra.iter().map(crate::repo_samples::RepoSample::to_json))
        .collect();
    serde_json::to_string(&value).unwrap_or_else(|_| "[]".into())
}
