use std::fs;
use std::path::Path;
use crate::error::{FuckLangError, Result};
use crate::lexer::Lexer;
use crate::parser::Parser;
use crate::runtime::Interpreter;

pub fn run_file(path: &Path) -> Result<()> {
    let source = fs::read_to_string(path).map_err(|e| FuckLangError::io(path.to_path_buf(), e.to_string()))?;
    let name = path.to_string_lossy().to_string();
    run_source(&name, &source)
}

pub fn run_source(name: &str, source: &str) -> Result<()> {
    let lexer = Lexer::new(name, source);
    let tokens = lexer.tokenize()?;
    let mut parser = Parser::new(name, tokens);
    let program = parser.parse_program()?;
    let mut interp = Interpreter::new();
    interp.run(&program)
}
