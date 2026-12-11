# status.md — snapshot do estado atual

## Última atualização

2026-12-11

## Resumo do estado atual

Etapa 5 concluída. Os manuais do usuário e do agente estão em `docs/MANUAL_USUARIO.md` e `docs/MANUAL_AGENTE_MCP.md`. Os exemplos foram conferidos no binário release `0.1.0`. A `spec-05-manuais-de-uso.md` foi movida para `specs/done/`. O ciclo das specs 01 a 05 está concluído. O cabeçalho dos scripts passou a ser uma tabela desenhada pelo `table-cli`, sem caixa montada dentro do script.

## Tarefas concluídas

- Conversão de saída do modo template realizada.
- Remoção completa de regras e referências de CCIA a pedido do usuário.
- Atualização de `spec-root.md` e `readme.md` com escopo completo do produto.
- Elaboração e refinamento da spec macro `specs/to-do/spec-table-cli.md` e specs filhas (01 a 05).
- Restrição de validação da árvore mínima: `scripts/validation/validate-structure.ps1` e `validate-structure.sh` só rodam quando o usuário pede, em `rules.md`, `flow.md` e `AGENTS.md`.
- **Implementação completa da Spec 01 (`specs/done/spec-01-estrutura-base-core.md`)**:
  - `core/Cargo.toml` configurado com `clap`, `serde`, `serde_json`, `dirs`, `csv`, `unicode-width`, `textwrap`, `crossterm` e `tempfile`.
  - Módulo `core/src/domain/` com entidades `Table`, `Row`, `Cell`, enums e structs de configuração (`LayoutConfig`, `ColorConfig`, `SpacingConfig`) e traits.
  - Módulo `core/src/config/` com `Config::load()`, `Config::save()`, `Config::reset()` e `Config::config_path()`.
  - 6 testes unitários passando com 100% de sucesso via `cargo test`.
  - Execução validada via `cargo run`.
- **Renomeação do produto para `table-cli`**:
  - Pacote e binário Cargo atualizados para `table-cli`.
  - Configuração persistente atualizada para pasta e arquivo `table-cli/table-cli.json`.
  - Specs, documentação e citações renomeadas de `ascii-table` para `table-cli`.
- **Implementação completa da Spec 02 (`specs/done/spec-02-parsers-e-renderizador.md`)**:
  - Parsers Markdown e CSV, com detecção automática e normalização de colunas.
  - Layout com crescimento automático, quebra por palavra, largura percentual e alinhamento na tela.
  - Cores de moldura e conteúdo, escopos `table` e `full-line`, e bordas simples e duplas.
  - 25 testes unitários passando em `cargo test`.
- **Implementação completa da Spec 03 (`specs/done/spec-03-cli-e-servidor-mcp.md`)**:
  - CLI com flags de entrada, layout, cores, margens, padding e persistência (`--save-config`, `--reset-config`, `--config-path`).
  - Servidor MCP em stdio (`table-cli mcp` ou `--mcp`), com `initialize`, `ping`, `tools/list` e `tools/call` da ferramenta `format_table`.
  - 31 testes passando em `cargo test`.
- **Implementação completa da Spec 04 (`specs/done/spec-04-scripts-produto-e-validacao.md`)**:
  - `build`, `test` e `install` em PowerShell e Bash, com `--quiet`, `--force`, `--log` e `--uninstall`.
  - Fixtures em `core/tests/fixtures/` e relatório em `reports/2026-12-11-spec-04-validacao.md`.
  - `validate-structure.ps1` aprovado, com 59 itens.
- **Implementação completa da Spec 05 (`specs/done/spec-05-manuais-de-uso.md`)**:
  - `docs/MANUAL_USUARIO.md` com CLI, instalação, layout, cores, margens e configuração.
  - `docs/MANUAL_AGENTE_MCP.md` com stdio, schema de `format_table` e a troca JSON-RPC testada.

## Tarefas pendentes

- Nenhuma das specs 01 a 05.

## Riscos

- Células longas com palavras gigantes desformatarem larguras: mitigado pelo uso de quebra de palavras forçada (`break_words: true`) no `textwrap`.
- Sequências de escape ANSI distorcerem alinhamento de colunas: mitigado calculando a largura visual no texto puro antes da aplicação de cores.

## Próximos passos

- Nenhuma spec pendente no ciclo 01 a 05.

## Mudanças recentes

- Cabeçalho dos scripts: `rules-scripts.md` e o resumo em `rules.md` exigem que o script chame `table-cli.exe` (Windows) ou `table-cli` (Linux). `build`, `test`, `install` e `validate-structure` deixaram de imprimir o título em texto puro.
- Conclusão da Spec 05: manuais do usuário e do agente, com exemplos conferidos no binário release. Arquivo movido para `specs/done/spec-05-manuais-de-uso.md`.
- `scripts/validation/validate-structure.ps1` e `validate-structure.sh` só rodam quando o usuário pede. Nova janela de chat e spec não autorizam essa execução.
- Conclusão da Spec 04: scripts de produto, fixtures, instalação reversível e validação da árvore mínima. Relatório em `reports/2026-12-11-spec-04-validacao.md`.
- Conclusão da Spec 03: CLI e servidor MCP via stdio, com 31 testes passando. Arquivo movido para `specs/done/spec-03-cli-e-servidor-mcp.md`.
- Detecção automática: linhas com `|` e sem delimitador CSV (`,`, `;` ou tab) passam a ser Markdown, para os exemplos da CLI sem a linha `---`.
- Conclusão da Spec 02: parsers, layout, cores e renderizador ASCII, com 25 testes passando. Arquivo movido para `specs/done/spec-02-parsers-e-renderizador.md`.
- Cópia de trabalho em `D:\proj\infra-local\core\tool\table-cli`, com o histórico deste chat religado a essa pasta no Cursor.
- Conclusão da Spec 01: estrutura base em `/core`, domínio, persistência `Config` (padrão CDD) e 6 testes unitários passando com sucesso. Arquivo movido para `specs/done/spec-01-estrutura-base-core.md`.
