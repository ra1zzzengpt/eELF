use elf::read_elf_file;
use deepseek::DeepSeek;
mod error;
mod storage;
use clap::Parser;
use error::Error;
use storage::{token_path,save_token,load_token};

#[derive(Parser, Debug)]
#[command(version, about = "Easy-ELF binary inspector with AI.")]
pub struct Cli {
    #[arg(short = 'p', long = "path", help = "Path to ELF file to inspect")]
    pub path: Option<String>,

    #[arg(
        short = 'a',
        long,
        value_name = "Distro",
        help = "Distro for find packages with AI (required token)"
    )]
    pub ai: Option<String>,

    #[arg(
        short = 't',
        long,
        value_name = "Token",
        help = "Token for DeepSeekAPI"
    )]
    pub token: Option<String>,

    #[arg(long = "head", help = "Show ELF header")]
    pub header: bool,

    #[arg(long = "ph", help = "Show ELF program headers")]
    pub program_headers: bool,

    #[arg(long = "sh", help = "Show ELF dynamic headers")]
    pub dynamic_headers: bool,

    #[arg(short = 'd', long)]
    pub dependencies: bool,

    #[arg(short = 'e', long)]
    pub easy: bool,
}

fn print_error(error: &Error) {
    println!("{}", term_ansi::red!("{}", error.to_string()));
}
fn main() {
    let cli = Cli::parse();
    if let Some(token) = cli.token {
        match token_path().and_then(|path| save_token(path, token)) {
            Ok(_) => {}
            Err(e) => print_error(&e),
        };
    }
    if let Some(path) = cli.path {
        match read_elf_file(path).map_err(Error::from) {
            Ok(elf) => {
                elf.display(
                    cli.header,
                    cli.program_headers,
                    cli.dynamic_headers,
                    cli.dependencies,
                );
                if let Some(distro) = cli.ai {
                    match token_path().and_then(load_token) {
                        Ok(token) => {
                            let deepseek = DeepSeek::new(
                                token,
                                "https://api.deepseek.com/responses".to_string(),
                            );
                            println!("DeepSeek thinking...");
                            match deepseek.analyze(&elf.dependencies, &distro).map_err(Error::from) {
                                Ok(answer) => {
                                    println!(
                                        "Install for {distro}: {}",
                                        term_ansi::yellow!("{}", answer)
                                    );
                                }
                                Err(e) => print_error(&e),
                            }
                        }
                        Err(e) => print_error(&e),
                    }
                }
            }
            Err(e) => {
                print_error(&e);
            }
        };
    }
}
