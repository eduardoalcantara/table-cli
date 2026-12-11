pub mod config;
pub mod domain;
pub mod mcp;
pub mod parser;
pub mod renderer;

fn main() {
    let config = config::Config::load();
    println!(
        "table-cli v{} - Spec 01 inicializada com sucesso",
        env!("CARGO_PKG_VERSION")
    );
    println!("Configuração padrão carregada de: {:?}", config::Config::config_path());
    println!("Estilo configurado: {:?}", config.style);
    println!("Alinhamento configurado: {:?}", config.align);
}
