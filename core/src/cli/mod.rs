//! Interface de linha de comando. As flags sobrescrevem `Config` só nesta execução.

use std::fs;
use std::io::{self, IsTerminal, Write};
use std::path::PathBuf;

use clap::{Parser, Subcommand, ValueEnum};

use crate::config::Config;
use crate::domain::{BorderStyle, ColorScope, TableAlignment, TableFormat};
use crate::mcp;
use crate::parser::parse_table;
use crate::renderer::render_with_style;

#[derive(Debug, Parser)]
#[command(
    name = "table-cli",
    version,
    about = "Formata tabelas Markdown ou CSV em caixas ASCII",
    disable_help_subcommand = true
)]
struct Cli {
    #[command(subcommand)]
    command: Option<Command>,

    /// Inicia o servidor MCP em stdio.
    #[arg(long)]
    mcp: bool,

    /// Texto da tabela. Sequências \n e \t são convertidas.
    #[arg(short, long)]
    input: Option<String>,

    /// Arquivo de entrada. Use - para ler o stdin.
    #[arg(short, long)]
    file: Option<String>,

    /// Estilo da moldura: single ou double.
    #[arg(short, long)]
    style: Option<StyleArg>,

    /// Formato de entrada: md, csv ou auto.
    #[arg(long)]
    format: Option<FormatArg>,

    /// Delimitador CSV, com um caractere.
    #[arg(short, long)]
    delimiter: Option<String>,

    /// Grava a tabela em arquivo, sem cor, salvo pedido explícito de cor.
    #[arg(short, long)]
    output: Option<PathBuf>,

    /// Alinhamento horizontal: left, center ou right.
    #[arg(short, long)]
    align: Option<AlignArg>,

    /// Largura: auto, 80%, 100% ou um número de colunas.
    #[arg(short, long)]
    width: Option<String>,

    /// Largura máxima de cada coluna. Aciona a quebra de linha.
    #[arg(long)]
    max_col_width: Option<u16>,

    /// Quebra o texto longo das células por palavra.
    #[arg(long)]
    wrap: bool,

    #[arg(long)]
    frame_fg: Option<String>,
    #[arg(long)]
    frame_bg: Option<String>,
    #[arg(long)]
    content_fg: Option<String>,
    #[arg(long)]
    content_bg: Option<String>,

    /// Escopo da cor: table ou full-line.
    #[arg(long)]
    color_scope: Option<ScopeArg>,

    /// Remove todas as sequências ANSI.
    #[arg(long)]
    no_color: bool,

    #[arg(long)]
    margin_left: Option<u16>,
    #[arg(long)]
    margin_top: Option<u16>,
    #[arg(long)]
    margin_bottom: Option<u16>,
    #[arg(long)]
    padding: Option<u16>,

    /// Grava as opções atuais como padrão.
    #[arg(long)]
    save_config: bool,

    /// Restaura o padrão de fábrica.
    #[arg(long)]
    reset_config: bool,

    /// Mostra o caminho do arquivo de configuração e encerra.
    #[arg(long)]
    config_path: bool,
}

#[derive(Debug, Clone, Subcommand)]
enum Command {
    /// Inicia o servidor MCP em stdio.
    Mcp,
}

#[derive(Debug, Clone, Copy, ValueEnum)]
enum StyleArg {
    Single,
    Double,
}

#[derive(Debug, Clone, Copy, ValueEnum)]
enum FormatArg {
    #[value(name = "md", alias = "markdown")]
    Md,
    Csv,
    Auto,
}

#[derive(Debug, Clone, Copy, ValueEnum)]
enum AlignArg {
    Left,
    Center,
    Right,
}

#[derive(Debug, Clone, Copy, ValueEnum)]
enum ScopeArg {
    Table,
    #[value(name = "full-line")]
    FullLine,
}

#[derive(Debug, Clone)]
struct Session {
    pub config_path: PathBuf,
    pub stdin_is_terminal: bool,
    pub stdin: String,
    pub env_no_color: bool,
    pub loaded_config: Config,
}

#[derive(Debug, Clone, PartialEq, Eq)]
struct Outcome {
    pub stdout: String,
    pub stderr: String,
    pub code: i32,
}

