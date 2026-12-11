mod cli;
pub mod config;
pub mod domain;
pub mod mcp;
pub mod parser;
pub mod renderer;

fn main() {
    let code = cli::run();
    std::process::exit(code);
}
