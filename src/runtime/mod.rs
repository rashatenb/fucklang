use crate::ast::{BinaryOp, Expr, ExprKind, Literal, Program, Stmt, StmtKind, UnaryOp, ElseBranch};
use crate::error::{FuckLangError, Result, Span};
use std::collections::HashMap;
use std::fmt;
use std::io::{self, Write};

#[derive(Debug, Clone, PartialEq)]
pub enum Value {
    Int(i64),
    Float(f64),
    String(String),
    Bool(bool),
    Nil,
    Function { name: String, params: Vec<String>, body: Vec<Stmt> },
    Native(String),
}

impl Value {
    pub fn type_name(&self) -> &'static str {
        match self {
            Value::Int(_) => "целое",
            Value::Float(_) => "дробное",
            Value::String(_) => "строка",
            Value::Bool(_) => "булево",
            Value::Nil => "нихуя",
            Value::Function { .. } => "функция",
            Value::Native(_) => "нативная_функция",
        }
    }
    pub fn as_bool(&self) -> bool {
        match self {
            Value::Bool(b) => *b,
            Value::Nil => false,
            Value::Int(n) => *n != 0,
            Value::Float(n) => *n != 0.0,
            Value::String(s) => !s.is_empty(),
            Value::Function { .. } | Value::Native(_) => true,
        }
    }
}

impl fmt::Display for Value {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Value::Int(n) => write!(f, "{n}"),
            Value::Float(n) => {
                if n.fract() == 0.0 { write!(f, "{n:.1}") } else { write!(f, "{n}") }
            }
            Value::String(s) => write!(f, "{s}"),
            Value::Bool(true) => write!(f, "ЕБАТЬ"),
            Value::Bool(false) => write!(f, "ХУЙ"),
            Value::Nil => write!(f, "НИХУЯ"),
            Value::Function { name, .. } => write!(f, "<функция {name}>"),
            Value::Native(name) => write!(f, "<нативная {name}>"),
        }
    }
}

#[derive(Debug, Clone)]
struct Env {
    vars: HashMap<String, Value>,
    consts: std::collections::HashSet<String>,
    parent: Option<Box<Env>>,
}

impl Env {
    fn new() -> Self { Self { vars: HashMap::new(), consts: std::collections::HashSet::new(), parent: None } }
    fn with_parent(parent: Env) -> Self { Self { vars: HashMap::new(), consts: std::collections::HashSet::new(), parent: Some(Box::new(parent)) } }
    fn get(&self, name: &str) -> Option<Value> {
        if let Some(v) = self.vars.get(name) { Some(v.clone()) }
        else if let Some(p) = &self.parent { p.get(name) }
        else { None }
    }
    fn set_local(&mut self, name: String, value: Value) { self.vars.insert(name, value); }
    fn set_const(&mut self, name: String, value: Value) { self.consts.insert(name.clone()); self.vars.insert(name, value); }
    fn assign(&mut self, name: &str, value: Value) -> bool {
        if self.consts.contains(name) { return false; } // caller handles error
        if self.vars.contains_key(name) { self.vars.insert(name.to_string(), value); return true; }
        if let Some(p) = &mut self.parent { return p.assign(name, value); }
        false
    }
    fn is_const(&self, name: &str) -> bool {
        if self.consts.contains(name) { return true; }
        if let Some(p) = &self.parent { return p.is_const(name); }
        false
    }
    fn delete(&mut self, name: &str) -> bool {
        if self.vars.remove(name).is_some() { self.consts.remove(name); return true; }
        if let Some(p) = &mut self.parent { return p.delete(name); }
        false
    }
    fn define(&mut self, name: String, value: Value) { self.vars.insert(name, value); }
}

#[derive(Debug)]
enum Flow {
    None,
    Return(Value),
    Break,
    Continue,
    Throw(Value),
}

pub struct Interpreter {
    env: Env,
}

impl Default for Interpreter { fn default() -> Self { Self::new() } }

impl Interpreter {
    pub fn new() -> Self {
        let mut env = Env::new();
        crate::stdlib::register(&mut EnvShim(&mut env));
        Self { env }
    }

