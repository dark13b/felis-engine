# Research laboratory

Compile the SDK first. From a PowerShell 7 prompt in the repository root run these commands. The optional training environment uses CPU PyTorch. No data is uploaded.

    uv sync --locked --extra train
    Copy-Item target/package/release/felis.dll target/package/release/felis.pyd
    $env:PYTHONPATH=(Resolve-Path target/package/release).Path
    uv run --no-sync python tests/interop.py
    uv run --no-sync python tests/lab_test.py
    uv run --no-sync python tests/calibration_test.py
    uv run --no-sync python python/lab.py synthetic qa/data
    uv run --no-sync python python/lab.py match qa/data/sim11.npz qa/data/sim01.npz qa/matches.csv
    uv run --no-sync python python/train.py qa/data qa/ml

Append --resume to restore the last complete epoch, optimizer, RNG and best validation score. Only use trusted local checkpoints. The example notebook requires the native module on the kernel import path.

## Study design

Twelve deterministic 15-second sessions vary scale, stride, lift and barrier height. Each includes 1,801 samples of 40 landmarks, contact flags, phase and speed. Sessions 0–7 train, 8–9 validate and 10–11 test. These are variants of one route. The match command performs single-frame retrieval every 12 ticks using root-relative geometry, speed and support. It does not synthesize transitions.

The 15 features are pad heights times 25, vertical and total pad velocities (backward differences), speed and phase sine and cosine. A two-hidden-layer MLP (64 ReLU units per layer) predicts four contact logits six ticks ahead. Seed 2026, Adam at 0.002, batches of 256, BCE loss, 20 epochs. Select the lowest validation loss. Compare with contact persistence and check ONNX CPU outputs against PyTorch. The simulator supplies phase and labels. These scores cannot establish real-world accuracy.

## Local camera workflow

Keep recordings, tracks and seed files outside Git. A single phone supplies pixel coordinates and timing. Seed corresponding visible points manually in the first frame with a JSON array of [u,v] pixel pairs. Use short constant-frame-rate clips of natural activity. Review results for drift and left/right swaps.

    python python/lab.py track VIDEO SEEDS.json TRACKS.npz
    python python/calibrate.py BOARD_FOLDER PITCH_METRES LEFT.npz RIGHT.npz PAIR.npz
    python python/lab.py triangulate PAIR.npz WORLD.npz

For stereo, synchronize and trim both streams to identical frames before tracking. Lock camera positions, resolution and focus. Provide ten or more paired PNG views of the same 9 by 6 inner-corner checkerboard in left and right directories with identical names. Inspect origin ordering. The provisional RMS limit is 2 px. Coordinates are in the left camera frame. For three cameras supply projection matrices [V,3,4] and undistorted observations [V,T,J,3] of u, v, confidence. Invalid points remain NaN. Low reprojection error cannot rule out poorly conditioned depth.

The optical flow test drops inconsistent tracks. It cannot automatically identify anatomy or recover hidden paws. The 40 simulator points and a synthetic 35-point calibration test are distinct from CatBCS.

## Privacy

Public inputs require documented rights to share and train. Isolate limited-use sources and models. Review cropped media and anonymous points before any external transfer. Obtain separate consent for cloud use and publication. Raw recordings stay local. No uploader or cloud credentials are needed. Never assume an academic weight license allows redistribution.
