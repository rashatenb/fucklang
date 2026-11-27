use crate::ast::*;
use crate::error::{FuckLangError, Result};
use crate::lexer::{Token, TokenKind};

pub struct Parser {
    tokens: Vec<Token>,
    pos: usize,
    file: String,
}

impl Parser {
    pub fn new(file: impl Into<String>, tokens: Vec<Token>) -> Self {
        Self { tokens, pos: 0, file: file.into() }
    }

    pub fn parse_program(&mut self) -> Result<Program> {
        let mut items = Vec::new();
        while !self.is_at_end() {
            items.push(self.parse_stmt()?);
        }
        Ok(Program { items })
    }

    fn is_at_end(&self) -> bool {
        matches!(self.peek_kind(), TokenKind::Eof)
    }

    fn peek(&self) -> &Token {
        &self.tokens[self.pos.min(self.tokens.len() - 1)]
    }
    fn peek_kind(&self) -> &TokenKind { &self.peek().kind }
    fn prev(&self) -> &Token { &self.tokens[self.pos - 1] }

    fn bump(&mut self) -> &Token {
        if !self.is_at_end() { self.pos += 1; }
        self.prev()
    }

    fn check(&self, k: &TokenKind) -> bool { std::mem::discriminant(self.peek_kind()) == std::mem::discriminant(k) || self.peek_kind() == k }

    fn matches(&mut self, kinds: &[TokenKind]) -> bool {
        for k in kinds {
            let same = match (self.peek_kind(), k) {
                (TokenKind::Ident(_), TokenKind::Ident(_)) => true,
                _ => std::mem::discriminant(self.peek_kind()) == std::mem::discriminant(k),
            };
            if same { self.bump(); return true; }
        }
        false
    }

    fn consume(&mut self, kind: &TokenKind, msg: &str) -> Result<&Token> {
        let same = match (self.peek_kind(), kind) {
            (TokenKind::Ident(_), TokenKind::Ident(_)) => true,
            _ => std::mem::discriminant(self.peek_kind()) == std::mem::discriminant(kind),
        };
        if same { Ok(self.bump()) } else {
            Err(FuckLangError::parse(self.peek().span.clone(), format!("{msg}, а получил {:?}. {}", self.peek_kind(), Self::friendly_hint(self.peek_kind(), Some(kind)))))
        }
    }

    fn consume_ident(&mut self, msg: &str) -> Result<String> {
        let tok = self.peek().clone();
        match tok.kind {
            TokenKind::Ident(name) => { self.bump(); Ok(name) }
            _ => Err(FuckLangError::parse(tok.span, format!("{msg}, а получил {:?}. {}", tok.kind, Self::friendly_hint(&tok.kind, None)))),
        }
    }

    fn eat_semi(&mut self) {
        if matches!(self.peek_kind(), TokenKind::Semicolon) { self.bump(); }
    }

    fn friendly_hint(got: &TokenKind, expected: Option<&TokenKind>) -> String {
        if let Some(exp) = expected {
            if matches!(exp, TokenKind::RParen) && matches!(got, TokenKind::Semicolon | TokenKind::RBrace | TokenKind::Eof) {
                return "Скобку ')' забыл закрыть, долбоёб.".to_string();
            }
            if matches!(exp, TokenKind::RBracket) {
                return "Массив или индекс не закрыл: где ']' , сука?".to_string();
            }
            if matches!(exp, TokenKind::RBrace) {
                return "Блок не закрыт: поставь '}' , блядь.".to_string();
            }
            if matches!(exp, TokenKind::Assign) {
                return "Тут ждали '='. Ты присваивание писал или херню?".to_string();
            }
        }
        match got {
            TokenKind::Eof => "Файл кончился внезапно, как твоя уверенность. Допиши код, блядь.".to_string(),
            TokenKind::RBrace => "Лишняя '}' или ты блок раньше времени захлопнул, еблан.".to_string(),
            TokenKind::RParen => "Лишняя ')' вылезла. Проверь скобки, умник хуев.".to_string(),
            TokenKind::RBracket => "Лишняя ']'. Ты массив уже закрыл, не еби мозги.".to_string(),
            _ => "Перепроверь синтаксис вокруг этого места, долбоёб.".to_string(),
        }
    }

