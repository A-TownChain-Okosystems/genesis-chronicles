# Genesis Chronicles Visual and Gameplay Target

Status: approved product direction; staged implementation target, not a claim of completed graphics.

## Product direction

- Camera: switchable first-person and third-person perspectives.
- Combat: hybrid action combat combining melee, ranged attacks, and character abilities.
- World: explorable open world with authored mission regions and instanced encounters.
- Initial client: Windows x86_64.
- Visual target: photorealistic AAA presentation, subject to a production renderer, content pipeline, and measured hardware budgets.

## System ownership

| Concern | Owner |
|---|---|
| Window lifecycle, OS input translation, Windows packaging | `modules/windows-client` |
| Genesis Chronicles player, weapons, abilities, mission rules, progression | `modules/atc-game` |
| Generic camera rig, renderer, animation, ECS, assets, audio, physics, world streaming | `genesis-engine` |
| Blockchain transactions and canonical execution | A-TownChain / canonical ATC-VM |
| Kernel and OS services | ShivaCore / GlobusOS |

No duplicate renderer, generic gameplay engine, physics engine, or world streamer is to be created in this repository.

## Camera contract

Genesis Engine is the source of truth for reusable camera behavior. The game layer selects a camera mode based on user preference and gameplay state. First-person mode uses eye-level framing; third-person mode uses a configurable over-shoulder follow camera. Switching perspective must preserve look orientation and must not reset player state.

The Windows client translates mouse/controller deltas and key/button events into engine input events. It must not own camera mathematics or weapon/combat simulation.

## Hybrid combat boundaries

- Melee: authored attack windows, hit validation, stamina/cooldown policy, animation events.
- Ranged: aim state, projectile/trace request, authoritative hit validation, recoil and reload presentation.
- Abilities: game-owned ability definitions and cooldown/resource policy.
- Shared: one player state and one combat authority across both camera modes. Perspective changes presentation, not damage rules or authority.

Combat resolution must not be trusted to a client. Multiplayer authority and anti-cheat remain explicit acceptance gates.

## World and mission boundaries

The game owns mission content, quest progression, encounters, and world-specific data. Genesis Engine owns generic chunk streaming, scene/resource lifecycle, and reusable world services. Open-world loading must be bounded by explicit memory, CPU, and I/O budgets; mission regions must reuse the same world/runtime systems rather than introduce a second scene engine.

## Graphics implementation gates

1. **Renderer backend:** production DirectX 12 or Vulkan backend in Genesis Engine; no backend claim based solely on Null/CommandBuffer tests.
2. **Asset pipeline:** validated mesh, material, texture, shader, animation, and streaming formats with deterministic asset identity.
3. **Character pipeline:** skeletal animation, skinning, locomotion blend, IK, weapon attachment, and LOD.
4. **Lighting and environment:** physically based materials, shadows, environment lighting, post-processing, terrain, vegetation, weather, and effects.
5. **Combat presentation:** first-person arms/weapon and third-person full-body animation with synchronized gameplay events.
6. **Performance:** measured frame-time, memory, streaming, and thermal budgets on declared Windows hardware tiers.
7. **Quality validation:** visual captures and runtime smoke tests on real Windows hardware; CI compilation alone is insufficient.

## Current baseline and limitation

The Windows host foundation is tracked in PR #21. It creates a native window and reuses the existing game crate, but it does not yet render a 3D scene. The Genesis Engine renderer currently exposes Null/CommandBuffer backend implementations; production GPU rendering is not established. Therefore photorealistic graphics, playable combat, and open-world gameplay are future gates, not current capabilities.

## Acceptance policy

Each implementation increment must have unit/integration tests and evidence tied to exact commit/tree/blob SHAs. Windows x86_64 is the first target; additional architectures require separate build and runtime evidence. No changes to `main` or merge are authorized by this plan.
