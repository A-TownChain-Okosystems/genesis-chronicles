# Genesis Chronicles — Windows Client Foundation

Status: **development / native window and camera-input foundation**

This crate adds the native Windows desktop entry point for Genesis Chronicles.
It is deliberately a thin operating-system adapter, not a second game engine.

## Current scope

- Native desktop window through `winit` 0.30.
- Initial client window: 1280 × 720, minimum 960 × 540.
- Close-window and Escape-key handling.
- Connects to the existing game-specific `atc-game` runtime.
- Uses the canonical Genesis Engine `CameraRig`, pinned to immutable engine commit `7bdbe2a80eb74c4ccff470f5faa4cc0c42280fe6`.
- Press **V** to switch first-person / third-person perspective.
- Hold the **right mouse button** and move the mouse to rotate the camera; focus loss releases mouse capture.
- Uses a bounded ~60 Hz host update cadence rather than an unbounded redraw loop.

## Explicit non-goals

This gate does **not** claim to provide:
- a production renderer, graphics device, scene presentation, or game HUD;
- player movement, combat, AI, mission logic, or a playable world;
- asset loading, audio, animation, physics, or world streaming;
- persistence, account management, multiplayer, or blockchain connectivity;
- a packaged installer or a production-ready release.

The camera API computes a canonical camera transform, but the inspected Genesis Engine revision does not provide a production DirectX 12 / Vulkan / WebGPU backend. The window therefore remains a host/input foundation and does not display a 3D scene. The Windows client must not create its own renderer.

## Architecture boundary

| Responsibility | Canonical owner |
|---|---|
| OS window and OS event translation | `modules/windows-client` |
| Game-specific rules and client orchestration | `modules/atc-game` / Genesis Chronicles |
| Generic camera, renderer, ECS, assets, audio, physics | `genesis-engine` |
| Chain execution and persistent chain state | A-TownChain / canonical ATC-VM |
| Kernel and capability services | ShivaCore / GlobusOS |

No generic engine subsystem is copied into this repository. The renderer dependency is pinned by commit SHA, not a moving branch or tag.

## Build and test on Windows

From the repository root in a Windows x86_64 Rust environment:

```powershell
cargo fmt --manifest-path modules/windows-client/Cargo.toml -- --check
cargo test --manifest-path modules/windows-client/Cargo.toml
cargo build --manifest-path modules/windows-client/Cargo.toml --release
```

The dedicated GitHub Actions workflow runs these gates on `windows-latest`.

## Acceptance gates

1. Windows x86_64 CI passes for format, unit tests, and release build at the exact PR HEAD.
2. Runtime smoke test confirms window creation, resize, Escape, close, perspective toggle, and mouse capture/release on Windows.
3. A production graphics backend is implemented in `genesis-engine`, not duplicated here.
4. A real Genesis Chronicles scene is rendered using the canonical engine backend.
5. Installer, signing, update, and release evidence are added only after the client is playable.

Until these gates pass, this is a Windows client foundation, not a playable game or verified release.
