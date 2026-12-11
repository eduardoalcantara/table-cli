use std::io::{self, BufRead, Write};

use crate::config::Config;
use crate::mcp::protocol::handle_line;

pub fn run_stdio(config: &Config) -> io::Result<()> {
    let stdin = io::stdin();
    let mut input = stdin.lock();
    let stdout = io::stdout();
    let mut output = stdout.lock();
    let mut line = String::new();
    loop {
        line.clear();
        if input.read_line(&mut line)? == 0 {
            break;
        }
        if let Some(response) = handle_line(&line, config) {
            writeln!(output, "{response}")?;
            output.flush()?;
        }
    }
    Ok(())
}
