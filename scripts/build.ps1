param([string]$Tag = '')
$ErrorActionPreference = 'Stop'
$PSNativeCommandUseErrorActionPreference = $true
Set-Location (Join-Path $PSScriptRoot '..')

$metadata = cargo metadata --format-version 1 --no-deps --locked | ConvertFrom-Json
$version = $metadata.packages[0].version
$manifest = Get-Content .github/release-please-manifest.json -Raw | ConvertFrom-Json
if ($manifest.'.' -cne $version) { throw 'Cargo and Release Please versions differ.' }
if ($Tag -and $Tag -cne "v$version") { throw 'Tag must match Cargo.toml.' }

cargo fmt --check
cargo clippy --locked --all-targets -- -D warnings
cargo test --locked
cargo build --locked --release --target x86_64-pc-windows-msvc
$binary = Join-Path $metadata.target_directory 'x86_64-pc-windows-msvc/release/keychron-battery-tray.exe'
if ((Get-Item $binary).VersionInfo.FileVersion -cne $version) {
    throw 'Windows file version does not match Cargo.toml.'
}
New-Item -ItemType Directory -Force dist | Out-Null
$name = 'KeychronBatteryTray.exe'
Copy-Item -LiteralPath $binary -Destination "dist/$name" -Force
$hash = (Get-FileHash "dist/$name" -Algorithm SHA256).Hash.ToLowerInvariant()
"$hash  $name" | Set-Content "dist/$name.sha256" -Encoding ascii
Write-Output "Windows x64 v$version  SHA-256 $hash"
