use crate::error::Span;
use std::fmt;

#[derive(Debug, Clone, PartialEq)]
pub enum TokenKind {
    // literals / identifiers
    Ident(String),
    Int(i64),
    Float(f64),
    String(String),

    // keywords - variables/values
    Blyat,      // БЛЯТЬ
    Nakhuy,     // НАХУЙ
    Nihuya,     // НИХУЯ
    Pizdec,     // ПИЗДЕЦ
    Huy,        // ХУЙ (false)
    Ebat,       // ЕБАТЬ (true)
    ZaeBis,     // ЗАЕБИСЬ (true)
    Khuevo,     // ХУЕВО (false)
    Suka,         // СУКА (true)
    Na,           // НА (false)
    Pizdato,    // ПИЗДАТО (true)
    Ohuyenno,   // ОХУЕННО (true)
    Govno,      // ГОВНО (false)
    Pohuy,      // ПОХУЙ (nil)
    Dohuya,     // ДОХУЯ

    // io
    Vyvedi,     // ВЫВЕДИ
    Sprosi,     // СПРОСИ
    Napechatay, // НАПЕЧАТАЙ
    Pokazhi,    // ПОКАЖИ

    // conditions
    Esli,       // ЕСЛИ
    Inache,     // ИНАЧЕ
    Poshlo,     // ПОШЛО
    Huynya,     // ХУЙНЯ

    // loops
    Poka,       // ПОКА
    Doebis,     // ДОЕБИСЬ
    Dlya,       // ДЛЯ
    Prervi,     // ПРЕРВИ
    Zaebalo,    // ЗАЕБАЛО (break)
    Prodolzhay, // ПРОДОЛЖАЙ

    // functions
    Funktsiya,  // ФУНКЦИЯ
    Vyzovi,     // ВЫЗОВИ
    Verni,      // ВЕРНИ
    Argumenty,  // АРГУМЕНТЫ

    // errors
    Poprobuy,   // ПОПРОБУЙ
    Oshibka,    // ОШИБКА
    Poymal,     // ПОЙМАЛ
    Proval,     // ПРОВАЛ
    Yebnut,     // ЁБНУТЬ (panic)
    Otyobat,    // ОТЁБАТЬ (delete)
    Blyadstvo,  // БЛЯДСТВО (error/throw)
    Yebaneshsya,// ЕБАНЁШЬСЯ (panic)
    Vyyidi,       // ВЫЙДИ (exit)
    Poshelyona,   // ПОШЁЛ_НА (panic)

    // misc
    Importiruy, // ИМПОРТИРУЙ
    Eksportiruy,// ЭКСПОРТИРУЙ
    Struktura,  // СТРУКТУРА
    Perechislenie, // ПЕРЕЧИСЛЕНИЕ
    Konstanta,  // КОНСТАНТА
    Tip,        // ТИП
    Makros,     // МАКРОС
    Asinhronno, // АСИНХРОННО
    Zhdi,       // ЖДИ
    Panika,     // ПАНИКА
    Kak,        // КАК

    // operators / punctuation
    Plus, Minus, Star, Slash, Percent,
    Eq, EqEq, Bang, BangEq,
    Lt, LtEq, Gt, GtEq,
    AndAnd, OrOr,
    Assign,
    LParen, RParen, LBrace, RBrace, LBracket, RBracket,
    Comma, Semicolon, Colon, Dot,

    Eof,
}

impl fmt::Display for TokenKind {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{:?}", self)
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct Token {
    pub kind: TokenKind,
    pub lexeme: String,
    pub span: Span,
}

impl Token {
    pub fn new(kind: TokenKind, lexeme: impl Into<String>, span: Span) -> Self {
        Self { kind, lexeme: lexeme.into(), span }
    }
}