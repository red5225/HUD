# Horizon HUD Fixes

A client-side native Rust mod for Horizon. The current feature is a toggleable 3D wireframe overlay around living entities.

## Current feature

- Cyan 3D hitbox-style outlines around living entities rendered in view.
- Enable/disable in **Options → Mods → Horizon HUD Fixes → Config**.
- Visual only: does not change collision, reach, damage, movement, packets, or server state.

## Coverage and limitations

The implementation uses Horizon's `render_living_pre` hook, which is called for mobs, players and armour stands in view. It does not cover dropped items, projectiles, boats, minecarts or the ender dragon. The current outline uses a standard-sized box, not each entity's exact collision AABB.

## Build on GitHub

Every push to `main` runs **Build Horizon HUD Fixes**. The workflow installs the Horizon mod tool, scaffolds a native mod against the pinned Horizon SDK build, compiles it, and uploads `horizon_hud_fixes.hmod` as a workflow artifact.

1. Open the repository's **Actions** tab.
2. Select **Build Horizon HUD Fixes**.
3. Open the latest run and wait for the build job.
4. Download the `Horizon-HUD-Fixes-hmod` artifact.

The launcher compiles native mod source against the exact Horizon build used by the target instance. Only install native mods whose source you trust.
