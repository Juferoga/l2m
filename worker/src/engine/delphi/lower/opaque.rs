use super::*;

impl Lower<'_> {
    pub(super) fn storage_type(&mut self, ty: &TypeRef, line: usize) -> TypeResult {
        let resolved = self.signature_type(ty, true);
        self.settle_opaque(resolved.is_ok(), line);
        resolved
    }

    pub(super) fn opaque_alias(&self, ty: &TypeRef) -> bool {
        matches!(ty, TypeRef::Named(name) if self.is_opaque_name(name))
    }

    pub(super) fn opaque_init(&mut self, ty: &Type, value: Expr, line: usize) -> Option<Expr> {
        let Type::Opaque(name) = ty else {
            return Some(value);
        };
        if matches!(value, Expr::Nil)
            || matches!(self.program.ty(&value), Type::Opaque(_) | Type::Object(_))
        {
            return Some(value);
        }
        self.tracker.warn(
            Code::DelphiClass,
            line,
            format!("El valor inicial de un {name}, un tipo opaco, no se traduce; se usó nil"),
        );
        None
    }
}
