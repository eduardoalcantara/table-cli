# Spec 02 — Parsers (Markdown e CSV), Cálculo de Largura, Layout (Wrap/Alinhamento), Cores e Renderizador ASCII

## Objetivo

Implementar os módulos de parsing para extração e normalização de tabelas (Markdown e CSV com auto-detecção), o cálculo de largura visual Unicode, o motor de quebra inteligente de texto em células longas (word wrap), o posicionamento no terminal (alinhamento esquerda, centro, direita e percentual da tela), o controle de margens/padding e a renderização de tabelas ASCII estendidas (linha simples ou dupla) com suporte a estilização por cores.

## Dependências

- Relação com `spec-root.md`: constrói a lógica de negócio, layout, quebra de linha e estilização estética em `/core`.
- Specs anteriores: `specs/to-do/spec-01-estrutura-base-core.md`.
- Pré-requisitos técnicos: modelo de domínio, structs de estilo (`LayoutConfig`, `ColorConfig`, `SpacingConfig`) e traits (`TableParser`, `TableRenderer`) definidos.

## Escopo

- Implementação do parser Markdown (`core/src/parser/markdown.rs`):
  - Extração de linhas de tabela delimitadas por pipe (`|`).
  - Limpeza de espaços em branco marginais de cada célula (`trim`).
  - Identificação e descarte das linhas separadoras de sintaxe do Markdown (ex: `|---|:---:|---:|`).
  - Tolerância a desalinhamentos prévios e ausência de pipes nas extremidades.
- Implementação do parser CSV (`core/src/parser/csv.rs`):
  - Suporte a múltiplos delimitadores padrão: vírgula (`,`), ponto-e-vírgula (`;`), tabulação (`\t`).
  - Suporte a campos contendo aspas e valores escapados via crate `csv`.
  - Tratamento de arquivos com ou sem linha de cabeçalho.
- Implementação do detector automático de formato (`core/src/parser/detector.rs`):
  - Heurística para inspecionar as primeiras linhas do texto de entrada.
  - Se contiver linhas com separadores de pipe (`|`) e linha de separador (`---`), classifica como `Markdown`.
  - Linhas com `|` e sem `,`, `;` ou tab também são `Markdown`, mesmo sem a linha `---`.
  - Caso contrário, testa delimitadores típicos (`,`, `;`, `\t`) para classificar como `Csv`.
  - Mecanismo unificado `parse_table(input: &str, format: TableFormat, delimiter: Option<char>) -> Result<Table, ParseError>`.
- Implementação do cálculo de largura e layout de colunas (`core/src/renderer/width.rs` e `layout.rs`):
  - Determinação da largura visual de cada célula utilizando o crate `unicode-width` (`UnicodeWidthStr::width`) imune a códigos ANSI.
  - Modo de crescimento automático (`AutoGrowth`): cada coluna assume a largura necessária para o maior conteúdo de suas células (mais padding).
  - Modo de quebra de linha / largura fixa (`Wrap`):
    - Se uma largura máxima por coluna for definida (`max_col_width`) ou a tabela precisar caber em uma largura total definida (`width`), o texto da célula é quebrado em múltiplas sub-linhas com `textwrap`.
    - Cada linha lógica (`Row`) passa a ter altura \(H = \max(\text{linhas da célula})\), preenchendo as células mais curtas com espaços em branco para manter a moldura perfeitamente retangular.
  - Dimensionamento total e proporcional (`width`):
    - Se informado em percentual (ex: `80%`, `100%`), detecta a largura do terminal via `crossterm::terminal::size()` e expande ou comprime as colunas proporcionalmente.
- Implementação do alinhamento horizontal na tela (`core/src/renderer/align.rs`):
  - `Left`: tabela renderizada à esquerda com margem esquerda fixa.
  - `Center`: calcula a diferença entre a largura do terminal e a largura da tabela, centralizando horizontalmente por meio de recuo automático à esquerda.
  - `Right`: alinha a tabela colada à margem direita da tela do terminal.
  - Fallback automático para 80 colunas caso a execução seja em ambiente sem TTY (pipe ou arquivo).
- Implementação do motor de cores e ANSI (`core/src/renderer/color.rs`):
  - Suporte a cores nomeadas básicas e valores hexadecimais (`#RRGGBB`).
  - Formatação de sequências de escape ANSI para foreground (`fg`) e background (`bg`).
  - Escopo de aplicação de cor (`ColorScope`):
    - `Table`: aplica a cor de fundo e texto estritamente dentro da moldura da tabela;
    - `FullLine`: aplica a cor de fundo em toda a extensão da linha do terminal.
  - Modo `--no-color`: suprime todas as sequências de escape ANSI, gerando texto puro.