pub fn run() -> i32 {
    let cli = match Cli::try_parse() {
        Ok(cli) => cli,
        Err(error) => {
            let _ = error.print();
            return error.exit_code();
        }
    };

    let config_path = Config::config_path();
    let stdin_is_terminal = io::stdin().is_terminal();
    let mcp = cli.mcp || matches!(cli.command, Some(Command::Mcp));
    let needs_stdin = !mcp && cli.input.is_none() && (cli.file.as_deref() == Some("-") || (cli.file.is_none() && !stdin_is_terminal));
    let stdin = if needs_stdin {
        let mut buffer = String::new();
        if io::Read::read_to_string(&mut io::stdin(), &mut buffer).is_err() {
            eprintln!("table-cli: não foi possível ler o stdin");
            return 1;
        }
        buffer
    } else {
        String::new()
    };

    if mcp {
        let session = Session {
            config_path: config_path.clone(),
            stdin_is_terminal,
            stdin,
            env_no_color: env_no_color(),
            loaded_config: Config::load(),
        };
        let merged = merge_config(&cli, &session);
        if let Err(error) = mcp::run_stdio(&merged) {
            eprintln!("table-cli: {error}");
            return 1;
        }
        return 0;
    }

    let session = Session {
        config_path,
        stdin_is_terminal,
        stdin,
        env_no_color: env_no_color(),
        loaded_config: Config::load(),
    };
    let outcome = execute(&cli, &session);
    let _ = write!(io::stdout(), "{}", outcome.stdout);
    if !outcome.stderr.is_empty() {
        let _ = write!(io::stderr(), "{}", outcome.stderr);
    }
    outcome.code
}

fn execute(cli: &Cli, session: &Session) -> Outcome {
    if cli.config_path {
        return Outcome {
            stdout: format!("{}\n", session.config_path.display()),
            stderr: String::new(),
            code: 0,
        };
    }

    if cli.reset_config {
        let config = Config::default();
        if let Err(error) = config.save_to_path(&session.config_path) {
            return failure(format!("não foi possível restaurar a configuração: {error}"));
        }
        return Outcome {
            stdout: String::new(),
            stderr: format!("Configuração restaurada para o padrão de fábrica em {}\n", session.config_path.display()),
            code: 0,
        };
    }

    let config = merge_config(cli, session);
    let mut stderr = String::new();
    if cli.save_config {
        if let Err(error) = config.save_to_path(&session.config_path) {
            return failure(format!("não foi possível salvar a configuração: {error}"));
        }
        stderr = format!("Configuração salva em {}\n", session.config_path.display());
    }

    let input = match resolve_input(cli, session) {
        Ok(input) => input,
        Err(error) => return failure(error),
    };
    let Some(input) = input else {
        if cli.save_config {
            return Outcome { stdout: String::new(), stderr, code: 0 };
        }
        return Outcome {
            stdout: Cli::command_for_update().render_help().to_string(),
            stderr,
            code: 0,
        };
    };

    let mut render_config = config.clone();
    if cli.output.is_some() && !explicit_color(cli) {
        render_config.colors.no_color = true;
    }

    let table = match parse_table(&input, render_config.format, render_config.delimiter) {
        Ok(table) => table,
        Err(error) => return failure(error.to_string()),
    };
    let rendered = render_with_style(
        &table,
        render_config.style,
        &render_config.to_layout_config(),
        &render_config.colors,
        &render_config.spacing,
        None,
    );

    if let Some(path) = &cli.output {
        if let Err(error) = fs::write(path, format!("{rendered}\n")) {
            return failure(format!("não foi possível gravar {}: {error}", path.display()));
        }
        return Outcome { stdout: String::new(), stderr, code: 0 };
    }

    Outcome {
        stdout: format!("{rendered}\n"),
        stderr,
        code: 0,
    }
}

