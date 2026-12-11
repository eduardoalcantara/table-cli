# install.ps1 — instala ou remove o binário release do table-cli
[CmdletBinding()]
param(
    [Alias('q')]
    [switch]$Quiet,
    [Alias('f')]
    [switch]$Force,
    [Alias('h')]
    [switch]$Help,
    [switch]$Uninstall,
    [switch]$Ssh,
    [string]$Log = ''
)

Set-StrictMode -Version Latest
$ErrorActionPreference = 'Stop'

function Show-Usage {
    @"
Uso: install.ps1 [-Uninstall] [-Quiet] [-Force] [-Log <caminho>] [-Ssh] [-Help]

Copia o binário release para %LOCALAPPDATA%\table-cli\bin e inclui essa pasta no PATH do usuário, se ela ainda não estiver lá.
--uninstall remove só o binário, o manifesto e a entrada de PATH criada por este script.

Opções:
  -Uninstall     Desfaz a instalação registrada por este script
  -Quiet, -q     Silencia a identificação e o progresso
  -Force, -f     Autoriza sobrescrever um arquivo alheio ou desinstalar sem pergunta
  -Log <caminho> Copia a saída para o arquivo indicado
  -Ssh           Não limpa a tela e não faz perguntas
  -Help, -h      Mostra esta ajuda

Desinstalar com -Quiet ou -Ssh exige -Force.
Na pergunta de desinstalação: 1 = sim, 0 = não, Enter = 0.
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

function Read-Manifest {
    param([string]$Path)
    $data = @{ binary = ''; path_added = '0' }
    if (-not (Test-Path -LiteralPath $Path)) {
        return $data
    }
    foreach ($line in Get-Content -LiteralPath $Path) {
        $pair = $line -split '=', 2
        if ($pair.Count -eq 2) {
            $key = $pair[0].Trim().TrimStart([char]0xFEFF)
            $data[$key] = $pair[1].Trim()
        }
    }
    return $data
}

function Write-Manifest {
    param([string]$Path, [string]$Binary, [string]$PathAdded)
    $dir = Split-Path -Parent $Path
    if (-not (Test-Path -LiteralPath $dir)) {
        New-Item -ItemType Directory -Path $dir -Force | Out-Null
    }
    $utf8 = New-Object System.Text.UTF8Encoding $false
    [System.IO.File]::WriteAllLines($Path, @("binary=$Binary", "path_added=$PathAdded"), $utf8)
}

function Get-UserPathEntries {
    $raw = [Environment]::GetEnvironmentVariable('Path', 'User')
    if ([string]::IsNullOrEmpty($raw)) {
        return @()
    }
    return @($raw -split ';' | Where-Object { $_ -ne '' })
}

function Test-PathEntry {
    param([string]$Directory)
    $target = $Directory.TrimEnd('\')
    foreach ($entry in (Get-UserPathEntries)) {
        if ($entry.TrimEnd('\').Equals($target, [StringComparison]::OrdinalIgnoreCase)) {
            return $true
        }
    }
    return $false
}

function Add-UserPathEntry {
    param([string]$Directory)
    $entries = @(Get-UserPathEntries)
    $entries += $Directory
    [Environment]::SetEnvironmentVariable('Path', ($entries -join ';'), 'User')
}

function Remove-UserPathEntry {
    param([string]$Directory)
    $target = $Directory.TrimEnd('\')
    $entries = @(Get-UserPathEntries | Where-Object {
        -not $_.TrimEnd('\').Equals($target, [StringComparison]::OrdinalIgnoreCase)
    })
    [Environment]::SetEnvironmentVariable('Path', ($entries -join ';'), 'User')
}

function Read-UninstallAnswer {
    while ($true) {
        Write-Host 'Desinstalar o table-cli instalado por este script?'
        Write-Host '1 = sim, 0 = não. Enter = 0.'
        $answer = Read-Host 'Opção'
        if ($script:LogFile) {
            Add-Content -LiteralPath $script:LogFile -Value "Opção: $answer" -Encoding utf8
        }
        if ([string]::IsNullOrEmpty($answer) -or $answer -eq '0') {
            return $false
        }
        if ($answer -eq '1') {
            return $true
        }
        Write-Host 'Opção inválida. Digite 1 ou 0.'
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

if (-not $Quiet -and -not $Ssh) {
    Clear-Host
}

$root = Find-ProductRoot
if (-not $root) {
    Write-Fail 'FAIL: raiz do produto não encontrada (marcador: Cargo.toml do table-cli em /core)'
    exit 1
}

$local = [Environment]::GetFolderPath('LocalApplicationData')
if ([string]::IsNullOrEmpty($local)) {
    Write-Fail 'FAIL: LOCALAPPDATA não está definido'
    exit 1
}

$destDir = Join-Path $local 'table-cli\bin'
$destBin = Join-Path $destDir 'table-cli.exe'
$manifestPath = Join-Path $local 'table-cli\install-manifest.txt'
$source = $null
$targetDir = Join-Path $root 'target'
if (Test-Path -LiteralPath $targetDir) {
    $source = Get-ChildItem -LiteralPath $targetDir -Recurse -File |
        Where-Object { $_.Name -in @('table-cli.exe', 'table-cli') -and $_.Directory.Name -eq 'release' } |
        Sort-Object LastWriteTime -Descending |
        Select-Object -First 1 -ExpandProperty FullName
}

Show-ScriptHeader 'install.ps1' 'Instala ou remove o binário release do table-cli' $root
Write-Info "Raiz do produto: $root"
Write-Info "Destino: $destBin"

if ($Uninstall) {
    if (($Quiet -or $Ssh) -and -not $Force) {
        Write-Fail 'FAIL: desinstalação com --quiet ou --ssh exige --force'
        exit 1
    }
    if (-not $Force -and -not (Read-UninstallAnswer)) {
        Write-Info 'SKIP: desinstalação cancelada'
        exit 0
    }
    if (-not (Test-Path -LiteralPath $manifestPath)) {
        Write-Fail 'FAIL: não há instalação registrada por este script'
        exit 1
    }
    $manifest = Read-Manifest $manifestPath
    $installed = [string]$manifest['binary']
    if ($installed -and (Test-Path -LiteralPath $installed)) {
        Remove-Item -LiteralPath $installed -Force
        Write-Info "OK   removido: $installed"
    }
    if ([string]$manifest['path_added'] -eq '1') {
        Remove-UserPathEntry $destDir
        Write-Info "OK   PATH do usuário sem: $destDir"
    }
    Remove-Item -LiteralPath $manifestPath -Force
    foreach ($dir in @($destDir, (Split-Path -Parent $destDir))) {
        if ((Test-Path -LiteralPath $dir) -and -not (Get-ChildItem -LiteralPath $dir -Force | Select-Object -First 1)) {
            Remove-Item -LiteralPath $dir -Force
            Write-Info "OK   pasta vazia removida: $dir"
        }
    }
    Write-Info 'Resumo: desinstalação concluída'
    exit 0
}

if (-not (Test-Path -LiteralPath $source)) {
    Write-Fail "FAIL: binário release ausente. Execute build.ps1. Esperado: $source"
    exit 1
}

$foreign = (Test-Path -LiteralPath $destBin) -and -not (Test-Path -LiteralPath $manifestPath)
if ($foreign -and -not $Force) {
    Write-Fail "FAIL: $destBin já existe e não foi criado por este script. Use --force para substituir."
    exit 1
}

$keptPath = '0'
if (Test-Path -LiteralPath $manifestPath) {
    $previous = Read-Manifest $manifestPath
    if ([string]$previous['path_added'] -eq '1') {
        $keptPath = '1'
    }
}

New-Item -ItemType Directory -Path $destDir -Force | Out-Null
Copy-Item -LiteralPath $source -Destination $destBin -Force
Write-Info "OK   copiado: $destBin"

if (Test-PathEntry $destDir) {
    if ($keptPath -ne '1') {
        $keptPath = '0'
    }
    Write-Info "SKIP: PATH do usuário já contém $destDir"
}
else {
    Add-UserPathEntry $destDir
    $keptPath = '1'
    Write-Info "OK   PATH do usuário inclui $destDir"
}

Write-Manifest $manifestPath $destBin $keptPath
Write-Info "OK   manifesto: $manifestPath"
Write-Info 'Resumo: instalação concluída'
exit 0
