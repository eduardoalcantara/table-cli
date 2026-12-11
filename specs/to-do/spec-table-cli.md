# Spec de Produto — Utilitário CLI e Servidor MCP `table-cli` em Rust

## Objetivo

Implementar em `/core` um utilitário CLI e servidor MCP de alta performance em Rust, denominado `table-cli`. A ferramenta recebe tabelas não alinhadas nos formatos Markdown ou CSV (via argumento inline, arquivo ou stdin/pipe) e renderiza tabelas perfeitamente alinhadas com bordas em caracteres ASCII estendidos (linha simples ou dupla), suporte opcional a cores (letra e fundo para moldura e conteúdo, com escopo na tabela ou na linha inteira), controle de margens externas e padding interno, dimensionamento responsivo na tela (largura automática, percentual da tela como 80% ou 100%, ou largura fixa em colunas), alinhamento horizontal no terminal (esquerda, centro, direita), quebra automática de texto de células longas (word wrap) e persistência de preferências em arquivo de configuração do usuário (padrão CDD). O resultado pode ser exibido no terminal (stdout) ou gravado em arquivo.

## Dependências

- Relação com `spec-root.md`: atende diretamente ao propósito e escopo do produto principal, centralizado em `/core`.
- Specs anteriores: nenhuma (primeira especificação de domínio).
- Referência de padrão de configuração persistível: projeto CDD (`G:\Meu Drive\02_projects\os\linux_commands\cdd`).
- Pré-requisitos técnicos: Rust / Cargo 1.91+ instalado no ambiente local.

## Escopo

- Projeto Rust em `/core` configurado via `Cargo.toml`.
- Módulo de Domínio e Configuração (`core/src/domain/` e `core/src/config/`):
  - Entidades de tabela (`Table`, `Row`, `Cell`).
  - Configuração persistente (`Config`) armazenada em `~/.config/table-cli/table-cli.json` (ou `%APPDATA%\table-cli\table-cli.json` via crate `dirs`).
  - Preferências persistíveis:
    - Estilo de borda: `single`, `double`;
    - Formato padrão: `auto`, `md`, `csv` e delimitador CSV opcional;
    - Alinhamento horizontal na tela: `left`, `center`, `right`;
    - Dimensionamento de largura: automático (`auto`), percentual do terminal (`80%`, `100%`) ou colunas fixas (`N`);
    - Quebra de linha / wrap: crescimento automático pelo conteúdo vs quebra em células longas (`wrap`, `max_col_width`);
    - Cores: `frame_fg`, `frame_bg`, `content_fg`, `content_bg`, `color_scope` (`table` vs `full-line`);
    - Espaçamentos: `margin_left`, `margin_top`, `margin_bottom`, `padding_horizontal`.
- Módulo de Parsing (`core/src/parser/`):
  - Parser de Markdown: identifica cabeçalhos, separadores (`|---|`) e linhas de dados, ignorando desalinhamentos de espaços originais.
  - Parser de CSV: suporta delimitadores usuais (vírgula `,`, ponto-e-vírgula `;`, tab `\t`) e campos entre aspas.
  - Auto-detecção de formato (`md` vs `csv`) quando não explicitado.
- Módulo de Renderização e Estilização (`core/src/renderer/`):
  - Cálculo de largura ideal por coluna com suporte a caracteres Unicode (`unicode-width`) realizado no texto bruto sem interferência de códigos de escape ANSI.
  - Conjunto de caracteres de linha simples (`┌ ─ ┬ ┐ │ ├ ┼ ┤ └ ┴ ┘`) e linha dupla (`╔ ═ ╦ ╗ ║ ╠ ╬ ╣ ╚ ╩ ╝`).
  - Quebra de linha e dimensionamento (`textwrap`):
    - Modo automático: as colunas expandem conforme o maior conteúdo da célula.
    - Modo com largura fixa / limitada: quebra o texto de células longas em múltiplas sub-linhas alinhadas sem distorcer as bordas laterais.
  - Posicionamento no terminal (`crossterm` / detecção de largura):
    - Alinhamento horizontal: esquerda (`left`), centro (`center`) ou direita (`right`) baseado na largura do terminal.
    - Aproveitamento de largura: ajusta a largura da tabela para percentuais do terminal (ex: `80%`, `100%`).
  - Sistema de cores ANSI/TrueColor para moldura (frame) e dados (content), permitindo configurar `fg` (texto) e `bg` (fundo) individualmente.
  - Escopo de aplicação de cor: `table` (apenas as células e bordas) ou `full-line` (estende a cor de fundo por toda a linha da tabela até a margem do terminal).
  - Controle de margens externas (linhas em branco superior/inferior e recuo à esquerda) e padding interno horizontal (espaços entre a borda e o texto).