    fn parse_stmt(&mut self) -> Result<Stmt> {
        let span = self.peek().span.clone();
        match self.peek_kind().clone() {
            TokenKind::Blyat => self.parse_var_decl(false),
            TokenKind::Konstanta => self.parse_var_decl(true),
            TokenKind::Nakhuy => {
                self.bump();
                let name = self.consume_ident("После НАХУЙ жду имя переменной")?;
                self.eat_semi();
                Ok(Stmt { kind: StmtKind::Delete(name), span })
            }
            TokenKind::Vyvedi => {
                self.bump();
                self.consume(&TokenKind::LParen, "После ВЫВЕДИ жду '('")?;
                let expr = self.parse_expr()?;
                self.consume(&TokenKind::RParen, "После аргумента ВЫВЕДИ жду ')'")?;
                self.eat_semi();
                Ok(Stmt { kind: StmtKind::Print(expr), span })
            }
            TokenKind::Pokazhi => {
                self.bump();
                self.consume(&TokenKind::LParen, "После ПОКАЖИ жду '('")?;
                let expr = self.parse_expr()?;
                self.consume(&TokenKind::RParen, "После аргумента ПОКАЖИ жду ')'")?;
                self.eat_semi();
                Ok(Stmt { kind: StmtKind::Show(expr), span })
            }
            TokenKind::Napechatay => {
                self.bump();
                self.consume(&TokenKind::LParen, "После НАПЕЧАТАЙ жду '('")?;
                let format = self.parse_expr()?;
                let mut args = Vec::new();
                while matches!(self.peek_kind(), TokenKind::Comma) {
                    self.bump();
                    args.push(self.parse_expr()?);
                }
                self.consume(&TokenKind::RParen, "После НАПЕЧАТАЙ жду ')'")?;
                self.eat_semi();
                Ok(Stmt { kind: StmtKind::Printf { format, args }, span })
            }
            TokenKind::Sprosi => {
                self.bump();
                self.consume(&TokenKind::LParen, "После СПРОСИ жду '('")?;
                let name = self.consume_ident("СПРОСИ ждёт имя переменной первым аргументом")?;
                let prompt = if matches!(self.peek_kind(), TokenKind::Comma) { self.bump(); Some(self.parse_expr()?) } else { None };
                self.consume(&TokenKind::RParen, "После СПРОСИ жду ')'")?;
                self.eat_semi();
                Ok(Stmt { kind: StmtKind::Ask { name, prompt }, span })
            }
            TokenKind::Esli => self.parse_if(),
            TokenKind::Poka => self.parse_while(),
            TokenKind::Doebis => self.parse_do_until(),
            TokenKind::Dlya => self.parse_for(),
            TokenKind::Prervi => { self.bump(); self.eat_semi(); Ok(Stmt { kind: StmtKind::Break, span }) }
            TokenKind::Prodolzhay => { self.bump(); self.eat_semi(); Ok(Stmt { kind: StmtKind::Continue, span }) }
            TokenKind::Funktsiya => self.parse_func(),
            TokenKind::Verni => {
                self.bump();
                let val = if matches!(self.peek_kind(), TokenKind::Semicolon | TokenKind::RBrace) { None } else { Some(self.parse_expr()?) };
                self.eat_semi();
                Ok(Stmt { kind: StmtKind::Return(val), span })
            }
            TokenKind::Poprobuy => self.parse_try(),
            TokenKind::Proval => {
                self.bump();
                let expr = self.parse_expr()?;
                self.eat_semi();
                Ok(Stmt { kind: StmtKind::Throw(expr), span })
            }
            TokenKind::Panika | TokenKind::Pizdec => {
                self.bump();
                self.consume(&TokenKind::LParen, "После ПАНИКА/ПИЗДЕЦ жду '('")?;
                let expr = self.parse_expr()?;
                self.consume(&TokenKind::RParen, "После сообщения ПАНИКА жду ')'")?;
                self.eat_semi();
                let kind = match self.prev().kind { _ => StmtKind::Panic(expr) };
                Ok(Stmt { kind, span })
            }
            TokenKind::Importiruy => {
                self.bump();
                let p = match self.peek_kind().clone() {
                    TokenKind::String(s) => { self.bump(); s }
                    TokenKind::Ident(_) => self.consume_ident("После ИМПОРТИРУЙ жду путь модуля")?,
                    _ => return Err(FuckLangError::parse(self.peek().span.clone(), "После ИМПОРТИРУЙ жду строку-путь типа \"mod.fuck\" или имя модуля, долбоёб")),
                };
                self.eat_semi();
                Ok(Stmt { kind: StmtKind::Import { path: p }, span })
            }
            TokenKind::Eksportiruy => {
                self.bump();
                let item = self.parse_stmt()?;
                Ok(Stmt { kind: StmtKind::Export { item: Box::new(item) }, span })
            }
            TokenKind::Struktura => self.parse_struct(),
            TokenKind::Perechislenie => self.parse_enum(),
            TokenKind::Tip => {
                self.bump();
                let name = self.consume_ident("После ТИП жду имя")?;
                self.consume(&TokenKind::Assign, "После имени типа жду '='")?;
                let target = self.consume_ident("После '=' в ТИП жду имя целевого типа")?;
                self.eat_semi();
                Ok(Stmt { kind: StmtKind::TypeAlias { name, target }, span })
            }
            TokenKind::LBrace => {
                let block = self.parse_block()?;
                Ok(Stmt { kind: StmtKind::Block(block), span })
            }
            _ => {
                let expr = self.parse_expr()?;
                // assignment: IDENT = expr  or  obj[index] = expr
                if matches!(self.peek_kind(), TokenKind::Assign) {
                    self.bump();
                    let value = self.parse_expr()?;
                    self.eat_semi();
                    match expr.kind {
                        ExprKind::Ident(name) => Ok(Stmt { kind: StmtKind::Assign { name, value }, span }),
                        ExprKind::Index { object, index } => Ok(Stmt { kind: StmtKind::IndexAssign { object: *object, index: *index, value }, span }),
                        ExprKind::Member { object, field } => Ok(Stmt { kind: StmtKind::MemberAssign { object: *object, field, value }, span }),
                        _ => Err(FuckLangError::parse(span, "Слева от '=' должна быть переменная, элемент массива или поле структуры, долбоёб")),
                    }
                } else {
                    self.eat_semi();
                    Ok(Stmt { kind: StmtKind::Expr(expr), span })
                }
            }
        }
    }