fn merge_config(cli: &Cli, session: &Session) -> Config {
    let mut config = session.loaded_config.clone();
    if let Some(style) = cli.style {
        config.style = match style {
            StyleArg::Single => BorderStyle::Single,
            StyleArg::Double => BorderStyle::Double,
        };
    }
    if let Some(format) = cli.format {
        config.format = match format {
            FormatArg::Md => TableFormat::Markdown,
            FormatArg::Csv => TableFormat::Csv,
            FormatArg::Auto => TableFormat::Auto,
        };
    }
    if let Some(delimiter) = &cli.delimiter {
        if let Some(character) = delimiter.chars().next() {
            if delimiter.chars().count() == 1 {
                config.delimiter = Some(character);
            }
        }
    }
    if let Some(align) = cli.align {
        config.align = match align {
            AlignArg::Left => TableAlignment::Left,
            AlignArg::Center => TableAlignment::Center,
            AlignArg::Right => TableAlignment::Right,
        };
    }
    if let Some(width) = &cli.width {
        config.width = width.clone();
    }
    if let Some(max_col_width) = cli.max_col_width {
        config.max_col_width = Some(max_col_width);
        config.wrap = true;
    }
    if cli.wrap {
        config.wrap = true;
    }
    if let Some(color) = &cli.frame_fg {
        config.colors.frame_fg = Some(color.clone());
    }
    if let Some(color) = &cli.frame_bg {
        config.colors.frame_bg = Some(color.clone());
    }
    if let Some(color) = &cli.content_fg {
        config.colors.content_fg = Some(color.clone());
    }
    if let Some(color) = &cli.content_bg {
        config.colors.content_bg = Some(color.clone());
    }
    if let Some(scope) = cli.color_scope {
        config.colors.color_scope = match scope {
            ScopeArg::Table => ColorScope::Table,
            ScopeArg::FullLine => ColorScope::FullLine,
        };
    }
    if let Some(value) = cli.margin_left {
        config.spacing.margin_left = value;
    }
    if let Some(value) = cli.margin_top {
        config.spacing.margin_top = value;
    }
    if let Some(value) = cli.margin_bottom {
        config.spacing.margin_bottom = value;
    }
    if let Some(value) = cli.padding {
        config.spacing.padding_horizontal = value;
    }
    if cli.no_color || session.env_no_color {
        config.colors.no_color = true;
    }
    config
}

fn explicit_color(cli: &Cli) -> bool {
    cli.frame_fg.is_some() || cli.frame_bg.is_some() || cli.content_fg.is_some() || cli.content_bg.is_some()
}

fn resolve_input(cli: &Cli, session: &Session) -> Result<Option<String>, String> {
    if let Some(delimiter) = &cli.delimiter {
        if delimiter.chars().count() != 1 {
            return Err("o delimitador deve ter exatamente um caractere".to_string());
        }
    }
    if let Some(input) = &cli.input {
        return Ok(Some(unescape(input)));
    }
    if let Some(file) = &cli.file {
        if file == "-" {
            return Ok(Some(session.stdin.clone()));
        }
        return fs::read_to_string(file).map(Some).map_err(|error| format!("não foi possível ler {file}: {error}"));
    }
    if !session.stdin_is_terminal {
        return Ok(Some(session.stdin.clone()));
    }
    Ok(None)
}

fn unescape(input: &str) -> String {
    let mut out = String::with_capacity(input.len());
    let mut chars = input.chars().peekable();
    while let Some(ch) = chars.next() {
        if ch != '\\' {
            out.push(ch);
            continue;
        }
        match chars.next() {
            Some('n') => out.push('\n'),
            Some('t') => out.push('\t'),
            Some('r') => out.push('\r'),
            Some('\\') => out.push('\\'),
            Some(other) => {
                out.push('\\');
                out.push(other);
            }
            None => out.push('\\'),
        }
    }
    out
}

fn env_no_color() -> bool {
    std::env::var("NO_COLOR").is_ok_and(|value| !value.is_empty())
}

fn failure(message: String) -> Outcome {
    Outcome {
        stdout: String::new(),
        stderr: format!("table-cli: {message}\n"),
        code: 1,
    }
}

trait CommandUpdate {
    fn command_for_update() -> clap::Command;
}

