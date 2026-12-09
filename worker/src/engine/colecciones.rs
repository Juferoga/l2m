use super::ir::{Expr, Program, Type};

pub const OBJECT: &str = "TObject";

#[derive(Debug, Clone, PartialEq)]
pub enum Collection {
    Strings,
    List { elem: Type, objects: bool },
    Map(Type, Type),
    Pair(Type, Type),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Kind {
    Strings,
    List,
    Map,
    Pair,
}

impl Collection {
    pub fn kind(&self) -> Kind {
        match self {
            Self::Strings => Kind::Strings,
            Self::List { .. } => Kind::List,
            Self::Map(..) => Kind::Map,
            Self::Pair(..) => Kind::Pair,
        }
    }

    pub fn elem(&self) -> Type {
        match self {
            Self::Strings => Type::Str,
            Self::List { elem, .. } => elem.clone(),
            Self::Map(_, value) | Self::Pair(_, value) => value.clone(),
        }
    }

    pub fn key(&self) -> Type {
        match self {
            Self::Map(key, _) | Self::Pair(key, _) => key.clone(),
            _ => Type::Int,
        }
    }

    pub fn display(&self) -> &'static str {
        match self {
            Self::Strings => "TStringList",
            Self::List { objects: true, .. } => "TObjectList",
            Self::List { .. } => "TList",
            Self::Map(..) => "TDictionary",
            Self::Pair(..) => "TPair",
        }
    }

