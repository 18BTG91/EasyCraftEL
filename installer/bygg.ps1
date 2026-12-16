# Bygger EasyCraftEL-installationen: programmet med EasyEL Demos filer inbyggda, sedan setup.exe.
# Kör från projektmappen eller var som helst:  powershell -File installer\bygg.ps1
$ErrorActionPreference = 'Stop'
$root = Split-Path -Parent $PSScriptRoot
$version = (Select-String -Path (Join-Path $root 'Cargo.toml') -Pattern '^version\s*=\s*"(.+)"').Matches[0].Groups[1].Value

Push-Location $root
try {
    cargo build --release --bin ritstudio
    if ($LASTEXITCODE -ne 0) { throw 'cargo build misslyckades' }
} finally { Pop-Location }

$iscc = @(
    "$env:LOCALAPPDATA\Programs\Inno Setup 6\ISCC.exe",
    "${env:ProgramFiles(x86)}\Inno Setup 6\ISCC.exe",
    "$env:ProgramFiles\Inno Setup 6\ISCC.exe"
) | Where-Object { Test-Path $_ } | Select-Object -First 1
if (-not $iscc) { throw 'Inno Setup 6 saknas (winget install JRSoftware.InnoSetup)' }

& $iscc "/DAppVersion=$version" (Join-Path $PSScriptRoot 'EasyCraftEL.iss')
if ($LASTEXITCODE -ne 0) { throw 'Inno Setup misslyckades' }
Get-Item (Join-Path $PSScriptRoot "ut\EasyCraftEL-$version-setup.exe")
