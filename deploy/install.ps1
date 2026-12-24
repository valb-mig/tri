param([switch]$Remove)

$repo = 'valb-mig/tri'
$dst = Join-Path $env:LOCALAPPDATA 'Programs\tri'

function Remove-Tri {
    $ErrorActionPreference = 'Stop'
    $uninstall = Join-Path $dst 'unins000.exe'
    if (-not (Test-Path $uninstall)) { throw 'tri: não achei o tri instalado.' }
    $run = Start-Process $uninstall -ArgumentList '/VERYSILENT', '/SUPPRESSMSGBOXES' -Wait -PassThru
    if ($run.ExitCode) { throw 'tri: o tri está aberto e apagando uma worktree. Espere terminar e rode de novo.' }
    Write-Host 'tri removido. Seus repos e worktrees continuam como estavam.'
}

function Install-Tri {
    $ErrorActionPreference = 'Stop'
    $ProgressPreference = 'SilentlyContinue'
    if (-not [Environment]::Is64BitOperatingSystem) { throw 'tri: só há versão para Windows de 64 bits.' }

    $setup = Join-Path ([IO.Path]::GetTempPath()) "tri-setup-$([guid]::NewGuid()).exe"
    try {
        Write-Host 'Baixando o tri...'
        Invoke-WebRequest "https://github.com/$repo/releases/latest/download/tri-setup.exe" -OutFile $setup -UseBasicParsing
        $run = Start-Process $setup -ArgumentList '/VERYSILENT', '/SUPPRESSMSGBOXES', '/NORESTART' -Wait -PassThru
        if ($run.ExitCode) { throw 'tri: não deu para instalar. Se o tri está apagando uma worktree, espere terminar e rode de novo.' }
    } finally {
        Remove-Item $setup -Force -ErrorAction SilentlyContinue
    }
    Write-Host 'tri instalado. Abra pelo menu Iniciar ou digite tri num terminal novo.'
}

if ($Remove) { Remove-Tri } else { Install-Tri }
