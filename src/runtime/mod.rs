use crate::ast::{BinaryOp, Expr, ExprKind, Literal, Program, Stmt, StmtKind, UnaryOp, ElseBranch};
use crate::error::{FuckLangError, Result, Span};
use std::collections::HashMap;
use std::rc::Rc;
use std::cell::RefCell;
use std::fmt;
use std::io::{self, Write};

#[derive(Debug, Clone, PartialEq)]
pub enum Value {
    Int(i64),
    Float(f64),
    String(String),
    Bool(bool),
    Nil,
    Array(Rc<RefCell<Vec<Value>>>),
    StructDef { name: String, fields: Vec<String> },
    StructInstance { name: String, fields: Rc<RefCell<HashMap<String, Value>>> },
    EnumDef { name: String, variants: Vec<String> },
    EnumVariant { enum_name: String, variant: String },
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
            Value::Array(_) => "массив",
            Value::StructDef { .. } => "структура",
            Value::StructInstance { .. } => "экземпляр_структуры",
            Value::EnumDef { .. } => "перечисление",
            Value::EnumVariant { .. } => "вариант_перечисления",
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
            Value::Array(a) => !a.borrow().is_empty(),
            Value::StructDef { .. } | Value::StructInstance { .. } | Value::EnumDef { .. } | Value::EnumVariant { .. } | Value::Function { .. } | Value::Native(_) => true,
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
            Value::Array(items) => {
                let items = items.borrow();
                write!(f, "[")?;
                for (i, v) in items.iter().enumerate() {
                    if i > 0 { write!(f, ", ")?; }
                    match v {
                        Value::String(s) => write!(f, "\"{s}\"")?,
                        other => write!(f, "{other}")?,
                    }
                }
                write!(f, "]")
            }
            Value::StructDef { name, .. } => write!(f, "<структура {name}>"),
            Value::StructInstance { name, fields } => {
                write!(f, "{name}{{")?;
                let fields = fields.borrow();
                let mut keys: Vec<_> = fields.keys().cloned().collect();
                keys.sort();
                for (i, k) in keys.iter().enumerate() {
                    if i > 0 { write!(f, ", ")?; }
                    let v = fields.get(k).unwrap();
                    match v {
                        Value::String(s) => write!(f, "{k}: \"{s}\"")?,
                        other => write!(f, "{k}: {other}")?,
                    }
                }
                write!(f, "}}")
            }
            Value::EnumDef { name, .. } => write!(f, "<перечисление {name}>"),
            Value::EnumVariant { enum_name, variant } => write!(f, "{enum_name}.{variant}"),
            Value::Function { name, .. } => write!(f, "<функция {name}>"),
            Value::Native(name) => write!(f, "<нативная {name}>"),
        }
    }
}

#[derive(Debug, Clone)]
pub(crate) struct Env {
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
    base_dir: std::path::PathBuf,
    call_args: Vec<Vec<Value>>,
}

impl Default for Interpreter { fn default() -> Self { Self::new() } }

impl Interpreter {
    pub fn new() -> Self {
        Self::with_base_dir(std::env::current_dir().unwrap_or_else(|_| std::path::PathBuf::from(".")))
    }

    pub fn with_base_dir(base_dir: std::path::PathBuf) -> Self {
        let mut env = Env::new();
        crate::stdlib::register(&mut EnvShim(&mut env));
        Self { env, base_dir, call_args: Vec::new() }
    }

    pub fn run(&mut self, program: &Program) -> Result<()> {
        let mut loading = std::collections::HashSet::new();
        self.run_with_loader(program, &mut loading)
    }

    pub fn eval_expr_public(&mut self, expr: &Expr) -> Result<Value> {
        self.eval_expr(expr)
    }

    pub fn run_with_loader(&mut self, program: &Program, loading: &mut std::collections::HashSet<std::path::PathBuf>) -> Result<()> {
        for stmt in &program.items {
            match self.exec_stmt(stmt, loading)? {
                Flow::None => {}
                Flow::Return(_) => return Err(FuckLangError::runtime(stmt.span.clone(), "ВЕРНИ вне функции — ты ебанулся?")),
                Flow::Break => return Err(FuckLangError::runtime(stmt.span.clone(), "ПРЕРВИ вне цикла — куда прерывать-то, блядь?")),
                Flow::Continue => return Err(FuckLangError::runtime(stmt.span.clone(), "ПРОДОЛЖАЙ вне цикла — продолжать нечего")),
                Flow::Throw(v) => return Err(FuckLangError::runtime(stmt.span.clone(), format!("Непойманный ПРОВАЛ: {v}"))),
            }
        }
        Ok(())
    }