- Implementação do renderizador ASCII (`core/src/renderer/ascii.rs`):
  - Suporte a estilos de borda:
    - Linha simples (`BorderStyle::Single`): `┌ ─ ┬ ┐ │ ├ ┼ ┤ └ ┴ ┘`
    - Linha dupla (`BorderStyle::Double`): `╔ ═ ╦ ╗ ║ ╠ ╬ ╣ ╚ ╩ ╝`
  - Aplicação de margens verticais (`margin_top`, `margin_bottom`) e padding interno horizontal.
  - Montagem de linhas de dados multi-linha (com sub-linhas alinhadas para cada célula).
- Testes unitários cobrindo:
  - Parsers Markdown e CSV com formatos irregulares e acentuação;
  - Quebra de linha (word wrap) em células longas garantindo integridade das bordas verticais;
  - Alinhamento horizontal na tela (centro, direita, esquerda);
  - Renderização com percentual de tela (ex: 80% e 100%);
  - Renderização comparada contra gabaritos esperados (single, double, com e sem cores).

## Fora de escopo

- Parser de sintaxes complexas como células mescladas (rowspan/colspan).
- Saída em formatos binários (PDF, imagens).
- Interface de linha de comando CLI e servidor MCP (escopo da Spec 03).
- Redação dos manuais de uso (escopo da Spec 05).

## Requisitos

1. O parser Markdown deve descartar linhas separadoras sintáticas (`|---|---|`) sem poluir os dados da tabela.
2. Toda tabela gerada pelos parsers deve ser normalizada automaticamente (`Table::normalize`), garantindo número uniforme de colunas.
3. No modo de quebra de linha (`wrap`), células com parágrafos ou textos longos devem ser quebradas por palavra (`textwrap`) sem quebrar a borda lateral da coluna.
4. Quando uma linha possuir células com quantidades diferentes de sub-linhas, todas as células daquela linha devem ser preenchidas verticalmente para manter altura uniforme.
5. O alinhamento horizontal (`center`, `right`) deve posicionar a tabela no terminal através de espaços de indentação calculados dinamicamente com base no tamanho do terminal.
6. A largura percentual (`80%`, `100%`) deve distribuir a largura total entre as colunas sem exceder a área visível do terminal.
7. As cores de moldura (`frame`) e de conteúdo (`content`) devem ser aplicadas de forma independente.
8. No modo sem cores (`no_color`), a string gerada não deve conter nenhum byte de escape ANSI (`\x1b[`).

## Resultado esperado

Módulos de parsing e renderização finalizados e amplamente testados, capazes de processar qualquer entrada Markdown ou CSV e renderizá-la em uma tabela ASCII estendida visualmente impecável, com suporte a crescimento automático ou quebra de linha inteligente, alinhamento na tela, cores vibrantes ou limpas e espaçamentos customizáveis.

## Critérios de aceite

- [x] Parser Markdown converte tabelas desalinhadas e descarta separadores `---`.
- [x] Parser CSV processa delimitadores variados (`,`, `;`, `\t`).
- [x] Auto-detecção identifica formato Markdown e CSV corretamente.
- [x] Quebra de linha (word wrap) divide células longas mantendo colunas e bordas perfeitamente alinhadas.
- [x] Alinhamento na tela (`left`, `center`, `right`) e largura percentual calculam espaços corretamente.
- [x] Cálculo de largura visual imune a tags ANSI e preciso com caracteres Unicode.
- [x] Suporte a cores de moldura (`frame_fg`, `frame_bg`) e conteúdo (`content_fg`, `content_bg`) nos escopos `Table` e `FullLine`.
- [x] Margens externas e padding interno horizontal personalizáveis.
- [x] Bateria de testes unitários passando em `cargo test`.
- [x] Documentação de progresso atualizada em `status.md` e `timeline.md`.

## Impacto

- Usuários / operadores: tabelas bonitas mesmo com textos longos, perfeitamente posicionadas e centralizadas na tela.
- Arquitetura: total separação entre lógica de dados (parsing), dimensionamento/quebra (layout), estilo (cores) e saída.
- Documentação: regras de renderização, quebra e alinhamento formalizadas.

## Arquivos afetados

- `core/src/parser/mod.rs`
- `core/src/parser/markdown.rs`
- `core/src/parser/csv.rs`
- `core/src/parser/detector.rs`
- `core/src/renderer/mod.rs`
- `core/src/renderer/ascii.rs`
- `core/src/renderer/layout.rs`
- `core/src/renderer/align.rs`
- `core/src/renderer/width.rs`
- `core/src/renderer/color.rs`
- `status.md`
- `timeline.md`

## Validações

- [x] `cargo test` executado em `/core` passando todos os testes de parsing, quebra de linha e renderização.
- [x] Teste de quebra de linha em célula com 100 caracteres e `--max-col-width 20`, conferindo a altura correta da linha e alinhamento de bordas.
- [x] Teste de centralização horizontal: conferir quantidade de espaços injetados à esquerda com base no tamanho do terminal.

## Riscos

- Palavras individuais maiores que a largura máxima da coluna: mitigado configurando o `textwrap` para quebrar palavras que excedam o limite (`break_words: true`).

## Próxima spec

- `specs/done/spec-03-cli-e-servidor-mcp.md`
