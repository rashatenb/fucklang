use crate::error::{FuckLangError, Result, Span};
use crate::runtime::Value;
use std::rc::Rc;
use std::cell::RefCell;

pub fn register(env: &mut crate::runtime::EnvShim<'_>) {
    for n in ["длина","тип","строка","число","пихни","выпихни","верх","низ","обрежь","есть","замени","раздели","соедини","подстрока","модуль","меньше","больше","корень","степень","округли","диапазон"] {
        env.define(n, Value::Native(n.into()));
    }
}

pub fn call_native(name: &str, args: &[Value], span: &Span) -> Result<Option<Value>> {
    let out = match name {
        "длина" => {
            check_arity(name, args, 1, span)?;
            match &args[0] {
                Value::String(s) => Value::Int(s.chars().count() as i64),
                Value::Array(a) => Value::Int(a.borrow().len() as i64),
                other => return Err(FuckLangError::runtime(span.clone(), format!("длина() ждёт строку или массив, а не {}, долбоёб", other.type_name()))),
            }
        }
        "тип" => { check_arity(name, args, 1, span)?; Value::String(args[0].type_name().to_string()) }
        "строка" => { check_arity(name, args, 1, span)?; Value::String(args[0].to_string()) }
        "число" => {
            check_arity(name, args, 1, span)?;
            match &args[0] {
                Value::Int(n) => Value::Int(*n),
                Value::Float(n) => Value::Float(*n),
                Value::Bool(b) => Value::Int(if *b {1} else {0}),
                Value::String(s) => s.trim().parse::<i64>().map(Value::Int)
                    .or_else(|_| s.trim().parse::<f64>().map(Value::Float))
                    .map_err(|_| FuckLangError::runtime(span.clone(), format!("Не могу превратить '{}' в число, хуйня какая-то", s)))?,
                Value::Nil => Value::Int(0),
                other => return Err(FuckLangError::runtime(span.clone(), format!("число() не может переварить {}, долбоёб", other.type_name()))),
            }
        }
        "пихни" => {
            check_arity(name, args, 2, span)?;
            match &args[0] {
                Value::Array(a) => { a.borrow_mut().push(args[1].clone()); Value::Nil }
                other => return Err(FuckLangError::runtime(span.clone(), format!("пихни() ждёт массив первым аргументом, а не {}", other.type_name()))),
            }
        }
        "выпихни" => {
            check_arity(name, args, 1, span)?;
            match &args[0] {
                Value::Array(a) => a.borrow_mut().pop().unwrap_or(Value::Nil),
                other => return Err(FuckLangError::runtime(span.clone(), format!("выпихни() ждёт массив, а не {}", other.type_name()))),
            }
        }
        "верх" => { check_arity(name, args, 1, span)?; Value::String(str_arg(name,&args[0],span)?.to_uppercase()) }
        "низ" => { check_arity(name, args, 1, span)?; Value::String(str_arg(name,&args[0],span)?.to_lowercase()) }
        "обрежь" => { check_arity(name, args, 1, span)?; Value::String(str_arg(name,&args[0],span)?.trim().to_string()) }
        "есть" => {
            check_arity(name, args, 2, span)?;
            match (&args[0], &args[1]) {
                (Value::Array(a), needle) => Value::Bool(a.borrow().iter().any(|v| values_equal(v, needle))),
                (Value::String(s), Value::String(needle)) => Value::Bool(s.contains(needle)),
                (a, b) => return Err(FuckLangError::runtime(span.clone(), format!("есть() не умеет искать {} в {}, читай доки, блядь", b.type_name(), a.type_name()))),
            }
        }
        "замени" => {
            check_arity(name, args, 3, span)?;
            let s = str_arg(name,&args[0],span)?;
            let from = str_arg(name,&args[1],span)?;
            let to = str_arg(name,&args[2],span)?;
            Value::String(s.replace(&from, &to))
        }
        "раздели" => {
            check_arity(name, args, 2, span)?;
            let s = str_arg(name,&args[0],span)?;
            let sep = str_arg(name,&args[1],span)?;
            let parts: Vec<Value> = s.split(&sep).map(|p| Value::String(p.to_string())).collect();
            Value::Array(Rc::new(RefCell::new(parts)))
        }
        "соедини" => {
            check_arity(name, args, 2, span)?;
            let arr = match &args[0] { Value::Array(a)=>a, other=> return Err(FuckLangError::runtime(span.clone(), format!("соедини() ждёт массив первым аргументом, а не {}", other.type_name()))) };
            let sep = str_arg(name,&args[1],span)?;
            let s = arr.borrow().iter().map(|v| v.to_string()).collect::<Vec<_>>().join(&sep);
            Value::String(s)
        }
        "подстрока" => {
            if args.len() < 2 || args.len() > 3 { return Err(FuckLangError::runtime(span.clone(), "подстрока() ждёт 2 или 3 аргумента, долбоёб".to_string())); }
            let s = str_arg(name,&args[0],span)?;
            let chars: Vec<char> = s.chars().collect();
            let start = int_arg(name,&args[1],span)? as usize;
            let end = if args.len()==3 { int_arg(name,&args[2],span)? as usize } else { chars.len() };
            let start = start.min(chars.len()); let end = end.min(chars.len());
            if start > end { return Err(FuckLangError::runtime(span.clone(), "подстрока(): старт больше конца, ты чё еблан?".to_string())); }
            Value::String(chars[start..end].iter().collect())
        }
        "модуль" => {
            check_arity(name, args, 1, span)?;
            match &args[0] {
                Value::Int(n) => Value::Int(n.abs()),
                Value::Float(n) => Value::Float(n.abs()),
                other => return Err(FuckLangError::runtime(span.clone(), format!("модуль() ждёт число, а не {}", other.type_name()))),
            }
        }
        "меньше" => { check_arity(name,args,2,span)?; num_cmp(name,&args[0],&args[1],span,false)? }
        "больше" => { check_arity(name,args,2,span)?; num_cmp(name,&args[0],&args[1],span,true)? }
        "корень" => {
            check_arity(name,args,1,span)?; let n = float_arg(name,&args[0],span)?;
            if n < 0.0 { return Err(FuckLangError::runtime(span.clone(), "корень() из отрицательного? Ты совсем ебанулся?".to_string())); }
            Value::Float(n.sqrt())
        }
        "степень" => { check_arity(name,args,2,span)?; let a=float_arg(name,&args[0],span)?; let b=float_arg(name,&args[1],span)?; Value::Float(a.powf(b)) }
        "округли" => { check_arity(name,args,1,span)?; let n=float_arg(name,&args[0],span)?; Value::Int(n.round() as i64) }
        "диапазон" => {
            if args.len() < 1 || args.len() > 2 { return Err(FuckLangError::runtime(span.clone(), "диапазон() ждёт 1 или 2 аргумента".to_string())); }
            let (start,end) = if args.len()==1 { (0i64, int_arg(name,&args[0],span)?) } else { (int_arg(name,&args[0],span)?, int_arg(name,&args[1],span)?) };
            let mut v = Vec::new(); let mut i=start; while i<end { v.push(Value::Int(i)); i+=1; }
            Value::Array(Rc::new(RefCell::new(v)))
        }
        _ => return Ok(None),
    };
    Ok(Some(out))
}

