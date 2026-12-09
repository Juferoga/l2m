use super::Go;
use crate::engine::colecciones::{Collection, Kind};
use crate::engine::emit::colecciones::{
    CollectionTarget, collection_access, collection_sources, failures, generic_name, source,
    uses_collections,
};
use crate::engine::emit::comun::Lowered;
use crate::engine::ir::Type;

const SOURCES: &[(Kind, &str)] = collection_sources!("go");

pub(super) fn text(kind: Kind) -> &'static str {
    source(SOURCES, kind)
}

pub(super) fn imports(kind: Kind) -> &'static [&'static str] {
    match kind {
        Kind::Strings => &["fmt", "sort", "strings"],
        Kind::List => &["sort"],
        Kind::Map | Kind::Pair => &[],
    }
}

impl Go<'_> {
    pub(super) fn collection_type(&self, found: &Collection) -> String {
        let name = generic_name(found, ("[", "]"), &mut |ty| self.type_name(ty));
        format!("*{name}")
    }

    pub(super) fn failure_factories(&mut self) {
        if !uses_collections(self.program) {
            return;
        }
        if let Some(failures) = failures(self.program) {
            for (_, class) in failures.raised() {
                self.factories.insert((class.0, Some(failures.create.0)));
            }
        }
    }

    pub(super) fn failure_hook(&mut self) -> String {
        let head = "func rtlFallo(clase string, mensaje string) {\n";
        let Some(failures) = failures(self.program) else {
            return format!("{head}\tpanic(clase + \": \" + mensaje)\n}}");
        };
        let body = failures.branches(
            &mut |class| self.factory_name(class, Some(failures.create)),
            &|fpc, factory| {
                format!("\tif clase == \"{fpc}\" {{\n\t\tpanic({factory}(mensaje))\n\t}}\n")
            },
            &|factory| format!("\tpanic({factory}(mensaje))\n}}"),
        );
        format!("{head}{body}")
    }
}

collection_access!(Go);

impl CollectionTarget for Go<'_> {
    const SNAKE: bool = false;
    const NEW: &'static str = "new";
    const BRACKETS: Option<(&'static str, &'static str)> = Some(("[", "]"));
    const PLAIN_OBJECT: &'static str = "new(struct{ _ byte })";

    fn element_name(&mut self, ty: &Type) -> String {
        self.type_name(ty)
    }
}
