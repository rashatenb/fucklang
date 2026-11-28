use crate::error::Span;

#[derive(Debug, Clone, PartialEq)]
pub enum Literal {
    Int(i64),
    Float(f64),
    String(String),
    Bool(bool),
    Nil,
}

#[derive(Debug, Clone, PartialEq)]
pub enum BinaryOp {
    Add, Sub, Mul, Div, Mod,
    Eq, NotEq, Lt, LtEq, Gt, GtEq,
    And, Or,
}

#[derive(Debug, Clone, PartialEq)]
pub enum UnaryOp {
    Neg,
    Not,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Program {
    pub items: Vec<Stmt>,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Stmt {
    pub kind: StmtKind,
    pub span: Span,
}

#[derive(Debug, Clone, PartialEq)]
pub enum StmtKind {
    VarDecl { name: String, value: Expr },
    ConstDecl { name: String, value: Expr },
    Assign { name: String, value: Expr },
    IndexAssign { object: Expr, index: Expr, value: Expr },
    MemberAssign { object: Expr, field: String, value: Expr },
    Delete(String),
    Expr(Expr),
    Print(Expr),
    Show(Expr),
    Printf { format: Expr, args: Vec<Expr> },
    Ask { name: String, prompt: Option<Expr> },
    If { cond: Expr, then_block: Vec<Stmt>, else_branch: Option<ElseBranch> },
    While { cond: Expr, body: Vec<Stmt> },
    DoUntil { body: Vec<Stmt>, cond: Expr },
    For { name: String, iter: Expr, body: Vec<Stmt> },
    Break,
    Continue,
    FuncDecl { name: String, params: Vec<String>, body: Vec<Stmt>, is_async: bool, is_macro: bool },
    Return(Option<Expr>),
    Try { body: Vec<Stmt>, catch_name: Option<String>, catch_body: Vec<Stmt> },
    Throw(Expr),
    Panic(Expr),
    Import { path: String, alias: Option<String> },
    Export { item: Box<Stmt> },
    StructDecl { name: String, fields: Vec<String> },
    EnumDecl { name: String, variants: Vec<String> },
    TypeAlias { name: String, target: String },
    Block(Vec<Stmt>),
}

#[derive(Debug, Clone, PartialEq)]
pub enum ElseBranch {
    Else(Vec<Stmt>),
    ElseIf(Box<Stmt>),
}

#[derive(Debug, Clone, PartialEq)]
pub struct Expr {
    pub kind: ExprKind,
    pub span: Span,
}

#[derive(Debug, Clone, PartialEq)]
pub enum ExprKind {
    Literal(Literal),
    Ident(String),
    Binary { left: Box<Expr>, op: BinaryOp, right: Box<Expr> },
    Unary { op: UnaryOp, expr: Box<Expr> },
    Call { callee: Box<Expr>, args: Vec<Expr> },
    Array(Vec<Expr>),
    Index { object: Box<Expr>, index: Box<Expr> },
    Member { object: Box<Expr>, field: String },
    Grouping(Box<Expr>),
    Await(Box<Expr>),
}