use clap::Parser;
use std::path::PathBuf;
use std::process::ExitCode;

#[derive(Parser, Debug)]
#[command(name = "fucklang", version, about = "FuckLang — русскоязычный экспериментальный язык программирования")]
struct Args {
    /// Путь к .fuck файлу
    file: Option<PathBuf>,

    /// Выполнить код из строки
    #[arg(short = 'e', long = "eval")]
    eval: Option<String>,
}

fn main() -> ExitCode {
    let args = Args::parse();

    let result = if let Some(code) = args.eval {
        fucklang::cli::run_source("<eval>", &code)
    } else if let Some(file) = args.file {
        fucklang::cli::run_file(&file)
    } else {
        eprintln!("Бля, дай файл или -e \"код\". Нечего выполнять.");
        return ExitCode::from(2);
    };

    match result {
        Ok(()) => ExitCode::SUCCESS,
        Err(err) => {
            eprintln!("{err}");
            ExitCode::from(1)
        }
    }
}
