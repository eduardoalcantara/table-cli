# build.ps1 — compila o table-cli em modo release
[CmdletBinding()]
param(
    [Alias('q')]
    [switch]$Quiet,
    [Alias('f')]
    [switch]$Force,
    [Alias('h')]
    [switch]$Help,
    [switch]$Ssh,
    [string]$Log = ''
)

Set-StrictMode -Version Latest
$ErrorActionPreference = 'Stop'

function Show-Usage {
    @"
Uso: build.ps1 [-Quiet] [-Force] [-Log <caminho>] [-Ssh] [-Help]

Compila o binário release do table-cli.

Opções:
  -Quiet, -q     Silencia a identificação e o progresso
  -Force, -f     Remove o binário release anterior antes de compilar
  -Log <caminho> Copia a saída para o arquivo indicado
  -Ssh           Não limpa a tela e não faz perguntas
  -Help, -h      Mostra esta ajuda
"@
}

function Find-ProductRoot {
    $dir = $PSScriptRoot
    while ($true) {
        $cargo = Join-Path $dir 'Cargo.toml'
        if (Test-Path -LiteralPath $cargo -PathType Leaf) {
            $text = Get-Content -LiteralPath $cargo -Raw
            if ($text -match 'name\s*=\s*"table-cli"') {
                return $dir
            }
        }
        $parent = Split-Path -Parent $dir
        if ([string]::IsNullOrEmpty($parent) -or $parent -eq $dir) {
            return $null
        }
        $dir = $parent
    }
}

function Write-Info {
    param([string]$Message)
    if ($script:LogFile) {
        Add-Content -LiteralPath $script:LogFile -Value $Message -Encoding utf8
    }
    if (-not $Quiet) {
        Write-Host $Message
    }
}

function Write-Fail {
    param([string]$Message)
    if ($script:LogFile) {
        Add-Content -LiteralPath $script:LogFile -Value $Message -Encoding utf8
    }
    [Console]::Error.WriteLine($Message)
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
        Write-Fail 'FAIL: table-cli.exe não encontrado para desenhar o cabeçalho'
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
        Write-Fail 'FAIL: table-cli.exe não desenhou o cabeçalho'
        exit 1
    }
    foreach ($line in $lines) { Write-Info $line }
}

if ($Help) {
    Show-Usage
    exit 0
}

$script:LogFile = ''
if ($Log) {
    $parent = Split-Path -Parent $Log
    if ($parent -and -not (Test-Path -LiteralPath $parent)) {
        New-Item -ItemType Directory -Path $parent -Force | Out-Null
    }
    Set-Content -LiteralPath $Log -Value '' -Encoding utf8
    $script:LogFile = $Log
}

if (-not $Quiet -and -not $Ssh -and -not $Help) {
    Clear-Host
}

$root = Find-ProductRoot
if (-not $root) {
    Write-Fail 'FAIL: raiz do produto não encontrada (marcador: Cargo.toml do table-cli em /core)'
    exit 1
}

Show-ScriptHeader 'build.ps1' 'Compila o table-cli em modo release' $root
Write-Info "Raiz do produto: $root"

function Get-ReleaseBinaries {
    param([string]$Root)
    $found = @()
    $target = Join-Path $Root 'target'
    if (-not (Test-Path -LiteralPath $target)) {
        return $found
    }
    Get-ChildItem -LiteralPath $target -Recurse -File | Where-Object { $_.Name -in @('table-cli.exe', 'table-cli') -and $_.Directory.Name -eq 'release' } | ForEach-Object {
        $found += $_
    }
    return $found
}

if ($Force) {
    foreach ($old in @(Get-ReleaseBinaries $root)) {
        Remove-Item -LiteralPath $old.FullName -Force
        Write-Info "OK   removido binário anterior: $($old.FullName)"
    }
}

$binary = $null
Push-Location $root
try {
    $previousPreference = $ErrorActionPreference
    $ErrorActionPreference = 'Continue'
    $cargoLines = @(& cargo build --release --message-format=json 2>&1)
    $cargoCode = $LASTEXITCODE
    $ErrorActionPreference = $previousPreference
    if (-not $Quiet) {
        foreach ($line in $cargoLines) {
            $text = [string]$line
            if ($text -notmatch '^\s*\{') {
                Write-Host $text
            }
        }
    }
    if ($cargoCode -ne 0) {
        Write-Fail 'FAIL: cargo build --release'
        exit 1
    }
    foreach ($line in $cargoLines) {
        try {
            $message = $line | ConvertFrom-Json
        }
        catch {
            continue
        }
        if ($message.reason -eq 'compiler-artifact' -and $message.executable) {
            $binary = [string]$message.executable
        }
    }
}
finally {
    Pop-Location
}

if (-not (Test-Path -LiteralPath $binary)) {
    Write-Fail "FAIL: binário não gerado: $binary"
    exit 1
}

Write-Info "OK   binário: $binary"
Write-Info 'Resumo: compilação release concluída'
exit 0
