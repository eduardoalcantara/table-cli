# validate-structure.ps1 — confere a árvore mínima listada em min-tree.txt
[CmdletBinding()]
param(
    [switch]$Help
)

Set-StrictMode -Version Latest
$ErrorActionPreference = 'Stop'

function Show-Usage {
    @"
Uso: validate-structure.ps1 [-Help]

Valida arquivos e pastas da única lista: scripts/validation/min-tree.txt

Opções:
  -Help    Mostra esta ajuda
"@
}

function Find-RepoRoot {
    $dir = $PSScriptRoot
    while ($true) {
        $spec = Join-Path $dir 'spec-root.md'
        $rules = Join-Path $dir 'rules.md'
        if ((Test-Path -LiteralPath $spec) -and (Test-Path -LiteralPath $rules)) {
            return $dir
        }
        $parent = Split-Path -Parent $dir
        if ([string]::IsNullOrEmpty($parent) -or $parent -eq $dir) {
            return $null
        }
        $dir = $parent
    }
}

function Get-TableCliPath {
    param([string]$ProductRoot)
    $command = Get-Command table-cli.exe -ErrorAction SilentlyContinue
    if ($command) { return $command.Source }
    $installed = Join-Path $env:LOCALAPPDATA 'table-cli\bin\table-cli.exe'
    if (Test-Path -LiteralPath $installed) { return $installed }
    $target = Join-Path $ProductRoot 'target'
    if (Test-Path -LiteralPath $target) {
        $found = Get-ChildItem -LiteralPath $target -Recurse -File -Filter table-cli.exe -ErrorAction SilentlyContinue |
            Sort-Object LastWriteTime -Descending |
            Select-Object -First 1
        if ($found) { return $found.FullName }
    }
    return $null
}

function Show-ScriptHeader {
    param([string]$ScriptName, [string]$Purpose, [string]$ProductRoot)
    $exe = Get-TableCliPath $ProductRoot
    if (-not $exe) {
        Write-Error 'FAIL: table-cli.exe não encontrado para desenhar o cabeçalho'
        exit 1
    }
    $payload = "| Campo | Valor |`n| --- | --- |`n| Script | $ScriptName |`n| Função | $Purpose |"
    $previous = $ErrorActionPreference
    $ErrorActionPreference = 'Continue'
    $lines = @(& $exe -i $payload --format md --style single --no-color --align left --width auto 2>&1)
    $code = $LASTEXITCODE
    $lines = @($lines | ForEach-Object { [string]$_ })
    $ErrorActionPreference = $previous
    if ($code -ne 0) {
        Write-Error 'FAIL: table-cli.exe não desenhou o cabeçalho'
        exit 1
    }
    foreach ($line in $lines) { Write-Host $line }
}

if ($Help) {
    Show-Usage
    exit 0
}

if ($Host.UI.SupportsVirtualTerminal) {
    Clear-Host
}

$root = Find-RepoRoot
if (-not $root) {
    Write-Error "FAIL: raiz do repositório não encontrada (marcadores: spec-root.md + rules.md)"
    exit 1
}

$listPath = Join-Path $root 'scripts/validation/min-tree.txt'
if (-not (Test-Path -LiteralPath $listPath -PathType Leaf)) {
    Write-Error "FAIL: lista ausente: scripts/validation/min-tree.txt"
    exit 1
}

Show-ScriptHeader 'validate-structure.ps1' 'Confere a árvore mínima listada em min-tree.txt' (Join-Path $root 'core')
Write-Host "Raiz: $root"
Write-Host ""

$entries = @(Get-Content -LiteralPath $listPath | ForEach-Object {
    $line = $_.Trim()
    if ($line -and -not $line.StartsWith('#')) { $line }
})

$missing = 0
foreach ($entry in $entries) {
    $isDir = $entry.EndsWith('/')
    $rel = $entry.TrimEnd('/')
    $path = Join-Path $root ($rel -replace '/', [IO.Path]::DirectorySeparatorChar)
    if ($isDir) {
        if (Test-Path -LiteralPath $path -PathType Container) {
            Write-Host "OK   dir   $entry"
        }
        else {
            Write-Host "FAIL dir   $entry"
            $missing++
        }
    }
    else {
        if (Test-Path -LiteralPath $path -PathType Leaf) {
            Write-Host "OK   file  $rel"
        }
        else {
            Write-Host "FAIL file  $rel"
            $missing++
        }
    }
}

Write-Host ""
if ($missing -eq 0) {
    Write-Host "OK: estrutura mínima completa ($($entries.Count) itens)."
    exit 0
}

Write-Error "FAIL: $missing item(ns) ausente(s)."
exit 1
