# Spec 05 — Manuais de Uso (Usuário Humano e Agente de IA)

## Objetivo

Redigir os manuais canônicos e exaustivos de uso do utilitário `table-cli` após a conclusão e validação integral das etapas de implementação (Specs 01 a 04): o Manual do Usuário Humano (`docs/MANUAL_USUARIO.md`) focado na CLI, scripts e preferências, e o Manual do Agente de IA (`docs/MANUAL_AGENTE_MCP.md`) focado no protocolo MCP, schemas e integração com LLMs.

## Dependências

- Relação com `spec-root.md`: cumpre o princípio fundacional de repositório documentado e operação sem ambiguidade.
- Specs anteriores:
  - `specs/to-do/spec-01-estrutura-base-core.md` (concluída)
  - `specs/to-do/spec-02-parsers-e-renderizador.md` (concluída)
  - `specs/to-do/spec-03-cli-e-servidor-mcp.md` (concluída)
  - `specs/to-do/spec-04-scripts-produto-e-validacao.md` (concluída e testada)
- Pré-requisitos técnicos: produto totalmente funcional e com suite de testes e relatório validados.

## Escopo

- Elaboração do **Manual do Usuário Humano** (`docs/MANUAL_USUARIO.md`):
  - Introdução e casos de uso típicos (relatórios, documentação, visualização no terminal);
  - Guia de instalação e desinstalação via `core/scripts/install.ps1` e `install.sh` (com `--uninstall`);
  - Guia de uso da CLI:
    - Modos de entrada: argumentos inline (`--input`), leitura de arquivos (`--file`) e pipelines UNIX/PowerShell (`stdin`);
    - Modos de saída: exibição na tela e exportação limpa para arquivos (`--output`);
    - Estilos de moldura: linha simples (`single`) e linha dupla (`double`);
    - Posicionamento e alinhamento na tela: alinhamento horizontal (`--align left|center|right`) e largura da tela (`--width auto|100%|80%|N`);
    - Quebra de linha de células longas: modo automático de crescimento pelo conteúdo vs largura fixa com quebra de linha inteligente (`wrap`);
    - Guia de cores: moldura vs conteúdo, cores de letra e fundo (`--frame-fg`, `--frame-bg`, `--content-fg`, `--content-bg`), escopo de linha (`--color-scope table|full-line`) e desativação (`--no-color`);
    - Controle de espaçamentos: margens externas (`--margin-left`, `--margin-top`, `--margin-bottom`) e padding interno (`--padding`);
    - Gerenciamento de preferências persistentes (padrão CDD): `--save-config`, `--reset-config`, `--config-path` e anatomia do arquivo `table-cli.json`;
    - Galeria de exemplos práticos (com tabelas de amostra antes e depois).
- Elaboração do **Manual do Agente de IA** (`docs/MANUAL_AGENTE_MCP.md`):
  - Visão geral do servidor MCP integrado via `stdio`;
  - Guia de configuração para clientes MCP (Cursor IDE via `.cursor/mcp.json`, Claude Desktop via `claude_desktop_config.json`, etc.);
  - Especificação detalhada da ferramenta `format_table`:
    - Descrição dos parâmetros: `table_content`, `format`, `style`, `align`, `width`, `max_col_width`, `wrap`, `frame_fg`, `frame_bg`, `content_fg`, `content_bg`, `color_scope`, `margin_left`, `padding`, `no_color`;
    - Schemas JSON rigorosos com tipos de dados e valores padrão;
  - Boas práticas para IA: quando formatar tabelas compactas vs expandidas, quando usar cores para destaque sem poluição visual, e como respeitar preferências globais do usuário;
  - Exemplos completos de intercâmbio de mensagens JSON-RPC (`initialize`, `tools/list`, `tools/call`);
  - Diagnóstico de falhas e regras de isolamento de streams (`stderr` para logs, `stdout` exclusivo para JSON).
- Atualização do índice documental em `docs/readme.md` e referências cruzadas em `readme.md`.

## Fora de escopo

- Implementação de novas funcionalidades de código ou refatoração no motor Rust (todo o código já deve estar congelado e testado nas specs 01 a 04).
- Geração de sites externos de documentação (a documentação permanece contida no repositório em formato Markdown).

## Requisitos

1. O manual do usuário humano deve ser acessível tanto para iniciantes em linha de comando quanto para usuários avançados de shell scripts.
2. Todos os comandos e flags exemplificados nos manuais devem ser testados e validados contra a versão compilada final do binário.
3. O manual do agente de IA deve fornecer snippets prontos de configuração JSON para inclusão direta em configurações do Cursor e do Claude Desktop.
4. Os manuais devem conter exemplos visuais renderizados em blocos de código com a representação fiel das bordas ASCII.

## Resultado esperado

Dois manuais completos, detalhados e autoexplicativos em `docs/` (`MANUAL_USUARIO.md` e `MANUAL_AGENTE_MCP.md`), capacitando tanto humanos quanto IAs a explorarem 100% das capacidades do `table-cli`.

## Critérios de aceite

- [ ] Arquivo `docs/MANUAL_USUARIO.md` criado cobrindo todos os parâmetros da CLI, cores, alinhamentos, quebra de linha, pipes e configuração persistente.
- [ ] Arquivo `docs/MANUAL_AGENTE_MCP.md` criado cobrindo setup MCP, schema de ferramentas, protocolo JSON-RPC e boas práticas para agentes.
- [ ] Exemplos e snippets testados e correspondentes ao binário final.
- [ ] `docs/readme.md` e `readme.md` atualizados referenciando os novos manuais.
- [ ] Documentação de progresso atualizada em `status.md` e `timeline.md`.

## Impacto

- Usuários / operadores: onboarding imediato e consulta rápida de sintaxe e exemplos.
- Agentes de IA: documentação clara para auto-instrução e uso eficiente da ferramenta MCP sem alucinações de parâmetros.
- Documentação: repositório 100% documentado para humanos e agentes.

## Arquivos afetados

- `docs/MANUAL_USUARIO.md`
- `docs/MANUAL_AGENTE_MCP.md`
- `docs/readme.md`
- `readme.md`
- `status.md`
- `timeline.md`

## Validações

- [ ] Revisão textual garantindo clareza e precisão técnica.
- [ ] Execução dos exemplos do manual no terminal e conferência das saídas esperadas.

## Riscos

- Divergência entre comandos documentados e comportamento real do binário: mitigado executando esta spec estritamente após a conclusão e congelamento dos testes da Spec 04.

## Próxima spec

- Nenhuma (conclusão do ciclo de vida da versão 1.0).
