#!/usr/bin/env bash
# test.sh — roda cargo test e os cenários de ponta a ponta do table-cli
set -euo pipefail

QUIET=0
HELP=0
SSH=0
LOG=""

usage() {
    cat <<'EOF'
Uso: test.sh [--quiet|-q] [--log <caminho>] [--ssh] [--help|-h]

Executa cargo test e os cenários de ponta a ponta com as fixtures em core/tests/fixtures.

Opções:
  --quiet, -q     Silencia a identificação e o progresso
  --log <caminho> Copia a saída para o arquivo indicado
  --ssh           Não limpa a tela e não faz perguntas
  --help, -h      Mostra esta ajuda
EOF
}

while [[ $# -gt 0 ]]; do
    case "$1" in
        -q|--quiet) QUIET=1 ;;
        -h|--help) HELP=1 ;;
        --ssh) SSH=1 ;;
        --log)
            shift
            LOG="${1:-}"
            if [[ -z "$LOG" ]]; then
                printf '%s\n' 'FAIL: --log exige um caminho' >&2
                exit 1
            fi
            ;;
        *)
            printf '%s\n' "FAIL: opção desconhecida: $1" >&2
            exit 1
            ;;
    esac
    shift
done

if [[ "$HELP" -eq 1 ]]; then
    usage
    exit 0
fi

if [[ -n "$LOG" ]]; then
    mkdir -p "$(dirname "$LOG")"
    : > "$LOG"
fi

info() {
    if [[ -n "$LOG" ]]; then
        printf '%s\n' "$*" >> "$LOG"
    fi
    if [[ "$QUIET" -eq 0 ]]; then
        printf '%s\n' "$*"
    fi
}

fail() {
    if [[ -n "$LOG" ]]; then
        printf '%s\n' "$*" >> "$LOG"
    fi
    printf '%s\n' "$*" >&2
}

find_table_cli() {
    local product_root="${1:-}" candidate
    if command -v table-cli >/dev/null 2>&1; then
        command -v table-cli
        return 0
    fi
    if command -v table-cli.exe >/dev/null 2>&1; then
        command -v table-cli.exe
        return 0
    fi
    if [[ -x "${HOME}/.local/bin/table-cli" ]]; then
        printf '%s\n' "${HOME}/.local/bin/table-cli"
        return 0
    fi
    if [[ -n "${LOCALAPPDATA:-}" && -f "${LOCALAPPDATA}/table-cli/bin/table-cli.exe" ]]; then
        printf '%s\n' "${LOCALAPPDATA}/table-cli/bin/table-cli.exe"
        return 0
    fi
    if [[ -n "$product_root" && -d "$product_root/target" ]]; then
        candidate="$(find "$product_root/target" -type f \( -name table-cli -o -name table-cli.exe \) ! -path '*/deps/*' -printf '%T@ %p\n' 2>/dev/null | sort -nr | head -n 1 | cut -d' ' -f2-)"
        if [[ -n "$candidate" ]]; then
            printf '%s\n' "$candidate"
            return 0
        fi
    fi
    return 1
}

show_header() {
    local name="$1" purpose="$2" product_root="${3:-}" exe payload rendered line
    if ! exe="$(find_table_cli "$product_root")"; then
        fail 'FAIL: table-cli não encontrado para desenhar o cabeçalho'
        exit 1
    fi
    payload="$(printf '| Campo | Valor |\n| --- | --- |\n| Script | %s |\n| Função | %s |' "$name" "$purpose")"
    if ! rendered="$(env -u NO_COLOR "$exe" -i "$payload" --format md --style single --no-color --align left --width auto)"; then
        fail 'FAIL: table-cli não desenhou o cabeçalho'
        exit 1
    fi
    while IFS= read -r line; do
        info "$line"
    done <<< "$rendered"
}

find_product_root() {
    local dir parent
    dir="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
    while true; do
        if [[ -f "$dir/Cargo.toml" ]] && grep -Eq 'name[[:space:]]*=[[:space:]]*"table-cli"' "$dir/Cargo.toml"; then
            printf '%s\n' "$dir"
            return 0
        fi
        parent="$(dirname "$dir")"
        if [[ "$parent" == "$dir" ]]; then
            return 1
        fi
        dir="$parent"
    done
}

STDOUT=""
STDERR=""
CODE=0

