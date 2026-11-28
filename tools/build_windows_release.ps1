<#
.SYNOPSIS
  End-to-end Windows 10/11 x64 release check, build, and packaging script for TiyaTube.
.DESCRIPTION
  Runs cargo fmt --check, cargo check, cargo test, cargo build --release,
  verifies libmpv-2.dll / vulkan-1.dll loading, packages TiyaTube-Setup.exe (Inno Setup 6)
  and TiyaTube-Windows-x64.zip, and writes dist\SHA256SUMS.txt.
#>
$ErrorActionPreference = 'Stop'
$root = Split-Path -Parent $PSScriptRoot
Set-Location $root

function Require-Tool([string]$name, [string]$hint) {
    $cmd = Get-Command $name -ErrorAction SilentlyContinue
    if (-not $cmd) {
        throw "Required tool '$name' was not found. $hint"
    }
    return $cmd.Source
}

Write-Host "==> Checking Windows build & packaging toolchain..."
$cargoCmd = Get-Command "cargo" -ErrorAction SilentlyContinue
$cargo = if ($cargoCmd) { $cargoCmd.Source } elseif (Test-Path "$env:USERPROFILE\.cargo\bin\cargo.exe") { "$env:USERPROFILE\.cargo\bin\cargo.exe" } else { $null }
if (-not $cargo) {
    throw "Required tool 'cargo' was not found. Install Rust 1.85+ (x86_64-pc-windows-msvc) via https://rustup.rs and VS Build Tools C++ + Windows SDK."
}
if (Test-Path "$env:USERPROFILE\.cargo\bin") {
    $env:PATH = "$env:USERPROFILE\.cargo\bin;$env:PATH"
}

$version = (Select-String -Path "Cargo.toml" -Pattern '^version = "(.+)"' | Select-Object -First 1).Matches.Groups[1].Value
if (-not $version) { throw "Could not determine package version from Cargo.toml" }
Write-Host "TiyaTube version: $version"

Write-Host "==> Running cargo fmt --check..."
& $cargo fmt --check
if ($LASTEXITCODE -ne 0) { throw "cargo fmt --check failed" }

Write-Host "==> Running cargo check --locked..."
& $cargo check --locked
if ($LASTEXITCODE -ne 0) { throw "cargo check failed" }

Write-Host "==> Running cargo test --locked..."
& $cargo test --locked
if ($LASTEXITCODE -ne 0) { throw "cargo test failed" }

Write-Host "==> Building release binary (cargo build --release --locked)..."
& $cargo build --release --locked
if ($LASTEXITCODE -ne 0) { throw "cargo build --release failed" }

Write-Host "==> Running release unit tests (cargo test --release --locked)..."
& $cargo test --release --locked
if ($LASTEXITCODE -ne 0) { throw "cargo test --release failed" }

# Stage libmpv-2.dll
New-Item -ItemType Directory -Force "third_party\mpv" | Out-Null
$localMpv = "D:\Project-Code\tools\mpv-dev\libmpv-2.dll"
if (-not (Test-Path "third_party\mpv\libmpv-2.dll") -and (Test-Path $localMpv)) {
    Write-Host "==> Staging libmpv-2.dll from $localMpv..."
    Copy-Item $localMpv "third_party\mpv\libmpv-2.dll"
}
if (-not (Test-Path "third_party\mpv\libmpv-2.dll")) {
    throw "third_party\mpv\libmpv-2.dll is missing. Copy it from shinchiro mpv-winbuild-cmake before packaging."
}

# Verify DLL load
Add-Type -Namespace TiyaNative -Name K32 -MemberDefinition '[DllImport("kernel32.dll", SetLastError=true, CharSet=CharSet.Unicode)] public static extern IntPtr LoadLibraryW(string p);'
if (Test-Path "third_party\vulkan\vulkan-1.dll") {
    $vk = [TiyaNative.K32]::LoadLibraryW((Resolve-Path "third_party\vulkan\vulkan-1.dll").Path)
    if ($vk -eq [IntPtr]::Zero) { throw "third_party\vulkan\vulkan-1.dll failed LoadLibraryW" }
}
$mpvPtr = [TiyaNative.K32]::LoadLibraryW((Resolve-Path "third_party\mpv\libmpv-2.dll").Path)
if ($mpvPtr -eq [IntPtr]::Zero) { throw "third_party\mpv\libmpv-2.dll failed LoadLibraryW" }

# Create portable ZIP
New-Item -ItemType Directory -Force "dist" | Out-Null
$stage = "dist\TiyaTube-Windows-x64"
if (Test-Path $stage) { Remove-Item -Recurse -Force $stage }
New-Item -ItemType Directory -Force $stage | Out-Null
Copy-Item "target\release\tiyatube.exe", "third_party\mpv\libmpv-2.dll", "README.md", "RELEASE_NOTES.md" $stage
New-Item -ItemType File -Path "$stage\tiyatube.portable" | Out-Null
if (Test-Path "third_party\vulkan\vulkan-1.dll") {
    New-Item -ItemType Directory -Force "$stage\vulkan" | Out-Null
    Copy-Item "third_party\vulkan\vulkan-1.dll" "$stage\vulkan\"
    if (Test-Path "third_party\vulkan\LICENSE.txt") { Copy-Item "third_party\vulkan\LICENSE.txt" "$stage\vulkan\" }
}
New-Item -ItemType Directory -Force "$stage\licenses\smarttube-subtitles" | Out-Null
Copy-Item "third_party\smarttube-subtitles\*" "$stage\licenses\smarttube-subtitles\"
Copy-Item "LICENSE" "$stage\LICENSE.txt"
Compress-Archive -Path "$stage\*" -DestinationPath "dist\TiyaTube-Windows-x64.zip" -Force
Remove-Item -Recurse -Force $stage

# Build Inno Setup 6 installer
$iscc = Get-Command "ISCC.exe" -ErrorAction SilentlyContinue | Select-Object -ExpandProperty Source
if (-not $iscc) {
    foreach ($candidate in @(
        "$env:LOCALAPPDATA\Programs\Inno Setup 6\ISCC.exe",
        "${env:ProgramFiles(x86)}\Inno Setup 6\ISCC.exe",
        "${env:ProgramFiles}\Inno Setup 6\ISCC.exe"
    )) {
        if (Test-Path $candidate) {
            $iscc = $candidate
            break
        }
    }
}
if (-not $iscc) {
    throw "Inno Setup 6 (ISCC.exe) not found. Install Inno Setup 6 to build dist\TiyaTube-Setup.exe."
}
Write-Host "==> Building dist\TiyaTube-Setup.exe with Inno Setup 6..."
& $iscc /Q "/DAppVersion=$version" "installer\tiyatube.iss"
if ($LASTEXITCODE -ne 0) { throw "ISCC.exe failed" }

# Generate SHA256SUMS.txt
Push-Location "dist"
Get-FileHash "TiyaTube-Setup.exe", "TiyaTube-Windows-x64.zip" -Algorithm SHA256 | ForEach-Object {
    "$($_.Hash.ToLower())  $(Split-Path $_.Path -Leaf)"
} | Set-Content -Encoding utf8 "SHA256SUMS.txt"
Pop-Location

Write-Host "==> Packaging complete:"
Get-ChildItem "dist" | Select-Object Name, Length