impl CommandUpdate for Cli {
    fn command_for_update() -> clap::Command {
        <Cli as clap::CommandFactory>::command()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::path::Path;
    use tempfile::tempdir;

    fn session(dir: &Path, config: Config) -> Session {
        Session {
            config_path: dir.join("table-cli.json"),
            stdin_is_terminal: true,
            stdin: String::new(),
            env_no_color: false,
            loaded_config: config,
        }
    }

    fn parse(args: &[&str]) -> Cli {
        Cli::try_parse_from(args).unwrap()
    }

    #[test]
    fn parses_layout_color_and_spacing_flags() {
        let cli = parse(&[
            "table-cli",
            "-i",
            "|a|b|\\n|---|---|\\n|1|2|",
            "--align",
            "center",
            "--width",
            "80%",
            "--max-col-width",
            "20",
            "--wrap",
            "--style",
            "double",
            "--format",
            "md",
            "--frame-fg",
            "cyan",
            "--content-fg",
            "#112233",
            "--color-scope",
            "full-line",
            "--margin-left",
            "2",
            "--padding",
            "0",
            "--no-color",
        ]);
        let dir = tempdir().unwrap();
        let outcome = execute(&cli, &session(dir.path(), Config::default()));
        assert_eq!(outcome.code, 0);
        assert!(outcome.stdout.contains('╔'));
        assert!(!outcome.stdout.contains('\u{1b}'));
        assert!(outcome.stdout.lines().next().unwrap().starts_with("  "));
    }

    #[test]
    fn wraps_long_cells_from_the_cli() {
        let cli = parse(&[
            "table-cli",
            "-i",
            "|id|desc|\\n|---|---|\\n|1|texto longo repetido texto longo repetido|",
            "--max-col-width",
            "15",
            "--format",
            "md",
        ]);
        let dir = tempdir().unwrap();
        let outcome = execute(&cli, &session(dir.path(), Config::default()));
        assert_eq!(outcome.code, 0);
        let content: Vec<_> = outcome.stdout.lines().filter(|line| line.contains('│')).collect();
        assert!(content.len() > 2);
    }

    #[test]
    fn save_reset_and_config_path_use_the_requested_streams() {
        let dir = tempdir().unwrap();
        let current = session(dir.path(), Config::default());

        let save = parse(&["table-cli", "--style", "double", "--align", "center", "--save-config"]);
        let saved = execute(&save, &current);
        assert_eq!(saved.code, 0);
        assert!(saved.stdout.is_empty());
        assert!(saved.stderr.contains("Configuração salva"));
        let loaded = Config::load_from_path(&current.config_path).unwrap();
        assert_eq!(loaded.style, BorderStyle::Double);
        assert_eq!(loaded.align, TableAlignment::Center);

        let again = parse(&["table-cli", "-i", "a,b\\n1,2", "--format", "csv"]);
        let rendered = execute(&again, &session(dir.path(), loaded));
        assert!(rendered.stdout.contains('╔'));

        let reset = parse(&["table-cli", "--reset-config"]);
        let restored = execute(&reset, &current);
        assert!(restored.stderr.contains("padrão de fábrica"));
        assert_eq!(Config::load_from_path(&current.config_path).unwrap().style, BorderStyle::Single);

        let path = parse(&["table-cli", "--config-path"]);
        let shown = execute(&path, &current);
        assert_eq!(shown.stdout.trim(), current.config_path.display().to_string());
    }

    #[test]
    fn output_file_strips_ansi_unless_color_is_explicit() {
        let dir = tempdir().unwrap();
        let target = dir.path().join("tabela.txt");
        let mut plain = parse(&["table-cli", "-i", "a,b\\n1,2", "--format", "csv"]);
        plain.output = Some(target.clone());
        let outcome = execute(&plain, &session(dir.path(), Config::default()));
        assert_eq!(outcome.code, 0);
        let written = fs::read_to_string(&target).unwrap();
        assert!(!written.contains('\u{1b}'));
        assert!(written.contains('┌'));

        let colored = target.with_file_name("colorida.txt");
        let mut forced = parse(&["table-cli", "-i", "a,b\\n1,2", "--format", "csv", "--frame-fg", "red"]);
        forced.output = Some(colored.clone());
        let outcome = execute(&forced, &session(dir.path(), Config::default()));
        assert_eq!(outcome.code, 0);
        assert!(fs::read_to_string(colored).unwrap().contains('\u{1b}'));
    }

    #[test]
    fn reads_piped_stdin_and_shows_help_on_a_terminal() {
        let dir = tempdir().unwrap();
        let mut piped = session(dir.path(), Config::default());
        piped.stdin_is_terminal = false;
        piped.stdin = "a,b\n1,2\n".to_string();
        let cli = parse(&["table-cli", "--format", "csv"]);
        let outcome = execute(&cli, &piped);
        assert!(outcome.stdout.contains('┌'));

        let interactive = parse(&["table-cli"]);
        let help = execute(&interactive, &session(dir.path(), Config::default()));
        assert!(help.stdout.contains("table-cli"));
        assert!(help.stdout.contains("--input"));
    }
}