run_table() {
    local in_file="$1"
    shift
    local out_file err_file
    out_file="$(mktemp)"
    err_file="$(mktemp)"
    set +e
    if [[ -n "$in_file" ]]; then
        env -u NO_COLOR "$BINARY" "$@" < "$in_file" > "$out_file" 2> "$err_file"
    else
        env -u NO_COLOR "$BINARY" "$@" < /dev/null > "$out_file" 2> "$err_file"
    fi
    CODE=$?
    set -e
    STDOUT="$(cat "$out_file")"
    STDERR="$(cat "$err_file")"
    rm -f "$out_file" "$err_file"
}

first_line() {
    printf '%s\n' "$1" | awk 'NF { print; exit }'
}

indent_of() {
    local line trimmed
    line="$(first_line "$1")"
    trimmed="${line#"${line%%[![:space:]]*}"}"
    printf '%s\n' "$(( ${#line} - ${#trimmed} ))"
}

width_of() {
    local line="$1"
    line="$(first_line "$line")"
    while [[ "$line" == *' ' ]]; do
        line="${line% }"
    done
    printf '%s\n' "${#line}"
}

CHECKS=0
FAILED=0

check() {
    local name="$1"
    local ok="$2"
    local detail="$3"
    CHECKS=$((CHECKS + 1))
    if [[ "$ok" -eq 1 ]]; then
        info "OK   $name"
    else
        FAILED=$((FAILED + 1))
        fail "FAIL $name — $detail"
    fi
}

contains() {
    local haystack="$1"
    local needle="$2"
    [[ "$haystack" == *"$needle"* ]]
}

if [[ "$QUIET" -eq 0 && "$SSH" -eq 0 && -t 1 ]]; then
    clear
fi

if ! ROOT="$(find_product_root)"; then
    fail 'FAIL: raiz do produto não encontrada (marcador: Cargo.toml do table-cli em /core)'
    exit 1
fi

show_header 'test.sh' 'Executa os testes do table-cli' "$ROOT"
info "Raiz do produto: $ROOT"

if [[ "$QUIET" -eq 1 ]]; then
    if ! (cd "$ROOT" && cargo test --quiet); then
        fail 'FAIL: cargo test'
        exit 1
    fi
else
    if ! (cd "$ROOT" && cargo test); then
        fail 'FAIL: cargo test'
        exit 1
    fi
fi
check 'cargo test' 1 ''

BINARY=""
if ! build_json="$(cd "$ROOT" && cargo build --message-format=json)"; then
    fail 'FAIL: cargo build'
    exit 1
