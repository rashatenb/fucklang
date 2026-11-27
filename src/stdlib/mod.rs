use crate::error::{FuckLangError, Result, Span};
use crate::runtime::Value;

pub fn register(env: &mut crate::runtime::EnvShim<'_>) {
    env.define("длина", Value::Native("длина".into()));
    env.define("тип", Value::Native("тип".into()));
    env.define("строка", Value::Native("строка".into()));
    env.define("число", Value::Native("число".into()));
    env.define("пихни", Value::Native("пихни".into()));
    env.define("выпихни", Value::Native("выпихни".into()));
    env.define("верх", Value::Native("верх".into()));
    env.define("низ", Value::Native("низ".into()));
    env.define("обрежь", Value::Native("обрежь".into()));
    env.define("есть", Value::Native("есть".into()));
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
        "тип" => {
            check_arity(name, args, 1, span)?;
            Value::String(args[0].type_name().to_string())
        }
        "строка" => {
            check_arity(name, args, 1, span)?;
            Value::String(args[0].to_string())
        }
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
                _ => return Err(FuckLangError::runtime(span.clone(), "число() не может это переварить")),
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
        "верх" => {
            check_arity(name, args, 1, span)?;
            match &args[0] {
                Value::String(s) => Value::String(s.to_uppercase()),
                other => return Err(FuckLangError::runtime(span.clone(), format!("верх() ждёт строку, а не {}, долбоёб", other.type_name()))),
            }
        }
        "низ" => {
            check_arity(name, args, 1, span)?;
            match &args[0] {
                Value::String(s) => Value::String(s.to_lowercase()),
                other => return Err(FuckLangError::runtime(span.clone(), format!("низ() ждёт строку, а не {}, долбоёб", other.type_name()))),
            }
        }
        "обрежь" => {
            check_arity(name, args, 1, span)?;
            match &args[0] {
                Value::String(s) => Value::String(s.trim().to_string()),
                other => return Err(FuckLangError::runtime(span.clone(), format!("обрежь() ждёт строку, а не {}, долбоёб", other.type_name()))),
            }
        }
        "есть" => {
            check_arity(name, args, 2, span)?;
            match (&args[0], &args[1]) {
                (Value::Array(a), needle) => Value::Bool(a.borrow().iter().any(|v| values_equal(v, needle))),
                (Value::String(s), Value::String(needle)) => Value::Bool(s.contains(needle)),
                (a, b) => return Err(FuckLangError::runtime(span.clone(), format!("есть() не умеет искать {} в {}, читай доки, блядь", b.type_name(), a.type_name()))),
            }
        }
        _ => return Ok(None),
    };
    Ok(Some(out))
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
