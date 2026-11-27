mod token;
pub use token::{Token, TokenKind};

use crate::error::{FuckLangError, Result, Span};

pub struct Lexer<'a> {
    file: String,
    src: &'a [u8],
    chars: std::str::Chars<'a>,
    pos: usize, // byte offset
    line: usize,
    col: usize,
}

impl<'a> Lexer<'a> {
    pub fn new(file: impl Into<String>, source: &'a str) -> Self {
        // Strip UTF-8 BOM if present
        let source = source.strip_prefix('\u{FEFF}').unwrap_or(source);
        Self {
            file: file.into(),
            src: source.as_bytes(),
            chars: source.chars(),
            pos: 0,
            line: 1,
            col: 1,
        }
    }

    pub fn tokenize(mut self) -> Result<Vec<Token>> {
        let mut tokens = Vec::new();
        loop {
            let tok = self.next_token()?;
            let eof = matches!(tok.kind, TokenKind::Eof);
            tokens.push(tok);
            if eof { break; }
        }
        Ok(tokens)
    }

    fn peek(&self) -> Option<char> {
        self.chars.clone().next()
    }

    fn peek_next(&self) -> Option<char> {
        let mut it = self.chars.clone();
        it.next();
        it.next()
    }

    fn advance(&mut self) -> Option<char> {
        let ch = self.chars.next()?;
        self.pos += ch.len_utf8();
        if ch == '\n' {
            self.line += 1;
            self.col = 1;
        } else {
            self.col += 1;
        }
        Some(ch)
    }

    fn span_from(&self, start_line: usize, start_col: usize, start_pos: usize) -> Span {
        let len = self.pos.saturating_sub(start_pos).max(1);
        Span::new(self.file.clone(), start_line, start_col, len)
    }

    fn skip_ws_and_comments(&mut self) -> Result<()> {
        loop {
            match self.peek() {
                Some(c) if c.is_whitespace() => { self.advance(); }
                Some('/') if self.peek_next() == Some('/') => {
                    while let Some(c) = self.peek() {
                        self.advance();
                        if c == '\n' { break; }
                    }
                }
                Some('#') => {
                    while let Some(c) = self.peek() {
                        self.advance();
                        if c == '\n' { break; }
                    }
                }
                Some('/') if self.peek_next() == Some('*') => {
                    let (sl, sc, sp) = (self.line, self.col, self.pos);
                    self.advance(); self.advance();
                    let mut closed = false;
                    while let Some(c) = self.advance() {
                        if c == '*' && self.peek() == Some('/') {
                            self.advance();
                            closed = true;
                            break;
                        }
                    }
                    if !closed {
                        return Err(FuckLangError::lex(self.span_from(sl, sc, sp), "Незакрытый блочный комментарий, долбоёб"));
                    }
                }
                _ => break,
            }
        }
        Ok(())
    }

    fn next_token(&mut self) -> Result<Token> {
        self.skip_ws_and_comments()?;
        let (sl, sc, sp) = (self.line, self.col, self.pos);
        let Some(ch) = self.advance() else {
            return Ok(Token::new(TokenKind::Eof, "", Span::point(self.file.clone(), self.line, self.col)));
        };

        let kind = match ch {
            '+' => TokenKind::Plus,
            '-' => TokenKind::Minus,
            '*' => TokenKind::Star,
            '/' => TokenKind::Slash,
            '%' => TokenKind::Percent,
            '(' => TokenKind::LParen,
            ')' => TokenKind::RParen,
            '{' => TokenKind::LBrace,
            '}' => TokenKind::RBrace,
            '[' => TokenKind::LBracket,
            ']' => TokenKind::RBracket,
            ',' => TokenKind::Comma,
            ';' => TokenKind::Semicolon,
            ':' => TokenKind::Colon,
            '.' => TokenKind::Dot,
            '!' => if self.peek() == Some('=') { self.advance(); TokenKind::BangEq } else { TokenKind::Bang },
            '=' => if self.peek() == Some('=') { self.advance(); TokenKind::EqEq } else { TokenKind::Assign },
            '<' => if self.peek() == Some('=') { self.advance(); TokenKind::LtEq } else { TokenKind::Lt },
            '>' => if self.peek() == Some('=') { self.advance(); TokenKind::GtEq } else { TokenKind::Gt },
            '&' => if self.peek() == Some('&') { self.advance(); TokenKind::AndAnd } else {
                return Err(FuckLangError::lex(self.span_from(sl, sc, sp), "Одинокий '&' — это не то. Пиши '&&', ебана"));
            },
            '|' => if self.peek() == Some('|') { self.advance(); TokenKind::OrOr } else {
                return Err(FuckLangError::lex(self.span_from(sl, sc, sp), "Одинокий '|' — хуйня. Пиши '||'"));
            },
            '"' => return self.string(sl, sc, sp),
            c if c.is_ascii_digit() => return self.number(c, sl, sc, sp),
            c if is_ident_start(c) => return self.ident(c, sl, sc, sp),
            _ => return Err(FuckLangError::lex(self.span_from(sl, sc, sp), format!("Непонятный символ '{}', нахуй его", ch))),
        };

        let lexeme = std::str::from_utf8(&self.src[sp..self.pos]).unwrap_or("").to_string();
        Ok(Token::new(kind, lexeme, self.span_from(sl, sc, sp)))
    }