fi
while IFS= read -r line; do
    case "$line" in
        *'"executable":null'*) continue ;;
        *'"reason":"compiler-artifact"'*)
            found="$(printf '%s\n' "$line" | sed -n 's/.*"executable":"\([^"]*\)".*/\1/p')"
            if [[ -n "$found" ]]; then
                BINARY="$found"
            fi
            ;;
    esac
done <<< "$build_json"
if [[ -z "$BINARY" || ! -f "$BINARY" ]]; then
    fail 'FAIL: binário de teste ausente após cargo build'
    exit 1
fi

FIXTURES="$ROOT/tests/fixtures"
BOX_SINGLE=$'\u250c'
BOX_DOUBLE=$'\u2554'
BOX_VERT=$'\u2502'
BOX_DOUBLE_VERT=$'\u2551'

run_table '' -f "$FIXTURES/unaligned.md" --format md --style single --no-color --align left --width auto
if [[ "$CODE" -eq 0 ]] && contains "$STDOUT" "$BOX_SINGLE" && contains "$STDOUT" 'Ana' && contains "$STDOUT" 'Belém' && contains "$STDOUT" 'São Paulo'; then
    check 'markdown desalinhado' 1 ''
else
    check 'markdown desalinhado' 0 "código $CODE"
fi

OUT_FILE="$(mktemp)"
run_table '' -f "$FIXTURES/simple.csv" --format csv --style double --no-color -o "$OUT_FILE"
if [[ "$CODE" -eq 0 && -f "$OUT_FILE" ]] && ! grep -q $'\033' "$OUT_FILE" && grep -q "$BOX_DOUBLE" "$OUT_FILE" && grep -q 'Belém' "$OUT_FILE"; then
    check 'csv duplo sem ANSI no arquivo' 1 ''
else
    check 'csv duplo sem ANSI no arquivo' 0 "código $CODE"
fi
rm -f "$OUT_FILE"

COLOR_FILE="$(mktemp)"
run_table '' -f "$FIXTURES/simple.csv" --format csv --frame-fg red -o "$COLOR_FILE"
if [[ "$CODE" -eq 0 && -f "$COLOR_FILE" ]] && grep -q $'\033' "$COLOR_FILE"; then
    check 'arquivo com cor explícita preserva ANSI' 1 ''
else
    check 'arquivo com cor explícita preserva ANSI' 0 "código $CODE"
fi
rm -f "$COLOR_FILE"

run_table '' -f "$FIXTURES/long-text.md" --format md --max-col-width 20 --no-color --align left --width auto
WRAP_COUNT="$(printf '%s\n' "$STDOUT" | grep -c "$BOX_VERT" || true)"
WRAP_WIDTHS="$(printf '%s\n' "$STDOUT" | grep "$BOX_VERT" | awk '{ print length($0) }' | sort -u | wc -l | tr -d ' ')"
if [[ "$CODE" -eq 0 && "$WRAP_COUNT" -gt 2 && "$WRAP_WIDTHS" -eq 1 ]]; then
    check 'quebra de linha' 1 ''
else
    check 'quebra de linha' 0 "linhas $WRAP_COUNT larguras $WRAP_WIDTHS"
fi

run_table '' -i '|a|b|\n|1|2|' --format md --align left --width auto --no-color
LEFT_OUT="$STDOUT"
LEFT_CODE="$CODE"
run_table '' -i '|a|b|\n|1|2|' --format md --align center --width auto --no-color
CENTER_OUT="$STDOUT"
CENTER_CODE="$CODE"
run_table '' -i '|a|b|\n|1|2|' --format md --align right --width auto --no-color
RIGHT_OUT="$STDOUT"
RIGHT_CODE="$CODE"
LEFT_PAD="$(indent_of "$LEFT_OUT")"
CENTER_PAD="$(indent_of "$CENTER_OUT")"
RIGHT_PAD="$(indent_of "$RIGHT_OUT")"
if [[ "$LEFT_CODE" -eq 0 && "$CENTER_CODE" -eq 0 && "$RIGHT_CODE" -eq 0 && "$LEFT_PAD" -lt "$CENTER_PAD" && "$CENTER_PAD" -lt "$RIGHT_PAD" ]]; then
    check 'alinhamento left center right' 1 ''
else
    check 'alinhamento left center right' 0 "recuos $LEFT_PAD $CENTER_PAD $RIGHT_PAD"
fi

run_table '' -i '|a|b|\n|1|2|' --format md --align left --width 80% --no-color
W80="$(width_of "$STDOUT")"
W80_CODE="$CODE"
run_table '' -i '|a|b|\n|1|2|' --format md --align left --width 100% --no-color
W100="$(width_of "$STDOUT")"
W100_CODE="$CODE"
if [[ "$W80_CODE" -eq 0 && "$W100_CODE" -eq 0 && "$W100" -gt "$W80" ]]; then
    check 'largura 80% e 100%' 1 ''
else
    check 'largura 80% e 100%' 0 "larguras $W80 $W100"
fi

run_table '' -i '|a|b|\n|1|2|' --format md --padding 0 --frame-fg red --content-fg blue --align left --width auto
PAD0="$STDOUT"
PAD0_CODE="$CODE"
PAD0_W="$(width_of "$PAD0")"
run_table '' -i '|a|b|\n|1|2|' --format md --padding 3 --frame-fg red --content-fg blue --align left --width auto
PAD3_W="$(width_of "$STDOUT")"
PAD3_CODE="$CODE"
if [[ "$PAD0_CODE" -eq 0 && "$PAD3_CODE" -eq 0 && "$PAD3_W" -gt "$PAD0_W" ]] && contains "$PAD0" $'\033[31m' && contains "$PAD0" $'\033[34m'; then
    check 'cores e padding' 1 ''
else
    check 'cores e padding' 0 'ANSI ou padding ausente'
fi

run_table '' -i '|a|b|\n|1|2|' --format md --align left --width auto --no-color --margin-left 4 --margin-top 1
FIRST="$(printf '%s\n' "$STDOUT" | head -n 1)"
MARGIN_PAD="$(indent_of "$STDOUT")"
if [[ "$CODE" -eq 0 && -z "$FIRST" && "$MARGIN_PAD" -eq 4 ]]; then
    check 'margem esquerda e superior' 1 ''
else
    check 'margem esquerda e superior' 0 "recuo $MARGIN_PAD"
fi

run_table '' -f "$FIXTURES/custom-delim.csv" --format csv -d ';' --no-color --align left --width auto
if [[ "$CODE" -eq 0 ]] && contains "$STDOUT" 'Ana' && contains "$STDOUT" 'Belém' && ! contains "$STDOUT" 'Ana;Belém'; then
    check 'delimitador ponto-e-vírgula' 1 ''
else
    check 'delimitador ponto-e-vírgula' 0 'células não separadas'
fi

run_table '' --config-path
CONFIG_PATH="$(printf '%s' "$STDOUT" | tr -d '\r')"
CONFIG_EXISTED=0
CONFIG_BACKUP=""
if [[ -f "$CONFIG_PATH" ]]; then
    CONFIG_EXISTED=1
    CONFIG_BACKUP="$(mktemp)"
    cp -f "$CONFIG_PATH" "$CONFIG_BACKUP"
fi
restore_config() {
    if [[ "$CONFIG_EXISTED" -eq 1 ]]; then
        mkdir -p "$(dirname "$CONFIG_PATH")"
        cp -f "$CONFIG_BACKUP" "$CONFIG_PATH"
        rm -f "$CONFIG_BACKUP"
    elif [[ -n "$CONFIG_PATH" && -f "$CONFIG_PATH" ]]; then
        rm -f "$CONFIG_PATH"
    fi
}
trap restore_config EXIT

run_table '' --style double --align center --save-config -i 'a,b\n1,2' --format csv
SAVE_CODE="$CODE"
SAVE_ERR="$STDERR"
SAVE_OUT="$STDOUT"
run_table '' -i 'a,b\n1,2' --format csv
AGAIN_OUT="$STDOUT"
run_table '' --reset-config
RESET_CODE="$CODE"
RESET_ERR="$STDERR"
run_table '' -i 'a,b\n1,2' --format csv
FACTORY_OUT="$STDOUT"
AGAIN_PAD="$(indent_of "$AGAIN_OUT")"
if [[ "$SAVE_CODE" -eq 0 && "$RESET_CODE" -eq 0 ]] && contains "$SAVE_ERR" 'Configuração salva' && contains "$SAVE_OUT" "$BOX_DOUBLE" && contains "$AGAIN_OUT" "$BOX_DOUBLE" && [[ "$AGAIN_PAD" -gt 0 ]] && contains "$RESET_ERR" 'padrão de fábrica' && contains "$FACTORY_OUT" "$BOX_SINGLE" && ! contains "$FACTORY_OUT" "$BOX_DOUBLE"; then
    check 'gravar e restaurar configuração' 1 ''
else
    check 'gravar e restaurar configuração' 0 "save $SAVE_CODE reset $RESET_CODE"
fi

MCP_FILE="$(mktemp)"
cat > "$MCP_FILE" <<'EOF'
{"jsonrpc":"2.0","id":1,"method":"initialize"}
{"jsonrpc":"2.0","method":"notifications/initialized"}
{"jsonrpc":"2.0","id":2,"method":"tools/call","params":{"name":"format_table","arguments":{"table_content":"|id|desc|\n|---|---|\n|1|texto longo repetido texto longo repetido|","align":"center","max_col_width":15,"wrap":true,"style":"double","no_color":true}}}
EOF
run_table "$MCP_FILE" mcp
rm -f "$MCP_FILE"
MCP_LINES="$(printf '%s\n' "$STDOUT" | awk 'NF { n++ } END { print n+0 }')"
MCP_BAD="$(printf '%s\n' "$STDOUT" | awk 'NF && $0 !~ /^[[:space:]]*\{/ { bad = 1 } END { print bad+0 }')"
if [[ "$CODE" -eq 0 && "$MCP_LINES" -eq 2 && "$MCP_BAD" -eq 0 ]] && contains "$STDOUT" 'table-cli-mcp' && contains "$STDOUT" "$BOX_DOUBLE_VERT"; then
    check 'mcp tools/call' 1 ''
else
    check 'mcp tools/call' 0 "linhas $MCP_LINES"
fi

info "Resumo: $CHECKS verificações, $FAILED falhas"
if [[ "$FAILED" -gt 0 ]]; then
    exit 1
fi
exit 0