    pub fn run(&mut self, program: &Program) -> Result<()> {
        for stmt in &program.items {
            match self.exec_stmt(stmt)? {
                Flow::None => {}
                Flow::Return(_) => return Err(FuckLangError::runtime(stmt.span.clone(), "ВЕРНИ вне функции — ты ебанулся?")),
                Flow::Break => return Err(FuckLangError::runtime(stmt.span.clone(), "ПРЕРВИ вне цикла — куда прерывать-то, блядь?")),
                Flow::Continue => return Err(FuckLangError::runtime(stmt.span.clone(), "ПРОДОЛЖАЙ вне цикла — продолжать нечего")),
                Flow::Throw(v) => return Err(FuckLangError::runtime(stmt.span.clone(), format!("Непойманный ПРОВАЛ: {v}"))),
            }
        }
        Ok(())
    }

    fn exec_block(&mut self, stmts: &[Stmt]) -> Result<Flow> {
        for s in stmts {
            let f = self.exec_stmt(s)?;
            match f { Flow::None => {} , other => return Ok(other) }
        }
        Ok(Flow::None)
    }

    fn exec_stmt(&mut self, stmt: &Stmt) -> Result<Flow> {
        match &stmt.kind {
            StmtKind::VarDecl { name, value } => {
                let v = self.eval_expr(value)?;
                self.env.define(name.clone(), v);
                Ok(Flow::None)
            }
            StmtKind::ConstDecl { name, value } => {
                let v = self.eval_expr(value)?;
                self.env.set_const(name.clone(), v);
                Ok(Flow::None)
            }
            StmtKind::Assign { name, value } => {
                let v = self.eval_expr(value)?;
                if self.env.is_const(name) {
                    return Err(FuckLangError::runtime(stmt.span.clone(), format!("Константу '{name}' трогать нельзя, она не твоя")));
                }
                if !self.env.assign(name, v.clone()) {
                    // implicit declare in loose mode? No, be strict-ish: error.
                    return Err(FuckLangError::runtime(stmt.span.clone(), format!("Переменная '{name}' не объявлена. Сначала БЛЯТЬ {name} = ...")));
                }
                Ok(Flow::None)
            }
            StmtKind::Delete(name) => {
                if !self.env.delete(name) {
                    return Err(FuckLangError::runtime(stmt.span.clone(), format!("Нечего удалять: '{name}' не существует, НАХУЙ уже")));
                }
                Ok(Flow::None)
            }
            StmtKind::Expr(e) => { self.eval_expr(e)?; Ok(Flow::None) }
            StmtKind::Print(e) | StmtKind::Show(e) => {
                let v = self.eval_expr(e)?;
                println!("{v}");
                Ok(Flow::None)
            }
            StmtKind::Printf { format, args } => {
                let fmt_val = self.eval_expr(format)?;
                let fmt_str = match fmt_val { Value::String(s) => s, other => other.to_string() };
                let mut out = String::new();
                let mut arg_i = 0;
                let mut chars = fmt_str.chars().peekable();
                while let Some(c) = chars.next() {
                    if c == '{' && chars.peek() == Some(&'}') {
                        chars.next();
                        if arg_i < args.len() { out.push_str(&self.eval_expr(&args[arg_i])?.to_string()); arg_i += 1; }
                        else { out.push_str("{}"); }
                    } else { out.push(c); }
                }
                println!("{out}");
                Ok(Flow::None)
            }
            StmtKind::Ask { name, prompt } => {
                if let Some(p) = prompt {
                    let pv = self.eval_expr(p)?;
                    print!("{pv}");
                    io::stdout().flush().ok();
                }
                let mut line = String::new();
                io::stdin().read_line(&mut line).map_err(|e| FuckLangError::runtime(stmt.span.clone(), format!("Не смог прочитать ввод: {e}")))?;
                let line = line.trim_end_matches(['\n', '\r']).to_string();
                self.env.define(name.clone(), Value::String(line));
                Ok(Flow::None)
            }
            StmtKind::If { cond, then_block, else_branch } => {
                if self.eval_expr(cond)?.as_bool() {
                    return self.exec_block(then_block);
                }
                if let Some(eb) = else_branch {
                    return self.exec_else(eb);
                }
                Ok(Flow::None)
            }
            StmtKind::While { cond, body } => {
                loop {
                    if !self.eval_expr(cond)?.as_bool() { break; }
                    match self.exec_block(body)? {
                        Flow::None => {}
                        Flow::Break => break,
                        Flow::Continue => continue,
                        other => return Ok(other),
                    }
                }
                Ok(Flow::None)
            }
            StmtKind::DoUntil { body, cond } => {
                loop {
                    match self.exec_block(body)? {
                        Flow::None => {}
                        Flow::Break => break,
                        Flow::Continue => {}
                        other => return Ok(other),
                    }
                    // ДОЕБИСЬ ПОКА (cond) - loop while cond is true? or until? 
                    // "do until" / "post-condition" - common: repeat until cond => while !cond. But name ДОЕБИСЬ...ПОКА reads like do...while.
                    // We'll treat as: do body while (cond is true).
                    if !self.eval_expr(cond)?.as_bool() { break; }
                }
                Ok(Flow::None)
            }
            StmtKind::For { name, iter, body } => {
                let itv = self.eval_expr(iter)?;
                let items: Vec<Value> = match itv {
                    Value::String(s) => s.chars().map(|c| Value::String(c.to_string())).collect(),
                    Value::Int(n) if n >= 0 => (0..n).map(Value::Int).collect(),
                    other => return Err(FuckLangError::runtime(stmt.span.clone(), format!("ДЛЯ не умеет перебирать {}, дай строку или целое число", other.type_name()))),
                };
                for item in items {
                    self.env.define(name.clone(), item);
                    match self.exec_block(body)? {
                        Flow::None => {}
                        Flow::Break => break,
                        Flow::Continue => continue,
                        other => return Ok(other),
                    }
                }
                Ok(Flow::None)
            }
            StmtKind::Break => Ok(Flow::Break),
            StmtKind::Continue => Ok(Flow::Continue),
            StmtKind::FuncDecl { name, params, body } => {
                self.env.define(name.clone(), Value::Function { name: name.clone(), params: params.clone(), body: body.clone() });
                Ok(Flow::None)
            }
            StmtKind::Return(opt) => {
                let v = if let Some(e) = opt { self.eval_expr(e)? } else { Value::Nil };
                Ok(Flow::Return(v))
            }
            StmtKind::Try { body, catch_name, catch_body } => {
                let result = self.exec_block(body);
                match result {
                    Ok(Flow::Throw(v)) => {
                        if let Some(n) = catch_name { self.env.define(n.clone(), v); }
                        self.exec_block(catch_body)
                    }
                    Err(e @ FuckLangError::Runtime { .. }) => {
                        let msg = e.to_string();
                        if let Some(n) = catch_name { self.env.define(n.clone(), Value::String(msg)); }
                        self.exec_block(catch_body)
                    }
                    other => other,
                }
            }
            StmtKind::Throw(e) => {
                let v = self.eval_expr(e)?;
                Ok(Flow::Throw(v))
            }
            StmtKind::Panic(e) => {
                let v = self.eval_expr(e)?;
                Err(FuckLangError::runtime(stmt.span.clone(), format!("ПАНИКА: {v}")))
            }
            StmtKind::Import { path } => {
                Err(FuckLangError::runtime(stmt.span.clone(), format!("ИМПОРТИРУЙ '{path}' пока не реализован в MVP, потерпи")))
            }
            StmtKind::Export { item } => self.exec_stmt(item),
            StmtKind::StructDecl { name, .. } | StmtKind::EnumDecl { name, .. } | StmtKind::TypeAlias { name, .. } => {
                // MVP: register as Nil placeholder so name exists
                self.env.define(name.clone(), Value::Nil);
                Ok(Flow::None)
            }
            StmtKind::Block(stmts) => self.exec_block(stmts),
        }
    }

