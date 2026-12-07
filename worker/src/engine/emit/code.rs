pub const POSTFIX: u8 = 30;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Assoc {
    Left,
    Right,
    None,
}

#[derive(Debug, Clone)]
pub enum Code {
    Atom(String),
    Paren(Box<Code>),
    Bin {
        op: &'static str,
        prec: u8,
        assoc: Assoc,
        left: Box<Code>,
        right: Box<Code>,
    },
    Un {
        op: &'static str,
        prec: u8,
        inner: Box<Code>,
    },
    Call(String, Vec<Code>),
    Method(Box<Code>, String, Vec<Code>),
    Prop(Box<Code>, String),
    Index(Box<Code>, Box<Code>),
    Slice(Box<Code>, Box<Code>, Box<Code>),
}

pub fn atom(text: impl Into<String>) -> Code {
    Code::Atom(text.into())
}

pub fn call(name: impl Into<String>, args: Vec<Code>) -> Code {
    Code::Call(name.into(), args)
}

pub fn method(receiver: Code, name: impl Into<String>, args: Vec<Code>) -> Code {
    Code::Method(Box::new(receiver), name.into(), args)
}

pub fn prop(receiver: Code, name: impl Into<String>) -> Code {
    Code::Prop(Box::new(receiver), name.into())
}

pub fn index(base: Code, idx: Code) -> Code {
    Code::Index(Box::new(base), Box::new(idx))
}

pub fn slice(base: Code, low: Code, high: Code) -> Code {
    Code::Slice(Box::new(base), Box::new(low), Box::new(high))
}

pub fn un(op: &'static str, prec: u8, inner: Code) -> Code {
    Code::Un {
        op,
        prec,
        inner: Box::new(inner),
    }
}

pub fn bin(op: &'static str, prec: u8, assoc: Assoc, left: Code, right: Code) -> Code {
    Code::Bin {
        op,
        prec,
        assoc,
        left: Box::new(left),
        right: Box::new(right),
    }
}

impl Code {
    pub fn prec(&self) -> u8 {
        match self {
            Self::Bin { prec, .. } | Self::Un { prec, .. } => *prec,
            _ => POSTFIX,
        }
    }

    pub fn print(&self) -> String {
        self.at(0)
    }

    fn at(&self, min: u8) -> String {
        let text = self.raw();
        if self.prec() < min {
            format!("({text})")
        } else {
            text
        }
    }

    fn raw(&self) -> String {
        match self {
            Self::Atom(text) => text.clone(),
            Self::Paren(inner) => format!("({})", inner.at(0)),
            Self::Bin {
                op,
                prec,
                assoc,
                left,
                right,
            } => {
                let (lmin, rmin) = match assoc {
                    Assoc::Left => (*prec, prec + 1),
                    Assoc::Right => (prec + 1, *prec),
                    Assoc::None => (prec + 1, prec + 1),
                };
                format!("{} {op} {}", left.at(lmin), right.at(rmin))
            }
            Self::Un { op, prec, inner } => unary(op, inner.at(*prec)),
            Self::Call(name, args) => format!("{name}({})", list(args)),
            Self::Method(receiver, name, args) => {
                format!("{}.{name}({})", receiver.at(POSTFIX), list(args))
            }
            Self::Prop(receiver, name) => format!("{}.{name}", receiver.at(POSTFIX)),
            Self::Index(base, idx) => format!("{}[{}]", base.at(POSTFIX), idx.at(0)),
            Self::Slice(base, low, high) => {
                format!("{}[{}:{}]", base.at(POSTFIX), low.at(0), high.at(0))
            }
        }
    }

    pub fn print_go(&self) -> String {
        go_expr(self, 0, 1)
    }
}

fn unary(op: &str, inner: String) -> String {
    let joins = op.ends_with(['-', '+', '!', '~', '*', '&']);
    if joins && inner.starts_with(['-', '+', '!', '~', '*', '&']) {
        format!("{op}({inner})")
    } else {
        format!("{op}{inner}")
    }
}

fn list(args: &[Code]) -> String {
    args.iter()
        .map(|arg| arg.at(0))
        .collect::<Vec<_>>()
        .join(", ")
}

fn reduce(depth: usize) -> usize {
    if depth > 1 { depth - 1 } else { depth }
}

fn go_expr(code: &Code, prec1: u8, depth: usize) -> String {
    match code {
        Code::Bin { .. } => {
            if code.prec() < prec1 {
                format!("({})", go_expr(code, 0, reduce(depth)))
            } else {
                go_binary(code, go_cutoff(code, depth), depth)
            }
        }
        Code::Un { op, inner, .. } => unary(op, go_expr(inner, 6, depth)),
        Code::Paren(inner) => format!("({})", go_expr(inner, 0, reduce(depth))),
        Code::Atom(text) => text.clone(),
        Code::Call(name, args) => format!("{name}({})", go_args(args, depth)),
        Code::Method(receiver, name, args) => format!(
            "{}.{name}({})",
            go_expr(receiver, POSTFIX, depth),
            go_args(args, depth)
        ),
        Code::Prop(receiver, name) => format!("{}.{name}", go_expr(receiver, POSTFIX, depth)),
        Code::Index(base, idx) => format!(
            "{}[{}]",
            go_expr(base, POSTFIX, depth),
            go_expr(idx, 0, depth + 1)
        ),
        Code::Slice(base, low, high) => {
            let binary = |code: &Code| matches!(code, Code::Bin { .. });
            let colon = if depth <= 1 && (binary(low) || binary(high)) {
                " : "
            } else {
                ":"
            };
            format!(
                "{}[{}{colon}{}]",
                go_expr(base, POSTFIX, depth),
                go_expr(low, 0, depth + 1),
                go_expr(high, 0, depth + 1)
            )
        }
    }
}

