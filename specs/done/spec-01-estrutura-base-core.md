# Spec 01 — Estrutura Base do Projeto Rust em /core

## Objetivo

Inicializar e configurar o pacote Rust do produto `table-cli` em `/core`, estabelecendo a arquitetura modular, o modelo de domínio para tabelas com suporte a alinhamento, dimensionamento e quebra de linha, o módulo de configuração persistente (seguindo o padrão do projeto CDD) e as dependências essenciais de acordo com os princípios de engenharia de `software-development-rules.md`.

## Dependências

- Relação com `spec-root.md`: materializa o essencial do produto em `/core`.
- Specs anteriores: `specs/to-do/spec-table-cli.md` (especificação de produto/visão geral).
- Padrão de referência: projeto CDD (`G:\Meu Drive\02_projects\os\linux_commands\cdd\core\src\config.rs`).
- Pré-requisitos técnicos: Rust e Cargo 1.91+ instalados no ambiente local.

## Escopo

- Criação e configuração do pacote Cargo em `/core` (`table-cli`).
- Configuração do `Cargo.toml` com dependências estritamente necessárias:
  - `clap` (com feature `derive`) para CLI;
  - `serde` (com feature `derive`) e `serde_json` para comunicação MCP e serialização de configurações;
  - `dirs` para localização agnóstica de plataforma do diretório de configuração do usuário (`dirs::config_dir()`);
  - `csv` para parsing e manipulação de fluxos CSV;
  - `unicode-width` para cálculo preciso da largura visual de caracteres Unicode (incluindo emojis e CJK);
  - `textwrap` para quebra de texto (word wrap) em células com limite de largura;
  - `crossterm` para detecção de tamanho do terminal (`terminal::size`) e sequências ANSI de cores.
- Estruturação modular em `core/src/`:
  - `core/src/domain/mod.rs`:
    - Entidades fundamentais: `Table`, `Row`, `Cell`;
    - Enums de formatação e alinhamento: `TableFormat`, `BorderStyle`, `TableAlignment` (`Left`, `Center`, `Right`), `ColorScope` (`Table`, `FullLine`), `ColorCode`;
    - Structs de configuração de layout e estilo: `LayoutConfig` (`width`, `align`, `wrap`, `max_col_width`), `ColorConfig` (`frame_fg`, `frame_bg`, `content_fg`, `content_bg`, `color_scope`), `SpacingConfig` (`margin_left`, `margin_top`, `margin_bottom`, `padding_horizontal`);
    - Traits de contrato: `TableParser`, `TableRenderer`;
  - `core/src/config/mod.rs`: modelo e persistência de configuração do usuário (`Config`), com métodos `config_path()`, `load()`, `save()` e valores padrão (idêntico ao padrão CDD);
  - `core/src/parser/mod.rs`: declaração do módulo de parsing;
  - `core/src/renderer/mod.rs`: declaração do módulo de renderização;
  - `core/src/mcp/mod.rs`: declaração do módulo de protocolo MCP;
  - `core/src/main.rs`: ponto de entrada do binário, estruturado com separação de responsabilidades.
- Implementação de métodos construtores e utilitários no modelo de domínio:
  - Criação de `Table::new()`, `Table::add_row()`, `Table::column_count()`, `Table::normalize()`.
  - Normalização tabular: assegurar que todas as linhas possuam o mesmo número de colunas (preenchimento com células vazias).
- Testes unitários para o modelo de domínio, normalização e ciclo de vida de persistência do `Config`.

## Fora de escopo

- Implementação completa dos algoritmos de parsing Markdown e CSV (escopo da Spec 02).
- Algoritmos de renderização de caixas ASCII, quebra de linha com `textwrap` e cores ANSI (escopo da Spec 02).
- Parsing de argumentos CLI avançados e loop stdio de MCP (escopo da Spec 03).
- Scripts de automação em `core/scripts/` (escopo da Spec 04).
- Redação dos manuais de uso (escopo da Spec 05).

## Requisitos