fn str_arg(name:&str, v:&Value, span:&Span) -> Result<String> {
    match v { Value::String(s)=>Ok(s.clone()), other=>Err(FuckLangError::runtime(span.clone(), format!("{}() ждёт строку, а не {}, долбоёб", name, other.type_name()))) }
}
fn int_arg(name:&str, v:&Value, span:&Span) -> Result<i64> {
    match v { Value::Int(n)=>Ok(*n), other=>Err(FuckLangError::runtime(span.clone(), format!("{}() ждёт целое число, а не {}", name, other.type_name()))) }
}
fn float_arg(name:&str, v:&Value, span:&Span) -> Result<f64> {
    match v { Value::Int(n)=>Ok(*n as f64), Value::Float(n)=>Ok(*n), other=>Err(FuckLangError::runtime(span.clone(), format!("{}() ждёт число, а не {}", name, other.type_name()))) }
}
fn num_cmp(name:&str, a:&Value, b:&Value, span:&Span, max:bool) -> Result<Value> {
    match (a,b) {
        (Value::Int(x),Value::Int(y)) => Ok(Value::Int(if max {*x.max(y)} else {*x.min(y)})),
        _ => { let x=float_arg(name,a,span)?; let y=float_arg(name,b,span)?; Ok(Value::Float(if max {x.max(y)} else {x.min(y)})) }
    }
}

fn values_equal(a: &Value, b: &Value) -> bool {
    match (a, b) {
        (Value::Int(a), Value::Int(b)) => a == b,
        (Value::Float(a), Value::Float(b)) => a == b,
        (Value::Int(a), Value::Float(b)) => (*a as f64) == *b,
        (Value::Float(a), Value::Int(b)) => *a == (*b as f64),
        (Value::String(a), Value::String(b)) => a == b,
        (Value::Bool(a), Value::Bool(b)) => a == b,
        (Value::Nil, Value::Nil) => true,
        (Value::EnumVariant { enum_name: ea, variant: va }, Value::EnumVariant { enum_name: eb, variant: vb }) => ea == eb && va == vb,
        _ => false,
    }
}

fn check_arity(name: &str, args: &[Value], expected: usize, span: &Span) -> Result<()> {
    if args.len() != expected {
        return Err(FuckLangError::runtime(span.clone(), format!("{}() ждёт {} арг., а получил {}", name, expected, args.len())));
    }
    Ok(())
}