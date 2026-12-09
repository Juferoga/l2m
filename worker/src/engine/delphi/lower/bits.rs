use super::Lower;
use crate::engine::delphi::ast::{BinOp as DBin, TypeRef};
use crate::engine::ir::{BinOp, Expr, Type, UnOp, VarId};

pub(super) fn unsigned_width(ty: &TypeRef) -> Option<u32> {
    match ty {
        TypeRef::Named(name) => match name.to_ascii_lowercase().as_str() {
            "byte" | "uint8" => Some(8),
            "word" | "uint16" => Some(16),
            "cardinal" | "longword" | "dword" | "uint32" | "fixeduint" => Some(32),
            _ => None,
        },
        TypeRef::Array { elem, .. } | TypeRef::Dynamic(elem) => unsigned_width(elem),
        _ => None,
    }
}

pub(super) fn fold_bits(op: DBin, left: i64, right: i64) -> Option<i64> {
    Some(match op {
        DBin::And => left & right,
        DBin::Or => left | right,
        DBin::Xor => left ^ right,
        DBin::Shl => left.wrapping_shl(right as u32),
        DBin::Shr => (left as u64).wrapping_shr(right as u32) as i64,
        _ => return None,
    })
}

fn mask(value: Expr, width: u32) -> Expr {
    Expr::binary(BinOp::BitAnd, value, Expr::Int((1i64 << width) - 1))
}

impl Lower<'_> {
    pub(super) fn mark_unsigned(&mut self, id: VarId, ty: &TypeRef) {
        if let Some(width) = unsigned_width(ty) {
            self.unsigned.insert(id, width);
        }
    }

    fn unsigned_of(&self, expr: &Expr) -> Option<u32> {
        let id = match expr {
            Expr::Var(id) | Expr::Index(id, _) | Expr::Field(_, id) => *id,
            Expr::Elem(array, _) => match array.as_ref() {
                Expr::Var(id) | Expr::Field(_, id) => *id,
                _ => return None,
            },
            _ => return None,
        };
        if self.program.ty(expr) != Type::Int {
            return None;
        }
        self.unsigned.get(&id).copied()
    }

    fn widened(&self, value: Expr) -> Expr {
        match self.unsigned_of(&value) {
            Some(32) => mask(value, 32),
            _ => value,
        }
    }

    pub(super) fn bit_not(&self, value: Expr) -> Expr {
        let width = self.unsigned_of(&value);
        let flipped = Expr::Unary(UnOp::BitNot, Box::new(value));
        match width {
            Some(width) => mask(flipped, width),
            None => flipped,
        }
    }

    pub(super) fn bitwise(&self, op: DBin, left: Expr, right: Expr) -> Expr {
        let shift = match op {
            DBin::Shl => BinOp::Shl,
            DBin::Shr => BinOp::Shr,
            _ => {
                let op = match op {
                    DBin::And => BinOp::BitAnd,
                    DBin::Or => BinOp::BitOr,
                    _ => BinOp::BitXor,
                };
                return Expr::binary(op, self.widened(left), self.widened(right));
            }
        };
        let unsigned = self.unsigned_of(&left).is_some();
        let shifted = Expr::binary(shift, left, right);
        if unsigned { mask(shifted, 32) } else { shifted }
    }
}
