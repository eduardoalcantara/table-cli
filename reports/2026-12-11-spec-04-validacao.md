# Relatório — Spec 04, scripts de produto e validação

Data: 2026-12-11

## O que foi entregue

Scripts de produto em `core/scripts/`: `build`, `test` e `install`, nas variantes PowerShell e Bash. Fixtures em `core/tests/fixtures/`. O instalador copia o binário release para `%LOCALAPPDATA%\table-cli\bin` no Windows e para `~/.local/bin` no Linux, e `--uninstall` remove só o que o próprio script registrou.

## Evidências no Windows

- `.\core\scripts\build.ps1 -Quiet` saiu com código 0. O binário ficou em `core/target/x86_64-pc-windows-gnu/release/table-cli.exe`.
- `.\core\scripts\build.ps1 -Quiet -Log` gravou a identificação e o resumo no arquivo de log, sem imprimir isso no console.
- `.\core\scripts\test.ps1 -Quiet` saiu com código 0. A bateria cobre `cargo test`, Markdown desalinhado, CSV duplo sem ANSI no arquivo, cor explícita preservada no arquivo, quebra de linha, alinhamento left/center/right, largura 80% e 100%, cores e padding, margens, delimitador `;`, `--save-config`/`--reset-config` e `tools/call` do MCP.
- A configuração do usuário em `%APPDATA%\table-cli\table-cli.json` não existia antes do teste e continuou ausente depois. O teste grava e restaura as preferências e devolve o arquivo original.
- `.\core\scripts\install.ps1 -Quiet` instalou o binário. `table-cli --version` no destino respondeu `table-cli 0.1.0`.
- `.\core\scripts\install.ps1 -Uninstall -Quiet -Force` removeu o binário, o manifesto e a entrada de PATH criada na instalação. O PATH do usuário voltou ao valor anterior. A pasta `%LOCALAPPDATA%\table-cli` não permaneceu.
- `.\scripts\validation\validate-structure.ps1` saiu com código 0: 59 itens da árvore mínima, sem faltas.

## Scripts Bash

`build.sh`, `test.sh` e `install.sh` passaram em `bash -n`. Não foram executados nesta máquina: o `rust-toolchain.toml` fixa `stable-x86_64-pc-windows-gnu`, e o Cargo dentro do WSL recusa esse alvo.

## Fora desta execução

A Spec 05, manuais de uso, continua pendente. Esta etapa não foi commitada.
