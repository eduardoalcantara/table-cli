# status.md — snapshot do estado atual

## Última atualização

2026-12-11

## Resumo do estado atual

Etapa 1 concluída com sucesso! Pacote Cargo `table-cli` criado em `/core`, entidades de domínio (`Table`, `Row`, `Cell`), structs de configuração de layout, cores e espaçamento, traits (`TableParser`, `TableRenderer`) e módulo de configuração persistente `Config` (padrão CDD com `dirs::config_dir()`) totalmente implementados e aprovados com 6 testes unitários em `cargo test`. A `spec-01-estrutura-base-core.md` foi movida para `specs/done/`. Repositório pronto para a Etapa 2 (`specs/to-do/spec-02-parsers-e-renderizador.md`).

## Tarefas concluídas

- Conversão de saída do modo template realizada.
- Remoção completa de regras e referências de CCIA a pedido do usuário.
- Atualização de `spec-root.md` e `readme.md` com escopo completo do produto.
- Elaboração e refinamento da spec macro `specs/to-do/spec-table-cli.md` e specs filhas (01 a 05).
- Restrição de validação da árvore mínima apenas para pedidos explícitos ou nova janela de chat em `rules.md`, `flow.md` e `AGENTS.md`.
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

## Tarefas pendentes

- Executar a implementação da Etapa 2 conforme `specs/to-do/spec-02-parsers-e-renderizador.md`.
- Executar a implementação da Etapa 3 conforme `specs/to-do/spec-03-cli-e-servidor-mcp.md`.
- Executar a implementação da Etapa 4 conforme `specs/to-do/spec-04-scripts-produto-e-validacao.md`.
- Executar a redação dos manuais conforme `specs/to-do/spec-05-manuais-de-uso.md`.

## Riscos

- Células longas com palavras gigantes desformatarem larguras: mitigado pelo uso de quebra de palavras forçada (`break_words: true`) no `textwrap`.
- Sequências de escape ANSI distorcerem alinhamento de colunas: mitigado calculando a largura visual no texto puro antes da aplicação de cores.

## Próximos passos

- Iniciar a implementação da `specs/to-do/spec-02-parsers-e-renderizador.md` (desenvolvimento dos parsers Markdown e CSV, cálculo de largura Unicode, motor de cores e renderizador ASCII).

## Mudanças recentes

- Cópia de trabalho em `D:\proj\infra-local\core\tool\table-cli`, com o histórico deste chat religado a essa pasta no Cursor.
- Conclusão da Spec 01: estrutura base em `/core`, domínio, persistência `Config` (padrão CDD) e 6 testes unitários passando com sucesso. Arquivo movido para `specs/done/spec-01-estrutura-base-core.md`.
