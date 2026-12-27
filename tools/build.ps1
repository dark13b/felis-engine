$ErrorActionPreference = "Stop"
Set-Location (Join-Path $PSScriptRoot "..")
$env:PYO3_PYTHON = (uv python find 3.12)
if ($LASTEXITCODE) { throw "Install Python 3.12 using uv first" }
$env:CARGO_TARGET_DIR = Join-Path (Get-Location) "target/package"
$env:CARGO_ENCODED_RUSTFLAGS = @("--remap-path-prefix=$HOME=/home/builder","--remap-path-prefix=$(Get-Location)=/felis","-C","link-arg=/PDBALTPATH:%_PDB%") -join [char]31
cargo build --locked --release --workspace -j 8
if ($LASTEXITCODE) { throw "Build failed" }
cargo test --locked --release --workspace -j 8
if ($LASTEXITCODE) { throw "Tests failed" }
