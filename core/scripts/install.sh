#!/usr/bin/env bash
# install.sh — instala ou remove o binário release do table-cli
set -euo pipefail

QUIET=0
FORCE=0
HELP=0
SSH=0
UNINSTALL=0
LOG=""

usage() {
    cat <<'EOF'
Uso: install.sh [--uninstall] [--quiet|-q] [--force|-f] [--log <caminho>] [--ssh] [--help|-h]

Copia o binário release para ~/.local/bin e, se essa pasta não estiver no PATH, acrescenta um bloco marcado em ~/.profile.
--uninstall remove só o binário, o manifesto e o bloco de PATH criado por este script.

Opções:
  --uninstall     Desfaz a instalação registrada por este script
  --quiet, -q     Silencia a identificação e o progresso
  --force, -f     Autoriza sobrescrever um arquivo alheio ou desinstalar sem pergunta
  --log <caminho> Copia a saída para o arquivo indicado
  --ssh           Não limpa a tela e não faz perguntas
  --help, -h      Mostra esta ajuda

Desinstalar com --quiet ou --ssh exige --force.
Na pergunta de desinstalação: 1 = sim, 0 = não, Enter = 0.
EOF
}

while [[ $# -gt 0 ]]; do
    case "$1" in
        -q|--quiet) QUIET=1 ;;
        -f|--force) FORCE=1 ;;
        -h|--help) HELP=1 ;;
        --ssh) SSH=1 ;;
        --uninstall) UNINSTALL=1 ;;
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

confirm_uninstall() {
    local answer
    while true; do
        printf '%s\n' 'Desinstalar o table-cli instalado por este script?'
        printf '%s\n' '1 = sim, 0 = não. Enter = 0.'
        IFS= read -r answer || answer=''
        if [[ -n "$LOG" ]]; then
            printf '%s\n' "Opção: $answer" >> "$LOG"
        fi
        case "$answer" in
            ''|0) return 1 ;;
            1) return 0 ;;
            *) printf '%s\n' 'Opção inválida. Digite 1 ou 0.' ;;
        esac
    done
}

remove_profile_block() {
    local profile="$HOME/.profile"
    local start='# table-cli install start'
    local end='# table-cli install end'
    [[ -f "$profile" ]] || return 0
    local tmp
    tmp="$(mktemp)"
    awk -v start="$start" -v end="$end" '
        $0 == start { skip = 1; next }
        $0 == end { skip = 0; next }
        skip != 1 { print }
    ' "$profile" > "$tmp"
    mv "$tmp" "$profile"
}

if [[ "$QUIET" -eq 0 && "$SSH" -eq 0 && -t 1 ]]; then
    clear
fi

if ! ROOT="$(find_product_root)"; then
    fail 'FAIL: raiz do produto não encontrada (marcador: Cargo.toml do table-cli em /core)'
    exit 1
fi

DEST_DIR="$HOME/.local/bin"
DEST_BIN="$DEST_DIR/table-cli"
MANIFEST="$HOME/.local/share/table-cli/install-manifest.txt"
SOURCE=""
if [[ -d "$ROOT/target" ]]; then
    SOURCE="$(find "$ROOT/target" -type f \( -path '*/release/table-cli' -o -path '*/release/table-cli.exe' \) -printf '%T@ %p\n' | sort -nr | head -n 1 | cut -d' ' -f2-)"
fi

show_header 'install.sh' 'Instala ou remove o binário release do table-cli' "$ROOT"
info "Raiz do produto: $ROOT"
info "Destino: $DEST_BIN"

if [[ "$UNINSTALL" -eq 1 ]]; then
    if [[ ( "$QUIET" -eq 1 || "$SSH" -eq 1 ) && "$FORCE" -eq 0 ]]; then
        fail 'FAIL: desinstalação com --quiet ou --ssh exige --force'
        exit 1
    fi
    if [[ "$FORCE" -eq 0 ]]; then
        if ! confirm_uninstall; then
            info 'SKIP: desinstalação cancelada'
            exit 0
        fi
    fi
    if [[ ! -f "$MANIFEST" ]]; then
        fail 'FAIL: não há instalação registrada por este script'
        exit 1
    fi
    INSTALLED="$(sed -n 's/^binary=//p' "$MANIFEST" | head -n 1)"
    PATH_ADDED="$(sed -n 's/^path_added=//p' "$MANIFEST" | head -n 1)"
    if [[ -n "$INSTALLED" && -f "$INSTALLED" ]]; then
        rm -f "$INSTALLED"
        info "OK   removido: $INSTALLED"
    fi
    if [[ "$PATH_ADDED" == "1" ]]; then
        remove_profile_block
        info 'OK   bloco de PATH removido de ~/.profile'
    fi
    rm -f "$MANIFEST"
    rmdir "$HOME/.local/share/table-cli" 2>/dev/null || true
    info 'Resumo: desinstalação concluída'
    exit 0
fi

if [[ ! -f "$SOURCE" ]]; then
    fail "FAIL: binário release ausente. Execute build.sh. Esperado: $SOURCE"
    exit 1
fi

if [[ -e "$DEST_BIN" && ! -f "$MANIFEST" && "$FORCE" -eq 0 ]]; then
    fail "FAIL: $DEST_BIN já existe e não foi criado por este script. Use --force para substituir."
    exit 1
fi

KEPT=0
if [[ -f "$MANIFEST" ]]; then
    previous="$(sed -n 's/^path_added=//p' "$MANIFEST" | head -n 1)"
    if [[ "$previous" == "1" ]]; then
        KEPT=1
    fi
fi

mkdir -p "$DEST_DIR"
cp -f "$SOURCE" "$DEST_BIN"
chmod +x "$DEST_BIN"
info "OK   copiado: $DEST_BIN"

case ":$PATH:" in
    *":$DEST_DIR:"*)
        info "SKIP: PATH já contém $DEST_DIR"
        ;;
    *)
        marker_start='# table-cli install start'
        marker_end='# table-cli install end'
        if [[ ! -f "$HOME/.profile" ]] || ! grep -qxF "$marker_start" "$HOME/.profile"; then
            {
                printf '\n%s\n' "$marker_start"
                printf '%s\n' 'export PATH="$HOME/.local/bin:$PATH"'
                printf '%s\n' "$marker_end"
            } >> "$HOME/.profile"
        fi
        KEPT=1
        info "OK   PATH registrado em ~/.profile para $DEST_DIR"
        ;;
esac

mkdir -p "$(dirname "$MANIFEST")"
printf 'binary=%s\npath_added=%s\n' "$DEST_BIN" "$KEPT" > "$MANIFEST"
info "OK   manifesto: $MANIFEST"
info 'Resumo: instalação concluída'
exit 0
