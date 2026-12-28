# Windows Client Foundation — Implementation Record

- Repository: `A-TownChain-Okosystems/genesis-chronicles`
- Branch: `feat/windows-client-foundation`
- Scope: first native Windows desktop host
- Base: `361dbc0a9e4340713c63894d5f4fb8e5bf031fb9`
- Status: implementation submitted for branch CI; runtime and release verification pending

## Decisions

1. Keep the Windows executable in `modules/windows-client`.
2. Use `winit` only for native window lifecycle and OS input events.
3. Depend on the existing `atc-game` crate for game-specific runtime behavior.
4. Do not implement graphics, assets, audio, physics, ECS, or chain execution here.
5. Preserve the Genesis Engine renderer as the generic rendering SSOT.

## Implemented

- Native window bootstrap using the `winit` ApplicationHandler API.
- 1280 × 720 initial window with a 960 × 540 minimum.
- Escape and close-request exit handling.
- Existing `atc_game::engine::GameEngine` startup and update call.
- Unit tests for window defaults and game tick startup.
- Windows-only CI workflow for formatting, tests, and release compilation.

## Known limitations

- No production renderer is connected; the window is not yet a playable scene.
- No Windows runtime smoke test has been executed by this change alone.
- No installer, signing, updater, asset pipeline, audio, or save system is included.
- Cargo dependency resolution and compilation must be confirmed by GitHub Actions.

## Evidence policy

The branch HEAD and tree/blob SHAs, workflow run IDs, and check conclusions must be recorded from GitHub after the commit is pushed. Source presence is not test evidence. A successful compile does not establish runtime correctness or production readiness.
