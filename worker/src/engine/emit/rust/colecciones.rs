use super::{Helper, P_UNARY, Rust};
use crate::engine::colecciones::{Collection, Kind};
use crate::engine::emit::code::{Code, call, un};
use crate::engine::emit::colecciones::{
    CollectionTarget, collection_access, collection_sources, failures, generic_name, source,
};
use crate::engine::ir::Type;

const SOURCES: &[(Kind, &str)] = collection_sources!("rs");

pub(super) fn text(kind: Kind) -> &'static str {
    source(SOURCES, kind)
}

fn api(kind: Kind) -> &'static str {
    match kind {
        Kind::Strings => "RtlCadenasApi",
        Kind::List => "RtlListaApi",
        Kind::Map => "RtlDiccionarioApi",
        Kind::Pair => "RtlParApi",
    }
}

fn constructor(kind: Kind) -> &'static str {
    match kind {
        Kind::Strings => "rtl_cadenas_nueva",
        Kind::List => "rtl_lista_nueva",
        Kind::Map | Kind::Pair => "rtl_diccionario_nuevo",
    }
}

impl Rust<'_> {
    pub(super) fn collection_type(&self, found: &Collection) -> String {
        generic_name(found, ("<", ">"), &mut |ty| self.rust_type(ty))
    }

    pub(super) fn failure_hook(&mut self) -> String {
        let head = "#[allow(dead_code)]\nfn rtl_fallo(clase: &str, mensaje: &str) -> ! {\n";
        let Some(failures) = failures(self.program) else {
            return format!("{head}    panic!(\"{{}}: {{}}\", clase, mensaje)\n}}");
        };
        self.helpers.insert(Helper::Exceptions);
        let owner = self.names.class(failures.root).to_string();
        let arm = |pattern: &str, ctor: &str| {
            format!("        {pattern} => delphi_raise({owner}::{ctor}(mensaje.to_string())),\n")
        };
        let body = failures.branches(
            &mut |class| self.new_name(class, Some(failures.create)),
            &|fpc, ctor| arm(&format!("\"{fpc}\""), ctor),
            &|ctor| arm("_", ctor),
        );
        format!("{head}    match clase {{\n{body}    }}\n}}")
    }
}

collection_access!(Rust);

impl CollectionTarget for Rust<'_> {
    const SNAKE: bool = true;
    const NEW: &'static str = "";
    const BRACKETS: Option<(&'static str, &'static str)> = Some(("::<", ">"));
    const PLAIN_OBJECT: &'static str =
        "Some(std::rc::Rc::new(()) as std::rc::Rc<dyn std::any::Any>)";

    fn element_name(&mut self, ty: &Type) -> String {
        self.rust_type(ty)
    }

    fn create(&mut self, found: &Collection, mut args: Vec<Code>) -> Code {
        let generics = self.type_text(found);
        let generics = generics.trim_start_matches(|c: char| c.is_alphabetic());
        if found.kind() == Kind::List && args.is_empty() {
            args.push(crate::engine::emit::code::atom("false"));
        }
        if found.kind() != Kind::List {
            args.clear();
        }
        call(format!("{}{generics}", constructor(found.kind())), args)
    }

    fn invoke(&mut self, kind: Kind, receiver: Code, name: &'static str, args: Vec<Code>) -> Code {
        let mut codes = vec![un("&", P_UNARY, receiver)];
        codes.extend(args);
        call(format!("{}::{name}", api(kind)), codes)
    }
}
