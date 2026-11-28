pub mod token;
pub use token::{Token, TokenKind};

use crate::error::{FuckLangError, Result, Span};

pub struct Lexer<'a> {
    file: String,
    chars: Vec<char>,
    pos: usize,
    line: usize,
    col: usize,
    _src: std::marker::PhantomData<&'a str>,
}

impl<'a> Lexer<'a> {
    pub fn new(file: impl Into<String>, src: &'a str) -> Self {
        let src = src.strip_prefix('\u{feff}').unwrap_or(src);
        Self {
            file: file.into(),
            chars: src.chars().collect(),
            pos: 0,
            line: 1,
            col: 1,
            _src: std::marker::PhantomData,
        }
    }

    pub fn tokenize(mut self) -> Result<Vec<Token>> {
        let mut tokens = Vec::new();
        while !self.is_at_end() {
            self.skip_ws_and_comments()?;
            if self.is_at_end() { break; }
            let start = self.pos;
            let line = self.line;
            let col = self.col;
            let ch = self.bump().unwrap();

            let tok = match ch {
                '+' => self.simple(TokenKind::Plus, "+", line, col),
                '-' => self.simple(TokenKind::Minus, "-", line, col),
                '*' => self.simple(TokenKind::Star, "*", line, col),
                '/' => self.simple(TokenKind::Slash, "/", line, col),
                '%' => self.simple(TokenKind::Percent, "%", line, col),
                '(' => self.simple(TokenKind::LParen, "(", line, col),
                ')' => self.simple(TokenKind::RParen, ")", line, col),
                '{' => self.simple(TokenKind::LBrace, "{", line, col),
                '}' => self.simple(TokenKind::RBrace, "}", line, col),
                '[' => self.simple(TokenKind::LBracket, "[", line, col),
                ']' => self.simple(TokenKind::RBracket, "]", line, col),
                ',' => self.simple(TokenKind::Comma, ",", line, col),
                ';' => self.simple(TokenKind::Semicolon, ";", line, col),
                ':' => self.simple(TokenKind::Colon, ":", line, col),
                '.' => self.simple(TokenKind::Dot, ".", line, col),
                '=' => {
                    if self.match_char('=') { self.simple(TokenKind::EqEq, "==", line, col) }
                    else { self.simple(TokenKind::Assign, "=", line, col) }
                }
                '!' => {
                    if self.match_char('=') { self.simple(TokenKind::BangEq, "!=", line, col) }
                    else { self.simple(TokenKind::Bang, "!", line, col) }
                }
                '<' => {
                    if self.match_char('=') { self.simple(TokenKind::LtEq, "<=", line, col) }
                    else { self.simple(TokenKind::Lt, "<", line, col) }
                }
                '>' => {
                    if self.match_char('=') { self.simple(TokenKind::GtEq, ">=", line, col) }
                    else { self.simple(TokenKind::Gt, ">", line, col) }
                }
                '&' => {
                    if self.match_char('&') { self.simple(TokenKind::AndAnd, "&&", line, col) }
                    else { return Err(FuckLangError::lex(self.span(line,col,1), "Один '&' - это не то. Пиши '&&', долбоёб")); }
                }
                '|' => {
                    if self.match_char('|') { self.simple(TokenKind::OrOr, "||", line, col) }
                    else { return Err(FuckLangError::lex(self.span(line,col,1), "Один '|' - хуйня. Пиши '||'")); }
                }
                '"' => self.lex_string(line, col)?,
                c if c.is_ascii_digit() => self.lex_number(start, line, col),
                c if is_ident_start(c) => self.lex_ident(start, line, col),
                _ => return Err(FuckLangError::lex(self.span(line,col,1), format!("Неизвестный символ '{}', нахуй это", ch))),
            };
            tokens.push(tok);
        }
        tokens.push(Token::new(TokenKind::Eof, "", self.span(self.line, self.col, 0)));
        Ok(tokens)
    }

    fn is_at_end(&self) -> bool { self.pos >= self.chars.len() }
    fn peek(&self) -> Option<char> { self.chars.get(self.pos).copied() }
    fn peek_next(&self) -> Option<char> { self.chars.get(self.pos + 1).copied() }
    fn bump(&mut self) -> Option<char> {
        let c = self.chars.get(self.pos).copied()?;
        self.pos += 1;
        if c == '\n' { self.line += 1; self.col = 1; } else { self.col += 1; }
        Some(c)
    }
    fn match_char(&mut self, expected: char) -> bool {
        if self.peek() == Some(expected) { self.bump(); true } else { false }
    }
    fn span(&self, line: usize, col: usize, len: usize) -> Span { Span::new(self.file.clone(), line, col, len.max(1)) }
    fn simple(&self, kind: TokenKind, lex: &str, line: usize, col: usize) -> Token { Token::new(kind, lex, self.span(line,col,lex.chars().count())) }