1. O projeto deve compilar limpo sem erros e sem warnings em `cargo check` dentro de `/core`.
2. As entidades centrais (`Table`, `Row`, `Cell`) devem ser desacopladas de qualquer formato de entrada ou saída específico (Princípio da Responsabilidade Única - SOLID).
3. A struct `Config` deve persistir em `table-cli/table-cli.json` dentro do diretório padrão de configurações do sistema operacional (`dirs::config_dir()`), criando pastas intermediárias se não existirem.
4. O `Config` deve armazenar:
   - `style`: `BorderStyle` (`Single` ou `Double`, padrão `Single`);
   - `format`: `TableFormat` (`Auto`, `Markdown`, `Csv`, padrão `Auto`);
   - `delimiter`: caractere opcional para CSV;
   - `align`: `TableAlignment` (`Left`, `Center`, `Right`, padrão `Left`);
   - `width`: string ou enum para largura (`"auto"`, `"80%"`, `"100%"` ou colunas fixas, padrão `"auto"`);
   - `max_col_width`: limite opcional de largura de coluna (u16);
   - `wrap`: booleano indicando se a quebra de linha está habilitada por padrão;
   - `colors`: `ColorConfig` com `frame_fg`, `frame_bg`, `content_fg`, `content_bg` e `color_scope`;
   - `spacing`: `SpacingConfig` com `margin_left`, `margin_top`, `margin_bottom` e `padding_horizontal`.
5. A trait `TableParser` deve definir o contrato canônico `fn parse(&self, input: &str) -> Result<Table, ParseError>` (Strategy Pattern).
6. A trait `TableRenderer` deve definir o contrato canônico `fn render(&self, table: &Table, layout: &LayoutConfig, colors: &ColorConfig, spacing: &SpacingConfig) -> String` (Strategy Pattern).
7. A suite de testes unitários do domínio e da configuração deve ser executável via `cargo test`.

## Resultado esperado

Projeto Rust devidamente estruturado em `/core`, compilando com sucesso via `cargo check` e `cargo test`, com tipos de domínio seguros, contratos de abstração (traits) e sistema de configuração persistível idêntico ao padrão CDD pronto para suportar todas as etapas seguintes.

## Critérios de aceite

- [x] Arquivo `core/Cargo.toml` criado e configurado com metadados e dependências corretas (incluindo `dirs`, `textwrap`, `crossterm`).
- [x] Módulos `domain`, `config`, `parser`, `renderer` e `mcp` devidamente organizados em `core/src/`.
- [x] Módulo `core/src/config/mod.rs` implementa `Config::load()`, `Config::save()` e `Config::config_path()`.
- [x] Traits `TableParser` e `TableRenderer` formalizadas em `core/src/domain/`.
- [x] Entidades `Table`, `Row`, `Cell`, `LayoutConfig`, `ColorConfig` e `SpacingConfig` implementadas.
- [x] `cargo check` e `cargo test` executam em `/core` sem falhas (6 testes unitários passando).
- [x] Documentação de progresso atualizada em `status.md` e `timeline.md`.

## Impacto

- Usuários / operadores: fundação sólida para build nativo, configuração persistente automática e modelos tipados para cores, layout e margens.
- Arquitetura: separação estrita entre domínio, configuração, adaptadores de entrada (parsers), adaptadores de saída (renderers) e interfaces de transporte (CLI/MCP).
- Documentação: contratos e arquitetura formalizados.

## Arquivos afetados

- `core/Cargo.toml`
- `core/src/main.rs`
- `core/src/domain/mod.rs`
- `core/src/config/mod.rs`
- `core/src/parser/mod.rs`
- `core/src/renderer/mod.rs`
- `core/src/mcp/mod.rs`
- `status.md`
- `timeline.md`

## Validações

- [x] Executar `cargo check` dentro de `/core` e obter código de retorno 0.
- [x] Executar `cargo test` dentro de `/core` confirmando sucesso dos testes de domínio e serialização/desserialização do `Config`.

## Riscos

- Dependências de terminal em ambientes headless (sem TTY): mitigado tratando a detecção de tamanho do terminal com valor fallback seguro (ex: 80 colunas padrão).

## Próxima spec

- `specs/to-do/spec-02-parsers-e-renderizador.md`
