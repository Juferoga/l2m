use super::*;
use crate::engine::colecciones::{Collection, CollectionOp as Op, OBJECT};

const OUT_OF_SCOPE: [&str; 9] = [
    "objects",
    "addobject",
    "indexofobject",
    "loadfromfile",
    "savetofile",
    "loadfromstream",
    "savetostream",
    "onchange",
    "onchanging",
];

pub(in crate::engine::delphi) fn rtl_generic(name: &str, arity: usize) -> bool {
    matches!(
        (name.to_ascii_lowercase().as_str(), arity),
        ("tlist" | "tobjectlist", 1) | ("tdictionary" | "tpair", 2)
    )
}

pub(super) fn collection_mismatch(target: &Type, value: &Type) -> Option<String> {
    let (Type::Collection(target), Type::Collection(value)) = (target.element(), value) else {
        return None;
    };
    Some(match (target.as_ref(), value.as_ref()) {
        (
            Collection::List { elem, objects },
            Collection::List {
                elem: other,
                objects: owned,
            },
        ) if elem == other && objects != owned => {
            "Un TObjectList<T> y un TList<T> no se asignan entre sí: quién libera los objetos se decide al traducir y no puede cambiar con la asignación".to_string()
        }
        _ => format!(
            "Las colecciones de la asignación no son del mismo tipo ({} y {})",
            target.display(),
            value.display()
        ),
    })
}

pub(super) fn plain_objects(left: &Type, right: &Type) -> bool {
    [left, right]
        .into_iter()
        .all(|ty| matches!(ty, Type::Opaque(name) if name == OBJECT))
}

pub(super) fn known_name(key: &str) -> bool {
    matches!(key, "tstringlist" | "tstrings" | "tobject" | "tlist")
}

pub(super) fn constant(key: &str) -> Option<Expr> {
    let value = match key {
        "dupignore" => 0,
        "dupaccept" => 1,
        "duperror" => 2,
        "lineending" | "slinebreak" => return Some(Expr::Str("\n".into())),
        _ => return None,
    };
    Some(Expr::Int(value))
}

fn collection(found: Collection) -> Type {
    Type::Collection(Box::new(found))
}

fn call(op: Op, args: Vec<Expr>) -> Expr {
    Expr::Builtin(Builtin::Collection(op), args)
}

fn eval(op: Op, args: Vec<Expr>) -> Stmt {
    Stmt::Eval(call(op, args))
}

fn assign(var: VarId, value: Expr) -> Stmt {
    Stmt::Assign {
        place: Place::scalar(var),
        value,
        round: Round::Truncate,
    }
}

fn only_if(cond: Expr, then_body: Vec<Stmt>) -> Stmt {
    Stmt::If {
        cond,
        then_body,
        else_body: Vec::new(),
    }
}

fn default_of(ty: &Type) -> Expr {
    match ty {
        Type::Int | Type::Long => Expr::Int(0),
        Type::Float => Expr::Real("0.0".into()),
        Type::Str => Expr::Str(String::new()),
        Type::Bool => Expr::Bool(false),
        _ => Expr::Nil,
    }
}

fn not_member(name: &str, found: &Collection) -> Fail {
    Fail::Skip(
        Code::DelphiClass,
        format!(
            "{name} no es un miembro de {} que se traduzca",
            found.display()
        ),
    )
}

struct IndexTarget {
    object: Expr,
    found: Collection,
    property: String,
    read: Op,
    write: Option<Op>,
}

fn out_of_scope(name: &str, found: &Collection) -> Fail {
    Fail::Skip(
        Code::DelphiClass,
        format!(
            "{name} de {} no se traduce; queda fuera del alcance de las colecciones de la RTL",
            found.display()
        ),
    )
}

