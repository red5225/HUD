# NOVA-HUD

A client-side Minecraft HUD mod for Horizon.

## Target design

- Remove all nine hotbar slot backgrounds and the outer hotbar frame.
- Remove the selected-slot square/outline.
- Render hotbar item icons directly over the game view.
- Preserve item counts and durability indicators.
- Keep the rest of the vanilla HUD intact.

## Build

GitHub Actions builds a native `.hmod` against the pinned Horizon SDK.

1. Open the **Actions** tab.
2. Select **Build NOVA-HUD**.
3. Run the workflow with **Run workflow**, or push a commit to `main`.
4. Open the successful run and download **NOVA-HUD-native-hmod** under Artifacts.

The artifact is `nova_hud.hmod`. Native mods go in the instance's
`horizon-native-mods/` folder. Enable it in `horizon-mods.txt` with:

```text
mod.nova_hud:true
```

## Implementation status

The repository contains the native mod entry point and CI packaging pipeline.
The transparent hotbar rendering hooks are not implemented yet. They must be
added against the exact pinned Horizon GUI hook signatures while preserving
vanilla item count and durability rendering. The initial package is a buildable
scaffold, not yet the finished visual HUD.

## SDK pin

Horizon build: `a397caeaceaf33013856fcc42e439022effa5edb`.
