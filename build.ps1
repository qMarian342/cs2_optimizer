<#
.SYNOPSIS
  One-click build for CS2 Optimizer (Rust + Tauri v2).

.EXAMPLE
  .\build.ps1                    # check prerequisites, build release exe + installer into .\release
  .\build.ps1 -InstallPrereqs    # install VS Build Tools, Rust, Node via winget first, then build
  .\build.ps1 -Dev               # run in dev mode with hot reload (run from an ELEVATED terminal)
  .\build.ps1 -Test              # run the core unit/integration tests only
#>
param(
  [switch]$InstallPrereqs,
  [switch]$Dev,
  [switch]$Test
)

$ErrorActionPreference = 'Stop'
Set-Location $PSScriptRoot

function Write-Step($msg) { Write-Host "`n==> $msg" -ForegroundColor Cyan }
function Has($cmd) { [bool](Get-Command $cmd -ErrorAction SilentlyContinue) }
function Refresh-Path {
  $env:Path = [Environment]::GetEnvironmentVariable('Path', 'Machine') + ';' +
              [Environment]::GetEnvironmentVariable('Path', 'User') + ';' +
              (Join-Path $env:USERPROFILE '.cargo\bin')
}
function Has-Msvc {
  $vswhere = Join-Path ${env:ProgramFiles(x86)} 'Microsoft Visual Studio\Installer\vswhere.exe'
  if (-not (Test-Path $vswhere)) { return $false }
  $path = & $vswhere -latest -products * -requires Microsoft.VisualStudio.Component.VC.Tools.x86.x64 -property installationPath
  return [bool]$path
}
function Has-WebView2 {
  $keys = @(
    'HKLM:\SOFTWARE\WOW6432Node\Microsoft\EdgeUpdate\Clients\{F3017226-FE2A-4295-8BDF-00C3A9A7E4C5}',
    'HKLM:\SOFTWARE\Microsoft\EdgeUpdate\Clients\{F3017226-FE2A-4295-8BDF-00C3A9A7E4C5}',
    'HKCU:\SOFTWARE\Microsoft\EdgeUpdate\Clients\{F3017226-FE2A-4295-8BDF-00C3A9A7E4C5}'
  )
  foreach ($k in $keys) { if (Test-Path $k) { return $true } }
  return $false
}

Refresh-Path

# ---------------------------------------------------------------- prerequisites
if ($InstallPrereqs) {
  if (-not (Has 'winget')) { throw 'winget not found. Install "App Installer" from the Microsoft Store, or install the prerequisites manually (see README.md).' }
  if (-not (Has-Msvc)) {
    Write-Step 'Installing Visual Studio 2022 Build Tools (C++ workload) - this takes a while'
    winget install --id Microsoft.VisualStudio.2022.BuildTools -e --accept-package-agreements --accept-source-agreements `
      --override '--wait --passive --add Microsoft.VisualStudio.Workload.VCTools --includeRecommended'
  }
  if (-not (Has 'rustup')) {
    Write-Step 'Installing Rust (rustup)'
    winget install --id Rustlang.Rustup -e --accept-package-agreements --accept-source-agreements
  }
  if (-not (Has 'node')) {
    Write-Step 'Installing Node.js LTS'
    winget install --id OpenJS.NodeJS.LTS -e --accept-package-agreements --accept-source-agreements
  }
  if (-not (Has-WebView2)) {
    Write-Step 'Installing Microsoft Edge WebView2 Runtime'
    winget install --id Microsoft.EdgeWebView2Runtime -e --accept-package-agreements --accept-source-agreements
  }
  Refresh-Path
}

Write-Step 'Checking prerequisites'
$missing = @()
if (-not (Has-Msvc))      { $missing += 'Visual Studio 2022 Build Tools with "Desktop development with C++"' }
if (-not (Has 'cargo'))   { $missing += 'Rust (https://rustup.rs)' }
if (-not (Has 'node'))    { $missing += 'Node.js 20+ (https://nodejs.org)' }
if (-not (Has-WebView2))  { Write-Host '  ! WebView2 Runtime not detected (preinstalled on Windows 11; the installer can fetch it).' -ForegroundColor Yellow }
if ($missing.Count) {
  Write-Host "Missing:" -ForegroundColor Red
  $missing | ForEach-Object { Write-Host "  - $_" -ForegroundColor Red }
  Write-Host "`nRun:  .\build.ps1 -InstallPrereqs   (then open a NEW terminal and run .\build.ps1 again)" -ForegroundColor Yellow
  exit 1
}
if (Has 'rustup') {
  $tc = (& rustup toolchain list) 2>$null
  if (-not $tc -or $tc -match 'no installed toolchains') { & rustup default stable }
}
Write-Host ("  rustc  : " + (& rustc --version))
Write-Host ("  node   : " + (& node --version))
Write-Host  "  MSVC   : ok"

# ---------------------------------------------------------------- tests only
if ($Test) {
  Write-Step 'Running core tests'
  cargo test -p cs2opt-core
  exit $LASTEXITCODE
}

# ---------------------------------------------------------------- deps
Write-Step 'Installing frontend dependencies (npm ci)'
if (Test-Path package-lock.json) { npm ci } else { npm install }
if ($LASTEXITCODE -ne 0) { throw 'npm install failed' }

# ---------------------------------------------------------------- dev
if ($Dev) {
  $admin = ([Security.Principal.WindowsPrincipal][Security.Principal.WindowsIdentity]::GetCurrent()).IsInRole([Security.Principal.WindowsBuiltInRole]::Administrator)
  if (-not $admin) {
    Write-Host 'The app requires Administrator (requireAdministrator manifest). Dev mode must run from an ELEVATED terminal, otherwise it fails with "os error 740".' -ForegroundColor Yellow
  }
  Write-Step 'Starting dev mode (npm run tauri dev)'
  npm run tauri dev
  exit $LASTEXITCODE
}

# ---------------------------------------------------------------- release
Write-Step 'Building release (npm run tauri build) - first build takes 5-10 minutes'
npm run tauri build
if ($LASTEXITCODE -ne 0) { throw 'tauri build failed' }

Write-Step 'Collecting artifacts into .\release'
$out = Join-Path $PSScriptRoot 'release'
New-Item -ItemType Directory -Force -Path $out | Out-Null
$exe = Get-ChildItem -Path 'target\release' -Filter '*.exe' -File | Where-Object { $_.Name -match 'cs2' -or $_.Name -match 'CS2' } | Select-Object -First 1
if ($exe) { Copy-Item $exe.FullName (Join-Path $out 'CS2-Optimizer-portable.exe') -Force }
Get-ChildItem -Path 'target\release\bundle\nsis' -Filter '*.exe' -ErrorAction SilentlyContinue | Copy-Item -Destination $out -Force

Write-Host "`nDone. Files in $out :" -ForegroundColor Green
Get-ChildItem $out | ForEach-Object { Write-Host ("  " + $_.Name + "  (" + [math]::Round($_.Length / 1MB, 1) + " MB)") }
Write-Host "`nRun CS2-Optimizer-portable.exe (accept the UAC prompt) or install with the *-setup.exe." -ForegroundColor Green
