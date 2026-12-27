# Run from PowerShell 7 after tools/build.ps1 and the Blender export.
$ErrorActionPreference = "Stop"
Set-Location (Join-Path $PSScriptRoot "..")
$src = "target/package/release"
$dest = "dist/Felis-0.1.0-windows-x64"
New-Item -ItemType Directory -Force $dest | Out-Null
foreach ($name in @("FelisStudio.exe","felis-cli.exe","felis_ffi.dll","felis_ffi.dll.lib")){
    Copy-Item "$src/$name" $dest
}
Copy-Item "$src/felis.dll" "$dest/felis.pyd"
Copy-Item LICENSE,README.md,bindings/c/felis.h,examples/walk.c,examples/walk.py,docs/AR.md,docs/SDK.md $dest
Copy-Item dist/model/Felis001.glb $dest
python tools/notices.py "$dest/THIRD-PARTY.txt"
if ($LASTEXITCODE) { throw "Notices failed" }
$env:PYTHONPATH = (Resolve-Path $dest).Path
uv run --no-sync python tests/interop.py
if ($LASTEXITCODE) { throw "Interop failed" }
& "$dest/felis-cli.exe" bench > "$dest/benchmark.json"
if ($LASTEXITCODE) { throw "Benchmark failed" }
Compress-Archive -Path $dest -DestinationPath "$dest.zip" -Force
Get-FileHash "$dest.zip","dist/Felis001.mp4","dist/model/Felis001.glb" | ForEach-Object {
    $_.Hash.ToLowerInvariant() + "  " + (Split-Path -Leaf $_.Path)
} | Set-Content -Encoding ascii dist/SHA256SUMS.txt
