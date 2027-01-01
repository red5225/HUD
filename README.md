# Horizon HUD Fixes — Entity ESP

A client-side native Rust mod for Horizon. It uses Horizon's native entity-outline hook rather than drawing fixed-size boxes.

## Features

- Through-wall outlines for entities the client is currently rendering. Horizon renders glowing silhouettes into a separate target with no depth attachment, then composites them over the frame.
- One master ESP toggle in **Options → Mods → Horizon HUD Fixes → Config**.
- Independent toggles for players, mobs, dropped items and XP orbs, projectiles, vehicles, and miscellaneous entities.
- Independent color pickers for each group.
- Configurable outline thickness.
- Unknown/modded entity ids default to the mob group so they are not silently skipped.
- Client-only: does not alter server state, packets, hitboxes, reach, damage, or collision.

## Coverage notes

The mod uses Horizon's `entity_outline` hook, which the pinned SDK documents as being asked for every mob, player, and other entity drawn by the client. Horizon's outline pipeline explicitly has no depth attachment, so opaque walls do not hide the silhouettes.

Horizon documents a few built-in outline exclusions: the Ender Dragon, evoker fangs, eyes of ender, fishing bobbers, leash knots, and text displays. Entity culling still applies, and a client cannot outline entities the server has not sent to it. Unknown entity types are still outlined by default, but their group/color classification falls back to mobs.

The outline radius is global to the glowing-outline pass. A resource pack or shader pack that replaces the outline post-effect may use its own radius instead.

## Build

Every push to `main` runs **Build Horizon ESP**. The workflow installs the Horizon mod tool pinned to the matching SDK commit, scaffolds a native **client-only** mod, copies the correctly namespaced language resources, checks the Rust source, builds the `.hmod`, verifies the ZIP package, and uploads it as `Horizon-HUD-Fixes-hmod`.

1. Open the repository's **Actions** tab.
2. Open the latest **Build Horizon ESP** run.
3. Wait for the build job to complete successfully.
4. Download the `Horizon-HUD-Fixes-hmod` artifact.

This package targets the Horizon build pinned in `.github/workflows/build.yml`. Install it only into a matching Horizon instance.
