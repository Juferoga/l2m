use super::Python;
use crate::engine::colecciones::Kind;
use crate::engine::emit::colecciones::{
    CollectionTarget, collection_access, collection_sources, failures, source,
};

const SOURCES: &[(Kind, &str)] = collection_sources!("py");

pub(super) fn text(kind: Kind) -> &'static str {
    source(SOURCES, kind)
}

impl Python<'_> {
    pub(super) fn failure_hook(&mut self) -> String {
        let Some(failures) = failures(self.program) else {
            return "def rtl_fallo(clase, mensaje):\n    return RuntimeError(clase + \": \" + mensaje)".into();
        };
        let message = self.names.var(failures.message).to_string();
        let body = failures.branches(
            &mut |class| self.expr(&failures.creation(class)).print(),
            &|fpc, code| format!("    if clase == \"{fpc}\":\n        return {code}\n"),
            &|code| format!("    return {code}"),
        );
        format!("def rtl_fallo(clase, {message}):\n{body}")
    }
}

collection_access!(Python);

impl CollectionTarget for Python<'_> {
    const SNAKE: bool = true;
    const NEW: &'static str = "";
    const BRACKETS: Option<(&'static str, &'static str)> = None;
    const PLAIN_OBJECT: &'static str = "object()";
}
