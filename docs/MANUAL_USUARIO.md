# Manual do usuário — table-cli

`table-cli` 0.1.0 converte uma tabela Markdown ou CSV em uma caixa ASCII de linha simples ou dupla. A saída vai para o terminal ou para um arquivo. As preferências podem ficar gravadas e valer nas próximas execuções.

Os exemplos de caixa abaixo foram gerados com o binário release. Quando a saída não é um terminal, a largura de referência é 80 colunas. Num terminal real, alinhamento e percentual usam a largura da tela.

## Para que serve

- Ver no terminal uma tabela que estava torta no Markdown ou no CSV.
- Gravar essa caixa num arquivo de texto, sem códigos de cor.
- Repetir o mesmo estilo sem redigitar as flags.
- Encaixar a tabela na tela, quebrando células longas em vez de estourar a linha.

## Instalar e remover

O binário de instalação é o release. Compile antes:

```powershell
.\core\scripts\build.ps1
```

```bash
./core/scripts/build.sh
```

Instalar:

```powershell
.\core\scripts\install.ps1
```

```bash
./core/scripts/install.sh
```

No Windows o executável fica em `%LOCALAPPDATA%\table-cli\bin\table-cli.exe`, e essa pasta entra no PATH do usuário se ainda não estiver lá. No Linux o executável fica em `~/.local/bin/table-cli`. Se essa pasta não estiver no `PATH`, o script acrescenta um bloco marcado em `~/.profile`.

Remover só o que este instalador criou:

```powershell
.\core\scripts\install.ps1 --uninstall
```

```bash
./core/scripts/install.sh --uninstall
```

A pergunta usa `1` para confirmar e `0` para cancelar. Enter vale `0`. Com `--quiet` ou `--ssh`, a remoção exige `--force`.

`--quiet` (`-q`) silencia a identificação. `--log <caminho>` copia a saída para um arquivo. `--force` (`-f`) também apaga o binário release anterior antes de um novo build.

Os testes do produto, incluindo os cenários de ponta a ponta, rodam com `.\core\scripts\test.ps1` ou `./core/scripts/test.sh`.

## Entrada

Três formas, nesta ordem de preferência: `--input`, `--file`, e o stdin quando o programa não está num terminal.

Texto na linha de comando. `\n`, `\t`, `\r` e `\\` são convertidos:

```powershell
table-cli -i "| Nome | Cidade |\n| --- | --- |\n| Ana | Belém |\n| João | São Paulo |" --format md --no-color
```

```text
┌──────┬───────────┐
│ Nome │ Cidade    │
├──────┼───────────┤
│ Ana  │ Belém     │
│ João │ São Paulo │
└──────┴───────────┘
```

Arquivo:

```powershell
table-cli --file dados.md --format md
table-cli -f dados.csv --format csv
```

Pipe, ou `--file -`:

```powershell
Get-Content dados.csv | table-cli --format csv
table-cli --file - --format csv
```

```bash
table-cli --format csv < dados.csv
```

Sem argumentos, num terminal, o programa mostra a ajuda e não fica esperando o stdin. `--help` e `--version` também existem. A versão testada responde `table-cli 0.1.0`.

## Formato e moldura

`--format` aceita `md`, `markdown`, `csv` ou `auto`. No modo `auto`:

- há `|` e uma linha `---` de separação: Markdown;
- há `|` e não há vírgula, ponto-e-vírgula nem tab: Markdown, mesmo sem `---`;
- nos outros casos: CSV.

No Markdown, a linha `|---|` não vira dado. A primeira linha antes dela é o cabeçalho. Pipes externos ausentes são aceitos. Uma linha sem `|` é ignorada. No CSV, a primeira linha vira cabeçalho quando há dois ou mais registros. Um único registro permanece corpo. Campos entre aspas seguem as regras comuns de CSV.

O sniff do CSV escolhe `,`, `;` ou tab, o que aparecer mais. Para forçar um caractere:

```powershell
table-cli -i "nome;cidade\nAna;Belém" --format csv -d ";" --no-color
```

```text
┌──────┬────────┐
│ nome │ cidade │
├──────┼────────┤
│ Ana  │ Belém  │
└──────┴────────┘
```

`-d` exige exatamente um caractere.

`--style` (`-s`) é `single` ou `double`.

```powershell
table-cli -i "a,b\n1,2" --format csv --style double --no-color
```

```text
╔═══╦═══╗
║ a ║ b ║
╠═══╬═══╣
║ 1 ║ 2 ║
╚═══╩═══╝
```

## Saída

Sem `--output`, a tabela vai para o stdout. Com `-o` ou `--output`, ela vai para o arquivo e as cores ANSI saem, a menos que você passe `--frame-fg`, `--frame-bg`, `--content-fg` ou `--content-bg` nessa execução. `NO_COLOR` no ambiente e `--no-color` vencem sempre: o arquivo fica sem ANSI.

```powershell
table-cli -i "a,b\n1,2" --format csv --style double -o tabela.txt
```

O arquivo testado contém a caixa dupla e não contém o byte de escape ANSI.

## Posição e largura

`--align` (`-a`): `left`, `center` ou `right`. `--width` (`-w`): `auto`, um percentual como `80%` ou `100%`, ou um número de colunas.