    fn parse_var_decl(&mut self, is_const: bool) -> Result<Stmt> {
        let span = self.peek().span.clone();
        self.bump(); // БЛЯТЬ / КОНСТАНТА
        let name = self.consume_ident("После объявления жду имя переменной")?;
        self.consume(&TokenKind::Assign, "После имени переменной жду '='")?;
        let value = self.parse_expr()?;
        self.eat_semi();
        let kind = if is_const { StmtKind::ConstDecl { name, value } } else { StmtKind::VarDecl { name, value } };
        Ok(Stmt { kind, span })
    }

    fn parse_block(&mut self) -> Result<Vec<Stmt>> {
        self.consume(&TokenKind::LBrace, "Жду '{' для блока")?;
        let mut stmts = Vec::new();
        while !matches!(self.peek_kind(), TokenKind::RBrace | TokenKind::Eof) {
            stmts.push(self.parse_stmt()?);
        }
        self.consume(&TokenKind::RBrace, "Жду '}' в конце блока")?;
        Ok(stmts)
    }

    fn parse_if(&mut self) -> Result<Stmt> {
        let span = self.peek().span.clone();
        self.bump(); // ЕСЛИ
        self.consume(&TokenKind::LParen, "После ЕСЛИ жду '('")?;
        let cond = self.parse_expr()?;
        self.consume(&TokenKind::RParen, "После условия ЕСЛИ жду ')'")?;
        if matches!(self.peek_kind(), TokenKind::Poshlo) { self.bump(); } // optional ПОШЛО
        let then_block = self.parse_block()?;
        let else_branch = if matches!(self.peek_kind(), TokenKind::Inache | TokenKind::Huynya) {
            self.bump();
            if matches!(self.peek_kind(), TokenKind::Esli) {
                Some(ElseBranch::ElseIf(Box::new(self.parse_if()?)))
            } else {
                if matches!(self.peek_kind(), TokenKind::Poshlo) { self.bump(); }
                Some(ElseBranch::Else(self.parse_block()?))
            }
        } else { None };
        Ok(Stmt { kind: StmtKind::If { cond, then_block, else_branch }, span })
    }

    fn parse_while(&mut self) -> Result<Stmt> {
        let span = self.peek().span.clone();
        self.bump();
        self.consume(&TokenKind::LParen, "После ПОКА жду '('")?;
        let cond = self.parse_expr()?;
        self.consume(&TokenKind::RParen, "После условия ПОКА жду ')'")?;
        let body = self.parse_block()?;
        Ok(Stmt { kind: StmtKind::While { cond, body }, span })
    }

