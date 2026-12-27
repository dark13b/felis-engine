# SDK 0.1

The core needs no renderer, network or Python interpreter. Coordinates are right handed. Y is up, +X forward at yaw zero, +Z to the animal's right. Positive yaw turns towards -Z. Units are metres, seconds and radians. Each update advances one 1/120 s step. Use an accumulator. Do not scale velocity per video frame.

## Rust

Depend on felis-core at a local path or use the tagged git URL. See crates/felis-core/examples/walk.rs. Engine::advance runs the scripted study. Engine::step consumes a velocity intent, not a displacement. Settings::valid must pass before Engine::new. Frame contains world-space landmarks, head quaternion XYZW, contacts, an approximate mass centre and body segments. No bone-local rotation mapping is claimed.

## C and C++

Use felis.h with the x64 import library and keep the DLL beside your executable. From a Visual Studio developer shell in the extracted package:

    cl /nologo walk.c felis_ffi.dll.lib
    walk.exe

One opaque handle per simulation, one owner. True means success. Never use a handle after destruction. Call load_rig for uniform scale (0.85–1.15) and reset, load_profile for stride (0.24–0.38 m) and swing clearance (0.018–0.060 m), set_environment for the reference sill (0–0.09 m) and memory toggle. No arbitrary terrain loader in this version. The barrier is centred at (2, height/2, -0.64) with X width 1.1 m and depth 0.044 m.

Intent is speed [0,0.8] m/s, yaw rate [-2,2] rad/s, gaze offset [-1,1] rad and sit [0,1]. Movement overrides sit. Finite values are clamped. get_pose writes 40 XYZ triples. Leg order is LF, RF, LH, RH. Each leg contains the proximal anchor, elbow or stifle, wrist or hock, then pad centre. Surface anchors are 14 mm times scale below these centres. Supported contacts refer to the planned state.

## Python

Windows CPython 3.12 x64 is the test target. Put felis.pyd beside walk.py and run python walk.py. No pip dependencies for replay. Cat.pose(), parts() and evaluate() return JSON strings. evaluate runs the whole reference route from the initial state. Cat.seek(tick) replays 001. Cat.advance() returns false at the end. Cat.step(speed,turn,look,sit) drives the same native controller.

All interfaces are provisional. This version supports one reference rig, not arbitrary skinned meshes.
