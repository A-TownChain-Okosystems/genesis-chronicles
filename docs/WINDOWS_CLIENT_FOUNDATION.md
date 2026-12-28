# Windows Client Foundation — Implementation Record

- Repository: `A-TownChain-Okosystems/genesis-chronicles`
- Branch: `feat/windows-client-foundation`
- Scope: native Windows desktop host and canonical camera-input integration
- Base: `361dbc0a9e4340713c63894d5f4fb8e5bf031fb9`
- Status: Gate A implementation submitted for branch CI; Windows runtime smoke test pending

## Decisions

1. Keep the Windows executable in `modules/windows-client`.
2. Use `winit` only for native window lifecycle and OS input events.
3. Depend on the existing `atc-game` crate for game-specific runtime behavior.
4. Consume the Genesis Engine camera API through a git dependency pinned to commit `7bdbe2a80eb74c4ccff470f5faa4cc0c42280fe6`.
5. Do not implement graphics, assets, audio, physics, ECS, or chain execution here.
6. Preserve the Genesis Engine renderer as the generic rendering SSOT.

## Implemented

- Native window bootstrap using the `winit` ApplicationHandler API.
- 1280 × 720 initial window with a 960 × 540 minimum.
- Escape and close-request exit handling.
- Existing `atc_game::engine::GameEngine` startup and update call.
- Canonical `CameraRig` initialization and camera transform derivation.
- V-key first-person / third-person perspective toggle.
- Right-mouse camera capture and raw mouse-delta rotation; focus loss releases capture.
- Bounded host update cadence to avoid the previous immediate redraw / `ControlFlow::Wait` loop.
- Unit tests for window defaults, game tick startup, camera perspective, and invalid input handling.

## Gate separation

### Gate A — camera and input adapter

Acceptance:
- Renderer crate is referenced by immutable commit SHA.
- Windows host compiles against the canonical `CameraRig`.
- Perspective toggle and mouse input update the canonical camera state.
- Unit tests and Windows x86_64 CI pass at the exact branch HEAD.

### Gate B — production image output

Acceptance:
- Extend the existing Genesis Engine renderer contracts/backend.
- Provide a real Windows graphics backend and present path.
- Render an engine-owned scene through the canonical renderer.
- Do not add a renderer, camera rig, ECS, or generic graphics abstraction to Genesis Chronicles.

Gate A does not satisfy Gate B and does not claim a visible 3D scene.

## Known limitations

- No production renderer is connected; the window does not yet present a playable scene.
- Windows runtime smoke testing on a physical host remains outstanding.
- No installer, signing, updater, asset pipeline, audio, or save system is included.

## Evidence policy

Record branch HEAD, tree/blob SHAs, workflow run IDs, and check conclusions from GitHub after each commit. Source presence is not test evidence. A successful compile does not establish runtime correctness or production readiness.