    fn parse_do_until(&mut self) -> Result<Stmt> {
        let span = self.peek().span.clone();
        self.bump(); // ДОЕБИСЬ
        let body = self.parse_block()?;
        self.consume(&TokenKind::Poka, "После блока ДОЕБИСЬ жду ПОКА (условие)")?;
        self.consume(&TokenKind::LParen, "После ПОКА жду '('")?;
        let cond = self.parse_expr()?;
        self.consume(&TokenKind::RParen, "После условия жду ')'")?;
        self.eat_semi();
        Ok(Stmt { kind: StmtKind::DoUntil { body, cond }, span })
    }

    fn parse_for(&mut self) -> Result<Stmt> {
        let span = self.peek().span.clone();
        self.bump(); // ДЛЯ
        self.consume(&TokenKind::LParen, "После ДЛЯ жду '('")?;
        let name = self.consume_ident("ДЛЯ ждёт имя переменной перебора")?;
        // accept ':' or 'В' as 'in' - simple: require colon or ident 'В' not a keyword; use Colon
        if matches!(self.peek_kind(), TokenKind::Colon) { self.bump(); }
        else { return Err(FuckLangError::parse(self.peek().span.clone(), "В ДЛЯ после имени жду ':' (пример: ДЛЯ (x: список))")); }
        let iter = self.parse_expr()?;
        self.consume(&TokenKind::RParen, "После ДЛЯ жду ')'")?;
        let body = self.parse_block()?;
        Ok(Stmt { kind: StmtKind::For { name, iter, body }, span })
    }

    fn parse_func(&mut self) -> Result<Stmt> {
        let span = self.peek().span.clone();
        self.bump(); // ФУНКЦИЯ
        let name = self.consume_ident("После ФУНКЦИЯ жду имя")?;
        self.consume(&TokenKind::LParen, "После имени функции жду '('")?;
        let mut params = Vec::new();
        if !matches!(self.peek_kind(), TokenKind::RParen) {
            loop {
                params.push(self.consume_ident("Жду имя параметра")?);
                if !matches!(self.peek_kind(), TokenKind::Comma) { break; }
                self.bump();
            }
        }
        self.consume(&TokenKind::RParen, "После параметров жду ')'")?;
        let body = self.parse_block()?;
        Ok(Stmt { kind: StmtKind::FuncDecl { name, params, body }, span })
    }

    fn parse_try(&mut self) -> Result<Stmt> {
        let span = self.peek().span.clone();
        self.bump(); // ПОПРОБУЙ
        let body = self.parse_block()?;
        // ОШИБКА or ПОЙМАЛ
        let (catch_name, catch_body) = if matches!(self.peek_kind(), TokenKind::Oshibka | TokenKind::Poymal) {
            self.bump();
            let name = if matches!(self.peek_kind(), TokenKind::LParen) {
                self.bump();
                let n = self.consume_ident("Жду имя переменной ошибки")?;
                self.consume(&TokenKind::RParen, "Жду ')' после имени ошибки")?;
                Some(n)
            } else { None };
            (name, self.parse_block()?)
        } else {
            (None, Vec::new())
        };
        Ok(Stmt { kind: StmtKind::Try { body, catch_name, catch_body }, span })
    }

    fn parse_struct(&mut self) -> Result<Stmt> {
        let span = self.peek().span.clone();
        self.bump();
        let name = self.consume_ident("После СТРУКТУРА жду имя")?;
        self.consume(&TokenKind::LBrace, "После имени структуры жду '{'")?;
        let mut fields = Vec::new();
        while !matches!(self.peek_kind(), TokenKind::RBrace | TokenKind::Eof) {
            fields.push(self.consume_ident("Жду имя поля структуры")?);
            if matches!(self.peek_kind(), TokenKind::Comma | TokenKind::Semicolon) { self.bump(); }
        }
        self.consume(&TokenKind::RBrace, "Жду '}' в конце структуры")?;
        Ok(Stmt { kind: StmtKind::StructDecl { name, fields }, span })
    }

    fn parse_enum(&mut self) -> Result<Stmt> {
        let span = self.peek().span.clone();
        self.bump();
        let name = self.consume_ident("После ПЕРЕЧИСЛЕНИЕ жду имя")?;
        self.consume(&TokenKind::LBrace, "После имени перечисления жду '{'")?;
        let mut variants = Vec::new();
        while !matches!(self.peek_kind(), TokenKind::RBrace | TokenKind::Eof) {
            variants.push(self.consume_ident("Жду имя варианта")?);
            if matches!(self.peek_kind(), TokenKind::Comma | TokenKind::Semicolon) { self.bump(); }
        }
        self.consume(&TokenKind::RBrace, "Жду '}' в конце перечисления")?;
        Ok(Stmt { kind: StmtKind::EnumDecl { name, variants }, span })
    }

