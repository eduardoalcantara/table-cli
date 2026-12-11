#!/usr/bin/env bash
# build.sh — compila o table-cli em modo release
set -euo pipefail

QUIET=0
FORCE=0
HELP=0
SSH=0
LOG=""

usage() {
    cat <<'EOF'
Uso: build.sh [--quiet|-q] [--force|-f] [--log <caminho>] [--ssh] [--help|-h]

Compila o binário release do table-cli.

Opções:
  --quiet, -q     Silencia a identificação e o progresso
  --force, -f     Remove o binário release anterior antes de compilar
  --log <caminho> Copia a saída para o arquivo indicado
  --ssh           Não limpa a tela e não faz perguntas
  --help, -h      Mostra esta ajuda
EOF
}

while [[ $# -gt 0 ]]; do
    case "$1" in
        -q|--quiet) QUIET=1 ;;
        -f|--force) FORCE=1 ;;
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

if [[ "$QUIET" -eq 0 && "$SSH" -eq 0 && -t 1 ]]; then
    clear
fi

if ! ROOT="$(find_product_root)"; then
    fail 'FAIL: raiz do produto não encontrada (marcador: Cargo.toml do table-cli em /core)'
    exit 1
fi

info 'build.sh — compila o table-cli em modo release'
info "Raiz do produto: $ROOT"

if [[ "$FORCE" -eq 1 && -d "$ROOT/target" ]]; then
    while IFS= read -r old; do
        [[ -n "$old" ]] || continue
        rm -f "$old"
        info "OK   removido binário anterior: $old"
    done < <(find "$ROOT/target" -type f \( -path '*/release/table-cli' -o -path '*/release/table-cli.exe' \))
fi

BINARY=""
if ! cargo_json="$(cd "$ROOT" && cargo build --release --message-format=json)"; then
    fail 'FAIL: cargo build --release'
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
done <<< "$cargo_json"

if [[ ! -f "$BINARY" ]]; then
    fail "FAIL: binário não gerado: $BINARY"
    exit 1
fi

info "OK   binário: $BINARY"
info 'Resumo: compilação release concluída'
exit 0
