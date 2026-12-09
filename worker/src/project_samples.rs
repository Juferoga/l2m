use serde_json::json;

pub struct ProjectSample {
    pub id: &'static str,
    pub source_language: &'static str,
    pub title: &'static str,
    pub files: &'static [(&'static str, &'static str)],
}

macro_rules! sample_files {
    ($id:literal: $($path:literal),+ $(,)?) => {
        &[$(($path, include_str!(concat!("project_samples/", $id, "/", $path)))),+]
    };
}

pub const PROJECT_SAMPLES: &[ProjectSample] = &[
    ProjectSample {
        id: "cooperativa-cobol",
        source_language: "cobol",
        title: "Cooperativa ficticia: 4 programas COBOL con CALL USING y 2 copybooks",
        files: sample_files!("cooperativa-cobol":
            "ALTASOC.cbl",
            "CALCINT.cbl",
            "CIERRE.cbl",
            "COOPMAIN.cbl",
            "copy/PARAMS.cpy",
            "copy/SOCIO.cpy",
        ),
    },
    ProjectSample {
        id: "facturacion-delphi",
        source_language: "delphi",
        title: "Facturación ficticia: programa Delphi con dos units (uses)",
        files: sample_files!("facturacion-delphi":
            "descuentos.pas",
            "facturacion.pas",
            "impuestos.pas",
        ),
    },
    ProjectSample {
        id: "cuentas-delphi",
        source_language: "delphi",
        title: "Banco ficticio: cuentas Delphi con clase base, dos subclases y métodos virtuales",
        files: sample_files!("cuentas-delphi": "banco.pas", "cuentas.pas", "informes.pas", "tarifas.pas"),
    },
    ProjectSample {
        id: "transferencias-cobol",
        source_language: "cobol",
        title: "Transferencias ficticias: COBOL con COPY REPLACING, pseudo-texto y LEADING",
        files: sample_files!("transferencias-cobol":
            "APLICAR.cbl",
            "TRANSFER.cbl",
            "copy/CUENTA.cpy",
            "copy/MOSTRAR.cpy",
            "copy/MOVTO.cpy",
            "copy/TASA.cpy",
        ),
    },
    ProjectSample {
        id: "despacho-cobol",
        source_language: "cobol",
        title: "Despacho de operaciones: COBOL con CALL dinámico por literal y por tabla",
        files: sample_files!("despacho-cobol":
            "DESPACHO.cbl",
            "DOBLAR.cbl",
            "RESTAR.cbl",
            "SUMAR.cbl",
            "copy/OPERANDOS.cpy",
        ),
    },
    ProjectSample {
        id: "calculo-cobol",
        source_language: "cobol",
        title: "Cálculo de intereses y descuentos: COBOL con un grupo 01 que se llama como su copybook",
        files: sample_files!("calculo-cobol":
            "CALCULAR.cbl",
            "DESCUENTO.cbl",
            "INTERES.cbl",
            "copy/CALCULO.cpy",
        ),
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
