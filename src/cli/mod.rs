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
    println!("FuckLang REPL. Пиши код, 'выйди' или 'exit' чтобы свалить, 'сброс' чтобы очистить мозги интерпретатору.");
    let mut interp = Interpreter::new();
    let mut loading = HashSet::new();
    let mut line_no = 0usize;
    loop {
        print!("ебать> ");
        io::stdout().flush().ok();
        let mut line = String::new();
        let read = io::stdin().read_line(&mut line).map_err(|e| FuckLangError::io(PathBuf::from("<repl>"), e.to_string()))?;
        if read == 0 { println!("\nПошёл нахуй, REPL закрыт."); break; }
        let trimmed = line.trim();
        if trimmed.is_empty() { continue; }
        if trimmed == "выйди" || trimmed == "exit" || trimmed == "quit" { println!("Съебался красиво."); break; }
        if trimmed == "сброс" || trimmed == "reset" { interp = Interpreter::new(); println!("Сбросил всё, как будто ничего не было, блядь."); continue; }

        line_no += 1;
        let name = format!("<repl:{line_no}>");
        let lexer = Lexer::new(&name, trimmed);
        let tokens = match lexer.tokenize() { Ok(t) => t, Err(e) => { eprintln!("{e}"); continue; } };
        let mut parser = Parser::new(&name, tokens);
        let program = match parser.parse_program() { Ok(p) => p, Err(e) => { eprintln!("{e}"); continue; } };
        if let Err(e) = interp.run_with_loader(&program, &mut loading) {
            eprintln!("{e}");
        }
    }
    Ok(())
}
