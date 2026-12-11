# Spec 04 — Scripts de Produto em /core/scripts e Validação Completa

## Objetivo

Implementar a suite de scripts de produto em `core/scripts/` (build, teste e instalação/desinstalação reversível) para Linux (`.sh`) e Windows (`.ps1`) em estrita conformidade com `rules-scripts.md`, consolidar a bateria de testes de ponta a ponta (incluindo quebra de linha, alinhamento na tela, aproveitamento percentual, cores, margens e preferências persistentes) e validar a integridade estrutural do repositório.

## Dependências

- Relação com `spec-root.md`: assegura que o produto possua scripts de manutenção e compilação em `core/scripts/` seguindo a regra da raiz vs produto.
- Specs anteriores: `specs/to-do/spec-03-cli-e-servidor-mcp.md`.
- Padrão de referência de scripts: `rules-scripts.md` e regras de instalação reversível.
- Pré-requisitos técnicos: binário e testes implementados nas Specs 01, 02 e 03.

## Escopo

- Scripts de compilação (`core/scripts/build.ps1` e `core/scripts/build.sh`):
  - Autodetecção da raiz do produto por marcador (`Cargo.toml` em `/core`);
  - Identificação em texto puro no início, sem cor e sem molduras decorativas;
  - Execução de `cargo build --release`;
  - Suporte às flags padrão de automação: `--quiet` (`-q`), `--force` (`-f`), `--log <caminho>`;
  - Código de saída semântico (0 para sucesso, 1 para falha).
- Scripts de teste e verificação (`core/scripts/test.ps1` e `core/scripts/test.sh`):
  - Execução de testes unitários e de integração (`cargo test`);
  - Execução de testes de ponta a ponta com fixtures reais:
    - Conversão de Markdown desalinhado com estilo simples;
    - Conversão de CSV com estilo duplo e saída em arquivo (verificando ausência de ANSI);
    - Teste de quebra de linha (word wrap) em parágrafos longos dentro de células;
    - Teste de alinhamento na tela (`--align center` e `--align right`);
    - Teste de largura percentual (`--width 80%` e `--width 100%`);
    - Teste de renderização com cores (`--frame-fg`, `--content-fg`) e padding customizado;
    - Teste de gravação e restauração de preferências (`--save-config` e `--reset-config`);
    - Teste de chamada de ferramenta MCP simulada (`tools/call` com estilização e layout);
  - Suporte às flags `--quiet` e `--log <caminho>`.
- Scripts de instalação (`core/scripts/install.ps1` e `core/scripts/install.sh`):
  - Cópia do binário compilado para diretório de ferramentas locais do usuário (ex: diretório no PATH do usuário ou pasta de binários local configurável);
  - **Suporte obrigatório a `--uninstall` reversível**, removendo unicamente o binário e os arquivos criados pela instalação;
  - Suporte a `--quiet` e `--force`.
- Criação de fixtures de teste em `core/tests/fixtures/`:
  - `unaligned.md`: tabela Markdown com espaçamentos desordenados;
  - `simple.csv`: tabela CSV com vírgulas e acentos;
  - `custom-delim.csv`: tabela CSV delimitada por ponto-e-vírgula;
  - `long-text.md`: tabela com células contendo textos extensos para validação de word wrap.
- Atualização da documentação operacional:
  - Documentação de uso dos scripts em `core/readme.md` e `core/scripts/readme.md`.
- Geração de relatório formal de validação em `reports/`.

## Fora de escopo

- Scripts de repositório (governança de git ou árvore documental da raiz — pertencem a `scripts/`).
- Publicação em crates.io ou gerenciadores de pacotes de terceiros.
- Redação dos manuais de uso (escopo da Spec 05).

## Requisitos

1. Os scripts devem seguir todas as normas de UX de `rules-scripts.md` (identificação limpa, sem cor, sem molduras).
2. Devem manter equivalência funcional estrita entre `.ps1` (PowerShell) e `.sh` (Bash).
3. O script de instalação deve fornecer `--uninstall` que desfaça integralmente a instalação sem afetar arquivos alheios.
4. Os scripts devem operar silenciosamente quando invocada a flag `--quiet`.
5. A execução dos testes de produto deve comprovar que todos os cenários da CLI, layout (wrap/width/align), cores, margens, persistência e MCP funcionam perfeitamente.
6. A árvore mínima do repositório deve ser validada e aprovada pelo script de repositório `scripts/validation/validate-structure.ps1` / `.sh`.

## Resultado esperado

Ambiente de build, teste e distribuição local 100% automatizado, com scripts documentados em `core/scripts/`, bateria de testes de ponta a ponta validada (cobrindo quebra de linha, alinhamentos, cores, padding, margem e persistência) e relatório formal de entrega arquivado em `reports/`, preparando o repositório para a elaboração dos manuais na Spec 05.

## Critérios de aceite

- [ ] `core/scripts/build.ps1` e `core/scripts/build.sh` compilam o produto em modo release com sucesso.
- [ ] `core/scripts/test.ps1` e `core/scripts/test.sh` executam `cargo test` e validações com fixtures.
- [ ] Testes de ponta a ponta cobrem word wrap, alinhamento na tela, estilização por cores, margens/padding e persistência de configuração.
- [ ] `core/scripts/install.ps1` e `core/scripts/install.sh` instalam e desinstalam com `--uninstall` de forma comprovadamente reversível.
- [ ] Identificação textual e suporte a `--quiet` e `--log` implementados conforme `rules-scripts.md`.
- [ ] `scripts/validation/validate-structure.ps1` executado com status OK.
- [ ] Relatório de validação criado em `reports/`.
- [ ] Documentação atualizada em `status.md` e `timeline.md`.

## Impacto

- Usuários / operadores: ciclo de vida do produto previsível, fácil de compilar, testar e instalar no terminal.
- Agentes de IA: automação transparente com `--quiet` e `--log` sem bloqueios de terminal.
- Arquitetura: isolamento dos scripts de produto em `core/scripts/` sem poluir a raiz.

## Arquivos afetados

- `core/scripts/build.ps1`
- `core/scripts/build.sh`
- `core/scripts/test.ps1`
- `core/scripts/test.sh`
- `core/scripts/install.ps1`
- `core/scripts/install.sh`
- `core/tests/fixtures/unaligned.md`
- `core/tests/fixtures/simple.csv`
- `core/tests/fixtures/custom-delim.csv`
- `core/tests/fixtures/long-text.md`
- `core/readme.md`
- `core/scripts/readme.md`
- `reports/` (novo relatório)
- `status.md`
- `timeline.md`

## Validações

- [ ] Executar `.\core\scripts\build.ps1` no Windows e verificar geração do binário.
- [ ] Executar `.\core\scripts\test.ps1` e certificar saída 0 em todos os testes unitários e de integração.
- [ ] Testar `.\core\scripts\install.ps1` seguido de `.\core\scripts\install.ps1 --uninstall`.
- [ ] Executar `.\scripts\validation\validate-structure.ps1` confirmando integridade da árvore mínima.

## Riscos

- Diferenças de permissão de execução de scripts `.sh` no ambiente Windows/Git Bash: mitigar garantindo sintaxe padrão POSIX compatível com bash e PowerShell Core.

## Próxima spec

- `specs/to-do/spec-05-manuais-de-uso.md`
