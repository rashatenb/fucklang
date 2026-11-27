use crate::error::{FuckLangError, Result, Span};
use crate::runtime::Value;

pub fn register(env: &mut crate::runtime::EnvShim<'_>) {
    env.define("длина", Value::Native("длина".into()));
    env.define("тип", Value::Native("тип".into()));
    env.define("строка", Value::Native("строка".into()));
    env.define("число", Value::Native("число".into()));
}

pub fn call_native(name: &str, args: &[Value], span: &Span) -> Result<Option<Value>> {
    let out = match name {
        "длина" => {
            check_arity(name, args, 1, span)?;
            match &args[0] {
                Value::String(s) => Value::Int(s.chars().count() as i64),
                _ => return Err(FuckLangError::runtime(span.clone(), "длина() ждёт строку, долбоёб")),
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
        _ => return Ok(None),
    };
    Ok(Some(out))
}

fn check_arity(name: &str, args: &[Value], expected: usize, span: &Span) -> Result<()> {
    if args.len() != expected {
        return Err(FuckLangError::runtime(span.clone(), format!("{}() ждёт {} арг., а получил {}", name, expected, args.len())));
    }
    Ok(())
}