    fn exec_else(&mut self, eb: &ElseBranch) -> Result<Flow> {
        match eb {
            ElseBranch::Else(stmts) => self.exec_block(stmts),
            ElseBranch::ElseIf(stmt) => self.exec_stmt(stmt),
        }
    }

    fn eval_expr(&mut self, expr: &Expr) -> Result<Value> {
        match &expr.kind {
            ExprKind::Literal(l) => Ok(match l {
                Literal::Int(n) => Value::Int(*n),
                Literal::Float(n) => Value::Float(*n),
                Literal::String(s) => Value::String(s.clone()),
                Literal::Bool(b) => Value::Bool(*b),
                Literal::Nil => Value::Nil,
            }),
            ExprKind::Ident(name) => self.env.get(name).ok_or_else(|| {
                FuckLangError::runtime(expr.span.clone(), format!("Переменная '{name}' не найдена. Ты её вообще объявлял, умник?"))
            }),
            ExprKind::Grouping(inner) => self.eval_expr(inner),
            ExprKind::Unary { op, expr: inner } => {
                let v = self.eval_expr(inner)?;
                match op {
                    UnaryOp::Neg => match v {
                        Value::Int(n) => Ok(Value::Int(-n)),
                        Value::Float(n) => Ok(Value::Float(-n)),
                        _ => Err(FuckLangError::runtime(expr.span.clone(), format!("Унарный минус не для типа {}", v.type_name()))),
                    },
                    UnaryOp::Not => Ok(Value::Bool(!v.as_bool())),
                }
            }
            ExprKind::Binary { left, op, right } => self.eval_binary(expr.span.clone(), left, op, right),
            ExprKind::Call { callee, args } => self.eval_call(expr.span.clone(), callee, args),
        }
    }