    fn string(&mut self, sl: usize, sc: usize, sp: usize) -> Result<Token> {
        let mut out = String::new();
        let mut closed = false;
        while let Some(c) = self.advance() {
            match c {
                '"' => { closed = true; break; }
                '\\' => {
                    let Some(esc) = self.advance() else { break };
                    let mapped = match esc {
                        'n' => '\n', 'r' => '\r', 't' => '\t', '\\' => '\\', '"' => '"', '0' => '\0',
                        other => return Err(FuckLangError::lex(self.span_from(sl, sc, sp), format!("Хуёвая escape-последовательность: \\{}", other))),
                    };
                    out.push(mapped);
                }
                '\n' => return Err(FuckLangError::lex(self.span_from(sl, sc, sp), "Строку закрой, блядь, перенос строки внутри")),
                other => out.push(other),
            }
        }
        if !closed {
            return Err(FuckLangError::lex(self.span_from(sl, sc, sp), "Незакрытая строка — кавычку поставь, долбоёб"));
        }
        let lexeme = std::str::from_utf8(&self.src[sp..self.pos]).unwrap_or("").to_string();
        Ok(Token::new(TokenKind::String(out), lexeme, self.span_from(sl, sc, sp)))
    }

    fn number(&mut self, first: char, sl: usize, sc: usize, sp: usize) -> Result<Token> {
        let mut text = String::new();
        text.push(first);
        while let Some(c) = self.peek() {
            if c.is_ascii_digit() || c == '_' { text.push(c); self.advance(); } else { break; }
        }
        let mut is_float = false;
        if self.peek() == Some('.') && self.peek_next().map(|c| c.is_ascii_digit()).unwrap_or(false) {
            is_float = true;
            text.push('.'); self.advance();
            while let Some(c) = self.peek() {
                if c.is_ascii_digit() || c == '_' { text.push(c); self.advance(); } else { break; }
            }
        }
        let clean: String = text.chars().filter(|c| *c != '_').collect();
        let lexeme = std::str::from_utf8(&self.src[sp..self.pos]).unwrap_or("").to_string();
        if is_float {
            let v: f64 = clean.parse().map_err(|_| FuckLangError::lex(self.span_from(sl, sc, sp), "Не могу распарсить дробное число"))?;
            Ok(Token::new(TokenKind::Float(v), lexeme, self.span_from(sl, sc, sp)))
        } else {
            let v: i64 = clean.parse().map_err(|_| FuckLangError::lex(self.span_from(sl, sc, sp), "Число слишком здоровое или кривая хуйня"))?;
            Ok(Token::new(TokenKind::Int(v), lexeme, self.span_from(sl, sc, sp)))
        }
    }

    fn ident(&mut self, first: char, sl: usize, sc: usize, sp: usize) -> Result<Token> {
        let mut text = String::new();
        text.push(first);
        while let Some(c) = self.peek() {
            if is_ident_continue(c) { text.push(c); self.advance(); } else { break; }
        }
        let lexeme = std::str::from_utf8(&self.src[sp..self.pos]).unwrap_or("").to_string();
        let kind = keyword_or_ident(&text);
        Ok(Token::new(kind, lexeme, self.span_from(sl, sc, sp)))
    }
}

fn is_ident_start(c: char) -> bool {
    c.is_alphabetic() || c == '_'
}

fn is_ident_continue(c: char) -> bool {
    c.is_alphanumeric() || c == '_'
}

fn keyword_or_ident(s: &str) -> TokenKind {
    match s {
        "БЛЯТЬ" => TokenKind::Blyat,
        "НАХУЙ" => TokenKind::Nakhuy,
        "НИХУЯ" => TokenKind::Nihuya,
        "ПИЗДЕЦ" => TokenKind::Pizdec,
        "ХУЙ" => TokenKind::Huy,
        "ЕБАТЬ" => TokenKind::Ebat,
        "ВЫВЕДИ" => TokenKind::Vyvedi,
        "СПРОСИ" => TokenKind::Sprosi,
        "НАПЕЧАТАЙ" => TokenKind::Napechatay,
        "ПОКАЖИ" => TokenKind::Pokazhi,
        "ЕСЛИ" => TokenKind::Esli,
        "ИНАЧЕ" => TokenKind::Inache,
        "ПОШЛО" => TokenKind::Poshlo,
        "ХУЙНЯ" => TokenKind::Huynya,
        "ПОКА" => TokenKind::Poka,
        "ДОЕБИСЬ" => TokenKind::Doebis,
        "ДЛЯ" => TokenKind::Dlya,
        "ПРЕРВИ" => TokenKind::Prervi,
        "ПРОДОЛЖАЙ" => TokenKind::Prodolzhay,
        "ФУНКЦИЯ" => TokenKind::Funktsiya,
        "ВЫЗОВИ" => TokenKind::Vyzovi,
        "ВЕРНИ" => TokenKind::Verni,
        "АРГУМЕНТЫ" => TokenKind::Argumenty,
        "ПОПРОБУЙ" => TokenKind::Poprobuy,
        "ОШИБКА" => TokenKind::Oshibka,
        "ПОЙМАЛ" => TokenKind::Poymal,
        "ПРОВАЛ" => TokenKind::Proval,
        "ИМПОРТИРУЙ" => TokenKind::Importiruy,
        "ЭКСПОРТИРУЙ" => TokenKind::Eksportiruy,
        "СТРУКТУРА" => TokenKind::Struktura,
        "ПЕРЕЧИСЛЕНИЕ" => TokenKind::Perechislenie,
        "КОНСТАНТА" => TokenKind::Konstanta,
        "ТИП" => TokenKind::Tip,
        "МАКРОС" => TokenKind::Makros,
        "АСИНХРОННО" => TokenKind::Asinhronno,
        "ЖДИ" => TokenKind::Zhdi,
        "ПАНИКА" => TokenKind::Panika,
        _ => TokenKind::Ident(s.to_string()),
    }
}
