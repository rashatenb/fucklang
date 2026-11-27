use std::collections::HashSet;
use std::fs;
use std::io::{self, Write};
use std::path::{Path, PathBuf};
use crate::error::{FuckLangError, Result};
use crate::lexer::Lexer;
use crate::parser::Parser;
use crate::runtime::Interpreter;

pub fn run_file(path: &Path) -> Result<()> {
    let source = fs::read_to_string(path).map_err(|e| FuckLangError::io(path.to_path_buf(), e.to_string()))?;
    let name = path.to_string_lossy().to_string();
    let lexer = Lexer::new(&name, &source);
    let tokens = lexer.tokenize()?;
    let mut parser = Parser::new(&name, tokens);
    let program = parser.parse_program()?;

    let mut loading = HashSet::new();
    let canonical = fs::canonicalize(path).unwrap_or_else(|_| path.to_path_buf());
    loading.insert(canonical.clone());
    let mut interp = Interpreter::with_base_dir(canonical.parent().unwrap_or(Path::new(".")).to_path_buf());
    interp.run_with_loader(&program, &mut loading)
}

pub fn run_source(name: &str, source: &str) -> Result<()> {
    let lexer = Lexer::new(name, source);
    let tokens = lexer.tokenize()?;
    let mut parser = Parser::new(name, tokens);
    let program = parser.parse_program()?;
    let mut loading = HashSet::new();
    let mut interp = Interpreter::new();
    interp.run_with_loader(&program, &mut loading)
}

pub fn repl() -> Result<()> {
    println!("FuckLang REPL. Пиши код, 'выйди'/'exit' чтобы свалить, 'сброс'/'reset' чтобы очистить мозги. Пустая строка в многострочном вводе — выполнить.");
    let mut interp = Interpreter::new();
    let mut loading = HashSet::new();
    let mut line_no = 0usize;
    let mut buffer = String::new();
    loop {
        let prompt = if buffer.is_empty() { "ебать> " } else { "...   " };
        print!("{prompt}");
        io::stdout().flush().ok();
        let mut line = String::new();
        let read = io::stdin().read_line(&mut line).map_err(|e| FuckLangError::io(PathBuf::from("<repl>"), e.to_string()))?;
        if read == 0 { println!("\nПошёл нахуй, REPL закрыт."); break; }
        let trimmed_end = line.trim_end_matches(['\r','\n']);

        if buffer.is_empty() {
            let cmd = trimmed_end.trim();
            if cmd.is_empty() { continue; }
            if cmd == "выйди" || cmd == "exit" || cmd == "quit" { println!("Съебался красиво."); break; }
            if cmd == "сброс" || cmd == "reset" { interp = Interpreter::new(); loading.clear(); println!("Сбросил всё, как будто ничего не было, блядь."); continue; }
        } else if trimmed_end.trim().is_empty() {
            let src = std::mem::take(&mut buffer);
            line_no += 1;
            eval_repl_chunk(&mut interp, &mut loading, &src, line_no);
            continue;
        }

        buffer.push_str(trimmed_end);
        buffer.push('\n');

        // auto-exec when braces/parens/brackets balanced
        let mut opens: i32 = 0;
        for ch in buffer.chars() { match ch { '{'|'('|'[' => opens+=1, '}'|')'|']' => opens-=1, _=>{} } }
        if opens <= 0 {
            let src = std::mem::take(&mut buffer);
            line_no += 1;
            eval_repl_chunk(&mut interp, &mut loading, &src, line_no);
        }
    }
    Ok(())
}

fn eval_repl_chunk(interp: &mut Interpreter, loading: &mut HashSet<PathBuf>, src: &str, line_no: usize) {
    let name = format!("<repl:{line_no}>");
    let lexer = Lexer::new(&name, src);
    let tokens = match lexer.tokenize() { Ok(t) => t, Err(e) => { eprintln!("{e}"); return; } };
    let mut parser = Parser::new(&name, tokens);
    match parser.parse_program() {
        Ok(program) => {
            // if single expression statement, print its value
            if program.items.len() == 1 {
                if let crate::ast::StmtKind::Expr(expr) = &program.items[0].kind {
                    match interp.eval_expr_public(expr) {
                        Ok(v) => { if !matches!(v, crate::runtime::Value::Nil) { println!("=> {v}"); } }
                        Err(e) => eprintln!("{e}"),
                    }
                    return;
                }
            }
            if let Err(e) = interp.run_with_loader(&program, loading) { eprintln!("{e}"); }
        }
        Err(e) => eprintln!("{e}"),
    }
}
