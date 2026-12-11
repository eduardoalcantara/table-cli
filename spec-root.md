# spec-root.md — autoridade arquitetural

## Propósito do projeto

`table-cli` existe para formatar tabelas não alinhadas (em Markdown ou CSV) em tabelas com bordas ASCII estendidas (linha simples ou dupla), suporte a cores (moldura e conteúdo, texto e fundo), controle de margens/padding, posicionamento no terminal (esquerda, centro, direita, aproveitamento percentual da tela), quebra de linha inteligente (word wrap) e preferências persistentes, funcionando via CLI (inline, scripts, pipes) e como servidor MCP para agentes de IA.

A espinha dorsal está nos arquivos de regra da raiz (`AGENTS.md` aponta para eles).

## Visão geral

- O projeto é governado pelos documentos da raiz.
- O agente opera segundo `flow.md`, `rules.md` e `AGENTS.md`.
- O essencial do produto/sistema vive em `/core` (código Rust e scripts necessários para manter, compilar, rodar e instalar).
- O progresso do projeto é rastreado em `status.md` e `timeline.md`.

## Princípios fundacionais

1. **Repositório nasce documentado** — contexto mínimo antes de código solto.
2. **A raiz orienta** — cada arquivo da raiz tem função operacional.
3. **Contexto explícito para o agente** — regras, fluxo, estado e histórico visíveis.
4. **Formato universal, conteúdo adaptável** — espinha dorsal fixa; interior muda por domínio.
5. **`/core` é o essencial do produto** — o que bastaria copiar sozinho para continuar a manutenção (alterar, compilar, rodar, gerar instalador), inclusive scripts de produto em `core/scripts/`; e o que se salvaria “no incêndio” se não desse tempo de salvar tudo. Script de repositório fica em `scripts/` na raiz e **não** entra em `/core`.
6. **Nomenclatura com hífen** — arquivos Markdown de governança na raiz usam `-`, nunca `_`.

## Escopo

- Utilitário em Rust sob `/core` para processamento e renderização de tabelas.
- Entrada a partir de string inline, stdin (pipe) ou arquivo.
- Suporte a entrada em formatos Markdown e CSV não alinhados com auto-detecção.
- Renderização em caracteres de caixa ASCII estendidos em linha simples (`single`) ou dupla (`double`).
- Layout e dimensionamento: crescimento automático pelo conteúdo, percentual da tela do terminal (ex: 80%, 100%), colunas fixas e quebra de linha por palavra (word wrap) em células longas.
- Posicionamento no terminal: alinhamento horizontal (esquerda, centro, direita).
- Estilização com cores ANSI/TrueColor (cor de letra e fundo independentes para moldura e conteúdo, com escopo na tabela ou na linha inteira).
- Controle de espaçamentos: margens externas (linhas acima/abaixo e recuo à esquerda) e padding interno de células.
- Sistema de preferências persistíveis em arquivo de configuração JSON no diretório de configuração do usuário (padrão CDD).
- Saída para terminal (stdout) com suporte a detecção de cores / TTY ou arquivo de destino (limpeza de ANSI em arquivos).
- Integração MCP (Model Context Protocol) via stdio para consumo direto por agentes de IA, expondo controles de cores, estilo, layout e quebra de linha.
- Manuais canônicos de uso para o usuário humano e para o agente de IA (`docs/MANUAL_USUARIO.md` e `docs/MANUAL_AGENTE_MCP.md`).
- Garantir testes automatizados, build limpo e documentação clara de uso.

## Fora de escopo

- Implementação de domínio específico antes de specs em `specs/to-do/`.
- Ferramentas, serviços ou integrações não documentadas.
- Alterações que violem a hierarquia normativa sem atualização explícita de `spec-root.md` e `rules.md`.

## Arquitetura de alto nível

```text
raiz documental (governança)
├── fluxo e regras do agente
├── estado e histórico
├── specs / docs / prompts
├── scripts / reports / resources
└── core/  ← essencial do produto (cópia mínima / “incêndio”)
```

## Contratos centrais

| Contrato | Documento |
|---|---|
| O que o projeto é | `spec-root.md`, `readme.md` |
| Como o agente age | `flow.md`, `AGENTS.md` |
| O que é permitido | `rules.md` |
| Como scripts funcionam | `rules-scripts.md` |
| Onde está o essencial do produto | `/core` (`core/readme.md`) |
| Árvore mínima | `scripts/validation/min-tree.txt` |

## Regras permanentes

- Não implementar fora do escopo confirmado.
- Não usar `.prompt-status` (desativado).
- Não colocar o essencial do produto fora de `/core` sem justificativa normativa; scripts essenciais de build/run/installer do produto ficam em `/core`, não em `scripts/` da raiz.
- `/core` ≠ pasta genérica de “código”: é o mínimo operacional do produto (critérios em `core/readme.md`).
- Não renomear arquivos de governança da raiz para underscore; manter hífen.
- Mudanças relevantes atualizam `status.md` e `timeline.md`.

## Critérios de sucesso

O repositório está pronto quando o Cursor responde sem ambiguidade:

- o que o projeto é;
- quais são as regras;
- como operar e validar;
- como documentar progresso;
- onde fica o essencial do produto em `/core` (cópia mínima / critério do “incêndio”);
- como o agente se comporta;
- como distinguir script de repositório (`scripts/`) de script de produto (`core/scripts/`).

## Conclusão normativa

Este arquivo é a autoridade arquitetural máxima. Specs em `specs/` detalham entregas; se houver conflito, `spec-root.md` prevalece até ser atualizado formalmente.
