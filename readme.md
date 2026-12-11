# table-cli

## Resumo

Utilitário de linha de comando de alta performance e servidor MCP (Model Context Protocol) desenvolvido em Rust para converter tabelas não alinhadas (formatos Markdown ou CSV) em tabelas com caracteres ASCII estendidos (linha simples ou linha dupla), com suporte completo a cores (moldura e conteúdo), margens externas, padding interno, alinhamento na tela (esquerda, centro, direita), largura percentual (ex: 80%, 100%), quebra automática de linha (word wrap) em células longas e preferências persistíveis pelo usuário (padrão CDD). Pode ser utilizado inline, em pipes, dentro de scripts e como ferramenta de IA via MCP.

## Público e objetivo

- **Público:** desenvolvedores, operadores de terminal, pipelines de automação e agentes de IA.
- **Objetivo:** formatar tabelas brutas Markdown ou CSV com alinhamento visual de colunas, molduras ASCII estendidas elegantes (simples ou duplas), opções estéticas e de layout avançadas (cores, quebra de linha, alinhamento no terminal) e preferências persistidas em arquivo de configuração, imprimindo no terminal ou salvando em arquivo.

## Estrutura de alto nível

| Caminho | Função |
|---|---|
| `AGENTS.md` | Índice único do agente (não repete as regras) |
| `CLAUDE.md` | Claude Code: importa `AGENTS.md` |
| `.gemini/settings.json` | Gemini CLI: contexto = `AGENTS.md` |
| `spec-root.md` | Autoridade arquitetural do projeto |
| `rules.md` | Governança permanente, inclusive fronteira script de repo vs script de produto |
| `software-development-rules.md` | SOLID, DI e padrões (só se o repo for software/sistemas) |
| `flow.md` | Ordem de leitura e execução |
| `status.md` / `timeline.md` | Estado e histórico do projeto |
| `setup.md` / `tools-*.md` | Ambiente e ferramentas |
| `specs/` | Especificações formais (`to-do/`, `done/`, `optional/`) |
| `scripts/validation/min-tree.txt` | Única lista da árvore mínima |
| `core/` | Essencial do produto, inclusive scripts de produto em `core/scripts/` |
| `scripts/` | Scripts do **repositório** (não entram em `/core`) |
| `docs/`, `ideas/`, `references/`, `reports/`, `prompts/`, `resources/` | Apoio documental e operacional |

## Agentes

`AGENTS.md` é o único texto de instrução. Cursor, OpenCode e Codex leem esse arquivo. Claude Code lê `CLAUDE.md`, que só importa `AGENTS.md`. Gemini CLI usa `.gemini/settings.json` para procurar `AGENTS.md` em vez de `GEMINI.md`.

## Como iniciar

1. Personalize com `specs/optional/bootstrap-personalizar-projeto.md` e abra no Cursor.
2. Leia: `spec-root.md` → `rules.md` → `flow.md` → `setup.md` → `core/readme.md`.
3. Preencha os placeholders. Código e scripts de build/run/installer do produto vão para `/core` (`core/scripts/`). Scripts que só servem ao repositório ficam em `scripts/`.
4. Atualize `status.md` e `timeline.md` a cada entrega relevante.

Detalhes de ambiente: ver `setup.md`, `tools-linux.md` e `tools-windows.md`.

## Documentação relacionada

- Manual do usuário: `docs/MANUAL_USUARIO.md`
- Manual do agente MCP: `docs/MANUAL_AGENTE_MCP.md`
- Fluxo do agente: `flow.md`
- Regras permanentes: `rules.md`
- Regras de scripts: `rules-scripts.md`
- Molde de specs: `spec-template.md`

## Estado atual

`status.md` e `timeline.md` registram pendências e alterações do projeto.
