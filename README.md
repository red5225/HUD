# Horizon Visuals — Entity ESP

A modular client-side Rust mod for Horizon. The implementation is split into entity classification, settings registration, and Horizon hook modules.

## Features in this build

- Horizon's native entity-outline hook for selected entity silhouettes.
- Independent toggles for players, mobs, dropped items and XP orbs, projectiles, vehicles, and miscellaneous entities.
- Independent colour pickers for each group.
- Adjustable global outline radius.
- Unknown/modded entity IDs fall back to the mob category.
- Unit tests covering representative entity classification.

The pinned Horizon renderer's outline pass is depth-independent, so supported silhouettes can remain visible through opaque walls. This is a visual client-side effect; it does not modify hitboxes, reach, damage, packets, or server state.

## Scope notes

This version draws entity silhouettes, not rectangular hitbox frames. Horizon's renderer exclusions, entity culling, and server tracking still apply. Distance/name/health labels and a custom in-world editor are not included until the exact supported render and UI APIs are verified.

See [docs/FEATURES.md](docs/FEATURES.md) for the feature map and limitations.

## Build

Every push to main runs **Build Horizon ESP**. The workflow installs the Horizon mod tool pinned to the matching SDK revision, scaffolds a client-only native mod, checks and builds the Rust source, verifies the .hmod archive, and uploads it as **Horizon-HUD-Fixes-hmod**.

1. Open the repository's **Actions** tab.
2. Open the latest **Build Horizon ESP** run.
3. Wait for the build job to complete successfully.
4. Download the **Horizon-HUD-Fixes-hmod** artifact.

This package targets the Horizon build pinned in the workflow; use it with a matching Horizon instance.
