#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum Rtl {
    Slice,
    Delete,
    Insert,
    SetLength,
    StringOfChar,
    ReplaceAll,
    ReplaceFirst,
    PosEx,
    IntToHex,
    StrToIntDef,
    StrToFloatDef,
    IfThen,
    Sin,
    Cos,
    ArcTan,
    Ln,
    Exp,
    Power,
    Now,
    NewGuid,
}

impl Rtl {
    pub fn arity(self) -> usize {
        match self {
            Self::Now | Self::NewGuid => 0,
            Self::Sin | Self::Cos | Self::ArcTan | Self::Ln | Self::Exp => 1,
            Self::SetLength
            | Self::StringOfChar
            | Self::IntToHex
            | Self::StrToIntDef
            | Self::StrToFloatDef
            | Self::Power => 2,
            Self::Slice
            | Self::Delete
            | Self::Insert
            | Self::ReplaceAll
            | Self::ReplaceFirst
            | Self::PosEx
            | Self::IfThen => 3,
        }
    }

    pub fn is_math(self) -> bool {
        matches!(
            self,
            Self::Sin | Self::Cos | Self::ArcTan | Self::Ln | Self::Exp | Self::Power
        )
    }
}