    // --- expressions (precedence climbing) ---
    fn parse_expr(&mut self) -> Result<Expr> { self.parse_or() }

    fn parse_or(&mut self) -> Result<Expr> {
        let mut left = self.parse_and()?;
        while matches!(self.peek_kind(), TokenKind::OrOr) {
            let op_span = self.peek().span.clone(); self.bump();
            let right = self.parse_and()?;
            left = Expr { span: op_span, kind: ExprKind::Binary { left: Box::new(left), op: BinaryOp::Or, right: Box::new(right) } };
        }
        Ok(left)
    }

    fn parse_and(&mut self) -> Result<Expr> {
        let mut left = self.parse_equality()?;
        while matches!(self.peek_kind(), TokenKind::AndAnd) {
            let op_span = self.peek().span.clone(); self.bump();
            let right = self.parse_equality()?;
            left = Expr { span: op_span, kind: ExprKind::Binary { left: Box::new(left), op: BinaryOp::And, right: Box::new(right) } };
        }
        Ok(left)
    }

    fn parse_equality(&mut self) -> Result<Expr> {
        let mut left = self.parse_cmp()?;
        loop {
            let op = match self.peek_kind() {
                TokenKind::EqEq => BinaryOp::Eq,
                TokenKind::BangEq => BinaryOp::NotEq,
                _ => break,
            };
            let op_span = self.peek().span.clone(); self.bump();
            let right = self.parse_cmp()?;
            left = Expr { span: op_span, kind: ExprKind::Binary { left: Box::new(left), op, right: Box::new(right) } };
        }
        Ok(left)
    }

    fn parse_cmp(&mut self) -> Result<Expr> {
        let mut left = self.parse_term()?;
        loop {
            let op = match self.peek_kind() {
                TokenKind::Lt => BinaryOp::Lt,
                TokenKind::LtEq => BinaryOp::LtEq,
                TokenKind::Gt => BinaryOp::Gt,
                TokenKind::GtEq => BinaryOp::GtEq,
                _ => break,
            };
            let op_span = self.peek().span.clone(); self.bump();
            let right = self.parse_term()?;
            left = Expr { span: op_span, kind: ExprKind::Binary { left: Box::new(left), op, right: Box::new(right) } };
        }
        Ok(left)
    }

    fn parse_term(&mut self) -> Result<Expr> {
        let mut left = self.parse_factor()?;
        loop {
            let op = match self.peek_kind() {
                TokenKind::Plus => BinaryOp::Add,
                TokenKind::Minus => BinaryOp::Sub,
                _ => break,
            };
            let op_span = self.peek().span.clone(); self.bump();
            let right = self.parse_factor()?;
            left = Expr { span: op_span, kind: ExprKind::Binary { left: Box::new(left), op, right: Box::new(right) } };
        }
        Ok(left)
    }

    fn parse_factor(&mut self) -> Result<Expr> {
        let mut left = self.parse_unary()?;
        loop {
            let op = match self.peek_kind() {
                TokenKind::Star => BinaryOp::Mul,
                TokenKind::Slash => BinaryOp::Div,
                TokenKind::Percent => BinaryOp::Mod,
                _ => break,
            };
            let op_span = self.peek().span.clone(); self.bump();
            let right = self.parse_unary()?;
            left = Expr { span: op_span, kind: ExprKind::Binary { left: Box::new(left), op, right: Box::new(right) } };
        }
        Ok(left)
    }

    fn parse_unary(&mut self) -> Result<Expr> {
        match self.peek_kind() {
            TokenKind::Bang => {
                let span = self.peek().span.clone(); self.bump();
                let expr = self.parse_unary()?;
                Ok(Expr { span, kind: ExprKind::Unary { op: UnaryOp::Not, expr: Box::new(expr) } })
            }
            TokenKind::Minus => {
                let span = self.peek().span.clone(); self.bump();
                let expr = self.parse_unary()?;
                Ok(Expr { span, kind: ExprKind::Unary { op: UnaryOp::Neg, expr: Box::new(expr) } })
            }
            _ => self.parse_call(),
        }
    }

