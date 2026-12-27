# Felis Engine

An open laboratory for domestic cat locomotion. Drive an original procedural cat, pause above a sill and measure what changes when the controller remembers the obstacle after the front paws pass.

[Windows x64 preview](https://github.com/dark13b/felis-engine/releases/tag/v0.1.0) · [Tagged source](https://github.com/dark13b/felis-engine/tree/v0.1.0) · [15-second demo](https://github.com/dark13b/felis-engine/releases/download/v0.1.0/Felis001.mp4) · [العربية](docs/AR.md)

![A procedural ginger cat crossing a sill](docs/cross.png)

## Run experiment 001

Unzip the release. Launch FelisStudio.exe on Windows x64 with a working graphics driver. No account, game installation, network connection or trained weights are needed. Use Space to pause, R to replay, arrows to orbit, W to walk, A/D to turn and S to sit. Click the contact timeline to seek. Green means planned stance and amber means swing.

At 10 seconds the front paws are beyond the sill. Choose **Isolate skeleton** and **Compare memory off**. Scrub from 11.5 to 13 seconds to compare the remembered height with a gold control. Click the route diagram to add targets. Parameter changes return to the standard study. Record JSONL writes poses in the working directory. Seeking while recording introduces discontinuities.

Run `felis-cli bench` for metrics or `felis-cli trace` for the full frame stream. The SDK includes C and Python examples. Rust consumers can depend on the tagged source of felis-core.

## Build from source

Use Rust stable MSVC, Visual Studio C++ tools, CPython 3.12 x64, uv and PowerShell 7. The reference build used Rust 1.99.1 and Blender 5.2.

    uv sync --locked
    ./tools/build.ps1
    ./target/package/release/FelisStudio.exe
    ./target/package/release/felis-cli.exe bench
    cargo run --release -p felis-core --example walk

Run these optional export commands with Blender and ffmpeg on PATH. The editable model is an animated assembly of 76 parts without skin weights.

    blender -b --factory-startup --python-exit-code 1 --python blender/export.py -- ./target/package/release/felis-cli.exe ./dist/model
    blender -b --factory-startup --python-exit-code 1 --python blender/verify.py -- ./dist/model
    New-Item -ItemType Directory -Force qa/sequence
    ./target/package/release/FelisStudio.exe --capture qa/sequence --sequence

Wait for the capture window to close and verify 451 PNG frames before encoding.

    ffmpeg -framerate 30 -i qa/sequence/%04d.png -an -c:v libx264 -crf 16 -pix_fmt yuv420p dist/Felis001.mp4
    ./tools/package.ps1

Run `FelisStudio.exe --profile new-file.json` on a 1080p display to measure one foreground route. Use a fresh filename. OS scheduling, refresh and GPU selection affect the result.

## Research

- [Results and limitations](research/experiments/001.md)
- [Lab and training](research/README.md)
- [Interfaces and conventions](docs/SDK.md)
- [Research questions and sources](research/literature/README.md)
- [Milestones](docs/ROADMAP.md) · [Contributing](CONTRIBUTING.md)

This preview uses heuristic limb lengths, two-link IK, one fixed obstacle, damped load transfer and stylized geometry. Validation against real cats, dynamic whole-body simulation, muscle modelling and learned control remain research objectives.

Apache-2.0 for original code and reference geometry. Dependencies retain their own terms.
