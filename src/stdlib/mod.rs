use crate::error::{FuckLangError, Result, Span};
use crate::runtime::Value;
use std::rc::Rc;
use std::cell::RefCell;
use std::thread;
use std::time::{Duration, SystemTime, UNIX_EPOCH};
use std::io::{self, Write};

pub fn register(env: &mut crate::runtime::EnvShim<'_>) {
    for n in [
        "длина","тип","строка","число","пихни","выпихни","верх","низ","обрежь","есть",
        "замени","раздели","соедини","подстрока","модуль","меньше","больше","корень","степень","округли","диапазон",
        "голова","хвост","срез","вставь","индекс","разверни","пусто","сортируй","добавь","к_строке","поля","варианты",
        "прочитай","запиши","допиши","файл_есть","удали_файл",
        "мат","крик","ору","базар","заебись","пиздато","ахуенно","хуета","случай","рандом",
        "выйди","ВЫЙДИ","пошёл_на","ПОШЁЛ_НА","сука","на",
        "спи","очисти","время_мс"
    ] {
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
                Value::Int(n) => Value::Int(n.checked_abs().ok_or_else(|| FuckLangError::runtime(span.clone(),"модуль() переполнился, слишком дохуя"))?),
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
        "голова" => {
            check_arity(name, args, 1, span)?;
            match &args[0] {
                Value::Array(a) => a.borrow().first().cloned().unwrap_or(Value::Nil),
                Value::String(s) => s.chars().next().map(|c| Value::String(c.to_string())).unwrap_or(Value::Nil),
                other => return Err(FuckLangError::runtime(span.clone(), format!("голова() ждёт массив или строку, а не {}", other.type_name()))),
            }
        }
        "хвост" => {
            check_arity(name, args, 1, span)?;
            match &args[0] {
                Value::Array(a) => { let b=a.borrow(); if b.is_empty() { Value::Array(Rc::new(RefCell::new(vec![]))) } else { Value::Array(Rc::new(RefCell::new(b[1..].to_vec()))) } }
                Value::String(s) => { let chars: Vec<char>=s.chars().collect(); if chars.is_empty() { Value::String(String::new()) } else { Value::String(chars[1..].iter().collect()) } }
                other => return Err(FuckLangError::runtime(span.clone(), format!("хвост() ждёт массив или строку, а не {}", other.type_name()))),
            }
        }
        "срез" => {
            if args.len() < 2 || args.len() > 3 { return Err(FuckLangError::runtime(span.clone(), "срез() ждёт 2 или 3 аргумента: (коллекция, старт, [конец])".to_string())); }
            let start = int_arg(name,&args[1],span)?.max(0) as usize;
            match &args[0] {
                Value::Array(a) => {
                    let b=a.borrow(); let end = if args.len()==3 { int_arg(name,&args[2],span)?.max(0) as usize } else { b.len() };
                    let start=start.min(b.len()); let end=end.min(b.len());
                    if start>end { return Err(FuckLangError::runtime(span.clone(), "срез(): старт больше конца, долбоёб".to_string())); }
                    Value::Array(Rc::new(RefCell::new(b[start..end].to_vec())))
                }
                Value::String(s) => {
                    let chars: Vec<char>=s.chars().collect();
                    let end = if args.len()==3 { int_arg(name,&args[2],span)?.max(0) as usize } else { chars.len() };
                    let start=start.min(chars.len()); let end=end.min(chars.len());
                    if start>end { return Err(FuckLangError::runtime(span.clone(), "срез(): старт больше конца, долбоёб".to_string())); }
                    Value::String(chars[start..end].iter().collect())
                }
                other => return Err(FuckLangError::runtime(span.clone(), format!("срез() ждёт массив или строку, а не {}", other.type_name()))),
            }
        }
        "вставь" => {
            check_arity(name, args, 3, span)?;
            match &args[0] {
                Value::Array(a) => {
                    let idx = int_arg(name,&args[1],span)?;
                    if idx < 0 { return Err(FuckLangError::runtime(span.clone(), "вставь(): индекс не может быть отрицательным, еблан".to_string())); }
                    let mut b=a.borrow_mut(); let idx = (idx as usize).min(b.len());
                    b.insert(idx, args[2].clone()); Value::Nil
                }
                other => return Err(FuckLangError::runtime(span.clone(), format!("вставь() ждёт массив, а не {}", other.type_name()))),
            }
        }
        "индекс" => {
            check_arity(name, args, 2, span)?;
            match (&args[0], &args[1]) {
                (Value::Array(a), needle) => {
                    let b=a.borrow();
                    match b.iter().position(|v| values_equal(v, needle)) { Some(i)=>Value::Int(i as i64), None=>Value::Int(-1) }
                }
                (Value::String(s), Value::String(needle)) => {
                    match s.find(needle.as_str()) { Some(byte_i)=> { let char_i = s[..byte_i].chars().count(); Value::Int(char_i as i64) }, None=>Value::Int(-1) }
                }
                (a,b) => return Err(FuckLangError::runtime(span.clone(), format!("индекс() не работает для {} и {}", a.type_name(), b.type_name()))),
            }
        }
        "разверни" => {
            check_arity(name, args, 1, span)?;
            match &args[0] {
                Value::Array(a) => { let mut b=a.borrow().clone(); b.reverse(); Value::Array(Rc::new(RefCell::new(b))) }
                Value::String(s) => Value::String(s.chars().rev().collect()),
                other => return Err(FuckLangError::runtime(span.clone(), format!("разверни() ждёт массив или строку, а не {}", other.type_name()))),
            }
        }
        "пусто" => {
            check_arity(name, args, 1, span)?;
            let empty = match &args[0] {
                Value::String(s)=>s.is_empty(), Value::Array(a)=>a.borrow().is_empty(), Value::Nil=>true,
                _=>false,
            };
            Value::Bool(empty)
        }
        "сортируй" => {
            check_arity(name, args, 1, span)?;
            match &args[0] {
                Value::Array(a) => {
                    let mut b=a.borrow().clone();
                    b.sort_by(|x,y| value_sort_key(x).cmp(&value_sort_key(y)));
                    Value::Array(Rc::new(RefCell::new(b)))
                }
                other => return Err(FuckLangError::runtime(span.clone(), format!("сортируй() ждёт массив, а не {}", other.type_name()))),
            }
        }
        "добавь" => {
            // alias for пихни
            check_arity(name, args, 2, span)?;
            match &args[0] { Value::Array(a)=>{a.borrow_mut().push(args[1].clone()); Value::Nil}, other=> return Err(FuckLangError::runtime(span.clone(), format!("добавь() ждёт массив, а не {}", other.type_name()))) }
        }
        "к_строке" => { check_arity(name, args, 1, span)?; Value::String(args[0].to_string()) }
        "поля" => {
            check_arity(name, args, 1, span)?;
            match &args[0] {
                Value::StructInstance { fields, .. } => {
                    let mut keys: Vec<String> = fields.borrow().keys().cloned().collect();
                    keys.sort();
                    Value::Array(Rc::new(RefCell::new(keys.into_iter().map(Value::String).collect())))
                }
                Value::StructDef { fields, .. } => Value::Array(Rc::new(RefCell::new(fields.iter().map(|s| Value::String(s.clone())).collect()))),
                other => return Err(FuckLangError::runtime(span.clone(), format!("поля() ждёт структуру или экземпляр, а не {}", other.type_name()))),
            }
        }
        "варианты" => {
            check_arity(name, args, 1, span)?;
            match &args[0] {
                Value::EnumDef { variants, .. } => Value::Array(Rc::new(RefCell::new(variants.iter().map(|s| Value::String(s.clone())).collect()))),
                other => return Err(FuckLangError::runtime(span.clone(), format!("варианты() ждёт перечисление, а не {}", other.type_name()))),
            }
        }
        "выйди" | "ВЫЙДИ" => {
            check_arity(name, args, 1, span)?;
            match &args[0] {
                Value::Int(n) => { std::process::exit(*n as i32); }
                other => return Err(FuckLangError::runtime(span.clone(), format!("выйди() ждёт целое число кода выхода, а не {}", other.type_name()))),
            }
        }
        "пошёл_на" | "ПОШЁЛ_НА" => {
            check_arity(name, args, 1, span)?;
            let msg = str_arg(name, &args[0], span)?;
            return Err(FuckLangError::runtime(span.clone(), format!("ПОШЁЛ НА: {}", msg)));
        }
        "сука" => { check_arity(name, args, 0, span)?; Value::Bool(true) }
        "на" => { check_arity(name, args, 0, span)?; Value::Bool(false) }
        "мат" => {
            let mats = ["блядь","сука","пиздец","нахуй","ебать","хуйня","заебись","охуенно","пиздато","ёбаный в рот"];
            let idx = (std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).unwrap_or_default().subsec_nanos() as usize) % mats.len();
            Value::String(mats[idx].to_string())
        }
        "крик" => {
            check_arity(name, args, 1, span)?;
            let s = str_arg(name,&args[0],span)?;
            Value::String(format!("{}!!!", s.to_uppercase()))
        }
        "ору" => {
            check_arity(name, args, 1, span)?;
            println!("{}", args[0]);
            Value::Nil
        }
        "базар" => {
            check_arity(name, args, 1, span)?;
            print!("{}", args[0]);
            use std::io::Write;
            std::io::stdout().flush().ok();
            Value::Nil
        }
        "заебись" | "пиздато" | "ахуенно" => { Value::Bool(true) }
        "хуета" => { Value::Nil }
        "случай" | "рандом" => {
            if args.len() == 1 {
                let max = int_arg(name,&args[0],span)?;
                if max <= 0 { return Err(FuckLangError::runtime(span.clone(), "случай() ждёт положительное число, долбоёб".to_string())); }
                let n = (std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).unwrap_or_default().subsec_nanos() as i64) % max;
                Value::Int(n)
            } else if args.len() == 2 {
                let a = int_arg(name,&args[0],span)?; let b = int_arg(name,&args[1],span)?;
                let range = (b - a).max(1);
                let n = a + (std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).unwrap_or_default().subsec_nanos() as i64) % range;
                Value::Int(n)
            } else {
                return Err(FuckLangError::runtime(span.clone(), "случай() ждёт 1 или 2 аргумента, еблан".to_string()));
            }
        }
        "прочитай" => {
            check_arity(name, args, 1, span)?;
            let path = str_arg(name, &args[0], span)?;
            let text = std::fs::read_to_string(&path).map_err(|e| FuckLangError::runtime(span.clone(), format!("Не смог прочитать файл '{}': {e}. пиздец ты еблан блять", path)))?;
            Value::String(text)
        }
        "запиши" => {
            check_arity(name, args, 2, span)?;
            let path = str_arg(name, &args[0], span)?;
            let text = str_arg(name, &args[1], span)?;
            std::fs::write(&path, text).map_err(|e| FuckLangError::runtime(span.clone(), format!("Не смог записать файл '{}': {e}. пиздец ты еблан блять", path)))?;
            Value::Nil
        }
        "допиши" => {
            check_arity(name, args, 2, span)?;
            let path = str_arg(name, &args[0], span)?;
            let text = str_arg(name, &args[1], span)?;
            use std::io::Write as _;
            let mut f = std::fs::OpenOptions::new().create(true).append(true).open(&path)
                .map_err(|e| FuckLangError::runtime(span.clone(), format!("Не смог открыть файл '{}': {e}. пиздец ты еблан блять", path)))?;
            f.write_all(text.as_bytes()).map_err(|e| FuckLangError::runtime(span.clone(), format!("Не смог дописать в '{}': {e}. пиздец ты еблан блять", path)))?;
            Value::Nil
        }
        "файл_есть" => {
            check_arity(name, args, 1, span)?;
            let path = str_arg(name, &args[0], span)?;
            Value::Bool(std::path::Path::new(&path).exists())
        }
        "удали_файл" => {
            check_arity(name, args, 1, span)?;
            let path = str_arg(name, &args[0], span)?;
            std::fs::remove_file(&path).map_err(|e| FuckLangError::runtime(span.clone(), format!("Не смог удалить файл '{}': {e}. пиздец ты еблан блять", path)))?;
            Value::Nil
        }
        "спи" => {
            check_arity(name, args, 1, span)?;
            let ms = int_arg(name, &args[0], span)?;
            if ms < 0 { return Err(FuckLangError::runtime(span.clone(), "спи() не принимает отрицательное время, долбоёб".to_string())); }
            thread::sleep(Duration::from_millis(ms as u64));
            Value::Nil
        }
        "очисти" => {
            check_arity(name, args, 0, span)?;
            print!("\x1b[2J\x1b[H");
            io::stdout().flush().ok();
            Value::Nil
        }
        "время_мс" => {
            check_arity(name, args, 0, span)?;
            let now = SystemTime::now().duration_since(UNIX_EPOCH)
                .map_err(|e| FuckLangError::runtime(span.clone(), format!("время_мс() сломалось: {e}")))?;
            Value::Int(now.as_millis() as i64)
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
        (Value::Array(a), Value::Array(b)) => {
            let a=a.borrow(); let b=b.borrow();
            a.len()==b.len() && a.iter().zip(b.iter()).all(|(x,y)| values_equal(x,y))
        }
        (Value::EnumVariant { enum_name: ea, variant: va }, Value::EnumVariant { enum_name: eb, variant: vb }) => ea == eb && va == vb,
        (Value::StructInstance { name: na, fields: fa }, Value::StructInstance { name: nb, fields: fb }) => {
            if na!=nb { return false; }
            let fa=fa.borrow(); let fb=fb.borrow();
            fa.len()==fb.len() && fa.iter().all(|(k,v)| fb.get(k).map(|v2| values_equal(v,v2)).unwrap_or(false))
        }
        _ => false,
    }
}


fn value_sort_key(v: &Value) -> (u8, String, i64) {
    match v {
        Value::Int(n) => (0, String::new(), *n),
        Value::Float(n) => (1, n.to_string(), 0),
        Value::String(s) => (2, s.clone(), 0),
        Value::Bool(b) => (3, String::new(), if *b {1} else {0}),
        Value::Nil => (4, String::new(), 0),
        other => (5, other.to_string(), 0),
    }
}
fn check_arity(name: &str, args: &[Value], expected: usize, span: &Span) -> Result<()> {
    if args.len() != expected {
        return Err(FuckLangError::runtime(span.clone(), format!("{}() ждёт {} арг., а получил {}", name, expected, args.len())));
    }
    Ok(())
}