fn go_args(args: &[Code], depth: usize) -> String {
    let depth = if args.len() > 1 { depth + 1 } else { depth };
    args.iter()
        .map(|arg| go_expr(arg, 0, depth))
        .collect::<Vec<_>>()
        .join(", ")
}

fn diff_prec(code: &Code, prec: u8) -> usize {
    match code {
        Code::Bin { prec: inner, .. } if *inner == prec => 0,
        _ => 1,
    }
}

fn go_binary(code: &Code, cutoff: u8, depth: usize) -> String {
    let Code::Bin {
        op,
        prec,
        left,
        right,
        ..
    } = code
    else {
        return code.raw();
    };
    let blank = *prec < cutoff;
    let lhs = go_expr(left, *prec, depth + diff_prec(left, *prec));
    let rhs = go_expr(right, prec + 1, depth + 1);
    if blank {
        format!("{lhs} {op} {rhs}")
    } else {
        format!("{lhs}{op}{rhs}")
    }
}

fn walk_binary(code: &Code) -> (bool, bool, u8) {
    let Code::Bin {
        op,
        prec,
        left,
        right,
        ..
    } = code
    else {
        return (false, false, 0);
    };
    let mut has4 = *prec == 4;
    let mut has5 = *prec == 5;
    let mut max_problem = 0;
    if let Code::Bin { prec: lp, .. } = left.as_ref()
        && lp >= prec
    {
        let (h4, h5, mp) = walk_binary(left);
        has4 |= h4;
        has5 |= h5;
        max_problem = max_problem.max(mp);
    }
    match right.as_ref() {
        Code::Bin { prec: rp, .. } if rp > prec => {
            let (h4, h5, mp) = walk_binary(right);
            has4 |= h4;
            has5 |= h5;
            max_problem = max_problem.max(mp);
        }
        Code::Un { op: unary, .. } => {
            let combined = format!("{op}{}", unary.trim());
            match combined.as_str() {
                "/*" | "&&" | "&^" => max_problem = 5,
                "++" | "--" => max_problem = max_problem.max(4),
                _ => {}
            }
        }
        _ => {}
    }
    (has4, has5, max_problem)
}

fn go_cutoff(code: &Code, depth: usize) -> u8 {
    let (has4, has5, max_problem) = walk_binary(code);
    if max_problem > 0 {
        return max_problem + 1;
    }
    if has4 && has5 {
        if depth == 1 {
            return 5;
        }
        return 4;
    }
    if depth == 1 { 6 } else { 4 }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn go_bin(op: &'static str, prec: u8, left: Code, right: Code) -> Code {
        bin(op, prec, Assoc::Left, left, right)
    }

    #[test]
    fn prints_parentheses_by_precedence() {
        let sum = bin("+", 11, Assoc::Left, atom("a"), atom("b"));
        let product = bin("*", 12, Assoc::Left, sum.clone(), atom("c"));
        assert_eq!(product.print(), "(a + b) * c");
        let nested = bin("-", 11, Assoc::Left, atom("a"), sum);
        assert_eq!(nested.print(), "a - (a + b)");
    }

    #[test]
    fn mimics_gofmt_spacing() {
        let product = go_bin("*", 5, atom("b"), atom("c"));
        let mixed = go_bin("+", 4, atom("a"), product);
        assert_eq!(mixed.print_go(), "a + b*c");
        let sum = go_bin("+", 4, atom("b"), atom("c"));
        let compare = go_bin("==", 3, atom("a"), sum.clone());
        assert_eq!(compare.print_go(), "a == b+c");
        assert_eq!(
            call("f", vec![atom("x"), sum.clone()]).print_go(),
            "f(x, b+c)"
        );
        assert_eq!(call("f", vec![sum.clone()]).print_go(), "f(b + c)");
        assert_eq!(go_bin("*", 5, sum, atom("d")).print_go(), "(b + c) * d");
        assert_eq!(
            index(atom("items"), go_bin("-", 4, atom("i"), atom("1"))).print_go(),
            "items[i-1]"
        );
        let end = go_bin("-", 4, atom("n"), atom("1"));
        assert_eq!(
            slice(atom("text"), atom("0"), end.clone()).print_go(),
            "text[0 : n-1]"
        );
        assert_eq!(
            call("f", vec![atom("x"), slice(atom("text"), atom("0"), end)]).print_go(),
            "f(x, text[0:n-1])"
        );
        assert_eq!(
            slice(atom("text"), atom("0"), atom("n")).print_go(),
            "text[0:n]"
        );
    }
}
