# test.ps1 — roda cargo test e os cenários de ponta a ponta do table-cli
[CmdletBinding()]
param(
    [Alias('q')]
    [switch]$Quiet,
    [Alias('h')]
    [switch]$Help,
    [switch]$Ssh,
    [string]$Log = ''
)

Set-StrictMode -Version Latest
$ErrorActionPreference = 'Stop'

function Show-Usage {
    @"
Uso: test.ps1 [-Quiet] [-Log <caminho>] [-Ssh] [-Help]

Executa cargo test e os cenários de ponta a ponta com as fixtures em core/tests/fixtures.

Opções:
  -Quiet, -q     Silencia a identificação e o progresso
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

function Invoke-Table {
    param(
        [string[]]$TableArgs,
        [string]$StdinText = ''
    )
    $stamp = [guid]::NewGuid().ToString()
    $inFile = Join-Path ([IO.Path]::GetTempPath()) "table-cli-in-$stamp"
    $outFile = Join-Path ([IO.Path]::GetTempPath()) "table-cli-out-$stamp"
    $errFile = Join-Path ([IO.Path]::GetTempPath()) "table-cli-err-$stamp"
    $utf8 = New-Object System.Text.UTF8Encoding $false
    [IO.File]::WriteAllText($inFile, $StdinText, $utf8)
    $savedNoColor = $env:NO_COLOR
    Remove-Item Env:NO_COLOR -ErrorAction SilentlyContinue
    try {
        $proc = Start-Process -FilePath $script:Binary -ArgumentList $TableArgs -WorkingDirectory $script:ProductRoot -RedirectStandardInput $inFile -RedirectStandardOutput $outFile -RedirectStandardError $errFile -NoNewWindow -Wait -PassThru
    }
    finally {
        if ($null -ne $savedNoColor) {
            $env:NO_COLOR = $savedNoColor
        }
        Remove-Item -LiteralPath $inFile -ErrorAction SilentlyContinue
    }
    $stdout = ''
    $stderr = ''
    if (Test-Path -LiteralPath $outFile) {
        $stdout = [IO.File]::ReadAllText($outFile, $utf8)
        Remove-Item -LiteralPath $outFile -Force
    }
    if (Test-Path -LiteralPath $errFile) {
        $stderr = [IO.File]::ReadAllText($errFile, $utf8)
        Remove-Item -LiteralPath $errFile -Force
    }
    return @{ Code = $proc.ExitCode; Stdout = $stdout; Stderr = $stderr }
}

function Get-FirstLine {
    param([string]$Text)
    foreach ($line in ($Text -split "`r?`n")) {
        if ($line.Trim() -ne '') {
            return $line
        }
    }
    return ''
}

function Get-Indent {
    param([string]$Text)
    $line = Get-FirstLine $Text
    return ($line.Length - $line.TrimStart().Length)
}

function Get-LineWidth {
    param([string]$Text)
    return (Get-FirstLine $Text).TrimEnd().Length
}

function Add-Check {
    param([string]$Name, [bool]$Ok, [string]$Detail)
    $script:Checks++
    if ($Ok) {
        Write-Info "OK   $Name"
    }
    else {
        $script:Failed++
        Write-Fail "FAIL $Name — $Detail"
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

$script:ProductRoot = Find-ProductRoot
if (-not $script:ProductRoot) {
    Write-Fail 'FAIL: raiz do produto não encontrada (marcador: Cargo.toml do table-cli em /core)'
    exit 1
}

Show-ScriptHeader 'test.ps1' 'Executa os testes do table-cli' $script:ProductRoot
Write-Info "Raiz do produto: $script:ProductRoot"

$script:Checks = 0
$script:Failed = 0
$fixtures = Join-Path $script:ProductRoot 'tests\fixtures'
$script:Binary = $null

Push-Location $script:ProductRoot
try {
    $cargoLog = Join-Path ([IO.Path]::GetTempPath()) 'table-cli-cargo-test.txt'
    $previousPreference = $ErrorActionPreference
    $ErrorActionPreference = 'Continue'
    if ($Quiet) {
        & cargo test --quiet *> $cargoLog
    }
    else {
        & cargo test
    }
    $cargoCode = $LASTEXITCODE
    $ErrorActionPreference = $previousPreference
    if ($cargoCode -ne 0) {
        if ($Quiet -and (Test-Path -LiteralPath $cargoLog)) {
            Write-Fail (Get-Content -LiteralPath $cargoLog -Raw)
        }
        Write-Fail 'FAIL: cargo test'
        exit 1
    }
    if ($Quiet -and $script:LogFile -and (Test-Path -LiteralPath $cargoLog)) {
        Get-Content -LiteralPath $cargoLog | Add-Content -LiteralPath $script:LogFile -Encoding utf8
    }
}
finally {
    Pop-Location
}
Add-Check 'cargo test' $true ''

Push-Location $script:ProductRoot
try {
    $previousPreference = $ErrorActionPreference
    $ErrorActionPreference = 'Continue'
    $buildLines = @(& cargo build --message-format=json 2>&1)
    $buildCode = $LASTEXITCODE
    $ErrorActionPreference = $previousPreference
    if ($buildCode -ne 0) {
        Write-Fail 'FAIL: cargo build'
        exit 1
    }
    foreach ($line in $buildLines) {
        try {
            $message = $line | ConvertFrom-Json
        }
        catch {
            continue
        }
        if ($message.reason -eq 'compiler-artifact' -and $message.executable) {
            $script:Binary = [string]$message.executable
        }
    }
}
finally {
    Pop-Location
}

if (-not $script:Binary -or -not (Test-Path -LiteralPath $script:Binary)) {
    Write-Fail 'FAIL: binário de teste ausente após cargo build'
    exit 1
}

$markdown = Invoke-Table @('-f', (Join-Path $fixtures 'unaligned.md'), '--format', 'md', '--style', 'single', '--no-color', '--align', 'left', '--width', 'auto')
Add-Check 'markdown desalinhado' ($markdown.Code -eq 0 -and $markdown.Stdout.Contains([char]0x250C) -and $markdown.Stdout.Contains('Ana') -and $markdown.Stdout.Contains('Belém') -and $markdown.Stdout.Contains('São Paulo')) "código $($markdown.Code); $($markdown.Stderr)"

$outFile = Join-Path ([IO.Path]::GetTempPath()) ("table-cli-e2e-" + [guid]::NewGuid().ToString() + '.txt')
$csv = Invoke-Table @('-f', (Join-Path $fixtures 'simple.csv'), '--format', 'csv', '--style', 'double', '--no-color', '-o', $outFile)
$csvBytes = @()
$csvText = ''
if (Test-Path -LiteralPath $outFile) {
    $csvBytes = [IO.File]::ReadAllBytes($outFile)
    $csvText = [Text.Encoding]::UTF8.GetString($csvBytes)
}
$csvOk = $csv.Code -eq 0 -and ($csvBytes -notcontains 27) -and $csvText.Contains([char]0x2554) -and $csvText.Contains('Belém')
Add-Check 'csv duplo sem ANSI no arquivo' $csvOk "código $($csv.Code)"
Remove-Item -LiteralPath $outFile -ErrorAction SilentlyContinue

$coloredFile = Join-Path ([IO.Path]::GetTempPath()) ("table-cli-e2e-color-" + [guid]::NewGuid().ToString() + '.txt')
$colored = Invoke-Table @('-f', (Join-Path $fixtures 'simple.csv'), '--format', 'csv', '--frame-fg', 'red', '-o', $coloredFile)
$coloredBytes = @()
if (Test-Path -LiteralPath $coloredFile) {
    $coloredBytes = [IO.File]::ReadAllBytes($coloredFile)
}
Add-Check 'arquivo com cor explícita preserva ANSI' ($colored.Code -eq 0 -and ($coloredBytes -contains 27)) "código $($colored.Code)"
Remove-Item -LiteralPath $coloredFile -ErrorAction SilentlyContinue

$wrapped = Invoke-Table @('-f', (Join-Path $fixtures 'long-text.md'), '--format', 'md', '--max-col-width', '20', '--no-color', '--align', 'left', '--width', 'auto')
$wrapLines = @($wrapped.Stdout -split "`r?`n" | Where-Object { $_.Contains([char]0x2502) })
$wrapLengths = @($wrapLines | ForEach-Object { $_.Length } | Select-Object -Unique)
Add-Check 'quebra de linha' ($wrapped.Code -eq 0 -and $wrapLines.Count -gt 2 -and $wrapLengths.Count -eq 1) "linhas $($wrapLines.Count)"

$left = Invoke-Table @('-i', '|a|b|\n|1|2|', '--format', 'md', '--align', 'left', '--width', 'auto', '--no-color')
$center = Invoke-Table @('-i', '|a|b|\n|1|2|', '--format', 'md', '--align', 'center', '--width', 'auto', '--no-color')
$right = Invoke-Table @('-i', '|a|b|\n|1|2|', '--format', 'md', '--align', 'right', '--width', 'auto', '--no-color')
$leftPad = Get-Indent $left.Stdout
$centerPad = Get-Indent $center.Stdout
$rightPad = Get-Indent $right.Stdout
Add-Check 'alinhamento left center right' ($left.Code -eq 0 -and $center.Code -eq 0 -and $right.Code -eq 0 -and $leftPad -lt $centerPad -and $centerPad -lt $rightPad) "recuos $leftPad $centerPad $rightPad"

$width80 = Invoke-Table @('-i', '|a|b|\n|1|2|', '--format', 'md', '--align', 'left', '--width', '80%', '--no-color')
$width100 = Invoke-Table @('-i', '|a|b|\n|1|2|', '--format', 'md', '--align', 'left', '--width', '100%', '--no-color')
$w80 = Get-LineWidth $width80.Stdout
$w100 = Get-LineWidth $width100.Stdout
Add-Check 'largura 80% e 100%' ($width80.Code -eq 0 -and $width100.Code -eq 0 -and $w100 -gt $w80) "larguras $w80 $w100"

$pad0 = Invoke-Table @('-i', '|a|b|\n|1|2|', '--format', 'md', '--padding', '0', '--frame-fg', 'red', '--content-fg', 'blue', '--align', 'left', '--width', 'auto')
$pad3 = Invoke-Table @('-i', '|a|b|\n|1|2|', '--format', 'md', '--padding', '3', '--frame-fg', 'red', '--content-fg', 'blue', '--align', 'left', '--width', 'auto')
$esc = [string][char]27
Add-Check 'cores e padding' ($pad0.Code -eq 0 -and $pad3.Code -eq 0 -and $pad0.Stdout.Contains("$esc[31m") -and $pad0.Stdout.Contains("$esc[34m") -and (Get-LineWidth $pad3.Stdout) -gt (Get-LineWidth $pad0.Stdout)) "código $($pad0.Code)/$($pad3.Code)"

$margin = Invoke-Table @('-i', '|a|b|\n|1|2|', '--format', 'md', '--align', 'left', '--width', 'auto', '--no-color', '--margin-left', '4', '--margin-top', '1')
$marginLines = @($margin.Stdout -split "`r?`n")
$marginOk = $margin.Code -eq 0 -and $marginLines.Count -gt 0 -and $marginLines[0] -eq '' -and (Get-Indent $margin.Stdout) -eq 4
Add-Check 'margem esquerda e superior' $marginOk "recuo $(Get-Indent $margin.Stdout)"

$semi = Invoke-Table @('-f', (Join-Path $fixtures 'custom-delim.csv'), '--format', 'csv', '-d', ';', '--no-color', '--align', 'left', '--width', 'auto')
Add-Check 'delimitador ponto-e-vírgula' ($semi.Code -eq 0 -and $semi.Stdout.Contains('Ana') -and $semi.Stdout.Contains('Belém') -and -not $semi.Stdout.Contains('Ana;Belém')) 'células não separadas'

$configProbe = Invoke-Table @('--config-path')
$configPath = $configProbe.Stdout.Trim()
$configExisted = Test-Path -LiteralPath $configPath
$configBackup = $null
if ($configExisted) {
    $configBackup = [IO.File]::ReadAllBytes($configPath)
}
try {
    $saved = Invoke-Table @('--style', 'double', '--align', 'center', '--save-config', '-i', 'a,b\n1,2', '--format', 'csv')
    $again = Invoke-Table @('-i', 'a,b\n1,2', '--format', 'csv')
    $reset = Invoke-Table @('--reset-config')
    $factory = Invoke-Table @('-i', 'a,b\n1,2', '--format', 'csv')
    $persistOk = $saved.Code -eq 0 -and $saved.Stderr.Contains('Configuração salva') -and $saved.Stdout.Contains([char]0x2554) -and $again.Stdout.Contains([char]0x2554) -and (Get-Indent $again.Stdout) -gt 0 -and $reset.Stderr.Contains('padrão de fábrica') -and $factory.Stdout.Contains([char]0x250C) -and -not $factory.Stdout.Contains([char]0x2554)
    Add-Check 'gravar e restaurar configuração' $persistOk "save $($saved.Code) reset $($reset.Code)"
}
finally {
    if ($configExisted) {
        $parent = Split-Path -Parent $configPath
        if (-not (Test-Path -LiteralPath $parent)) {
            New-Item -ItemType Directory -Path $parent -Force | Out-Null
        }
        [IO.File]::WriteAllBytes($configPath, $configBackup)
    }
    elseif (Test-Path -LiteralPath $configPath) {
        Remove-Item -LiteralPath $configPath -Force
    }
}

$mcpInput = '{"jsonrpc":"2.0","id":1,"method":"initialize"}' + "`n" + '{"jsonrpc":"2.0","method":"notifications/initialized"}' + "`n" + '{"jsonrpc":"2.0","id":2,"method":"tools/call","params":{"name":"format_table","arguments":{"table_content":"|id|desc|\n|---|---|\n|1|texto longo repetido texto longo repetido|","align":"center","max_col_width":15,"wrap":true,"style":"double","no_color":true}}}' + "`n"
$mcp = Invoke-Table @('mcp') $mcpInput
$mcpLines = @($mcp.Stdout -split "`r?`n" | Where-Object { $_.Trim() -ne '' })
$mcpJson = $true
foreach ($line in $mcpLines) {
    if (-not $line.Trim().StartsWith('{')) {
        $mcpJson = $false
    }
}
$mcpName = $mcp.Stdout.Contains('table-cli-mcp')
$mcpVert = $mcp.Stdout.Contains([char]0x2551)
$mcpOk = $mcp.Code -eq 0 -and $mcpLines.Count -eq 2 -and $mcpJson -and $mcpName -and $mcpVert
Add-Check 'mcp tools/call' $mcpOk "código $($mcp.Code); linhas $($mcpLines.Count); json $mcpJson; nome $mcpName; barra $mcpVert; $($mcp.Stderr)"

Write-Info "Resumo: $($script:Checks) verificações, $($script:Failed) falhas"
if ($script:Failed -gt 0) {
    exit 1
}
exit 0
