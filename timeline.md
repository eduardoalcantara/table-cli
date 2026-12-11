# timeline.md — histórico evolutivo (cronológico reverso)

Entrada nova no topo.

## 2026-12-11

- Cabeçalho dos scripts passou a ser tabela do `table-cli` (`--format md --style single --no-color`). `rules-scripts.md`, o resumo em `rules.md` e os scripts `build`, `test`, `install` e `validate-structure` (`.ps1` e `.sh`) foram ajustados. Sem o binário, o script termina com `FAIL` e não desenha um substituto.
- Concluída a Spec 05 (`specs/done/spec-05-manuais-de-uso.md`): `docs/MANUAL_USUARIO.md` e `docs/MANUAL_AGENTE_MCP.md`, com exemplos de caixa e a troca MCP conferidos no binário release `0.1.0`.
- Regra de governança: `scripts/validation/validate-structure.ps1` e `validate-structure.sh` só são executados quando o usuário pede. Nova janela de chat e spec não autorizam mais essa execução. Ajuste em `rules.md`, `flow.md` e `AGENTS.md`.
- Concluída a Spec 04 (`specs/done/spec-04-scripts-produto-e-validacao.md`): scripts de build, teste e instalação reversível, fixtures de ponta a ponta e validação da árvore mínima. Relatório em `reports/2026-12-11-spec-04-validacao.md`. Os scripts Bash passaram em `bash -n` e não foram executados aqui porque a toolchain fixa o alvo Windows.
- Concluída a Spec 03 (`specs/done/spec-03-cli-e-servidor-mcp.md`): CLI com flags de layout, cores, margens e persistência, e servidor MCP em stdio com a ferramenta `format_table`. `cargo test` com 31 testes aprovados.
- Detecção automática de formato: tabela só com pipes, sem vírgula, ponto-e-vírgula ou tab, é Markdown mesmo sem a linha `---`.
- Concluída a Spec 02 (`specs/done/spec-02-parsers-e-renderizador.md`): parsers Markdown e CSV, detecção automática, quebra de linha, alinhamento, largura percentual, cores e renderizador ASCII. `cargo test` com 25 testes aprovados.
- Cópia de trabalho do repositório criada em `D:\proj\infra-local\core\tool\table-cli` para o Cursor reabrir este chat a partir dessa pasta.
- Renomeação do produto e utilitário de `ascii-table` para `table-cli`: atualizados `core/Cargo.toml`, código Rust (`Config::config_path()`), suite de testes unitários, specs (`spec-table-cli.md`, specs 01 a 05) e documentação raiz.
- Concluída a implementação da Spec 01 (`specs/done/spec-01-estrutura-base-core.md`): estrutura base do projeto Rust em `/core`, entidades de domínio (`Table`, `Row`, `Cell`), persistência `Config` no padrão CDD (`dirs::config_dir()`) e 6 testes unitários aprovados em `cargo test`.
- Atualizadas as regras de governança (`rules.md`, `flow.md`, `AGENTS.md`) para restringir a execução da validação estrutural (`validate-structure`) somente quando solicitado pelo usuário ou ao iniciar uma conversa em nova janela de chat.
- Criada `specs/to-do/spec-05-manuais-de-uso.md` para redação dos manuais de usuário e de agente de IA após a conclusão e testes do sistema.
- Incorporados requisitos de layout avançado em todas as especificações e documentos normativos (`spec-root.md`, `readme.md`, `spec-table-cli.md`, specs 01 a 04):
  - Alinhamento horizontal no terminal: esquerda, centro, direita (`--align`);
  - Dimensionamento responsivo da tabela: automático, colunas fixas ou percentual da tela (`--width 80%`, `100%`);
  - Quebra de linha inteligente por palavra (word wrap com `textwrap`) para células com parágrafos ou textos longos (`--wrap`, `--max-col-width`);
- Incorporados requisitos de cores (moldura e conteúdo, fg e bg, escopo de linha), margens externas (topo, base, esquerda), padding horizontal e sistema de preferências persistentes (padrão CDD).
- Criados documentos de especificação de implementação para as 4 etapas iniciais em `specs/to-do/`:
  - `spec-01-estrutura-base-core.md`: Estrutura base do projeto Rust em `/core`, modelo de domínio e configuração persistível (padrão CDD).
  - `spec-02-parsers-e-renderizador.md`: Parsers (Markdown e CSV), cálculo de largura Unicode, word wrap, alinhamento de tela, motor de cores e renderizador ASCII.
  - `spec-03-cli-e-servidor-mcp.md`: Interface CLI com flags de layout/wrap/cor/config e servidor MCP via stdio com schema estendido.
  - `spec-04-scripts-produto-e-validacao.md`: Scripts de produto em `core/scripts/` e validação completa.

## 2026-11-05

- Definida especificação ativa em `specs/to-do/spec-table-cli.md` para utilitário CLI e MCP em Rust.
- Removidas todas as regras e referências a CCIA após confirmação do usuário.
- Atualizados `spec-root.md` e `readme.md` com propósito e escopo do projeto `table-cli`.
- Saiu do modo template porque o nome da pasta raiz não contém `template`.
