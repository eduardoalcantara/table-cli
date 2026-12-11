//! Servidor MCP em stdio. `stdout` recebe só JSON-RPC; erros de transporte ficam fora daqui.

mod protocol;
mod server;

pub use protocol::{handle_line, serve_text};
pub use server::run_stdio;
