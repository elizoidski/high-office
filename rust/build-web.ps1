# Builds HIGH OFFICE for the browser: compiles to WebAssembly and writes web\high_office.js + web\high_office_bg.wasm.
# Needs, once:  rustup target add wasm32-unknown-unknown
#               cargo install wasm-bindgen-cli --version 0.2.130 --locked     (same version as in Cargo.toml)
$env:Path = "$env:USERPROFILE\.cargo\bin;" + $env:Path
Set-Location $PSScriptRoot
# keep this PC's folder names (and so your Windows user name) out of the published file
$env:CARGO_ENCODED_RUSTFLAGS = "--remap-path-prefix=$PSScriptRoot=.", "--remap-path-prefix=$env:USERPROFILE=~" -join [char]0x1f
cargo build --profile web --target wasm32-unknown-unknown
if ($LASTEXITCODE -ne 0) { exit 1 }
wasm-bindgen --target web --no-typescript --out-dir ..\web --out-name high_office target\wasm32-unknown-unknown\web\high_office.wasm
if ($LASTEXITCODE -ne 0) { exit 1 }
Write-Host "Built ..\web\high_office_bg.wasm"