    fn exec_block(&mut self, stmts: &[Stmt], loading: &mut std::collections::HashSet<std::path::PathBuf>) -> Result<Flow> {
        for s in stmts {
            let f = self.exec_stmt(s, loading)?;
            match f { Flow::None => {} , other => return Ok(other) }
        }
        Ok(Flow::None)
    }

    fn exec_stmt(&mut self, stmt: &Stmt, loading: &mut std::collections::HashSet<std::path::PathBuf>) -> Result<Flow> {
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
                    return Err(FuckLangError::runtime(stmt.span.clone(), format!("Переменная '{name}' не объявлена. Сначала БЛЯТЬ {name} = ...")));
                }
                Ok(Flow::None)
            }
            StmtKind::IndexAssign { object, index, value } => {
                let obj = self.eval_expr(object)?;
                let idx = self.eval_expr(index)?;
                let val = self.eval_expr(value)?;
                match obj {
                    Value::Array(arr) => {
                        let i = Self::index_to_usize(&idx, &stmt.span)?;
                        let mut arr = arr.borrow_mut();
                        if i >= arr.len() {
                            return Err(FuckLangError::runtime(stmt.span.clone(), format!("Индекс {i} вне массива, длина {}, долбоёб", arr.len())));
                        }
                        arr[i] = val;
                        Ok(Flow::None)
                    }
                    other => Err(FuckLangError::runtime(stmt.span.clone(), format!("Индексация присваивания только для массивов, а у тебя {}", other.type_name()))),
                }
            }
            StmtKind::MemberAssign { object, field, value } => {
                let obj = self.eval_expr(object)?;
                let val = self.eval_expr(value)?;
                match obj {
                    Value::StructInstance { name, fields } => {
                        let mut fields = fields.borrow_mut();
                        if !fields.contains_key(field) {
                            return Err(FuckLangError::runtime(stmt.span.clone(), format!("У структуры '{name}' нет поля '{field}', не выдумывай хуету")));
                        }
                        fields.insert(field.clone(), val);
                        Ok(Flow::None)
                    }
                    other => Err(FuckLangError::runtime(stmt.span.clone(), format!("Присваивание поля работает только для структур, а у тебя {}", other.type_name()))),
                }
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
                    return self.exec_block(then_block, loading);
                }
                if let Some(eb) = else_branch {
                    return self.exec_else(eb, loading);
                }
                Ok(Flow::None)
            }
            StmtKind::While { cond, body } => {
                loop {
                    if !self.eval_expr(cond)?.as_bool() { break; }
                    match self.exec_block(body, loading)? {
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
                    match self.exec_block(body, loading)? {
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
                    Value::Array(arr) => arr.borrow().clone(),
                    other => return Err(FuckLangError::runtime(stmt.span.clone(), format!("ДЛЯ не умеет перебирать {}, дай строку, число или массив", other.type_name()))),
                };
                for item in items {
                    self.env.define(name.clone(), item);
                    match self.exec_block(body, loading)? {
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
                let result = self.exec_block(body, loading);
                match result {
                    Ok(Flow::Throw(v)) => {
                        if let Some(n) = catch_name { self.env.define(n.clone(), v); }
                        self.exec_block(catch_body, loading)
                    }
                    Err(e @ FuckLangError::Runtime { .. }) => {
                        let msg = e.to_string();
                        if let Some(n) = catch_name { self.env.define(n.clone(), Value::String(msg)); }
                        self.exec_block(catch_body, loading)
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
                self.import_file(path, &stmt.span, loading)?;
                Ok(Flow::None)
            }
            StmtKind::Export { item } => self.exec_stmt(item, loading),
            StmtKind::StructDecl { name, fields } => {
                self.env.define(name.clone(), Value::StructDef { name: name.clone(), fields: fields.clone() });
                Ok(Flow::None)
            }
            StmtKind::EnumDecl { name, variants } => {
                self.env.define(name.clone(), Value::EnumDef { name: name.clone(), variants: variants.clone() });
                Ok(Flow::None)
            }
            StmtKind::TypeAlias { name, .. } => {
                self.env.define(name.clone(), Value::Nil);
                Ok(Flow::None)
            }
            StmtKind::Block(stmts) => self.exec_block(stmts, loading),
        }
    }

    fn exec_else(&mut self, eb: &ElseBranch, loading: &mut std::collections::HashSet<std::path::PathBuf>) -> Result<Flow> {
        match eb {
            ElseBranch::Else(stmts) => self.exec_block(stmts, loading),
            ElseBranch::ElseIf(stmt) => self.exec_stmt(stmt, loading),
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
            ExprKind::Ident(name) => {
                if name == "АРГУМЕНТЫ" {
                    let args = self.call_args.last().cloned().unwrap_or_default();
                    return Ok(Value::Array(Rc::new(RefCell::new(args))));
                }
                self.env.get(name).ok_or_else(|| {
                    FuckLangError::runtime(expr.span.clone(), format!("Переменная '{name}' не найдена. Ты её вообще объявлял, умник?"))
                })
            }
            ExprKind::Grouping(inner) => self.eval_expr(inner),
            ExprKind::Array(items) => {
                let mut out = Vec::with_capacity(items.len());
                for it in items { out.push(self.eval_expr(it)?); }
                Ok(Value::Array(Rc::new(RefCell::new(out))))
            }
            ExprKind::Index { object, index } => {
                let obj = self.eval_expr(object)?;
                let idx = self.eval_expr(index)?;
                match obj {
                    Value::Array(arr) => {
                        let i = Self::index_to_usize(&idx, &expr.span)?;
                        let arr = arr.borrow();
                        arr.get(i).cloned().ok_or_else(|| FuckLangError::runtime(expr.span.clone(), format!("Индекс {i} вне массива, длина {}, долбоёб", arr.len())))
                    }
                    Value::String(s) => {
                        let i = Self::index_to_usize(&idx, &expr.span)?;
                        let ch = s.chars().nth(i).ok_or_else(|| FuckLangError::runtime(expr.span.clone(), format!("Индекс {i} вне строки, длина {}, долбоёб", s.chars().count())))?;
                        Ok(Value::String(ch.to_string()))
                    }
                    other => Err(FuckLangError::runtime(expr.span.clone(), format!("Индексация не работает для {}, нужен массив или строка", other.type_name()))),
                }
            }
            ExprKind::Member { object, field } => {
                let obj = self.eval_expr(object)?;
                match obj {
                    Value::StructInstance { name, fields } => {
                        let fields = fields.borrow();
                        fields.get(field).cloned().ok_or_else(|| FuckLangError::runtime(expr.span.clone(), format!("У структуры '{name}' нет поля '{field}', долбоёб")))
                    }
                    Value::EnumDef { name, variants } => {
                        if variants.iter().any(|v| v == field) {
                            Ok(Value::EnumVariant { enum_name: name, variant: field.clone() })
                        } else {
                            Err(FuckLangError::runtime(expr.span.clone(), format!("У перечисления '{name}' нет варианта '{field}', не выдумывай")))
                        }
                    }
                    other => Err(FuckLangError::runtime(expr.span.clone(), format!("Доступ через '.' не работает для {}, это не структура и не перечисление", other.type_name()))),
                }
            }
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
            ExprKind::Call { callee, args } => self.eval_call_expr(expr.span.clone(), callee, args),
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

    fn eval_call_expr(&mut self, span: Span, callee: &Expr, args: &[Expr]) -> Result<Value> {
        let mut argv = Vec::with_capacity(args.len());
        for a in args { argv.push(self.eval_expr(a)?); }

        if let ExprKind::Ident(name) = &callee.kind {
            if let Some(res) = crate::stdlib::call_native(name, &argv, &span)? { return Ok(res); }
            let func = self.env.get(name).ok_or_else(|| {
                FuckLangError::runtime(span.clone(), format!("Функция '{name}' не найдена. Её нет, блядь."))
            })?;
            return self.call_value(func, argv, span, Some(name));
        }

        let func = self.eval_expr(callee)?;
        self.call_value(func, argv, span, None)
    }

    fn call_value(&mut self, func: Value, argv: Vec<Value>, span: Span, name_hint: Option<&str>) -> Result<Value> {
        match func {
            Value::Function { name, params, body } => {
                if params.len() != argv.len() {
                    return Err(FuckLangError::runtime(span, format!("Функция '{name}' ждёт {} арг., а ты дал {}", params.len(), argv.len())));
                }
                let parent = std::mem::replace(&mut self.env, Env::new());
                self.env = Env::with_parent(parent);
                for (p, v) in params.iter().zip(argv.iter().cloned()) { self.env.define(p.clone(), v); }
                self.call_args.push(argv);
                let mut loading = std::collections::HashSet::new();
                let flow = self.exec_block(&body, &mut loading);
                self.call_args.pop();
                let child = std::mem::replace(&mut self.env, Env::new());
                self.env = *child.parent.unwrap();
                match flow? {
                    Flow::Return(v) => Ok(v),
                    Flow::None => Ok(Value::Nil),
                    Flow::Break => Err(FuckLangError::runtime(span, "ПРЕРВИ вылетел из функции — хуёво написал")),
                    Flow::Continue => Err(FuckLangError::runtime(span, "ПРОДОЛЖАЙ вылетел из функции — хуёво написал")),
                    Flow::Throw(v) => Err(FuckLangError::runtime(span, format!("Непойманный ПРОВАЛ: {v}"))),
                }
            }
            Value::StructDef { name, fields } => {
                if !argv.is_empty() {
                    return Err(FuckLangError::runtime(span, format!("Конструктор структуры '{name}' не принимает аргументы, пиши {name}() и потом ставь поля через точку")));
                }
                let mut map = HashMap::new();
                for f in fields { map.insert(f, Value::Nil); }
                Ok(Value::StructInstance { name, fields: Rc::new(RefCell::new(map)) })
            }
            Value::Native(name) => {
                if let Some(res) = crate::stdlib::call_native(&name, &argv, &span)? { Ok(res) }
                else { Err(FuckLangError::runtime(span, format!("Нативная '{name}' потерялась"))) }
            }
            other => {
                let label = name_hint.unwrap_or("<выражение>");
                Err(FuckLangError::runtime(span, format!("'{label}' — это {}, а не функция, долбоёб", other.type_name())))
            }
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
        (Value::Array(a), Value::Array(b)) => {
            let a = a.borrow();
            let b = b.borrow();
            a.len() == b.len() && a.iter().zip(b.iter()).all(|(x,y)| values_equal(x,y))
        }
        (Value::EnumVariant { enum_name: ea, variant: va }, Value::EnumVariant { enum_name: eb, variant: vb }) => ea == eb && va == vb,
        _ => false,
    }
}

impl Interpreter {
    fn index_to_usize(v: &Value, span: &Span) -> Result<usize> {
        match v {
            Value::Int(n) if *n >= 0 => Ok(*n as usize),
            Value::Int(n) => Err(FuckLangError::runtime(span.clone(), format!("Индекс не может быть отрицательным: {n}"))),
            other => Err(FuckLangError::runtime(span.clone(), format!("Индекс должен быть целым числом, а не {}", other.type_name()))),
        }
    }

    fn import_file(&mut self, path: &str, span: &Span, loading: &mut std::collections::HashSet<std::path::PathBuf>) -> Result<()> {
        let mut target = self.base_dir.join(path);
        if target.extension().is_none() {
            target.set_extension("fuck");
        }
        let canonical = std::fs::canonicalize(&target).unwrap_or(target.clone());
        if loading.contains(&canonical) {
            return Err(FuckLangError::runtime(span.clone(), format!("Циклический ИМПОРТИРУЙ '{path}' — сам себя ебёшь по кругу?")));
        }
        let source = std::fs::read_to_string(&canonical).map_err(|e| FuckLangError::runtime(span.clone(), format!("Не смог импортировать '{path}': {e}")))?;
        let name = canonical.to_string_lossy().to_string();
        let lexer = crate::lexer::Lexer::new(&name, &source);
        let tokens = lexer.tokenize()?;
        let mut parser = crate::parser::Parser::new(&name, tokens);
        let program = parser.parse_program()?;

        let old_base = self.base_dir.clone();
        self.base_dir = canonical.parent().unwrap_or(std::path::Path::new(".")).to_path_buf();
        loading.insert(canonical.clone());
        let res = self.run_with_loader(&program, loading);
        loading.remove(&canonical);
        self.base_dir = old_base;
        res
    }
}

// Helper to let stdlib register into env without exposing Env internals publicly in a messy way
pub struct EnvShim<'a>(pub(crate) &'a mut Env);
impl<'a> EnvShim<'a> {
    pub fn define(&mut self, name: impl Into<String>, value: Value) {
        self.0.define(name.into(), value);
    }
}
