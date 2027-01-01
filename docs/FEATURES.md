# Horizon Visuals feature map

## Implemented
- Client-side entity silhouette ESP using Horizon's native outline hooks.
- Independent toggles for players, mobs, dropped items/XP, projectiles, vehicles, and miscellaneous entities.
- Independent colour settings for each group.
- Adjustable global outline radius.
- Unknown namespaced entity IDs fall back to the mob category.
- Unit tests for representative entity classification cases.

## Scope and limitations
This version draws silhouettes, not rectangular hitbox/AABB frames. It does not change hitboxes, reach, attack behaviour, packets, or server state. The hook only runs for entities Horizon asks the outline renderer to process; server tracking, render culling, and Horizon's documented entity exclusions still apply.

Distance/name/health labels and a custom in-world editor are not claimed as implemented: they need additional render/UI API support and should be added only after their exact Horizon interfaces are verified.
