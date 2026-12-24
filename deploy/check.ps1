$ErrorActionPreference = 'Stop'

$root = Split-Path $PSScriptRoot
$setup = Join-Path $root 'release\tri-setup.exe'
$app = Join-Path $env:LOCALAPPDATA 'Programs\tri'
$prints = Join-Path $root 'prints'
$quiet = '/VERYSILENT', '/SUPPRESSMSGBOXES'

New-Item -ItemType Directory -Force $prints | Out-Null
Add-Type -AssemblyName System.Drawing, System.Windows.Forms

function Shot($name) {
    $area = [Windows.Forms.Screen]::PrimaryScreen.Bounds
    $image = [Drawing.Bitmap]::new($area.Width, $area.Height)
    [Drawing.Graphics]::FromImage($image).CopyFromScreen(0, 0, 0, 0, $area.Size)
    $image.Save("$prints\$name.png")
}

function Run($file) {
    $run = Start-Process $file -ArgumentList $quiet -Wait -PassThru
    if ($run.ExitCode) { throw "$(Split-Path -Leaf $file): $($run.ExitCode)" }
}

$demo = Join-Path $env:RUNNER_TEMP 'demo'
New-Item -ItemType Directory -Force $demo | Out-Null
git init -q -b main "$demo\loja"
git -C "$demo\loja" -c user.name=ana -c user.email=ana@loja commit -q --allow-empty -m 'feat: começa'
foreach ($name in 'frete', 'cupom') { git -C "$demo\loja" worktree add -q -b "ana/$name" "$demo\$name" }
Set-Content "$demo\cupom\novo.txt" 'novo'
$env:TRI_HOME = $demo

$run = Start-Process $setup -PassThru
1..5 | ForEach-Object { Start-Sleep -Milliseconds 900; Shot "instalador-$_" }
Start-Sleep 5
Shot 'instalador-fim'
$run, (Get-Process tri-setup* -ErrorAction SilentlyContinue) | Stop-Process -Force -ErrorAction SilentlyContinue

Run $setup
$said = & "$app\bin\tri.exe" ls | Out-String
Write-Host $said
if ($LASTEXITCODE -or $said -notmatch 'frete' -or $said -notmatch 'cupom') { throw 'o comando não listou as worktrees' }

Start-Process "$app\tri.exe" -WorkingDirectory $env:TEMP
Start-Sleep 8
if (-not (Get-Process tri -ErrorAction SilentlyContinue)) { throw 'a janela não abriu' }
Shot 'janela'

Run $setup
if (Get-Process tri -ErrorAction SilentlyContinue) { throw 'atualizar não fechou a janela' }

& "$app\bin\tri.exe" rm frete --yes
if ($LASTEXITCODE -or (Test-Path "$demo\frete")) { throw 'o comando não apagou a worktree' }

$run = Start-Process "$app\unins000.exe" -ArgumentList '/SILENT' -PassThru
Start-Sleep 3
Shot 'desinstalador'
$open = Get-Process unins*, _unins* -ErrorAction SilentlyContinue
$open | Stop-Process -Force
$open | Wait-Process -Timeout 10 -ErrorAction SilentlyContinue

Run "$app\unins000.exe"
Start-Sleep 2
if (Test-Path "$app\tri.exe") { throw 'não desinstalou' }
$path = (Get-ItemProperty HKCU:\Environment -Name Path -ErrorAction SilentlyContinue).Path
if ($path -like "*$app*") { throw 'o PATH ficou com o tri' }
