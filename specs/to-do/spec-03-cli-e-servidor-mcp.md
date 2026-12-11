# Spec 03 — Interface CLI e Servidor MCP via stdio

## Objetivo

Implementar a interface de linha de comando (CLI) via `clap` com suporte completo a flags de entrada, layout de tela (alinhamento, largura percentual, quebra de linha), cores, margens, padding e persistência de preferências do usuário (padrão CDD), e o servidor Model Context Protocol (MCP) operando sobre `stdio` via JSON-RPC 2.0 para consumo nativo por agentes de IA.

## Dependências

- Relação com `spec-root.md`: atende ao requisito arquitetural de uso inline, em scripts e como MCP para agentes.
- Specs anteriores: `specs/to-do/spec-02-parsers-e-renderizador.md`.
- Referência de padrão de configuração persistível: projeto CDD (`G:\Meu Drive\02_projects\os\linux_commands\cdd`).
- Pré-requisitos técnicos: módulos de parsing, renderização, layout/wrap, cores e `Config` implementados e testados.

## Escopo

- Interface CLI (`core/src/cli/mod.rs` ou `core/src/main.rs`):
  - Integração com `Config::load()`: a CLI carrega as preferências salvas em `table-cli.json` na inicialização; qualquer argumento passado sobrescreve a preferência para a execução atual.
  - Entrada de dados:
    - `--input <TEXTO>` (ou `-i`): string de tabela fornecida diretamente na linha de comando;
    - `--file <CAMINHO>` (ou `-f`): leitura do conteúdo a partir de arquivo em disco;
    - `stdin` (pipe): leitura contínua quando a entrada for redirecionada (`cat dados.csv | table-cli`) ou quando `--file -` for passado.
  - Parâmetros estruturais:
    - `--style <single|double>` (ou `-s`): estilo da moldura ASCII;
    - `--format <md|csv|auto>`: formato da tabela de entrada;
    - `--delimiter <CHAR>` (ou `-d`): caractere delimitador personalizado para CSV;
    - `--output <CAMINHO>` (ou `-o`): gravação do resultado diretamente em arquivo (desativa cores ANSI por padrão para evitar caracteres espúrios no arquivo).
  - Parâmetros de layout e alinhamento no terminal:
    - `--align <left|center|right>` (ou `-a`): alinhamento horizontal da tabela na tela do terminal;
    - `--width <auto|80%|100%|N>` (ou `-w`): largura alvo da tabela (automática por conteúdo, percentual da tela ou colunas fixas);
    - `--max-col-width <N>`: limite máximo de largura por coluna (força quebra de linha se o conteúdo ultrapassar);
    - `--wrap`: habilita a quebra de linha por palavra (word wrap) em células com textos longos.
  - Parâmetros de cores e estilização:
    - `--frame-fg <COR>`: cor de primeiro plano (letra/traço) da moldura (ex: `cyan`, `blue`, `#00AACC`);
    - `--frame-bg <COR>`: cor de fundo da moldura (ex: `black`, `blue`, `#222222`);
    - `--content-fg <COR>`: cor do texto do conteúdo/células (ex: `white`, `yellow`);
    - `--content-bg <COR>`: cor de fundo do conteúdo/células;
    - `--color-scope <table|full-line>`: escopo de aplicação de cor de fundo (`table` ou `full-line`);
    - `--no-color`: desativa completamente as sequências de escape ANSI (respeita também a variável de ambiente `NO_COLOR`).
  - Parâmetros de margens e padding:
    - `--margin-left <N>`: quantidade de espaços à esquerda da tabela (indentação adicional);
    - `--margin-top <N>`: quantidade de linhas em branco antes da tabela;
    - `--margin-bottom <N>`: quantidade de linhas em branco após a tabela;
    - `--padding <N>`: padding horizontal interno de cada célula (espaços entre texto e borda).
  - Gerenciamento de preferências persistentes (padrão CDD):
    - `--save-config`: grava as configurações/flags atuais no arquivo `table-cli.json` como novo padrão permanente;
    - `--reset-config`: restaura o arquivo de configuração para os padrões de fábrica;
    - `--config-path`: imprime o caminho do arquivo de configuração no disco e encerra.
  - Flags informativas: `--help`, `--version`.