- Interface de Linha de Comando (CLI):
  - Entrada: `--input <TEXTO>`, `--file <CAMINHO>` ou via `stdin` (pipe).
  - Configuração: `--format <md|csv|auto>`, `--style <single|double>`, delimitador CSV opcional `--delimiter <CHAR>`.
  - Opções de layout e alinhamento: `--align <left|center|right>`, `--width <auto|80%|100%|N>`, `--max-col-width <N>`, `--wrap`.
  - Opções de cor: `--frame-fg <COR>`, `--frame-bg <COR>`, `--content-fg <COR>`, `--content-bg <COR>`, `--color-scope <table|full-line>`, `--no-color`.
  - Opções de espaçamento: `--margin-left <N>`, `--margin-top <N>`, `--margin-bottom <N>`, `--padding <N>`.
  - Gerenciamento de preferências: `--save-config` (salva configurações atuais como padrão), `--reset-config` (restaura padrão de fábrica), `--config-path` (exibe caminho do arquivo JSON).
  - Saída: padrão no terminal (stdout) ou `--output <ARQUIVO>` para persistência direta (com desativação automática de ANSI ao gravar em arquivo, salvo se forçado).
- Modo MCP (Model Context Protocol):
  - Subcomando `table-cli mcp` ou flag `--mcp` para rodar como servidor stdio JSON-RPC.
  - Exposição da ferramenta MCP `format_table` com parâmetros: `table_content` (obrigatório), `format`, `style`, `align`, `width`, `max_col_width`, `wrap`, `frame_fg`, `frame_bg`, `content_fg`, `content_bg`, `color_scope`, `margin_left`, `padding`, `no_color`.
- Scripts de produto em `core/scripts/`:
  - `core/scripts/build.ps1` e `core/scripts/build.sh` para compilação local.
  - `core/scripts/test.ps1` e `core/scripts/test.sh` para execução de bateria de testes.
  - `core/scripts/install.ps1` e `core/scripts/install.sh` com suporte a `--uninstall`.
- Manuais de Uso (Spec 05):
  - Manual do Usuário Humano (`docs/MANUAL_USUARIO.md`) e Manual do Agente de IA (`docs/MANUAL_AGENTE_MCP.md`), implementados após conclusão e testes do sistema.

## Fora de escopo

- Suporte a formatos binários proprietários (XLSX, ODS) ou HTML/LaTeX.
- Interface gráfica de usuário (GUI).
- Hospedagem remota / servidores HTTP/REST (o servidor MCP opera via stdio para uso local por agentes).

## Requisitos

1. O binário compilado deve ser standalone, rápido e executável via linha de comando.
2. Suportar piping no shell (ex: `cat tabela.csv | table-cli` ou `table-cli -f dados.md -s double`).
3. O parsing deve normalizar linhas com número desigual de colunas (preenchendo células faltantes com espaço vazio).
4. Suportar saída direta em arquivo sem corromper codificação UTF-8 (`--output caminho/tabela.txt`), removendo sequências de cores ANSI para gerar arquivos de texto limpos.
5. O cálculo de largura de colunas deve ignorar sequências de escape ANSI para garantir alinhamento perfeito.
6. A quebra de linha (word wrap) deve dividir células longas em múltiplas sub-linhas mantendo alinhamento vertical rigoroso de cada linha da tabela.
7. O alinhamento horizontal (center, right) deve posicionar a tabela suavemente no terminal com base na largura atual da tela.
8. As preferências do usuário devem persistir em `table-cli.json` e ser carregadas automaticamente quando não houver flags na linha de comando.
9. No modo MCP, implementar o protocolo stdio com `tools/call` aceitando estilização de cores, alinhamentos, margens e quebra de linha.
10. Cobrir parsers, renderizador, cores, alinhamento e persistência com testes automatizados em Rust (`cargo test`).

## Resultado esperado

Um binário em `/core/target/release/table-cli` capaz de formatar tabelas brutas Markdown e CSV em tabelas ASCII de altíssimo acabamento visual, com suporte a crescimento automático ou quebra de linha fixa, alinhamento na tela (esquerda, centro, direita), percentual de largura (ex: 80%, 100%), cores customizadas, controle de margens/padding, preferências salvas em arquivo de configuração e manuais de uso completos para humanos e agentes.