    fn skip_ws_and_comments(&mut self) -> Result<()> {
        loop {
            while let Some(c) = self.peek() { if c.is_whitespace() { self.bump(); } else { break; } }
            if self.peek() == Some('/') && self.peek_next() == Some('/') {
                while let Some(c) = self.peek() { self.bump(); if c == '\n' { break; } }
                continue;
            }
            if self.peek() == Some('#') {
                while let Some(c) = self.peek() { self.bump(); if c == '\n' { break; } }
                continue;
            }
            if self.peek() == Some('/') && self.peek_next() == Some('*') {
                let (sl, sc) = (self.line, self.col);
                self.bump(); self.bump();
                let mut closed = false;
                while let Some(c) = self.bump() {
                    if c == '*' && self.peek() == Some('/') { self.bump(); closed = true; break; }
                }
                if !closed { return Err(FuckLangError::lex(self.span(sl,sc,2), "Комментарий /* ... */ не закрыт, еблан")); }
                continue;
            }
            break;
        }
        Ok(())
    }

    fn lex_string(&mut self, line: usize, col: usize) -> Result<Token> {
        let mut value = String::new();
        while let Some(c) = self.peek() {
            if c == '"' { break; }
            let c = self.bump().unwrap();
            if c == '\\' {
                let esc = self.bump().ok_or_else(|| FuckLangError::lex(self.span(line,col,1), "Строка оборвалась на escape, блядь"))?;
                let r = match esc {
                    'n' => '\n', 'r' => '\r', 't' => '\t', '\\' => '\\', '"' => '"', '0' => '\0',
                    other => return Err(FuckLangError::lex(self.span(self.line,self.col.saturating_sub(1),1), format!("Хуёвый escape \\{other}"))),
                };
                value.push(r);
            } else { value.push(c); }
        }
        if self.peek() != Some('"') { return Err(FuckLangError::lex(self.span(line,col,1), "Строку закрой, сука, кавычку забыл")); }
        self.bump();
        Ok(Token::new(TokenKind::String(value.clone()), format!("\"{}\"", value), self.span(line,col,1)))
    }

    fn lex_number(&mut self, start: usize, line: usize, col: usize) -> Token {
        while let Some(c) = self.peek() { if c.is_ascii_digit() { self.bump(); } else { break; } }
        let mut is_float = false;
        if self.peek() == Some('.') && self.peek_next().map(|c| c.is_ascii_digit()).unwrap_or(false) {
            is_float = true; self.bump();
            while let Some(c) = self.peek() { if c.is_ascii_digit() { self.bump(); } else { break; } }
        }
        let text: String = self.chars[start..self.pos].iter().collect();
        if is_float { Token::new(TokenKind::Float(text.parse().unwrap_or(0.0)), text.clone(), self.span(line,col,text.chars().count())) }
        else { Token::new(TokenKind::Int(text.parse().unwrap_or(0)), text.clone(), self.span(line,col,text.chars().count())) }
    }

    fn lex_ident(&mut self, start: usize, line: usize, col: usize) -> Token {
        while let Some(c) = self.peek() { if is_ident_continue(c) { self.bump(); } else { break; } }
        let text: String = self.chars[start..self.pos].iter().collect();
        let kind = keyword_or_ident(&text);
        Token::new(kind, text.clone(), self.span(line,col,text.chars().count()))
    }
}

fn is_ident_start(c: char) -> bool { c.is_alphabetic() || c == '_' }
fn is_ident_continue(c: char) -> bool { c.is_alphanumeric() || c == '_' }

fn keyword_or_ident(s: &str) -> TokenKind {
    match s {
        "БЛЯТЬ" => TokenKind::Blyat,
        "НАХУЙ" => TokenKind::Nakhuy,
        "НИХУЯ" => TokenKind::Nihuya,
        "ПИЗДЕЦ" => TokenKind::Pizdec,
        "ХУЙ" => TokenKind::Huy,
        "ЕБАТЬ" => TokenKind::Ebat,
        "ЗАЕБИСЬ" => TokenKind::ZaeBis,
        "ХУЕВО" => TokenKind::Khuevo,
        "СУКА" => TokenKind::Suka,
        "НА" => TokenKind::Na,
        "ПИЗДАТО" => TokenKind::Pizdato,
        "ОХУЕННО" => TokenKind::Ohuyenno,
        "ГОВНО" => TokenKind::Govno,
        "ПОХУЙ" => TokenKind::Pohuy,
        "ДОХУЯ" => TokenKind::Dohuya,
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
        "ЗАЕБАЛО" => TokenKind::Zaebalo,
        "ПРОДОЛЖАЙ" => TokenKind::Prodolzhay,
        "ФУНКЦИЯ" => TokenKind::Funktsiya,
        "ВЫЗОВИ" => TokenKind::Vyzovi,
        "ВЕРНИ" => TokenKind::Verni,
        "АРГУМЕНТЫ" => TokenKind::Argumenty,
        "ПОПРОБУЙ" => TokenKind::Poprobuy,
        "ОШИБКА" => TokenKind::Oshibka,
        "ПОЙМАЛ" => TokenKind::Poymal,
        "ПРОВАЛ" => TokenKind::Proval,
        "ЁБНУТЬ" => TokenKind::Yebnut,
        "ОТЁБАТЬ" => TokenKind::Otyobat,
        "БЛЯДСТВО" => TokenKind::Blyadstvo,
        "ЕБАНЁШЬСЯ" => TokenKind::Yebaneshsya,
        "ВЫЙДИ" => TokenKind::Vyyidi,
        "ПОШЁЛ_НА" => TokenKind::Poshelyona,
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
        "КАК" => TokenKind::Kak,
        _ => TokenKind::Ident(s.to_string()),
    }
}
