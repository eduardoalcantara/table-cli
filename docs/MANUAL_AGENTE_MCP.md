# Manual do agente — table-cli MCP

O `table-cli` 0.1.0 também é um servidor MCP em stdio. O cliente escreve uma mensagem JSON-RPC por linha no stdin. O servidor responde uma linha JSON no stdout e continua até o stdin fechar. Log e erro de transporte vão para o stderr. O stdout não recebe texto solto.

O nome publicado em `initialize` é `table-cli-mcp`, versão `0.1.0`, protocolo `2024-11-05`.

## Como ligar o servidor

Pelo subcomando ou pela flag:

```text
table-cli mcp
table-cli --mcp
```

Cursor, em `.cursor/mcp.json` do projeto ou na configuração de MCP do usuário:

```json
{
  "mcpServers": {
    "table-cli": {
      "command": "table-cli",
      "args": ["mcp"]
    }
  }
}
```

Claude Desktop, em `claude_desktop_config.json`:

```json
{
  "mcpServers": {
    "table-cli": {
      "command": "table-cli",
      "args": ["mcp"]
    }
  }
}
```

No Windows, se o executável não estiver no PATH, use o caminho completo, por exemplo `%LOCALAPPDATA%\table-cli\bin\table-cli.exe`. Argumentos: `["mcp"]`.

Flags da CLI passadas junto com `mcp` ou `--mcp` misturam-se à configuração do usuário e valem para as chamadas que não repetirem aquele campo.

## Troca testada

Entrada enviada ao binário release:

```json
{"jsonrpc":"2.0","id":1,"method":"initialize"}
{"jsonrpc":"2.0","method":"notifications/initialized"}
{"jsonrpc":"2.0","id":2,"method":"tools/list"}
{"jsonrpc":"2.0","id":3,"method":"tools/call","params":{"name":"format_table","arguments":{"table_content":"|a|b|\n|---|---|\n|1|2|","format":"md","style":"single","align":"left","width":"auto","no_color":true}}}
```

Saída, só JSON, stderr vazio. `notifications/initialized` não gera resposta:

```json
{"id":1,"jsonrpc":"2.0","result":{"capabilities":{"tools":{"listChanged":false}},"protocolVersion":"2024-11-05","serverInfo":{"name":"table-cli-mcp","version":"0.1.0"}}}
{"id":2,"jsonrpc":"2.0","result":{"tools":[{"name":"format_table","description":"Converte uma tabela Markdown ou CSV em uma tabela ASCII com bordas, alinhamento, largura e cores.","inputSchema":{"type":"object","required":["table_content"],"properties":{"table_content":{"type":"string"},"style":{"type":"string","enum":["single","double"]},"format":{"type":"string","enum":["md","csv","auto"]},"delimiter":{"type":"string"},"align":{"type":"string","enum":["left","center","right"]},"width":{"type":"string"},"max_col_width":{"type":"integer"},"wrap":{"type":"boolean"},"frame_fg":{"type":"string"},"frame_bg":{"type":"string"},"content_fg":{"type":"string"},"content_bg":{"type":"string"},"color_scope":{"type":"string","enum":["table","full-line"]},"margin_left":{"type":"integer"},"padding":{"type":"integer"},"no_color":{"type":"boolean"}}}}]}}
{"id":3,"jsonrpc":"2.0","result":{"content":[{"type":"text","text":"┌───┬───┐\n│ a │ b │\n├───┼───┤\n│ 1 │ 2 │\n└───┴───┘"}]}}
```

`ping` com `id` responde `result` igual a `{}`. Uma notificação, mensagem sem `id`, não recebe resposta. Linha vazia também não.

## format_table

O único nome aceito em `tools/call` é `format_table`. Os argumentos cobrem a configuração carregada do usuário. O que vier na chamada substitui o campo correspondente nesta execução.

| Campo | Tipo publicado | Obrigatório | Valores |
|---|---|---|---|
| `table_content` | string | sim | Texto bruto da tabela. Use quebras de linha reais dentro da string JSON |
| `style` | string | não | `single`, `double` |
| `format` | string | não | `md`, `markdown`, `csv`, `auto` |
| `delimiter` | string | não | Um caractere. Exemplo: `";"` |
| `align` | string | não | `left`, `center`, `right` |
| `width` | string | não | `auto`, `80%`, `100%` ou colunas em texto, como `"64"` |
| `max_col_width` | integer | não | Limite da coluna. Também liga a quebra |
| `wrap` | boolean | não | Liga ou desliga a quebra nesta chamada |
| `frame_fg`, `frame_bg` | string | não | Nome ou `#RRGGBB` |
| `content_fg`, `content_bg` | string | não | Nome ou `#RRGGBB` |
| `color_scope` | string | não | `table`, `full-line` |
| `margin_left` | integer | não | Espaços à esquerda |
| `padding` | integer | não | Espaços internos entre texto e borda |
| `no_color` | boolean | não | `true` remove ANSI |

O schema publicado declara `width` como string. O servidor também aceita número JSON, por exemplo `80`. Um cliente que valida o schema ao pé da letra deve enviar string.

Fora de um terminal, alinhamento e percentual usam 80 colunas. `no_color: true` é o padrão seguro quando o consumidor da resposta não interpreta ANSI. Cores nomeadas seguem o manual do usuário: `red` na moldura vira `ESC[31m`, `blue` no texto vira `ESC[34m`.

A detecção `auto` é a mesma da CLI. Tabela só com `|`, sem vírgula, ponto-e-vírgula ou tab, é Markdown mesmo sem a linha `---`. Com esses delimitadores e sem `---`, é CSV. Se a chamada não disser `format`, vale o `format` gravado na configuração do usuário, que nasce como `Auto`.

## Quando escolher cada layout

- Texto curto e leitura rápida: `width` `auto`, `align` `left`, `no_color` `true`.
- Célula com parágrafo: `max_col_width` entre 15 e 40 e `wrap` `true`. Não use `width` percentual junto se a intenção for manter esse teto por coluna: o percentual pode alargar as colunas depois do teto natural.
- Tabela no meio de um painel largo: `align` `center` e `width` `80%`.
- Destaque pontual, só se o cliente mostra ANSI: `frame_fg` numa cor e `content_fg` em outra. Evite fundo nas duas ao mesmo tempo se a tabela for longa.
- `color_scope` `full-line` pinta o fundo até a borda da tela. Use quando o fundo precisa acompanhar a linha inteira, não quando a resposta será colada num documento.

Não grave preferência por este protocolo. `--save-config` é da CLI. A chamada MCP não altera `table-cli.json`.

## Erros e isolamento

Resposta de erro:

```json
{"jsonrpc":"2.0","id":1,"error":{"code":-32602,"message":"Invalid params: table_content é obrigatório"}}
```

| Código | Quando |
|---|---|
| `-32700` | A linha não é JSON |
| `-32600` | Pedido sem método |
| `-32601` | Método desconhecido |
| `-32602` | Ferramenta, argumento ou tabela inválidos |
| `-32603` | Falha interna ao serializar a resposta |

O cliente deve ler o stdout linha a linha e ignorar o stderr para o parse. Se aparecer texto que não começa com `{`, isso é defeito de transporte, não conteúdo da tabela. A tabela fica dentro de `result.content[0].text`, com `\n` escapado na JSON.
