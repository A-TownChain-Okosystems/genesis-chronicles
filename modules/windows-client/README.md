# Genesis Chronicles — Windows Client Foundation

Status: **development / window-host foundation only**

This crate adds the native Windows desktop entry point for Genesis Chronicles.
It is deliberately a thin operating-system adapter, not a second game engine.

## Current scope

- Native desktop window through `winit` 0.30.
- Initial client window: 1280 × 720, minimum 960 × 540.
- Close-window and Escape-key handling.
- Connects to the existing game-specific `atc-game` runtime.
- Uses the existing game tick API; it does not reimplement game rules.

## Explicit non-goals

This first foundation does **not** claim to provide:
- a production renderer, graphics device, scene presentation, or game HUD;
- asset loading, audio, animation, physics, or world streaming;
- persistence, account management, multiplayer, or blockchain connectivity;
- a packaged installer or a production-ready release.

The current Genesis Engine renderer surface contains backend abstractions and test backends, but the inspected source does not establish a production DirectX 12 / Vulkan / WebGPU backend. The Windows client therefore does not create its own renderer. Rendering must be integrated through the canonical `genesis-engine` repository and its existing renderer contracts.

## Architecture boundary

| Responsibility | Canonical owner |
|---|---|
| OS window and OS event translation | `modules/windows-client` |
| Game-specific rules and client orchestration | `modules/atc-game` / Genesis Chronicles |
| Generic renderer, ECS, assets, audio, physics | `genesis-engine` |
| Chain execution and persistent chain state | A-TownChain / canonical ATC-VM |
| Kernel and capability services | ShivaCore / GlobusOS |

No generic engine subsystem is copied into this repository.

## Build and test on Windows

From the repository root in a Windows x86_64 Rust environment:

```powershell
cargo fmt --manifest-path modules/windows-client/Cargo.toml -- --check
cargo test --manifest-path modules/windows-client/Cargo.toml
cargo build --manifest-path modules/windows-client/Cargo.toml --release
```

The dedicated GitHub Actions workflow runs these gates on `windows-latest`.

## Next acceptance gates

1. Windows x86_64 CI passes for format, unit tests, and release build.
2. Runtime smoke test confirms window creation, resize, Escape, and close behavior on a Windows runner or physical Windows host.
3. Renderer integration is implemented in `genesis-engine`, not duplicated here.
4. A real Genesis Chronicles scene is rendered using the canonical engine backend.
5. Installer, signing, update, and release evidence are added only after the client is playable.

Until these gates pass, this is a Windows client foundation, not a playable game or verified release.
