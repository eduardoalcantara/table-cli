#!/usr/bin/env bash
# validate-structure.sh — confere a árvore mínima listada em min-tree.txt
set -euo pipefail

clear_screen() {
  if [[ -t 1 ]] && command -v clear >/dev/null 2>&1; then
    clear
  fi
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
    echo 'FAIL: table-cli não encontrado para desenhar o cabeçalho' >&2
    exit 1
  fi
  payload="$(printf '| Campo | Valor |\n| --- | --- |\n| Script | %s |\n| Função | %s |' "$name" "$purpose")"
  if ! rendered="$(env -u NO_COLOR "$exe" -i "$payload" --format md --style single --no-color --align left --width auto)"; then
    echo 'FAIL: table-cli não desenhou o cabeçalho' >&2
    exit 1
  fi
  while IFS= read -r line; do
    printf '%s\n' "$line"
  done <<< "$rendered"
}

find_repo_root() {
  local dir
  dir="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
  while [[ "$dir" != "/" ]]; do
    if [[ -f "$dir/spec-root.md" && -f "$dir/rules.md" ]]; then
      printf '%s\n' "$dir"
      return 0
    fi
    dir="$(dirname "$dir")"
  done
  return 1
}

usage() {
  cat <<'EOF'
Uso: validate-structure.sh [--help]

Valida arquivos e pastas da única lista: scripts/validation/min-tree.txt

Opções:
  --help    Mostra esta ajuda
EOF
}

main() {
  if [[ "${1:-}" == "--help" || "${1:-}" == "-h" ]]; then
    usage
    exit 0
  fi

  clear_screen

  local root
  if ! root="$(find_repo_root)"; then
    echo "FAIL: raiz do repositório não encontrada (marcadores: spec-root.md + rules.md)" >&2
    exit 1
  fi

  local list="$root/scripts/validation/min-tree.txt"
  if [[ ! -f "$list" ]]; then
    echo "FAIL: lista ausente: scripts/validation/min-tree.txt" >&2
    exit 1
  fi

  show_header 'validate-structure.sh' 'Confere a árvore mínima listada em min-tree.txt' "$root/core"
  echo "Raiz: $root"
  echo

  local missing=0 total=0 line rel
  while IFS= read -r line || [[ -n "$line" ]]; do
    line="${line#"${line%%[![:space:]]*}"}"
    line="${line%"${line##*[![:space:]]}"}"
    [[ -z "$line" || "$line" == \#* ]] && continue
    total=$((total + 1))
    if [[ "$line" == */ ]]; then
      rel="${line%/}"
      if [[ -d "$root/$rel" ]]; then
        echo "OK   dir   $line"
      else
        echo "FAIL dir   $line"
        missing=$((missing + 1))
      fi
    else
      if [[ -f "$root/$line" ]]; then
        echo "OK   file  $line"
      else
        echo "FAIL file  $line"
        missing=$((missing + 1))
      fi
    fi
  done <"$list"

  echo
  if [[ "$missing" -eq 0 ]]; then
    echo "OK: estrutura mínima completa ($total itens)."
    exit 0
  fi

  echo "FAIL: $missing item(ns) ausente(s)." >&2
  exit 1
}

main "$@"
