# setup.md — preparação do ambiente

## Pré-requisitos

- Git
- Cursor IDE
- Ferramentas de domínio conforme `tools-linux.md` ou `tools-windows.md`

## Instalação

1. Clone o repositório:

```bash
git clone <URL_DO_REPO>
cd <NOME_DO_REPO>
```

2. Abra a pasta no Cursor.

## Bootstrap

1. Leia `readme.md`, `spec-root.md`, `rules.md` e `flow.md`.
2. Substitua placeholders (`[NOME DO PROJETO]`, `[PROPÓSITO]`, etc.) — use `specs/optional/bootstrap-personalizar-projeto.md`.
3. Valide a estrutura (a lista é `scripts/validation/min-tree.txt`):

```bash
# Linux / macOS
./scripts/validation/validate-structure.sh

# Windows (PowerShell)
.\scripts\validation\validate-structure.ps1
```

4. Coloque o essencial do produto em `/core`. Scripts de produto em `core/scripts/`. Scripts de repositório permanecem em `scripts/`.

## Scripts do table-cli

```powershell
.\core\scripts\build.ps1
.\core\scripts\test.ps1
.\core\scripts\install.ps1
.\core\scripts\install.ps1 --uninstall
```

```bash
./core/scripts/build.sh
./core/scripts/test.sh
./core/scripts/install.sh
./core/scripts/install.sh --uninstall
```

Flags comuns: `--quiet` (`-q`), `--force` (`-f`, obrigatório para desinstalar com `--quiet`), `--log <caminho>`. O detalhe está em `core/scripts/readme.md`.

## Variáveis de ambiente

- Use `.env.example` (quando existir) como modelo.
- Nunca versionar `.env` nem credenciais.
- Documente variáveis novas em `docs/` ou neste arquivo.

## Verificações

- [ ] Estrutura raiz presente (`min-tree.txt` sem faltas)
- [ ] `status.md` e `timeline.md` atualizáveis
- [ ] Script de validação executa com sucesso
- [ ] Placeholders principais revisados

## Execução inicial

1. Crie a primeira spec em `specs/to-do/` usando `spec-template.md`.
2. Peça ao Cursor para seguir `flow.md` e implementar somente o escopo da spec.
3. Ao final, confira `status.md` / `timeline.md` se material. Não use `.prompt-status`.

## Solução de problemas

| Problema | Ação |
|---|---|
| Falta pasta ou arquivo da raiz | Restaurar a partir do commit de fundação |
| Script de validação falha | Conferir caminhos e permissões de execução |
| Agente ignora regras | Reforçar leitura de `AGENTS.md`, `rules.md` e `flow.md` |
| Segredos commitados por engano | Rotacionar credenciais; remover do histórico se necessário |