`auto` deixa cada coluna do tamanho do conteúdo. Um percentual é calculado sobre a largura do terminal, descontando a margem esquerda. Fora de um terminal, a base é 80 colunas. Por isso `80%` nesta captura tem 64 colunas de tabela:

```powershell
table-cli -i "|a|b|\n|1|2|" --format md --align left --width 80% --no-color
```

```text
┌──────────────────────────────┬───────────────────────────────┐
│ a                            │ b                             │
│ 1                            │ 2                             │
└──────────────────────────────┴───────────────────────────────┘
```

Centro e direita, também fora de um terminal, com a mesma tabela estreita:

```powershell
table-cli -i "|a|b|\n|1|2|" --format md --align center --width auto --no-color
```

```text
                                   ┌───┬───┐
                                   │ a │ b │
                                   │ 1 │ 2 │
                                   └───┴───┘
```

```powershell
table-cli -i "|a|b|\n|1|2|" --format md --align right --width auto --no-color
```

```text
                                                                       ┌───┬───┐
                                                                       │ a │ b │
                                                                       │ 1 │ 2 │
                                                                       └───┴───┘
```

Essa entrada não tem linha `---`, então as duas linhas são corpo e não há o traço de cabeçalho no meio.

## Quebra de linha

Sem limite, a coluna cresce com o texto. `--max-col-width <N>` limita a coluna e liga a quebra. `--wrap` liga a quebra sem definir esse limite. Os dois não desligam uma preferência que já estava salva: a ausência da flag mantém o que está no arquivo de configuração.

Palavra maior que a coluna é quebrada no meio.

```powershell
table-cli -i "|id|desc|\n|---|---|\n|1|texto longo repetido texto longo repetido|" --format md --max-col-width 15 --no-color
```

```text
┌────┬─────────────────┐
│ id │ desc            │
├────┼─────────────────┤
│ 1  │ texto longo     │
│    │ repetido texto  │
│    │ longo repetido  │
└────┴─────────────────┘
```

## Cores

| Flag | Efeito |
|---|---|
| `--frame-fg` | Cor do traço da moldura |
| `--frame-bg` | Fundo da moldura |
| `--content-fg` | Cor do texto das células |
| `--content-bg` | Fundo das células |
| `--color-scope table` | A cor fica na tabela |
| `--color-scope full-line` | O fundo segue até a borda do terminal |
| `--no-color` | Não emite ANSI |

Nomes: `black`, `red`, `green`, `yellow`, `blue`, `magenta`, `cyan`, `white`, `gray` e os `bright-*` correspondentes. Também vale `#RRGGBB`.

`red` na moldura é a sequência `ESC[31m`. `blue` no texto é `ESC[34m`. Cada trecho colorido termina com `ESC[0m`. O teste com `--frame-fg red --content-fg blue -o arquivo.txt` gravou o byte de escape no arquivo, porque a cor foi pedida na hora.

Se a variável `NO_COLOR` existir e não estiver vazia, a saída fica sem cor mesmo com essas flags.

## Margens e padding

O padding padrão é 1 espaço entre o texto e a borda. `--padding 0` cola o texto na borda. `--margin-left`, `--margin-top` e `--margin-bottom` acrescentam recuo e linhas em branco.

```powershell
table-cli -i "|a|b|\n|---|---|\n|1|2|" --format md --padding 0 --margin-left 2 --margin-top 1 --no-color
```

```text

  ┌─┬─┐
  │a│b│
  ├─┼─┤
  │1│2│
  └─┴─┘
```

A primeira linha está vazia por causa de `--margin-top 1`. As duas colunas de espaços vêm de `--margin-left 2`.

## Preferências gravadas

O arquivo é `table-cli.json`, na pasta de configuração do usuário: no Windows, `%APPDATA%\table-cli\table-cli.json`; no Linux, em geral `~/.config/table-cli/table-cli.json`. O caminho exato sai em `--config-path`, no stdout, e o programa encerra.

Na abertura, esse arquivo é lido. Qualquer flag desta execução cobre o valor só agora. `--save-config` grava o resultado da mistura e avisa no stderr, sem colocar esse aviso no stdout. `--reset-config` regrava o padrão de fábrica e também avisa no stderr.

O padrão de fábrica, no formato gravado pelo programa:

```json
{
  "style": "Single",
  "format": "Auto",
  "delimiter": null,
  "align": "Left",
  "width": "auto",
  "max_col_width": null,
  "wrap": false,
  "colors": {
    "frame_fg": null,
    "frame_bg": null,
    "content_fg": null,
    "content_bg": null,
    "color_scope": "Table",
    "no_color": false
  },
  "spacing": {
    "margin_left": 0,
    "margin_top": 0,
    "margin_bottom": 0,
    "padding_horizontal": 1
  }
}
```

Os nomes dos enums no JSON são os da implementação: `Single`, `Double`, `Auto`, `Markdown`, `Csv`, `Left`, `Center`, `Right`, `Table`, `FullLine`. `--padding` corresponde a `padding_horizontal`.

```powershell
table-cli --style double --align center --save-config
table-cli --reset-config
table-cli --config-path
```

Não passe `--no-color` junto com `--save-config` se a intenção for só mudar a moldura: a flag entra na configuração gravada.
