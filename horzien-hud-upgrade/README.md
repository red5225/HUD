# Horzien HUD Upgrade

A separate native Horizon mod package for an integrated-world-only aim assist.

## Features

- Selects another player from the client-visible player roster.
- Uses an adjustable angular target radius around the crosshair.
- Smoothly eases the local view toward the best candidate.
- Optional auto-attack with an adjustable tick delay.
- Requires Horizon to report that this window owns the integrated server.
- Uses Horizon's normal target, attack-range, occlusion, cooldown and server validation checks. It does not attack through walls or extend reach.

The module is disabled by default. Enable it in Options → Mods → Horzien HUD Upgrade → Config.

## Build

The repository workflow builds this package separately from Horizon HUD Fixes and uploads it as the `Horzien-HUD-Upgrade-hmod` artifact.