    fn parse_call(&mut self) -> Result<Expr> {
        // support ВЫЗОВИ name(args) as expression
        if matches!(self.peek_kind(), TokenKind::Vyzovi) {
            let span = self.peek().span.clone();
            self.bump();
            let callee_name = self.consume_ident("После ВЫЗОВИ жду имя функции")?;
            let callee_span = self.prev().span.clone();
            self.consume(&TokenKind::LParen, "После имени функции жду '('")?;
            let mut args = Vec::new();
            if !matches!(self.peek_kind(), TokenKind::RParen) {
                loop {
                    args.push(self.parse_expr()?);
                    if !matches!(self.peek_kind(), TokenKind::Comma) { break; }
                    self.bump();
                }
            }
            self.consume(&TokenKind::RParen, "Жду ')' после аргументов")?;
            let callee = Expr { span: callee_span, kind: ExprKind::Ident(callee_name) };
            return Ok(Expr { span, kind: ExprKind::Call { callee: Box::new(callee), args } });
        }

        let mut expr = self.parse_primary()?;
        loop {
            if matches!(self.peek_kind(), TokenKind::LParen) {
                let span = self.peek().span.clone();
                self.bump(); // (
                let mut args = Vec::new();
                if !matches!(self.peek_kind(), TokenKind::RParen) {
                    loop {
                        args.push(self.parse_expr()?);
                        if !matches!(self.peek_kind(), TokenKind::Comma) { break; }
                        self.bump();
                    }
                }
                self.consume(&TokenKind::RParen, "Жду ')' после аргументов вызова")?;
                expr = Expr { span, kind: ExprKind::Call { callee: Box::new(expr), args } };
                continue;
            }
            if matches!(self.peek_kind(), TokenKind::LBracket) {
                let span = self.peek().span.clone();
                self.bump(); // [
                let index = self.parse_expr()?;
                self.consume(&TokenKind::RBracket, "Жду ']' после индекса")?;
                expr = Expr { span, kind: ExprKind::Index { object: Box::new(expr), index: Box::new(index) } };
                continue;
            }
            if matches!(self.peek_kind(), TokenKind::Dot) {
                let span = self.peek().span.clone();
                self.bump(); // .
                let field = self.consume_ident("После '.' жду имя поля")?;
                expr = Expr { span, kind: ExprKind::Member { object: Box::new(expr), field } };
                continue;
            }
            break;
        }
        Ok(expr)
    }

    fn parse_primary(&mut self) -> Result<Expr> {
        let tok = self.peek().clone();
        let span = tok.span.clone();
        match tok.kind {
            TokenKind::Int(v) => { self.bump(); Ok(Expr { span, kind: ExprKind::Literal(Literal::Int(v)) }) }
            TokenKind::Float(v) => { self.bump(); Ok(Expr { span, kind: ExprKind::Literal(Literal::Float(v)) }) }
            TokenKind::String(s) => { self.bump(); Ok(Expr { span, kind: ExprKind::Literal(Literal::String(s)) }) }
            TokenKind::Ebat => { self.bump(); Ok(Expr { span, kind: ExprKind::Literal(Literal::Bool(true)) }) }
            TokenKind::Huy => { self.bump(); Ok(Expr { span, kind: ExprKind::Literal(Literal::Bool(false)) }) }
            TokenKind::Nihuya => { self.bump(); Ok(Expr { span, kind: ExprKind::Literal(Literal::Nil) }) }
            TokenKind::Huynya => { self.bump(); Ok(Expr { span, kind: ExprKind::Literal(Literal::Nil) }) }
            TokenKind::Ident(name) => { self.bump(); Ok(Expr { span, kind: ExprKind::Ident(name) }) }
            TokenKind::LParen => {
                self.bump();
                let expr = self.parse_expr()?;
                self.consume(&TokenKind::RParen, "Жду ')' после выражения")?;
                Ok(Expr { span, kind: ExprKind::Grouping(Box::new(expr)) })
            }
            TokenKind::LBracket => {
                self.bump();
                let mut items = Vec::new();
                if !matches!(self.peek_kind(), TokenKind::RBracket) {
                    loop {
                        items.push(self.parse_expr()?);
                        if !matches!(self.peek_kind(), TokenKind::Comma) { break; }
                        self.bump();
                    }
                }
                self.consume(&TokenKind::RBracket, "Жду ']' в конце массива")?;
                Ok(Expr { span, kind: ExprKind::Array(items) })
            }
            _ => Err(FuckLangError::parse(span, format!("Ожидал выражение, а получил {:?}. {}", tok.kind, Self::friendly_hint(&tok.kind, None)))),
        }
    }
}