impl Lower<'_> {
    pub(super) fn rtl_type(&mut self, ty: &TypeRef) -> Option<TypeResult> {
        let (name, args): (&str, &[TypeRef]) = match ty {
            TypeRef::Named(name) => (name, &[]),
            TypeRef::Generic(name, args) => (name, args),
            _ => return None,
        };
        let key = name.to_ascii_lowercase();
        if self.types.contains_key(&key) || self.class_keys.contains_key(&key) {
            return None;
        }
        Some(match (key.as_str(), args) {
            ("tstringlist" | "tstrings", []) => Ok(collection(Collection::Strings)),
            ("tobject", []) => Ok(Type::Opaque(OBJECT.into())),
            ("tlist", []) => Err((
                Code::DelphiPointer,
                "TList sin tipo guarda punteros; use TList<T> de Generics.Collections".into(),
            )),
            ("tlist" | "tobjectlist", [elem]) => {
                let objects = key == "tobjectlist";
                self.rtl_elem(elem, objects)
                    .map(|elem| collection(Collection::List { elem, objects }))
            }
            ("tdictionary" | "tpair", [key_ty, value_ty]) => {
                let pair = key == "tpair";
                self.rtl_key(key_ty).and_then(|found| {
                    let value = self.rtl_elem(value_ty, false)?;
                    Ok(collection(if pair {
                        Collection::Pair(found, value)
                    } else {
                        Collection::Map(found, value)
                    }))
                })
            }
            _ => return None,
        })
    }

    fn rtl_elem(&mut self, ty: &TypeRef, objects: bool) -> TypeResult {
        let resolved = self.resolve_type(ty)?;
        let fits = match &resolved {
            Type::Object(class) => !self.program.class(*class).record,
            Type::Collection(inner) => !matches!(**inner, Collection::Pair(..)),
            Type::Int | Type::Long | Type::Float | Type::Str | Type::Bool => !objects,
            _ => false,
        };
        if fits {
            Ok(resolved)
        } else {
            Err((
                Code::DelphiClass,
                format!(
                    "Las colecciones de {} no se traducen",
                    super::super::generics::spelled(ty)
                ),
            ))
        }
    }

    fn rtl_key(&mut self, ty: &TypeRef) -> TypeResult {
        let resolved = self.resolve_type(ty)?;
        if matches!(resolved, Type::Int | Type::Long | Type::Str | Type::Bool) {
            Ok(resolved)
        } else {
            Err((
                Code::DelphiClass,
                format!(
                    "Un diccionario con claves de tipo {} no se traduce",
                    super::super::generics::spelled(ty)
                ),
            ))
        }
    }

    pub(super) fn rtl_new(
        &mut self,
        inner: &ast::Expr,
        name: &str,
        args: &[ast::Expr],
    ) -> R<Option<Expr>> {
        let ast::Expr::Name(type_name) = inner else {
            return Ok(None);
        };
        if self.lookup(type_name).is_some() {
            return Ok(None);
        }
        let aliased = match self.types.get(&type_name.to_ascii_lowercase()) {
            Some(Ok(ty @ Type::Collection(_))) => Some(Ok(ty.clone())),
            _ => None,
        };
        let found = match aliased {
            Some(found) => found,
            None => {
                let Some(parsed) = super::super::generics::parsed(type_name) else {
                    return Ok(None);
                };
                let Some(found) = self.rtl_type(&parsed) else {
                    return Ok(None);
                };
                found
            }
        };
        let ty = found.map_err(|(code, reason)| Fail::Skip(code, reason))?;
        if !name.eq_ignore_ascii_case("create") {
            return skip(
                Code::DelphiClass,
                format!("{name} no es un constructor de {type_name} que se traduzca"),
            );
        }
        let built = match ty {
            Type::Opaque(_) if args.is_empty() => call(Op::NewObject, Vec::new()),
            Type::Collection(found) => {
                let lowered = self.constructor_args(&found, args)?;
                Expr::NewCollection(found, lowered)
            }
            _ => {
                return skip(
                    Code::DelphiClass,
                    format!("{type_name}.Create con argumentos no se traduce"),
                );
            }
        };
        Ok(Some(built))
    }

    fn constructor_args(&mut self, found: &Collection, args: &[ast::Expr]) -> R<Vec<Expr>> {
        match (found, args) {
            (Collection::List { objects: true, .. }, []) => Ok(vec![Expr::Bool(true)]),
            (Collection::List { objects: true, .. }, [owns]) => {
                Ok(vec![self.typed_arg(owns, &Type::Bool)?])
            }
            (Collection::Pair(..), _) => skip(
                Code::DelphiClass,
                "TPair.Create no se traduce; los pares salen de recorrer un TDictionary",
            ),
            (_, []) => Ok(Vec::new()),
            _ => skip(
                Code::DelphiClass,
                format!("{}.Create con argumentos no se traduce", found.display()),
            ),
        }
    }

    fn typed_arg(&mut self, arg: &ast::Expr, ty: &Type) -> R<Expr> {
        let value = if ty.is_integral() {
            self.ordinal(arg)?
        } else {
            self.expr_as(arg, ty)?
        };
        let value = self.adapt(value, ty);
        self.check_assignable(ty, &value)?;
        Ok(value)
    }

    fn slot_args(
        &mut self,
        op: Op,
        found: &Collection,
        receiver: Expr,
        args: &[ast::Expr],
        name: &str,
    ) -> R<Vec<Expr>> {
        let slots = crate::engine::colecciones::slots(op, found);
        if slots.len() != args.len() {
            return skip(
                Code::DelphiClass,
                format!(
                    "{name} de {} con {} argumentos no se traduce",
                    found.display(),
                    args.len()
                ),
            );
        }
        let mut out = vec![receiver];
        for (slot, arg) in slots.into_iter().zip(args) {
            let ty = crate::engine::colecciones::slot_type(slot, found);
            out.push(self.typed_arg(arg, &ty)?);
        }
        Ok(out)
    }

    fn collection_candidate(&mut self, inner: &ast::Expr) -> R<Option<(Expr, Collection)>> {
        if through_pointer(inner) {
            return Ok(None);
        }
        match self.expr(inner) {
            Ok(base) => match self.program.ty(&base) {
                Type::Collection(found) => Ok(Some((base, *found))),
                _ => Ok(None),
            },
            Err(Fail::Skip(..)) => Ok(None),
            Err(error) => Err(error),
        }
    }

    fn read_op(found: &Collection, key: &str, arity: usize) -> Option<Op> {
        let map = matches!(found, Collection::Map(..));
        Some(match (found, key, arity) {
            (Collection::Pair(..), "key", 0) => Op::PairKey,
            (Collection::Pair(..), "value", 0) => Op::PairValue,
            (Collection::Pair(..), ..) => return None,
            (_, "count", 0) => Op::Count,
            (Collection::Strings, "text", 0) => Op::Text,
            (Collection::Strings, "commatext", 0) => Op::CommaText,
            (Collection::Strings, "delimitedtext", 0) => Op::DelimitedText,
            (Collection::Strings, "delimiter", 0) => Op::Delimiter,
            (Collection::Strings, "sorted", 0) => Op::Sorted,
            (Collection::Strings, "duplicates", 0) => Op::Duplicates,
            (Collection::Strings, "names", 1) => Op::Name,
            (Collection::Strings, "values", 1) => Op::Value,
            (Collection::Strings, "valuefromindex", 1) => Op::ValueFromIndex,
            (Collection::Strings, "strings", 1) => Op::Get,
            (Collection::Strings | Collection::List { .. }, "add", 1) => Op::Add,
            (Collection::Strings | Collection::List { .. }, "indexof", 1) => Op::IndexOf,
            (Collection::List { .. }, "contains", 1) => Op::Contains,
            (Collection::List { .. }, "remove", 1) => Op::Remove,
            (Collection::List { objects: true, .. }, "ownsobjects", 0) => Op::Owns,
            (Collection::List { .. } | Collection::Map(..), "items", 1) => Op::Get,
            (_, "containskey", 1) if map => Op::ContainsKey,
            _ => return None,
        })
    }

    fn collection_read(
        &mut self,
        object: Expr,
        found: &Collection,
        name: &str,
        args: &[ast::Expr],
    ) -> R<Expr> {
        let key = name.to_ascii_lowercase();
        if key == "classname" && args.is_empty() && *found == Collection::Strings {
            return Ok(Expr::Str("TStringList".into()));
        }
        if OUT_OF_SCOPE.contains(&key.as_str()) {
            return Err(out_of_scope(name, found));
        }
        if key == "trygetvalue" {
            return skip(
                Code::DelphiClass,
                "TryGetValue solo se traduce como sentencia o como condición de un if",
            );
        }
        let Some(op) = Self::read_op(found, &key, args.len()) else {
            return Err(not_member(name, found));
        };
        if op == Op::Remove && self.owned_class(found).is_some() {
            return skip(
                Code::DelphiClass,
                "Remove de un TObjectList que libera sus objetos solo se traduce como sentencia",
            );
        }
        let lowered = self.slot_args(op, found, object, args, name)?;
        Ok(call(op, lowered))
    }

    pub(super) fn rtl_member_expr(
        &mut self,
        object: &Expr,
        name: &str,
        args: &[ast::Expr],
    ) -> R<Option<Expr>> {
        match self.program.ty(object) {
            Type::Collection(found) => self
                .collection_read(object.clone(), &found, name, args)
                .map(Some),
            Type::Opaque(display) if display == OBJECT => skip(
                Code::DelphiClass,
                format!(
                    "{name} sobre un TObject depende de la clase real del objeto; no se traduce"
                ),
            ),
            Type::Object(class)
                if name.eq_ignore_ascii_case("classname")
                    && args.is_empty()
                    && self.member(class, "classname").is_none()
                    && !self.program.is_exception(class) =>
            {
                if self
                    .program
                    .classes
                    .iter()
                    .any(|other| other.base == Some(class))
                {
                    return skip(
                        Code::DelphiClass,
                        "ClassName sobre una clase con subclases depende de la clase real del objeto; no se traduce",
                    );
                }
                Ok(Some(Expr::Str(self.program.class(class).display.clone())))
            }
            _ => Ok(None),
        }
    }

    pub(super) fn rtl_member_stmt(
        &mut self,
        object: Expr,
        name: &str,
        args: &[ast::Expr],
        line: usize,
    ) -> R<Option<Vec<Stmt>>> {
        let key = name.to_ascii_lowercase();
        let found = match self.program.ty(&object) {
            Type::Collection(found) => *found,
            Type::Opaque(display) if display == OBJECT => {
                if matches!(key.as_str(), "free" | "destroy") && args.is_empty() {
                    let out = self.rtl_free(&object)?.unwrap_or_default();
                    self.done(Rule::DelphiRoutine, line);
                    return Ok(Some(out));
                }
                return self.rtl_member_expr(&object, name, args).map(|_| None);
            }
            _ => return Ok(None),
        };
        let out = self.collection_stmt(object, &found, &key, name, args)?;
        self.done(Rule::DelphiRoutine, line);
        Ok(Some(out))
    }

    fn collection_stmt(
        &mut self,
        object: Expr,
        found: &Collection,
        key: &str,
        name: &str,
        args: &[ast::Expr],
    ) -> R<Vec<Stmt>> {
        let strings = *found == Collection::Strings;
        let map = matches!(found, Collection::Map(..));
        let list = matches!(found, Collection::List { .. });
        let op = match (key, args.len()) {
            ("free" | "destroy", 0) => {
                return Ok(self.rtl_free(&object)?.unwrap_or_default());
            }
            ("beginupdate" | "endupdate", 0) if strings => return Ok(Vec::new()),
            ("addpair", 2) if strings => {
                let pair_name = self.typed_arg(&args[0], &Type::Str)?;
                let value = self.typed_arg(&args[1], &Type::Str)?;
                let joined = Expr::binary(
                    BinOp::Add,
                    Expr::binary(BinOp::Add, pair_name, Expr::Str("=".into())),
                    value,
                );
                return Ok(vec![eval(Op::Add, vec![object, joined])]);
            }
            ("trygetvalue", 2) if map => {
                return self.try_get_value(object, found, args, None);
            }
            ("add", 2) if map => Op::Add,
            ("addorsetvalue", 2) if map => Op::AddOrSet,
            ("remove", 1) if map => Op::Remove,
            ("insert", 2) if strings || list => Op::Insert,
            ("exchange", 2) if strings || list => Op::Exchange,
            ("sort", 0) if strings || list => {
                self.check_sortable(found)?;
                Op::Sort
            }
            ("clear", 0) => {
                return self.owned_clear(object, found);
            }
            ("delete", 1) if strings || list => {
                let index = self.typed_arg(&args[0], &Type::Int)?;
                return self.owned_delete(object, found, index);
            }
            ("remove", 1) if list && self.owned_class(found).is_some() => {
                return self.owned_remove(object, found, &args[0]);
            }
            _ => {
                let value = self.collection_read(object, found, name, args)?;
                return Ok(vec![Stmt::Eval(value)]);
            }
        };
        let lowered = self.slot_args(op, found, object, args, name)?;
        Ok(vec![eval(op, lowered)])
    }

    fn check_sortable(&self, found: &Collection) -> R<()> {
        match found.elem() {
            Type::Int | Type::Long | Type::Float | Type::Str => Ok(()),
            _ => skip(
                Code::DelphiClass,
                format!(
                    "Sort de {} sin comparador solo se traduce con números o cadenas",
                    found.display()
                ),
            ),
        }
    }

    fn owned_class(&self, found: &Collection) -> Option<ClassId> {
        match found {
            Collection::List {
                elem: Type::Object(class),
                objects: true,
            } if self.chain_destructor(Some(*class)).is_some() => Some(*class),
            _ => None,
        }
    }

    fn stable(&mut self, object: Expr, line: usize) -> (Vec<Stmt>, Expr) {
        if Self::simple_object(&object) {
            return (Vec::new(), object);
        }
        let ty = self.program.ty(&object);
        let held = self.pending_var("coleccion", ty, line);
        (vec![assign(held, object)], Expr::Var(held))
    }

    fn release(&mut self, object: &Expr, index: Expr, class: ClassId) -> R<Vec<Stmt>> {
        let held = self.pending_var("elemento", Type::Object(class), 1);
        let mut out = vec![assign(held, call(Op::Get, vec![object.clone(), index]))];
        out.extend(self.free_stmt(Expr::Var(held), class, 1)?);
        Ok(out)
    }

    fn detach_all(&mut self, object: &Expr, class: ClassId) -> R<Vec<Stmt>> {
        let detached = Collection::List {
            elem: Type::Object(class),
            objects: false,
        };
        let held = self.pending_var("liberados", collection(detached.clone()), 1);
        let position = self.pending_var("posicion", Type::Int, 1);
        let advance = assign(
            position,
            Expr::binary(BinOp::Add, Expr::Var(position), Expr::Int(1)),
        );
        let walk = |list: &Expr, body: Vec<Stmt>| {
            vec![
                assign(position, Expr::Int(0)),
                Stmt::While {
                    cond: Expr::binary(
                        BinOp::Lt,
                        Expr::Var(position),
                        call(Op::Count, vec![list.clone()]),
                    ),
                    body,
                },
            ]
        };
        let copy = vec![
            eval(
                Op::Add,
                vec![
                    Expr::Var(held),
                    call(Op::Get, vec![object.clone(), Expr::Var(position)]),
                ],
            ),
            advance.clone(),
        ];
        let mut free = self.release(&Expr::Var(held), Expr::Var(position), class)?;
        free.push(advance);
        let mut out = vec![assign(
            held,
            Expr::NewCollection(Box::new(detached), Vec::new()),
        )];
        out.extend(walk(object, copy));
        out.push(eval(Op::Clear, vec![object.clone()]));
        out.extend(walk(&Expr::Var(held), free));
        Ok(out)
    }

    fn owned_clear(&mut self, object: Expr, found: &Collection) -> R<Vec<Stmt>> {
        let Some(class) = self.owned_class(found) else {
            return Ok(vec![eval(Op::Clear, vec![object])]);
        };
        let (mut out, object) = self.stable(object, 1);
        out.push(Stmt::If {
            cond: call(Op::Owns, vec![object.clone()]),
            then_body: self.detach_all(&object, class)?,
            else_body: vec![eval(Op::Clear, vec![object])],
        });
        Ok(out)
    }

    fn owned_delete(&mut self, object: Expr, found: &Collection, index: Expr) -> R<Vec<Stmt>> {
        let Some(class) = self.owned_class(found) else {
            return Ok(vec![eval(Op::Delete, vec![object, index])]);
        };
        let (mut out, object) = self.stable(object, 1);
        let position = self.pending_var("posicion", Type::Int, 1);
        out.push(assign(position, index));
        let held = self.pending_var("elemento", Type::Object(class), 1);
        let mut owned = vec![
            assign(
                held,
                call(Op::Get, vec![object.clone(), Expr::Var(position)]),
            ),
            eval(Op::Delete, vec![object.clone(), Expr::Var(position)]),
        ];
        owned.extend(self.free_stmt(Expr::Var(held), class, 1)?);
        out.push(Stmt::If {
            cond: call(Op::Owns, vec![object.clone()]),
            then_body: owned,
            else_body: vec![eval(Op::Delete, vec![object, Expr::Var(position)])],
        });
        Ok(out)
    }

    fn owned_remove(&mut self, object: Expr, found: &Collection, arg: &ast::Expr) -> R<Vec<Stmt>> {
        let value = self.typed_arg(arg, &found.elem())?;
        let (mut out, object) = self.stable(object, 1);
        let position = self.pending_var("posicion", Type::Int, 1);
        out.push(assign(
            position,
            call(Op::IndexOf, vec![object.clone(), value]),
        ));
        let removed = self.owned_delete(object, found, Expr::Var(position))?;
        out.push(only_if(
            Expr::binary(BinOp::Ge, Expr::Var(position), Expr::Int(0)),
            removed,
        ));
        Ok(out)
    }

    pub(super) fn rtl_free(&mut self, object: &Expr) -> R<Option<Vec<Stmt>>> {
        match self.program.ty(object) {
            Type::Opaque(display) if display == OBJECT => {
                let destructors = self
                    .program
                    .methods
                    .values()
                    .any(|method| method.kind == MethodKind::Destructor);
                if destructors {
                    return skip(
                        Code::DelphiClass,
                        "Free sobre un TObject no llama al destructor de la clase real; no se traduce",
                    );
                }
                Ok(Some(Vec::new()))
            }
            Type::Collection(found) => {
                let Some(class) = self.owned_class(&found) else {
                    return Ok(Some(Vec::new()));
                };
                if !Self::simple_object(object) {
                    return skip(
                        Code::DelphiClass,
                        "Free sobre una expresión compleja no se traduce",
                    );
                }
                let detached = self.detach_all(object, class)?;
                Ok(Some(vec![only_if(
                    Expr::binary(BinOp::Ne, object.clone(), Expr::Nil),
                    vec![only_if(call(Op::Owns, vec![object.clone()]), detached)],
                )]))
            }
            _ => Ok(None),
        }
    }

    fn try_get_value(
        &mut self,
        object: Expr,
        found: &Collection,
        args: &[ast::Expr],
        flag: Option<VarId>,
    ) -> R<Vec<Stmt>> {
        let place = self.place(&args[1])?;
        let ty = place.ty(&self.program);
        let value_ty = found.elem();
        if !self.check_scalar(&ty, &value_ty) {
            return skip(
                Code::DelphiUnknown,
                "Los tipos de la asignación no son compatibles",
            );
        }
        let key = self.typed_arg(&args[0], &found.key())?;
        let (mut out, object) = self.stable(object, 1);
        let found_var = match flag {
            Some(var) => var,
            None => self.pending_var("encontrado", Type::Bool, 1),
        };
        out.push(assign(
            found_var,
            call(Op::ContainsKey, vec![object.clone(), key.clone()]),
        ));
        let store = |value: Expr| Stmt::Assign {
            place: place.clone(),
            value,
            round: Round::Truncate,
        };
        out.push(Stmt::If {
            cond: Expr::Var(found_var),
            then_body: vec![store(call(Op::Get, vec![object, key]))],
            else_body: vec![store(default_of(&value_ty))],
        });
        Ok(out)
    }

    pub(super) fn rtl_condition(&mut self, cond: &ast::Expr) -> R<Option<(Vec<Stmt>, Expr)>> {
        let (inner, negated) = match cond {
            ast::Expr::Unary(DUn::Not, inner) => (inner.as_ref(), true),
            other => (other, false),
        };
        let ast::Expr::Call(callee, args) = inner else {
            return Ok(None);
        };
        let ast::Expr::Field(object, member) = callee.as_ref() else {
            return Ok(None);
        };
        if !member.eq_ignore_ascii_case("trygetvalue") || args.len() != 2 {
            return Ok(None);
        }
        let Some((object, found)) = self.collection_candidate(object)? else {
            return Ok(None);
        };
        if !matches!(found, Collection::Map(..)) {
            return Ok(None);
        }
        let flag = self.pending_var("encontrado", Type::Bool, 1);
        let out = self.try_get_value(object, &found, args, Some(flag))?;
        let test = if negated {
            Expr::negated(Expr::Var(flag))
        } else {
            Expr::Var(flag)
        };
        Ok(Some((out, test)))
    }

    fn indexed_collection(&mut self, inner: &ast::Expr) -> R<Option<(Expr, Collection, String)>> {
        if let ast::Expr::Field(object, property) = inner
            && let Some((object, found)) = self.collection_candidate(object)?
        {
            return Ok(Some((object, found, property.clone())));
        }
        Ok(self
            .collection_candidate(inner)?
            .map(|(object, found)| (object, found, String::new())))
    }

    fn index_op(found: &Collection, property: &str) -> Option<(Op, Option<Op>)> {
        Some(match (found, property) {
            (Collection::Strings, "" | "strings") => (Op::Get, Some(Op::Set)),
            (Collection::List { .. } | Collection::Map(..), "" | "items") => {
                (Op::Get, Some(Op::Set))
            }
            (Collection::Strings, "names") => (Op::Name, None),
            (Collection::Strings, "values") => (Op::Value, Some(Op::SetValue)),
            (Collection::Strings, "valuefromindex") => {
                (Op::ValueFromIndex, Some(Op::SetValueFromIndex))
            }
            _ => return None,
        })
    }

    fn index_target(&mut self, inner: &ast::Expr, args: &[ast::Expr]) -> R<Option<IndexTarget>> {
        let Some((object, found, property)) = self.indexed_collection(inner)? else {
            return Ok(None);
        };
        let key = property.to_ascii_lowercase();
        if OUT_OF_SCOPE.contains(&key.as_str()) {
            return Err(out_of_scope(&property, &found));
        }
        let Some((read, write)) = Self::index_op(&found, &key) else {
            return Err(not_member(&property, &found));
        };
        if args.len() != 1 {
            return skip(
                Code::DelphiClass,
                format!("{} requiere un solo índice", found.display()),
            );
        }
        Ok(Some(IndexTarget {
            object,
            found,
            property,
            read,
            write,
        }))
    }

    pub(super) fn rtl_index(&mut self, inner: &ast::Expr, args: &[ast::Expr]) -> R<Option<Expr>> {
        let Some(IndexTarget {
            object,
            found,
            property,
            read,
            ..
        }) = self.index_target(inner, args)?
        else {
            return Ok(None);
        };
        let lowered = self.slot_args(read, &found, object, args, &property)?;
        Ok(Some(call(read, lowered)))
    }

    pub(super) fn rtl_assign(
        &mut self,
        target: &ast::Expr,
        lowered: Option<&Expr>,
        source: Option<&ast::Expr>,
        line: usize,
    ) -> R<Option<Vec<Stmt>>> {
        let out = match target {
            ast::Expr::Index(inner, args) => {
                let Some(IndexTarget {
                    object,
                    found,
                    property,
                    write,
                    ..
                }) = self.index_target(inner, args)?
                else {
                    return Ok(None);
                };
                let Some(write) = write else {
                    return skip(
                        Code::DelphiClass,
                        format!("{property} de {} es de solo lectura", found.display()),
                    );
                };
                let slot = crate::engine::colecciones::slots(write, &found)[0];
                let slot_ty = crate::engine::colecciones::slot_type(slot, &found);
                let at = self.typed_arg(&args[0], &slot_ty)?;
                let value_ty = if write == Op::Set {
                    found.elem()
                } else {
                    Type::Str
                };
                let value = self.assigned_value(lowered, source, &value_ty)?;
                self.indexed_store(object, &found, write, at, value)?
            }
            ast::Expr::Field(inner, property) => {
                let Some((object, found)) = self.collection_candidate(inner)? else {
                    return Ok(None);
                };
                let key = property.to_ascii_lowercase();
                let (op, ty) = match (&found, key.as_str()) {
                    (Collection::Strings, "text") => (Op::SetText, Type::Str),
                    (Collection::Strings, "commatext") => (Op::SetCommaText, Type::Str),
                    (Collection::Strings, "delimitedtext") => (Op::SetDelimitedText, Type::Str),
                    (Collection::Strings, "delimiter") => (Op::SetDelimiter, Type::Str),
                    (Collection::Strings, "sorted") => (Op::SetSorted, Type::Bool),
                    (Collection::Strings, "duplicates") => (Op::SetDuplicates, Type::Int),
                    (Collection::List { objects: true, .. }, "ownsobjects") => {
                        (Op::SetOwns, Type::Bool)
                    }
                    _ if OUT_OF_SCOPE.contains(&key.as_str()) => {
                        return Err(out_of_scope(property, &found));
                    }
                    _ => return Err(not_member(property, &found)),
                };
                let value = self.assigned_value(lowered, source, &ty)?;
                vec![eval(op, vec![object, value])]
            }
            _ => return Ok(None),
        };
        self.done(Rule::DelphiAssign, line);
        Ok(Some(out))
    }

    fn assigned_value(
        &mut self,
        lowered: Option<&Expr>,
        source: Option<&ast::Expr>,
        ty: &Type,
    ) -> R<Expr> {
        let value = match (lowered, source) {
            (Some(value), _) => value.clone(),
            (None, Some(source)) => return self.typed_arg(source, ty),
            _ => return skip(Code::DelphiUnknown, "Asignación sin valor"),
        };
        let value = self.adapt(value, ty);
        self.check_assignable(ty, &value)?;
        Ok(value)
    }

    fn indexed_store(
        &mut self,
        object: Expr,
        found: &Collection,
        write: Op,
        at: Expr,
        value: Expr,
    ) -> R<Vec<Stmt>> {
        let Some(class) = self.owned_class(found).filter(|_| write == Op::Set) else {
            return Ok(vec![eval(write, vec![object, at, value])]);
        };
        let (mut out, object) = self.stable(object, 1);
        let position = self.pending_var("posicion", Type::Int, 1);
        out.push(assign(position, at));
        let held = self.pending_var("elemento", Type::Object(class), 1);
        out.push(assign(
            held,
            call(Op::Get, vec![object.clone(), Expr::Var(position)]),
        ));
        out.push(eval(
            Op::Set,
            vec![object.clone(), Expr::Var(position), value],
        ));
        let freed = self.free_stmt(Expr::Var(held), class, 1)?;
        out.push(only_if(call(Op::Owns, vec![object]), freed));
        Ok(out)
    }

    pub(super) fn for_in(
        &mut self,
        var: &str,
        source: &ast::Expr,
        body: &ast::Stmt,
        line: usize,
    ) -> R<Vec<Stmt>> {
        let value = self.expr(source)?;
        let Type::Collection(found) = self.program.ty(&value) else {
            return skip(
                Code::DelphiUnknown,
                "for..in solo se traduce sobre TStringList, TList<T>, TObjectList<T> y TDictionary<K,V>",
            );
        };
        if matches!(*found, Collection::Pair(..)) {
            return skip(Code::DelphiUnknown, "for..in sobre un TPair no se traduce");
        }
        let place = self.place(&ast::Expr::Name(var.to_string()))?;
        if place.index.is_some() {
            return skip(
                Code::DelphiUnknown,
                format!("La variable de control {var} debe ser simple"),
            );
        }
        let held = self.pending_var("coleccion", Type::Collection(found.clone()), line);
        let position = self.pending_var("posicion", Type::Int, line);
        let item = match &*found {
            Collection::Map(..) => call(Op::PairAt, vec![Expr::Var(held), Expr::Var(position)]),
            _ => call(Op::Get, vec![Expr::Var(held), Expr::Var(position)]),
        };
        let ty = place.ty(&self.program);
        self.check_assignable(&ty, &item)?;
        self.done(Rule::DelphiLoop, line);
        let mut inner = vec![
            Stmt::Assign {
                place,
                value: item,
                round: Round::Truncate,
            },
            assign(
                position,
                Expr::binary(BinOp::Add, Expr::Var(position), Expr::Int(1)),
            ),
        ];
        inner.extend(self.stmt(body)?);
        Ok(vec![
            assign(held, value),
            assign(position, Expr::Int(0)),
            Stmt::While {
                cond: Expr::binary(
                    BinOp::Lt,
                    Expr::Var(position),
                    call(Op::Count, vec![Expr::Var(held)]),
                ),
                body: inner,
            },
        ])
    }
}
