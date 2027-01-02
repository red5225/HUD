# Horizon Visuals — Entity ESP

A modular client-side Rust mod for Horizon.

## Features in this build

- Horizon's native entity-outline hook for selected entity silhouettes.
- Independent toggles for players, mobs, dropped items and XP orbs, projectiles, vehicles, and miscellaneous entities.
- Independent colour pickers for each group.
- Adjustable global outline radius.
- Unknown/modded entity IDs fall back to the mob category.

The pinned Horizon renderer's outline pass is depth-independent, so supported silhouettes can remain visible through opaque walls. This is a visual client-side effect; it does not modify hitboxes, reach, damage, packets, or server state.

This draws entity silhouettes, not rectangular hitbox frames. Horizon's renderer exclusions, entity culling, and server tracking still apply. Distance/name/health labels and a custom in-world editor are not included.

## Install the native mod

1. Download the **Horizon-HUD-Fixes-hmod** artifact from the latest successful Actions run.
2. Extract the downloaded GitHub artifact ZIP. The file you need inside it is `horizon_hud_fixes.hmod` (do not copy the outer artifact ZIP).
3. Put `horizon_hud_fixes.hmod` in the instance's `horizon-native-mods/` folder, beside `options.txt`.
4. Add this line to `horizon-mods.txt`, also beside `options.txt`:
   `mod.horizon_hud_fixes:true`
5. Restart the Horizon Launcher and launch that instance.
6. Open Options → Mods → Horizon HUD Fixes → Config → Enable ESP.

Native mods are built by the launcher for the instance. This package targets Horizon game build 26.4.1, pinned in `horizon-mod.toml`; use a matching instance.

## Build

Every push to `main` runs **Build Horizon ESP**. The workflow installs the Horizon mod tool pinned to the matching SDK revision, scaffolds a client-only native mod, checks and builds the Rust source, verifies the `.hmod` archive, and uploads it as **Horizon-HUD-Fixes-hmod**.
