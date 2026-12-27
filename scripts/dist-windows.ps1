# Builds the Windows downloads into dist\ for the runner architecture (x64 or arm64):
#   Glint-<version>-windows-<arch>-setup.exe     the installer (needs Inno Setup 6: `iscc`)
#   Glint-<version>-windows-<arch>-portable.zip  glint.exe that keeps its data beside itself
#
#   .\scripts\dist-windows.ps1                  both
#   .\scripts\dist-windows.ps1 -Only portable   just the zip (no Inno Setup needed)
#   .\scripts\dist-windows.ps1 -Only setup      just the installer
#   .\scripts\dist-windows.ps1 -NoBuild         package the exe already in target\release
#
# Release builds leave out RUNE's headless tools (`--no-default-features`); a developer build
# (`cargo build --release`) keeps them.
param(
    [ValidateSet("all", "setup", "portable")] [string] $Only = "all",
    [ValidateSet("x64", "arm64")] [string] $Arch = "",
    [switch] $NoBuild,
    [switch] $Dev,
    [switch] $Fast
)
$ErrorActionPreference = "Stop"
$root = Split-Path -Parent $PSScriptRoot
Set-Location $root
if (-not $Arch) { $Arch = if ($env:PROCESSOR_ARCHITECTURE -eq "ARM64") { "arm64" } else { "x64" } }

$version = (Select-String -Path Cargo.toml -Pattern '^version\s*=\s*"([^"]+)"' | Select-Object -First 1).Matches[0].Groups[1].Value
$profileDir = if ($Fast) { "fast" } else { "release" }
$exe = Join-Path $root "target\$profileDir\glint.exe"
$dist = Join-Path $root "dist"
New-Item -ItemType Directory -Force $dist | Out-Null

if ($Dev -and -not $env:GLINT_DEV_SHA) {
    $sha = (git rev-parse --short=7 HEAD 2>$null)
    if ($LASTEXITCODE -eq 0 -and $sha) { $env:GLINT_DEV_SHA = $sha.Trim() }
}

if (-not $NoBuild) {
    Get-Process glint -ErrorAction SilentlyContinue | Stop-Process -Force
    $cargoArgs = @("build", "--locked", "-p", "glint", "--bin", "glint", "--no-default-features")
    if ($Fast) { $cargoArgs += @("--profile", "fast") } else { $cargoArgs += "--release" }
    if ($Dev) { $cargoArgs += @("--features", "dev-tools") }
    cargo @cargoArgs
    if ($LASTEXITCODE -ne 0) { throw "cargo build failed" }
}
if (-not (Test-Path $exe)) { throw "no $exe; build it first" }

if ($Only -in "all", "portable") {
    $stage = Join-Path $dist "portable"
    Remove-Item -Recurse -Force $stage -ErrorAction SilentlyContinue
    New-Item -ItemType Directory -Force $stage | Out-Null
    Copy-Item $exe $stage
    # The marker that makes glint.exe keep its settings, sign-in and cache in .\data beside it.
    Set-Content -Path (Join-Path $stage "glint.portable") -Encoding ascii -Value "Glint keeps its data in the data folder next to glint.exe while this file is here."
    Copy-Item LICENSE (Join-Path $stage "LICENSE.txt")
    Copy-Item NOTICE.md $stage
    $suffix = if ($Dev) { "-dev" } else { "" }
    $zip = Join-Path $dist "Glint-$version$suffix-windows-$Arch-portable.zip"
    Remove-Item -Force $zip -ErrorAction SilentlyContinue
    Compress-Archive -Path (Join-Path $stage "*") -DestinationPath $zip -CompressionLevel Optimal
    Remove-Item -Recurse -Force $stage
    Write-Host "portable: $zip"
}

if ($Only -in "all", "setup") {
    $iscc = (Get-Command iscc -ErrorAction SilentlyContinue).Source
    if (-not $iscc) {
        foreach ($p in @("${env:ProgramFiles(x86)}\Inno Setup 6\ISCC.exe", "$env:ProgramFiles\Inno Setup 6\ISCC.exe", "$env:LOCALAPPDATA\Programs\Inno Setup 6\ISCC.exe")) {
            if (Test-Path $p) { $iscc = $p; break }
        }
    }
    if (-not $iscc) { throw "Inno Setup 6 (ISCC.exe) not found: install it, or run with -Only portable" }
    $archAllowed = if ($Arch -eq "arm64") { "arm64" } else { "x64compatible" }
    $suffix = if ($Dev) { "-dev" } else { "" }
    & $iscc /Q "/DAppVersion=$version" "/DOutSuffix=$suffix" "/DArch=$Arch" "/DArchAllowed=$archAllowed" "/DSourceExe=$exe" "/DOutDir=$dist" "packaging\windows\glint.iss"
    if ($LASTEXITCODE -ne 0) { throw "iscc failed" }
    Write-Host "setup: $(Join-Path $dist "Glint-$version$suffix-windows-$Arch-setup.exe")"
}