- Servidor MCP (`core/src/mcp/mod.rs`, `server.rs`, `protocol.rs`):
  - Ativação via subcomando `table-cli mcp` ou flag `--mcp`.
  - Comunicação via `stdin`/`stdout` usando JSON-RPC 2.0 delimitado por quebra de linha (`\n`).
  - Isolamento estrito de streams: **qualquer log ou mensagem de erro deve ser enviada exclusivamente para `stderr`** (`eprintln!`), mantendo `stdout` estritamente limpo para payloads JSON.
  - Tratamento dos métodos do protocolo MCP:
    - `initialize`: handshake inicial retornando informações do servidor (`table-cli-mcp`, versão `0.1.0`), capacidades (`tools`) e `protocolVersion`;
    - `notifications/initialized`: recebimento de confirmação de prontidão do cliente;
    - `ping`: resposta vazia (`{}`) para keep-alive;
    - `tools/list`: declaração formal da ferramenta `format_table` com schema JSON estendido:
      - `table_content`: string obrigatória com o texto bruto da tabela;
      - `style`: string opcional (`single` ou `double`);
      - `format`: string opcional (`md`, `csv` ou `auto`);
      - `delimiter`: string opcional com caractere delimitador para CSV;
      - `align`: string opcional (`left`, `center`, `right`);
      - `width`: string opcional (`auto`, `80%`, `100%`, ou número fixo);
      - `max_col_width`: inteiro opcional com largura máxima por coluna;
      - `wrap`: booleano opcional para forçar quebra de linha em células longas;
      - `frame_fg`, `frame_bg`: strings opcionais com cores de moldura;
      - `content_fg`, `content_bg`: strings opcionais com cores de conteúdo;
      - `color_scope`: string opcional (`table` ou `full-line`);
      - `margin_left`: inteiro opcional com recuo à esquerda;
      - `padding`: inteiro opcional com padding horizontal;
      - `no_color`: booleano opcional para forçar texto puro;
    - `tools/call`: execução da formatação com mesclagem inteligente entre os parâmetros fornecidos e o `Config` padrão do usuário, retornando o conteúdo formatado em `{ content: [{ type: "text", text: ... }] }`.
- Testes automatizados:
  - Testes de parsing de comandos CLI (combinações de flags de alinhamento, wrap, largura e cores);
  - Testes de mensagens JSON-RPC simuladas no protocolo MCP com validação dos parâmetros de estilização e layout.

## Fora de escopo

- Transmissão MCP via SSE (Server-Sent Events) ou HTTP remoto (o escopo é estritamente local via stdio).
- Scripts de automação e empacotamento (escopo da Spec 04).
- Redação dos manuais de uso (escopo da Spec 05).

## Requisitos

1. O utilitário deve funcionar perfeitamente em pipes UNIX e PowerShell sem exigir flags extras de terminal interativo.
2. Quando a flag `--output <PATH>` for informada, as sequências de escape ANSI devem ser omitidas para gerar um arquivo legível e limpo, salvo se explicitamente forçado.
3. As opções de layout `--align center` e `--width 80%` devem produzir tabelas centralizadas e proporcionais à tela atual do terminal quando executadas em TTY.
4. A flag `--save-config` deve atualizar o arquivo `table-cli.json` imediatamente, emitindo mensagem de confirmação em `stderr` sem quebrar pipes de dados no `stdout`.
5. No modo MCP, nenhuma saída em texto puro pode vazar para o `stdout`; somente mensagens JSON-RPC válidas são permitidas no `stdout`.
6. O servidor MCP deve responder a requisições contínuas até fechamento do `stdin` (EOF).
7. Se invocado interativamente sem argumentos em terminal TTY, deve exibir instruções breves de uso ou `--help` em vez de travar esperando dados no `stdin`.

## Resultado esperado

Binário completo e integrado, executável como ferramenta CLI expressiva com persistência de preferências de estilo, layout responsivo e como servidor MCP avançado para agentes de IA formatarem tabelas visualmente atraentes e adequadas a qualquer largura de tela.

## Critérios de aceite

- [ ] CLI aceita todas as opções de entrada, saída, estilo, layout (align/width/wrap), cores, margens e padding.
- [ ] Comandos de configuração persistente (`--save-config`, `--reset-config`, `--config-path`) funcionam perfeitamente.
- [ ] Subcomando `table-cli mcp` inicializa servidor JSON-RPC com suporte a todas as propriedades da ferramenta `format_table`.
- [ ] `stdout` no modo MCP permanece estritamente reservado para JSON-RPC.
- [ ] Bateria de testes automatizados de CLI e MCP executam com sucesso via `cargo test`.
- [ ] Documentação de progresso atualizada em `status.md` e `timeline.md`.

## Impacto

- Usuários / operadores: agilidade com configurações salvas e tabelas perfeitamente ajustadas ao gosto do usuário e largura do monitor.
- Agentes de IA: capacidade de produzir tabelas centralizadas, ajustadas a 80% ou 100% da tela e sem estouro de linha via MCP.
- Arquitetura: desacoplamento completo entre transporte, persistência e motor gráfico.

## Arquivos afetados

- `core/src/main.rs`
- `core/src/cli/mod.rs`
- `core/src/config/mod.rs`
- `core/src/mcp/mod.rs`
- `core/src/mcp/server.rs`
- `core/src/mcp/protocol.rs`
- `status.md`
- `timeline.md`

## Validações

- [ ] Teste CLI com alinhamento e largura: `cargo run --manifest-path core/Cargo.toml -- -i "|a|b|\n|1|2|" --align center --width 80%`.
- [ ] Teste CLI com quebra de linha: `cargo run --manifest-path core/Cargo.toml -- -i "|id|desc|\n|1|texto longo repetido texto longo repetido|" --max-col-width 15`.
- [ ] Teste de persistência: salvar preferências com `--save-config` e verificar leitura automática na próxima execução.
- [ ] Teste MCP enviando via echo mensagens `initialize` e `tools/call` com parâmetros de alinhamento e quebra de linha.

## Riscos

- Bloqueio involuntário de `stdin`: mitigado checando `std::io::stdin().is_terminal()` antes de aguardar leitura em pipes interativos.

## Próxima spec

- `specs/to-do/spec-04-scripts-produto-e-validacao.md`