    fn eval_binary(&mut self, span: Span, left: &Expr, op: &BinaryOp, right: &Expr) -> Result<Value> {
        // short-circuit
        if matches!(op, BinaryOp::And) {
            let l = self.eval_expr(left)?;
            return Ok(if !l.as_bool() { Value::Bool(false) } else { Value::Bool(self.eval_expr(right)?.as_bool()) });
        }
        if matches!(op, BinaryOp::Or) {
            let l = self.eval_expr(left)?;
            return Ok(if l.as_bool() { Value::Bool(true) } else { Value::Bool(self.eval_expr(right)?.as_bool()) });
        }
        let l = self.eval_expr(left)?;
        let r = self.eval_expr(right)?;
        match op {
            BinaryOp::Add => match (&l, &r) {
                (Value::Int(a), Value::Int(b)) => Ok(Value::Int(a + b)),
                (Value::Float(a), Value::Float(b)) => Ok(Value::Float(a + b)),
                (Value::Int(a), Value::Float(b)) => Ok(Value::Float(*a as f64 + b)),
                (Value::Float(a), Value::Int(b)) => Ok(Value::Float(a + *b as f64)),
                (Value::String(a), Value::String(b)) => Ok(Value::String(format!("{a}{b}"))),
                (Value::String(a), b) => Ok(Value::String(format!("{a}{b}"))),
                (a, Value::String(b)) => Ok(Value::String(format!("{a}{b}"))),
                _ => Err(FuckLangError::runtime(span, format!("Нельзя сложить {} и {}", l.type_name(), r.type_name()))),
            },
            BinaryOp::Sub => num_bin(span, &l, &r, |a,b| a-b, |a,b| a-b),
            BinaryOp::Mul => num_bin(span, &l, &r, |a,b| a*b, |a,b| a*b),
            BinaryOp::Div => match (&l, &r) {
                (Value::Int(_), Value::Int(0)) => Err(FuckLangError::runtime(span, "Деление на ноль. Математику в школе учил, долбоёб?")),
                _ => num_bin(span, &l, &r, |a,b| a/b, |a,b| a/b),
            },
            BinaryOp::Mod => match (&l, &r) {
                (Value::Int(_), Value::Int(0)) => Err(FuckLangError::runtime(span, "Модуль на ноль — хуйня идея")),
                (Value::Int(a), Value::Int(b)) => Ok(Value::Int(a % b)),
                _ => Err(FuckLangError::runtime(span, format!("% только для целых, а у тебя {} и {}", l.type_name(), r.type_name()))),
            },
            BinaryOp::Eq => Ok(Value::Bool(values_equal(&l, &r))),
            BinaryOp::NotEq => Ok(Value::Bool(!values_equal(&l, &r))),
            BinaryOp::Lt => cmp_bin(span, &l, &r, |a,b| a<b, |a,b| a<b),
            BinaryOp::LtEq => cmp_bin(span, &l, &r, |a,b| a<=b, |a,b| a<=b),
            BinaryOp::Gt => cmp_bin(span, &l, &r, |a,b| a>b, |a,b| a>b),
            BinaryOp::GtEq => cmp_bin(span, &l, &r, |a,b| a>=b, |a,b| a>=b),
            BinaryOp::And | BinaryOp::Or => unreachable!(),
        }
    }

