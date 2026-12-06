use std::fmt;

use super::{MAX_BYTES, MAX_DEPTH, MAX_LINES};

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum EngineError {
    Empty,
    TooLarge(usize),
    TooManyLines(usize),
    Syntax {
        line: usize,
        column: usize,
        message: String,
    },
    TooDeep {
        line: usize,
        column: usize,
    },
    NotRecognized(&'static str),
    Limit(String),
    Timeout,
}

impl EngineError {
    pub fn syntax(line: usize, column: usize, message: impl Into<String>) -> Self {
        Self::Syntax {
            line,
            column,
            message: message.into(),
        }
    }
}

impl fmt::Display for EngineError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Empty => write!(f, "El código está vacío"),
            Self::TooLarge(bytes) => write!(
                f,
                "El código ocupa {bytes} bytes y el máximo es {MAX_BYTES}"
            ),
            Self::TooManyLines(lines) => write!(
                f,
                "El código tiene {lines} líneas y el máximo es {MAX_LINES}"
            ),
            Self::Syntax {
                line,
                column,
                message,
            } => write!(
                f,
                "Error de sintaxis en la línea {line}, columna {column}: {message}"
            ),
            Self::TooDeep { line, column } => write!(
                f,
                "Anidamiento mayor a {MAX_DEPTH} niveles en la línea {line}, columna {column}"
            ),
            Self::NotRecognized(language) => {
                write!(f, "No se reconoció código {language} en la entrada")
            }
            Self::Limit(message) => write!(f, "{message}"),
            Self::Timeout => write!(f, "timeout"),
        }
    }
}

impl std::error::Error for EngineError {}
