use std::fmt;
use std::path::PathBuf;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Span {
    pub file: String,
    pub line: usize,
    pub col: usize,
    pub len: usize,
}

impl Span {
    pub fn new(file: impl Into<String>, line: usize, col: usize, len: usize) -> Self {
        Self { file: file.into(), line, col, len }
    }

    pub fn point(file: impl Into<String>, line: usize, col: usize) -> Self {
        Self::new(file, line, col, 1)
    }
}

impl fmt::Display for Span {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}:{}:{}", self.file, self.line, self.col)
    }
}

#[derive(Debug, Clone)]
pub enum FuckLangError {
    Lex { span: Span, message: String },
    Parse { span: Span, message: String },
    Type { span: Span, message: String },
    Runtime { span: Span, message: String },
    Io { path: PathBuf, message: String },
}

impl FuckLangError {
    pub fn lex(span: Span, message: impl Into<String>) -> Self {
        Self::Lex { span, message: message.into() }
    }
    pub fn parse(span: Span, message: impl Into<String>) -> Self {
        Self::Parse { span, message: message.into() }
    }
    pub fn runtime(span: Span, message: impl Into<String>) -> Self {
        Self::Runtime { span, message: message.into() }
    }
    pub fn io(path: PathBuf, message: impl Into<String>) -> Self {
        Self::Io { path, message: message.into() }
    }

    fn kind_ru(&self) -> &'static str {
        match self {
            Self::Lex { .. } => "Лексическая хуйня",
            Self::Parse { .. } => "Синтаксический пиздец",
            Self::Type { .. } => "Типовая залупа",
            Self::Runtime { .. } => "Рантайм-пиздец",
            Self::Io { .. } => "IO-хуйня",
        }
    }

    fn punchline(&self) -> &'static str {
        match self {
            Self::Lex { .. } => "Буквы в ряд ставить научись, ёбаный рот.",
            Self::Parse { .. } => "Синтаксис курил в стороне — и видно. пиздец ты еблан блять",
            Self::Type { .. } => "Типы не сошлись, как твои планы и реальность. пиздец ты еблан блять",
            Self::Runtime { .. } => "На выполнении всё пошло по пизде. пиздец ты еблан блять",
            Self::Io { .. } => "Файл где? Я его не вижу, блядь. пиздец ты еблан блять",
        }
    }
}

impl fmt::Display for FuckLangError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Io { path, message } => write!(
                f,
                "[{}] {}: {}\n  → {}",
                self.kind_ru(),
                path.display(),
                message,
                self.punchline()
            ),
            Self::Lex { span, message }
            | Self::Parse { span, message }
            | Self::Type { span, message }
            | Self::Runtime { span, message } => write!(
                f,
                "[{}] {}: {}\n  → {}",
                self.kind_ru(),
                span,
                message,
                self.punchline()
            ),
        }
    }
}

impl std::error::Error for FuckLangError {}

pub type Result<T> = std::result::Result<T, FuckLangError>;