    fn eval_call(&mut self, span: Span, callee: &str, args: &[Expr]) -> Result<Value> {
        // evaluate args first
        let mut argv = Vec::with_capacity(args.len());
        for a in args { argv.push(self.eval_expr(a)?); }

        // native
        if let Some(res) = crate::stdlib::call_native(callee, &argv, &span)? { return Ok(res); }

        let func = self.env.get(callee).ok_or_else(|| {
            FuckLangError::runtime(span.clone(), format!("Функция '{callee}' не найдена. Её нет, блядь."))
        })?;
        match func {
            Value::Function { params, body, .. } => {
                if params.len() != argv.len() {
                    return Err(FuckLangError::runtime(span, format!("Функция '{callee}' ждёт {} арг., а ты дал {}", params.len(), argv.len())));
                }
                // new env with closure-less lexical parent = current globals? Simple: chain to current env
                let parent = std::mem::replace(&mut self.env, Env::new());
                self.env = Env::with_parent(parent);
                for (p, v) in params.iter().zip(argv.into_iter()) { self.env.define(p.clone(), v); }
                let flow = self.exec_block(&body)?;
                // restore
                let child = std::mem::replace(&mut self.env, Env::new());
                self.env = *child.parent.unwrap();
                match flow {
                    Flow::Return(v) => Ok(v),
                    Flow::None => Ok(Value::Nil),
                    Flow::Break => Err(FuckLangError::runtime(span, "ПРЕРВИ вылетел из функции — хуёво написал")),
                    Flow::Continue => Err(FuckLangError::runtime(span, "ПРОДОЛЖАЙ вылетел из функции — хуёво написал")),
                    Flow::Throw(v) => Err(FuckLangError::runtime(span, format!("Непойманный ПРОВАЛ: {v}"))),
                }
            }
            Value::Native(name) => {
                // should have been handled above, but just in case
                if let Some(res) = crate::stdlib::call_native(&name, &argv, &span)? { Ok(res) }
                else { Err(FuckLangError::runtime(span, format!("Нативная '{name}' потерялась"))) }
            }
            _ => Err(FuckLangError::runtime(span, format!("'{callee}' — это {}, а не функция", func.type_name()))),
        }
    }
}

fn num_bin(span: Span, l: &Value, r: &Value, ii: fn(i64,i64)->i64, ff: fn(f64,f64)->f64) -> Result<Value> {
    match (l, r) {
        (Value::Int(a), Value::Int(b)) => Ok(Value::Int(ii(*a,*b))),
        (Value::Float(a), Value::Float(b)) => Ok(Value::Float(ff(*a,*b))),
        (Value::Int(a), Value::Float(b)) => Ok(Value::Float(ff(*a as f64, *b))),
        (Value::Float(a), Value::Int(b)) => Ok(Value::Float(ff(*a, *b as f64))),
        _ => Err(FuckLangError::runtime(span, format!("Арифметика не работает для {} и {}", l.type_name(), r.type_name()))),
    }
}

fn cmp_bin(span: Span, l: &Value, r: &Value, ii: fn(i64,i64)->bool, ff: fn(f64,f64)->bool) -> Result<Value> {
    match (l, r) {
        (Value::Int(a), Value::Int(b)) => Ok(Value::Bool(ii(*a,*b))),
        (Value::Float(a), Value::Float(b)) => Ok(Value::Bool(ff(*a,*b))),
        (Value::Int(a), Value::Float(b)) => Ok(Value::Bool(ff(*a as f64, *b))),
        (Value::Float(a), Value::Int(b)) => Ok(Value::Bool(ff(*a, *b as f64))),
        (Value::String(a), Value::String(b)) => {
            let ord = a.cmp(b);
            let res = if ii(0,1) && !ii(1,0) { ord.is_lt() }          // <
                else if ii(0,1) && ii(0,0) { ord.is_le() }              // <=
                else if ii(1,0) && !ii(0,1) { ord.is_gt() }             // >
                else if ii(1,0) && ii(0,0) { ord.is_ge() }              // >=
                else { false };
            Ok(Value::Bool(res))
        }
        _ => Err(FuckLangError::runtime(span, format!("Сравнение не работает для {} и {}", l.type_name(), r.type_name()))),
    }
}

fn values_equal(a: &Value, b: &Value) -> bool {
    match (a,b) {
        (Value::Int(a), Value::Int(b)) => a==b,
        (Value::Float(a), Value::Float(b)) => a==b,
        (Value::Int(a), Value::Float(b)) => (*a as f64)==*b,
        (Value::Float(a), Value::Int(b)) => *a==(*b as f64),
        (Value::String(a), Value::String(b)) => a==b,
        (Value::Bool(a), Value::Bool(b)) => a==b,
        (Value::Nil, Value::Nil) => true,
        _ => false,
    }
}

// Helper to let stdlib register into env without exposing Env internals publicly in a messy way
pub struct EnvShim<'a>(pub &'a mut Env);
impl<'a> EnvShim<'a> {
    pub fn define(&mut self, name: impl Into<String>, value: Value) {
        self.0.define(name.into(), value);
    }
}
