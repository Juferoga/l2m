use super::Node;
use crate::engine::colecciones::Kind;
use crate::engine::emit::colecciones::{
    CollectionTarget, collection_access, collection_sources, failures, source,
};
use crate::engine::emit::comun::Lowered;

const SOURCES: &[(Kind, &str)] = collection_sources!("js");

pub(super) fn text(kind: Kind) -> &'static str {
    source(SOURCES, kind)
}

impl Node<'_> {
    pub(super) fn failure_hook(&mut self) -> String {
        let Some(failures) = failures(self.program) else {
            return "function rtlFallo(clase, mensaje) {\n    return new Error(clase + \": \" + mensaje);\n}".into();
        };
        let message = self.names.var(failures.message).to_string();
        let body = failures.branches(
            &mut |class| self.expr(&failures.creation(class)).print(),
            &|fpc, code| {
                format!("    if (clase === \"{fpc}\") {{\n        return {code};\n    }}\n")
            },
            &|code| format!("    return {code};\n}}"),
        );
        format!("function rtlFallo(clase, {message}) {{\n{body}")
    }
}

collection_access!(Node);

impl CollectionTarget for Node<'_> {
    const SNAKE: bool = false;
    const NEW: &'static str = "new ";
    const BRACKETS: Option<(&'static str, &'static str)> = None;
    const PLAIN_OBJECT: &'static str = "new Object()";
}
