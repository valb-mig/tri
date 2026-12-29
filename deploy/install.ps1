param([switch]$Remove)

$repo = 'valb-mig/tri'
$dst = Join-Path $env:LOCALAPPDATA 'Programs\tri'
$live = -not ([Console]::IsOutputRedirected -or $env:NO_COLOR)

function Show-Banner($text) {
    if ($live) {
        Write-Host @'

    _        _
   | |_ _ __(_)
   | __| '__| |
   | |_| |  | |
    \__|_|  |_|

'@ -ForegroundColor Blue
    }
    Write-Host "  $text"
    if ($live) { Write-Host '' }
}

function Invoke-Step($label, $file, $list) {
    $run = Start-Process $file -ArgumentList $list -PassThru
    $null = $run.Handle
    if (-not $live) { Write-Host "  $label" }
    $turn = 0
    while (-not $run.WaitForExit(100)) {
        if ($live) { Write-Host "`r  $('|/-\'[$turn++ % 4])  $label" -NoNewline }
    }
    if ($live) {
        $mark, $color = if ($run.ExitCode) { 'x ', 'Red' } else { 'ok', 'Green' }
        Write-Host "`r  " -NoNewline
        Write-Host $mark -ForegroundColor $color -NoNewline
        Write-Host " $label"
    }
    $run.ExitCode
}

function Get-Latest {
    $page = curl.exe -fsSL -o NUL -w '%{url_effective}' "https://github.com/$repo/releases/latest"
    if ($LASTEXITCODE) { throw 'tri: não deu para falar com o GitHub. Confira a internet e rode de novo.' }
    ($page -split '/')[-1]
}

function Remove-Tri {
    $ErrorActionPreference = 'Stop'
    $uninstall = Join-Path $dst 'unins000.exe'
    if (-not (Test-Path $uninstall)) { throw 'tri: não achei o tri instalado.' }
    Show-Banner 'Desinstalando o tri'
    if (Invoke-Step 'Removendo' $uninstall @('/VERYSILENT', '/SUPPRESSMSGBOXES')) {
        throw 'tri: o tri está aberto e apagando uma worktree. Espere terminar e rode de novo.'
    }
    Write-Host "`ntri removido. Seus repos e worktrees continuam como estavam."
}

function Install-Tri {
    $ErrorActionPreference = 'Stop'
    if (-not [Environment]::Is64BitOperatingSystem) { throw 'tri: só há versão para Windows de 64 bits.' }

    $tag = Get-Latest
    Show-Banner "tri $($tag.TrimStart('v'))"
    $setup = Join-Path ([IO.Path]::GetTempPath()) "tri-setup-$([guid]::NewGuid()).exe"
    try {
        Write-Host '  Baixando'
        $bar = if ($live) { '--progress-bar' } else { '-sS' }
        curl.exe -fL $bar "https://github.com/$repo/releases/download/$tag/tri-setup.exe" -o $setup
        if ($LASTEXITCODE) { throw 'tri: não deu para baixar. Confira a internet e rode de novo.' }
        if (Invoke-Step 'Instalando' $setup @('/VERYSILENT', '/SUPPRESSMSGBOXES', '/NORESTART')) {
            throw 'tri: não deu para instalar. Se o tri está apagando uma worktree, espere terminar e rode de novo.'
        }
    } finally {
        Remove-Item $setup -Force -ErrorAction SilentlyContinue
    }
    Write-Host "`nPronto. Abra o tri pelo menu Iniciar ou digite tri num terminal novo."

    if (-not (Get-Command git -ErrorAction SilentlyContinue)) {
        Write-Host "`nFalta o Git para Windows. Instale com:"
        Write-Host '  winget install --id Git.Git'
    }
}

if ($Remove) { Remove-Tri } else { Install-Tri }