## Critérios de aceite

- [ ] Estrutura Rust criada em `/core` com compilação sem warnings via `cargo build`.
- [ ] Módulo de configuração carrega e salva preferências em `table-cli.json` conforme padrão CDD.
- [ ] Parser Markdown e CSV extraem células e cabeçalhos corretamente.
- [ ] Renderizador gera bordas simples e duplas respeitando largura visual Unicode, cores, margens e padding.
- [ ] Quebra de linha inteligente (word wrap) funciona sem quebrar as bordas laterais.
- [ ] Alinhamento na tela (esquerda, centro, direita) e largura proporcional funcionam na CLI e no terminal.
- [ ] Opção de escopo de cores (`table` vs `full-line`) implementada corretamente.
- [ ] CLI aceita todas as flags de dados, layout, cores, margens, padding e persistência de configuração.
- [ ] Subcomando `mcp` inicializa e atende requisições de ferramentas via stdio com suporte a todos os parâmetros.
- [ ] Bateria de testes unitários passando (`cargo test`).
- [ ] Scripts de compilação/teste/instalação presentes em `core/scripts/`.
- [ ] Manuais completos em `docs/MANUAL_USUARIO.md` e `docs/MANUAL_AGENTE_MCP.md` elaborados na Spec 05.
- [ ] Documentação de progresso atualizada em `status.md` e `timeline.md`.

## Impacto

- Usuários / operadores: flexibilidade total de formatação, desde tabelas simples e rápidas até tabelas centralizadas, coloridas e ajustadas perfeitamente ao monitor.
- Agentes de IA: capacidade de produzir tabelas visualmente atraentes e adequadas a qualquer largura de tela.
- Arquitetura: produto modular, robusto e autocontido em `/core`.

## Arquivos afetados

- `specs/to-do/spec-table-cli.md`
- `core/Cargo.toml`
- `core/src/main.rs`
- `core/src/config/mod.rs`
- `core/src/domain/mod.rs`
- `core/src/parser/mod.rs`
- `core/src/renderer/mod.rs`
- `core/src/mcp/mod.rs`
- `core/scripts/build.ps1` / `core/scripts/build.sh`
- `core/scripts/test.ps1` / `core/scripts/test.sh`
- `core/scripts/install.ps1` / `core/scripts/install.sh`
- `docs/MANUAL_USUARIO.md`
- `docs/MANUAL_AGENTE_MCP.md`
- `status.md`
- `timeline.md`

## Validações

- [ ] `cargo test` em `/core` executando com 100% de sucesso.
- [ ] Teste CLI com alinhamento centralizado: `table-cli -i "|a|b|\n|1|2|" --align center`.
- [ ] Teste CLI com aproveitamento de tela: `table-cli -f input.csv --width 80%`.
- [ ] Teste CLI com quebra de linha em células longas: `table-cli -i "|Item|Descricao|\n|1|Texto muito longo que precisa ser quebrado|" --max-col-width 20`.
- [ ] Teste de persistência: `table-cli --style double --align center --save-config`.
- [ ] Teste MCP manual via envio de JSON-RPC `tools/call` no stdio.

## Riscos

- Quebra de linha em células de tamanhos diferentes desalinhar a altura das colunas: mitigado calculando a altura máxima por linha lógica e preenchendo as células menores com sub-linhas em branco.

## Especificações de Implementação Filhas

1. `specs/done/spec-01-estrutura-base-core.md` (Concluída): Estrutura base do projeto Rust em `/core`, modelo de domínio, dependências (`textwrap`, `crossterm`, `dirs`, etc.) e módulo de configuração persistível (padrão CDD).
2. `specs/done/spec-02-parsers-e-renderizador.md` (Concluída): Parsers (Markdown e CSV), cálculo de largura Unicode, quebra de linha inteligente (word wrap), alinhamento de tela (center/right/width%), motor de cores e renderizador ASCII.
3. `specs/done/spec-03-cli-e-servidor-mcp.md` (Concluída): Interface CLI com flags de layout/alinhamento/wrap/cor/config e servidor MCP via stdio com schema estendido para agentes de IA.
4. `specs/done/spec-04-scripts-produto-e-validacao.md` (Concluída): Scripts de produto em `core/scripts/` e validação completa.
5. `specs/done/spec-05-manuais-de-uso.md` (Concluída): Redação dos manuais de uso para o usuário humano e para o agente de IA após a implementação e testes do sistema.

## Próxima spec

- Nenhuma. O ciclo das specs 01 a 05 está concluído.