    pub fn types(&self) -> Vec<&Type> {
        match self {
            Self::Strings => Vec::new(),
            Self::List { elem, .. } => vec![elem],
            Self::Map(key, value) | Self::Pair(key, value) => vec![key, value],
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum CollectionOp {
    Count,
    Get,
    Set,
    Add,
    Insert,
    Delete,
    Clear,
    IndexOf,
    Exchange,
    Sort,
    Remove,
    Contains,
    Text,
    SetText,
    CommaText,
    SetCommaText,
    DelimitedText,
    SetDelimitedText,
    Delimiter,
    SetDelimiter,
    Name,
    Value,
    SetValue,
    ValueFromIndex,
    SetValueFromIndex,
    Sorted,
    SetSorted,
    Duplicates,
    SetDuplicates,
    Owns,
    SetOwns,
    AddOrSet,
    ContainsKey,
    PairAt,
    PairKey,
    PairValue,
    NewObject,
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Slot {
    Index,
    Text,
    Flag,
    Elem,
    Key,
}

use Slot::{Elem, Flag, Index, Key, Text};

const TABLE: [(CollectionOp, &str, &str, &[Slot]); 36] = {
    use CollectionOp as Op;
    [
        (Op::Count, "count", "count", &[]),
        (Op::Get, "get", "get", &[Index]),
        (Op::Set, "set", "set", &[Index, Elem]),
        (Op::Add, "add", "add", &[Elem]),
        (Op::Insert, "insert", "insert", &[Index, Elem]),
        (Op::Delete, "delete", "delete", &[Index]),
        (Op::Clear, "clear", "clear", &[]),
        (Op::IndexOf, "indexOf", "index_of", &[Elem]),
        (Op::Exchange, "exchange", "exchange", &[Index, Index]),
        (Op::Sort, "sort", "sort", &[]),
        (Op::Remove, "remove", "remove", &[Elem]),
        (Op::Contains, "contains", "contains", &[Elem]),
        (Op::Text, "text", "text", &[]),
        (Op::SetText, "setText", "set_text", &[Text]),
        (Op::CommaText, "commaText", "comma_text", &[]),
        (Op::SetCommaText, "setCommaText", "set_comma_text", &[Text]),
        (Op::DelimitedText, "delimitedText", "delimited_text", &[]),
        (
            Op::SetDelimitedText,
            "setDelimitedText",
            "set_delimited_text",
            &[Text],
        ),
        (Op::Delimiter, "delimiter", "delimiter", &[]),
        (Op::SetDelimiter, "setDelimiter", "set_delimiter", &[Text]),
        (Op::Name, "name", "name", &[Index]),
        (Op::Value, "value", "value", &[Text]),
        (Op::SetValue, "setValue", "set_value", &[Text, Text]),
        (
            Op::ValueFromIndex,
            "valueFromIndex",
            "value_from_index",
            &[Index],
        ),
        (
            Op::SetValueFromIndex,
            "setValueFromIndex",
            "set_value_from_index",
            &[Index, Text],
        ),
        (Op::Sorted, "sorted", "sorted", &[]),
        (Op::SetSorted, "setSorted", "set_sorted", &[Flag]),
        (Op::Duplicates, "duplicates", "duplicates", &[]),
        (
            Op::SetDuplicates,
            "setDuplicates",
            "set_duplicates",
            &[Index],
        ),
        (Op::Owns, "owns", "owns", &[]),
        (Op::SetOwns, "setOwns", "set_owns", &[Flag]),
        (Op::AddOrSet, "addOrSet", "add_or_set", &[Key, Elem]),
        (Op::ContainsKey, "containsKey", "contains_key", &[Key]),
        (Op::PairAt, "pairAt", "pair_at", &[Index]),
        (Op::PairKey, "key", "key", &[]),
        (Op::PairValue, "value", "value", &[]),
    ]
};

fn entry(op: CollectionOp) -> &'static (CollectionOp, &'static str, &'static str, &'static [Slot]) {
    TABLE
        .iter()
        .find(|entry| entry.0 == op)
        .expect("operación de colección sin entrada")
}

pub fn method_name(op: CollectionOp, snake: bool) -> &'static str {
    let found = entry(op);
    if snake { found.2 } else { found.1 }
}

pub fn slots(op: CollectionOp, collection: &Collection) -> Vec<Slot> {
    let keyed = matches!(collection, Collection::Map(..));
    match op {
        CollectionOp::Get | CollectionOp::Remove if keyed => vec![Key],
        CollectionOp::Set | CollectionOp::Add if keyed => vec![Key, Elem],
        _ => entry(op).3.to_vec(),
    }
}

pub fn slot_type(slot: Slot, collection: &Collection) -> Type {
    match slot {
        Index => Type::Int,
        Text => Type::Str,
        Flag => Type::Bool,
        Elem => collection.elem(),
        Key => collection.key(),
    }
}

pub fn collection_of(program: &Program, receiver: &Expr) -> Option<Collection> {
    match receiver.ty(program) {
        Type::Collection(found) => Some(*found),
        _ => None,
    }
}

pub fn result_type(op: CollectionOp, args: &[Expr], program: &Program) -> Type {
    if op == CollectionOp::NewObject {
        return Type::Opaque(OBJECT.into());
    }
    let Some(collection) = args.first().and_then(|first| collection_of(program, first)) else {
        return Type::Unknown;
    };
    match op {
        CollectionOp::Count
        | CollectionOp::IndexOf
        | CollectionOp::Duplicates
        | CollectionOp::Add
        | CollectionOp::Remove
            if !matches!(collection, Collection::Map(..)) =>
        {
            Type::Int
        }
        CollectionOp::Count => Type::Int,
        CollectionOp::Get | CollectionOp::PairValue => collection.elem(),
        CollectionOp::PairKey => collection.key(),
        CollectionOp::Text
        | CollectionOp::CommaText
        | CollectionOp::DelimitedText
        | CollectionOp::Delimiter
        | CollectionOp::Name
        | CollectionOp::Value
        | CollectionOp::ValueFromIndex => Type::Str,
        CollectionOp::Contains
        | CollectionOp::ContainsKey
        | CollectionOp::Sorted
        | CollectionOp::Owns => Type::Bool,
        CollectionOp::PairAt => Type::Collection(Box::new(Collection::Pair(
            collection.key(),
            collection.elem(),
        ))),
        _ => Type::Unknown,
    }
}
